//! What the owner sets of the Bot (`pluto_core::bot::settings_form`): its name and its colour, its
//! quiet hours, the projects entrusted to it, the model that it may wake, when that one writes first,
//! and its limit for a day. Only what changed is sent, and the choices stay until the server took
//! them.

use pluto_core::bot::Call;
use pluto_core::bot::face::{self, Colour};
use pluto_core::bot::settings;
use pluto_core::bot::settings_form::{
    AT_NIGHT, FIRST, First, NEVER, NO_MODEL, NO_PROJECT, ONLY_READS, Readers, SENT, SettingsForm,
    TRUST, named_projects,
};
use pluto_core::bot::wakes::{self, Woken};
use pluto_core::protocol::Action;
use pluto_core::spaces::Space;
use serde_json::json;

use super::page::{BotFace, BotMood};
use super::{READERS, ask, listens};
use crate::Core;
use crate::catalog::{ModelOption, mark};
use crate::session::Session;

pub(super) struct Settings {
    serial: u64,
    pub(super) form: SettingsForm,
    /// Why it was not taken, in the server's own words.
    problem: Option<String>,
    /// The number of its request on its way.
    pub(super) sending: Option<u64>,
}

impl Settings {
    /// The server says what is set now; `forms` counts the forms that were opened.
    pub(super) fn follow(&mut self, known: &settings::Settings, forms: &mut u64) {
        if self.sending.is_some() {
            return;
        }
        let name = self.form.name.clone();
        self.form.follow(known);
        // The line where it is typed begins again with it.
        if self.form.name != name {
            *forms += 1;
            self.serial = *forms;
        }
    }

    /// The server did not take it: it is there to be sent again.
    pub(super) fn refused(&mut self, error: &str) {
        self.sending = None;
        self.problem = Some(error.to_owned());
    }
}

/// What a choice of the form changes.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Enum)]
pub enum BotSetting {
    Name,
    Colour,
    Quiet,
    Wakes,
    Level,
    Limit,
}

/// One of a few to choose from, sent back as its `value`.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotChoice {
    pub value: String,
    pub label: String,
    pub chosen: bool,
}

/// A colour of its face, and the face in it.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotColour {
    pub choice: BotChoice,
    pub face: BotFace,
}

/// How it shows itself.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotLooks {
    pub name: String,
    pub hint: String,
    pub example: String,
    pub colours: Vec<BotColour>,
}

/// The model that it may wake.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotWaking {
    /// "No model" or "A model".
    pub choices: Vec<BotChoice>,
    /// What it gets, or what is done without one.
    pub about: String,
    /// The one chosen, when one is to be.
    pub model: Option<String>,
    /// There are some to choose from.
    pub listed: bool,
    /// Who pays for it, and what its provider says of that.
    pub pays: Vec<String>,
    pub problem: Option<String>,
    /// When it writes first; empty where nothing can be said of it.
    pub levels: Vec<BotChoice>,
    pub levels_about: Vec<String>,
    /// How many times in any 24 hours, and how many it woke already.
    pub limits: Vec<BotChoice>,
    pub used: String,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotSettingsView {
    /// Tells the form from the one before: what the screen keeps of its fields goes with it.
    pub serial: u64,
    /// None on a server that gives it no face.
    pub looks: Option<BotLooks>,
    pub hours: Vec<BotChoice>,
    pub hours_about: String,
    /// The projects entrusted to it; none on a server whose Bot does nothing by itself.
    pub projects: Option<Vec<BotChoice>>,
    pub projects_about: String,
    /// None on a server that cannot say what a model costs.
    pub waking: Option<BotWaking>,
    /// What is left to choose, or that it cannot be saved now.
    pub note: Option<String>,
    pub problem: Option<String>,
    pub can_save: bool,
    pub busy: bool,
}

/// An agent of the owner's that it can wake, with its models.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotReader {
    pub name: String,
    pub mark: Option<String>,
    pub pays: String,
    /// Why it cannot be chosen now.
    pub refusal: Option<String>,
    pub models: Vec<ModelOption>,
}

fn choice(value: impl ToString, label: &str, chosen: bool) -> BotChoice {
    BotChoice {
        value: value.to_string(),
        label: label.into(),
        chosen,
    }
}

fn looks(form: &SettingsForm) -> Option<BotLooks> {
    let colour = form.colour.as_ref()?;
    let mut offered = Vec::from(Colour::ALL);
    // One of a later version stays among them while it is the one chosen.
    offered.extend(Some(colour.clone()).filter(|colour| !Colour::ALL.contains(colour)));
    let colours = offered.iter().map(|one| BotColour {
        choice: choice(one.word(), one.label(), one == colour),
        face: BotFace::of(one, BotMood::Watch),
    });
    Some(BotLooks {
        name: form.name.clone(),
        hint: format!("optional, {} characters at most", face::LONGEST_NAME),
        example: face::NAME.into(),
        colours: colours.collect(),
    })
}

fn waking(form: &SettingsForm, woken: Option<Woken>) -> Option<BotWaking> {
    if matches!(form.readers, Readers::Unknown) {
        return None;
    }
    let mut waking = BotWaking {
        choices: vec![
            choice(false, "No model", !form.wakes),
            choice(true, "A model", form.wakes),
        ],
        about: NO_MODEL.into(),
        model: None,
        listed: !form.known().is_empty(),
        pays: Vec::new(),
        problem: None,
        levels: Vec::new(),
        levels_about: Vec::new(),
        limits: Vec::new(),
        used: String::new(),
    };
    if !form.wakes {
        return Some(waking);
    }
    waking.about = SENT.into();
    waking.model = Some(form.model_said());
    waking.problem = form.model_problem();
    if let Some((Some(reader), _)) = form.reader() {
        let said = [&reader.pays, &reader.terms].into_iter();
        waking.pays = said.filter(|line| !line.is_empty()).cloned().collect();
    }
    match form.first() {
        First::Unsaid => {}
        First::OnlyReads => waking.levels_about = vec![ONLY_READS.into()],
        First::Chosen => {
            let levels = form.levels();
            let offered = levels.iter().enumerate().map(|(place, level)| {
                choice(place, level.label(), form.level.as_ref() == Some(level))
            });
            waking.levels = offered.collect();
            let never = choice("never", NEVER, form.level.is_none());
            waking.levels.push(never);
            waking.levels_about = vec![form.level_about().into()];
            if form.level.is_some() {
                waking.levels_about.push(FIRST.into());
            }
        }
    }
    let limits = form.limits.iter();
    let limits = limits.map(|limit| choice(limit, &limit.to_string(), *limit == form.limit));
    waking.limits = limits.collect();
    waking.used = wakes::used(woken, form.limit);
    Some(waking)
}

fn view(session: &Session) -> Option<BotSettingsView> {
    let settings = session.bot.settings.as_ref()?;
    let form = &settings.form;
    let listens = listens(session);
    let busy = settings.sending.is_some();
    let left = form.change().err();
    let hours = form.offered.iter().enumerate();
    let hours = hours.map(|(place, one)| choice(place, &one.label(), form.chosen == Some(place)));
    let never = choice("never", NEVER, form.chosen.is_none());
    let projects = form.projects.as_ref().map(|projects| {
        let projects = projects.iter();
        let offered = projects.map(|(id, name)| choice(id, name, form.entrusted.contains(id)));
        offered.collect::<Vec<_>>()
    });
    let woken = session.bot.state.as_ref().and_then(|state| state.woken);
    Some(BotSettingsView {
        serial: settings.serial,
        looks: looks(form),
        hours: hours.chain([never]).collect(),
        hours_about: AT_NIGHT.into(),
        projects_about: match &projects {
            Some(projects) if projects.is_empty() => NO_PROJECT,
            _ => TRUST,
        }
        .into(),
        projects,
        waking: waking(form, woken),
        note: match (listens, busy) {
            (false, false) => {
                Some("Not connected: this can be saved once the connection is back.".into())
            }
            _ => left.map(str::to_owned),
        },
        problem: settings.problem.clone(),
        can_save: listens && !busy && left.is_none(),
        busy,
    })
}

fn set(form: &mut SettingsForm, setting: BotSetting, value: String) {
    let place = value.parse::<usize>().ok();
    match setting {
        BotSetting::Name => form.name = value,
        BotSetting::Colour => form.colour = Some(Colour::of(&value)),
        BotSetting::Quiet => form.chosen = place.filter(|place| *place < form.offered.len()),
        BotSetting::Wakes => form.wakes = value == "true",
        BotSetting::Level => form.level = place.and_then(|place| form.levels().get(place).cloned()),
        BotSetting::Limit => {
            let limit = value.parse().ok();
            if let Some(limit) = limit.filter(|limit| form.limits.contains(limit)) {
                form.limit = limit;
            }
        }
    }
}

impl Core {
    /// Changes the form, unless it is on its way.
    fn change_bot_settings(&self, change: impl FnOnce(&mut SettingsForm)) {
        self.update(|app, _| {
            let settings = app.session.bot.settings.as_mut();
            if let Some(settings) = settings.filter(|settings| settings.sending.is_none()) {
                change(&mut settings.form);
                settings.problem = None;
            }
        });
    }
}

#[uniffi::export]
impl Core {
    /// Opens the form on what is set now, on the wall of the time zone `zone`. False while nothing
    /// is known of it.
    pub fn bot_settings_open(&self, zone: String) -> bool {
        self.update(|app, _| {
            let session = &mut app.session;
            let Some(state) = session.bot.state.clone() else {
                return false;
            };
            let Some(known) = &state.settings else {
                return false;
            };
            let code = session.state.projects.iter();
            let code = code.filter(|project| session.project_space(project) == Space::Code);
            let projects = state.asks.is_some().then(|| named_projects(code));
            session.bot.forms += 1;
            session.bot.settings = Some(Settings {
                serial: session.bot.forms,
                form: SettingsForm::new(known, projects, &zone),
                problem: None,
                sending: None,
            });
            let sent = session.send(Action::Request {
                key: READERS.into(),
                method: wakes::READERS,
                payload: json!({}),
            });
            if !sent && let Some(settings) = &mut session.bot.settings {
                settings.form.lose_readers();
            }
            true
        })
    }

    /// None once the server took them: their page closes.
    pub fn bot_settings(&self) -> Option<BotSettingsView> {
        self.read(|app| view(&app.session))
    }

    pub fn bot_settings_set(&self, setting: BotSetting, value: String) {
        self.change_bot_settings(|form| set(form, setting, value));
    }

    /// Entrusts the project `id`, or no longer. Said as it is wanted: the list may have changed since
    /// it was drawn.
    pub fn bot_settings_entrust(&self, id: String, entrusts: bool) {
        self.change_bot_settings(|form| form.entrust(&id, entrusts));
    }

    /// The models to choose from, by who pays for them.
    pub fn bot_readers(&self) -> Vec<BotReader> {
        self.read(|app| {
            let session = &app.session;
            let Some(settings) = &session.bot.settings else {
                return Vec::new();
            };
            let chosen = settings.form.model.as_ref();
            let readers = settings.form.known().iter().map(|reader| {
                let mut providers = session.providers().iter();
                let known = providers.find(|one| one["instanceId"] == *reader.instance);
                let driver = known.and_then(|one| one["driver"].as_str());
                let models = reader.models.iter().map(|(slug, label)| ModelOption {
                    instance_id: reader.instance.clone(),
                    slug: slug.clone(),
                    label: label.clone(),
                    checked: chosen.is_some_and(|(instance, model)| {
                        (instance, model) == (&reader.instance, slug)
                    }),
                });
                BotReader {
                    name: reader.name.clone(),
                    mark: driver.and_then(mark).map(str::to_owned),
                    pays: reader.pays.clone(),
                    refusal: reader.refusal.clone(),
                    models: models.collect(),
                }
            });
            readers.collect()
        })
    }

    pub fn bot_settings_model(&self, instance: String, model: String) {
        self.change_bot_settings(|form| form.model = Some((instance, model)));
    }

    /// Sends what changed.
    pub fn bot_settings_save(&self) {
        self.update(|app, _| {
            let session = &mut app.session;
            if !listens(session) {
                return;
            }
            let settings = session.bot.settings.as_mut();
            let Some(settings) = settings.filter(|settings| settings.sending.is_none()) else {
                return;
            };
            match settings.form.change() {
                Ok(change) if change.is_none() => session.bot.settings = None,
                Ok(change) => {
                    settings.problem = None;
                    // Its answer may come at once, when it cannot be sent.
                    settings.sending = Some(session.bot.sent + 1);
                    ask(session, Call::ChangeSettings(change));
                }
                Err(problem) => settings.problem = Some(problem.into()),
            }
        });
    }

    /// Their page was left without saving.
    pub fn bot_settings_close(&self) {
        self.hub.lock().session.bot.settings = None;
    }
}
