//! The dialog of what the owner sets of the Bot: its name and its colour, its quiet hours, the projects entrusted to it, the
//! model that it may wake, when that one writes first, and its limit for a day. A choice is sent as the dialog is saved, and
//! stays there until the server took it.
//!
//! The server says which models can be chosen, who pays for each and what the provider's terms say
//! of it (`wakes::READERS`); it is asked each time the dialog opens, since a sign-in may have come
//! or gone. No model is chosen for the owner.

use eframe::egui::{Id, Rect, Ui};
use pluto_core::bot::face::{self, Colour, Face, FaceChange};
use pluto_core::bot::settings::{Change, Quiet};
use pluto_core::bot::wakes::{self, FIRST_LIMIT, LIMITS, Level, Reader, Wakes, Woken};
use pluto_core::bot::{Call, settings::Settings as Known};
use pluto_core::forge::one_line;
use serde_json::{Value, json};

use super::face::colours;
use super::form::return_in;
use super::{PREFIX, READERS, UNREADABLE};
use crate::app::App;
use crate::model::{ModelSelection, Project};
use crate::protocol::UNKNOWN_REQUEST;
use crate::theme::{self, Weight, font};
use crate::ui::chat::read_time_zone;
use crate::ui::scheduled_tasks::parts::{
    CONTROL, Dialog, Field, GAP, Said, label, labeled, line, note, toggles, trigger, warning,
};
use crate::ui::widgets;

pub(super) const SETTINGS: &str = "Bot settings";
const NAME_LINE: &str = "bot-name";
const QUIET: &str = "bot-quiet";
const NEVER: &str = "Never";
const WAKES: &str = "bot-wakes";
const MODEL_MENU: &str = "bot-model";
const LIMIT: &str = "bot-limit";
const LEVEL: &str = "bot-level";
const ENTRUSTED: &str = "bot-entrusted";
const ABOUT: &str = "How it shows itself, when it may tell you things, what it may do, and the model that \
                     it may wake.";
const TRUST: &str = "There the Bot writes to threads, those in Full access too, and starts some without \
                     asking you, 20 a day at most. It still asks for a command, and once it has read \
                     a text from outside. A project that is private for your chats stays hidden from \
                     it.";
/// How much of a project's name is on its button, in characters.
const NAME: usize = 32;
pub(super) const AT_NIGHT: &str =
    "Then the Bot tells you reminders alone. The rest comes when they end, in one message.";
const NO_MODEL: &str = "Choose who pays for it. Until then, the Bot tells you what changed without a \
                        model, and never writes to you first.";
const SENT: &str = "To sum up what changed, it gets the lines that changed on a page, the notes of a \
                    release or the end of the log of tests that failed, and nothing of yours. It has \
                    no tool.";
const NEVER_FIRST: &str = "It sums up what changed. It writes to you only in answer.";
const FIRST: &str = "To write first, it works out of your sight with the rights that it has in your \
                     conversation. Its provider then gets your memory, its notebook, your last \
                     messages, and the names and texts of the threads that it looks at.";
const ONLY_READS: &str = "This model can only sum up what changed. To write first, the Bot needs \
                          Claude Code, Codex or OpenCode 2.";

/// What the server says of the models that can be chosen.
enum Readers {
    Asked,
    /// Its version does not know the request.
    Unknown,
    Failed(String),
    Known(Vec<Reader>),
}

pub(super) struct Settings {
    /// As it is typed.
    name: String,
    /// `None` for a server that gives the Bot no face.
    colour: Option<Colour>,
    face_before: Option<Face>,
    /// The hours to choose from: those that a client offers, and the owner's when they are others.
    offered: Vec<Quiet>,
    /// By its place among `offered`; none is never.
    chosen: Option<usize>,
    quiet_before: Option<usize>,
    /// The projects of code, by their ids and names, and those entrusted; `None` for a server whose
    /// Bot does nothing by itself.
    projects: Option<Vec<(String, String)>>,
    entrusted: Vec<String>,
    entrusted_before: Vec<String>,
    readers: Readers,
    /// A model may be woken: the one of `model`, once there is one.
    wakes: bool,
    /// Its agent and its id.
    model: Option<(String, String)>,
    /// The limits to choose from, and the one chosen.
    limits: Vec<u64>,
    limit: u64,
    /// When it writes first; `None` is never.
    level: Option<Level>,
    wakes_before: Option<Wakes>,
    /// Why it was not taken, in the server's own words.
    problem: Option<String>,
    /// The number of its request on its way.
    sending: Option<u64>,
}

impl Settings {
    fn new(known: &Known, projects: Option<Vec<(String, String)>>, time_zone: &str) -> Self {
        let offered = Quiet::OFFERED.map(|hours| Quiet::new(hours, time_zone));
        let mut offered = Vec::from(offered);
        let chosen = known.quiet.as_ref().map(|quiet| {
            let same = |one: &Quiet| one.hours() == quiet.hours();
            offered.iter().position(same).unwrap_or_else(|| {
                offered.push(quiet.clone());
                offered.len() - 1
            })
        });
        let wakes = known.wakes.clone();
        let limit = wakes.as_ref().map_or(FIRST_LIMIT, |wakes| wakes.limit);
        let mut limits = Vec::from(LIMITS);
        if !limits.contains(&limit) {
            limits.push(limit);
            limits.sort_unstable();
        }
        let face = known.face.clone();
        Self {
            name: (face.as_ref())
                .and_then(|face| face.name.clone())
                .unwrap_or_default(),
            colour: face.as_ref().map(|face| face.colour.clone()),
            face_before: face,
            offered,
            chosen,
            quiet_before: chosen,
            projects,
            entrusted: known.entrusted.clone(),
            entrusted_before: known.entrusted.clone(),
            readers: Readers::Asked,
            wakes: wakes.is_some(),
            model: wakes.clone().map(|wakes| (wakes.instance, wakes.model)),
            limits,
            limit,
            level: match &wakes {
                Some(wakes) => wakes.level.clone(),
                None => Some(Level::ALL[0].clone()),
            },
            wakes_before: wakes,
            problem: None,
            sending: None,
        }
    }

    pub(super) fn waits_for(&self, number: u64) -> bool {
        self.sending == Some(number)
    }

    /// The server did not take it: it is there to be sent again.
    pub(super) fn refused(&mut self, error: &str) {
        self.sending = None;
        self.problem = Some(error.to_owned());
    }

    pub(super) fn take_readers(&mut self, result: &Result<Value, String>) {
        self.readers = match result {
            Ok(answer) => Reader::list(answer)
                .map_or_else(|| Readers::Failed(UNREADABLE.to_owned()), Readers::Known),
            Err(error) if error == UNKNOWN_REQUEST => Readers::Unknown,
            Err(error) => Readers::Failed(error.clone()),
        };
    }

    /// The connection dropped before they came: opening the dialog again asks for them.
    pub(super) fn lose_readers(&mut self) {
        if matches!(self.readers, Readers::Asked) {
            self.readers = Readers::Failed("The connection dropped before they came.".into());
        }
    }

    fn known(&self) -> &[Reader] {
        match &self.readers {
            Readers::Known(readers) => readers,
            _ => &[],
        }
    }

    /// Who reads, and by which model, as chosen now; the agent is `None` when it is gone.
    fn reader(&self) -> Option<(Option<&Reader>, &str)> {
        let (instance, model) = self.model.as_ref()?;
        let reader = self.known().iter().find(|one| one.instance == *instance);
        Some((reader, model))
    }

    /// Whether the model chosen can be the Bot's agent. While nothing says, what was chosen stays.
    fn may_write_first(&self) -> bool {
        let reader = self.reader().and_then(|(reader, _)| reader);
        reader.is_none_or(|reader| reader.acts)
    }

    /// What the owner chose for the wakes; an error is what is left to choose.
    fn wanted(&self) -> Result<Option<Wakes>, &'static str> {
        if !self.wakes {
            return Ok(None);
        }
        let (instance, model) = self
            .model
            .clone()
            .ok_or("Choose the model that it may wake.")?;
        Ok(Some(Wakes {
            instance,
            model,
            limit: self.limit,
            level: self.level.clone().filter(|_| self.may_write_first()),
        }))
    }

    /// What is to be sent.
    fn change(&self) -> Result<Change, &'static str> {
        let wakes = self.wanted()?;
        let quiet = self.chosen.map(|place| self.offered[place].clone());
        Ok(Change {
            face: self.wanted_face()?,
            quiet: (self.chosen != self.quiet_before).then_some(quiet),
            wakes: (wakes != self.wakes_before).then_some(wakes),
            entrusted: (self.entrusted != self.entrusted_before).then(|| self.entrusted.clone()),
        })
    }

    /// How the Bot shows itself, for a server that lets the owner choose. Returns its first control.
    fn face(&mut self, ui: &mut Ui) -> Option<Id> {
        let colour = self.colour.as_mut()?;
        let name = Field {
            id: Id::new(NAME_LINE),
            name: "Name",
            example: face::NAME,
            secret: false,
        };
        let hint = format!("optional, {} characters at most", face::LONGEST_NAME);
        let before = self.name.len();
        labeled(ui, name.name, &hint, &name, &mut self.name);
        ui.add_space(GAP);
        label(ui, "Colour", "");
        let clicked = colours(ui, "bot-colour", colour);
        if clicked.is_some() || self.name.len() != before {
            self.problem = None;
        }
        if let Some(clicked) = clicked {
            *colour = clicked;
        }
        ui.add_space(GAP);
        Some(name.id)
    }

    /// What the owner chose of its face, when it is another than before.
    fn wanted_face(&self) -> Result<Option<FaceChange>, &'static str> {
        let (Some(before), Some(colour)) = (&self.face_before, &self.colour) else {
            return Ok(None);
        };
        // One that was not touched is not judged: a later server may allow more.
        let name = match self.name == before.name.as_deref().unwrap_or_default() {
            true => before.name.clone(),
            false => face::name_of(&self.name)?,
        };
        // Another client may have changed the rest meanwhile.
        let change = FaceChange {
            name: (name != before.name).then_some(name),
            colour: (*colour != before.colour).then(|| colour.clone()),
        };
        Ok((!change.is_none()).then_some(change))
    }

    fn quiet_hours(&mut self, ui: &mut Ui) {
        label(ui, "Quiet hours", "");
        if choose_hours(ui, QUIET, &self.offered, &mut self.chosen) {
            self.problem = None;
        }
        ui.add_space(6.0);
        note(ui, AT_NIGHT, 12.0, theme::muted_foreground());
    }

    fn trust(&mut self, ui: &mut Ui) {
        let Some(projects) = &self.projects else {
            return;
        };
        ui.add_space(GAP);
        label(ui, "Projects entrusted to it", "");
        let muted = theme::muted_foreground();
        if projects.is_empty() {
            note(ui, "There is no project of code yet.", 12.0, muted);
            return;
        }
        let choices: Vec<_> = projects
            .iter()
            .map(|(id, name)| (name.as_str(), self.entrusted.contains(id), true))
            .collect();
        if let Some(clicked) = toggles(ui, ENTRUSTED, 10.0, &choices) {
            let id = &projects[clicked].0;
            match self.entrusted.iter().position(|one| one == id) {
                Some(place) => _ = self.entrusted.remove(place),
                None => self.entrusted.push(id.clone()),
            }
            self.problem = None;
        }
        ui.add_space(6.0);
        note(ui, TRUST, 12.0, muted);
    }

    /// The model that may be woken. Returns where its picker opens, once there is something in it.
    fn model(
        &mut self,
        ui: &mut Ui,
        woken: Option<Woken>,
        open: &mut Option<String>,
    ) -> Option<Rect> {
        let muted = theme::muted_foreground();
        label(ui, "The model that it may wake", "");
        let choices = [
            ("No model", !self.wakes, true),
            ("A model", self.wakes, true),
        ];
        if let Some(clicked) = toggles(ui, WAKES, 10.0, &choices) {
            self.wakes = clicked == 1;
            self.problem = None;
        }
        ui.add_space(6.0);
        if !self.wakes {
            note(ui, NO_MODEL, 12.0, muted);
            return None;
        }
        note(ui, SENT, 12.0, muted);
        ui.add_space(GAP);
        label(ui, "Model", "");
        let place = line(ui, CONTROL);
        let value = match (&self.readers, self.reader()) {
            (_, Some((Some(reader), model))) => {
                format!("{}, {}", reader.model_name(model), reader.name)
            }
            (_, Some((None, model))) => model.to_owned(),
            (Readers::Asked, None) => "Loading\u{2026}".into(),
            (_, None) => "Choose a model".into(),
        };
        let listed = !self.known().is_empty();
        if trigger(ui, place, Id::new(MODEL_MENU), "Model", &value, None) && listed {
            *open = Some(MODEL_MENU.into());
        }
        ui.add_space(6.0);
        match (&self.readers, self.reader()) {
            (Readers::Failed(why), _) => {
                warning(ui, &format!("The models could not be listed: {why}"));
            }
            (Readers::Known(readers), _) if readers.is_empty() => warning(
                ui,
                "None of your agents can be kept from its tools. Claude Code, Codex, OpenCode 2 \
                 or a key can.",
            ),
            (Readers::Known(_), Some((None, _))) => {
                warning(
                    ui,
                    "This model is no longer there. Nothing is asked of another one.",
                );
            }
            (_, Some((Some(reader), _))) => {
                note(ui, &reader.pays, 12.0, muted);
                ui.add_space(4.0);
                note(ui, &reader.terms, 12.0, muted);
                if let Some(refusal) = &reader.refusal {
                    ui.add_space(4.0);
                    warning(ui, refusal);
                }
            }
            (_, None) | (Readers::Asked | Readers::Unknown, _) => {}
        }
        self.first(ui);
        ui.add_space(GAP);
        label(ui, "Limit for a day", "wakes in any 24 hours");
        let names: Vec<String> = self.limits.iter().map(u64::to_string).collect();
        let choices: Vec<_> = names
            .iter()
            .zip(&self.limits)
            .map(|(name, limit)| (name.as_str(), *limit == self.limit, true))
            .collect();
        if let Some(clicked) = toggles(ui, LIMIT, 14.0, &choices) {
            self.limit = self.limits[clicked];
            self.problem = None;
        }
        ui.add_space(6.0);
        note(ui, &wakes::used(woken, self.limit), 12.0, muted);
        listed.then_some(place)
    }

    /// When the model chosen writes first, or why it cannot.
    fn first(&mut self, ui: &mut Ui) {
        let muted = theme::muted_foreground();
        // Its agent alone says whether it can: a server that says so of none has no such thing.
        let Some((Some(reader), _)) = self.reader() else {
            return;
        };
        if !reader.acts {
            if self.known().iter().any(|reader| reader.acts) {
                ui.add_space(GAP);
                label(ui, "When it writes first", "");
                note(ui, ONLY_READS, 12.0, muted);
            }
            return;
        }
        ui.add_space(GAP);
        label(ui, "When it writes first", "");
        let mut levels = Vec::from(Level::ALL);
        levels.extend(self.level.clone().filter(|level| !levels.contains(level)));
        let mut choices: Vec<_> = levels
            .iter()
            .map(|level| (level.label(), self.level.as_ref() == Some(level), true))
            .collect();
        choices.push((NEVER, self.level.is_none(), true));
        if let Some(clicked) = toggles(ui, LEVEL, 10.0, &choices) {
            self.level = levels.get(clicked).cloned();
            self.problem = None;
        }
        ui.add_space(6.0);
        let about = self.level.as_ref().map_or(NEVER_FIRST, Level::about);
        note(ui, about, 12.0, muted);
        if self.level.is_some() {
            ui.add_space(4.0);
            note(ui, FIRST, 12.0, muted);
        }
    }
}

/// Of the words of an hour on both sides.
const PAD: f32 = 10.0;

/// The quiet hours `offered`, and never. Whether another one was chosen, by its place.
pub(super) fn choose_hours(
    ui: &mut Ui,
    id: &str,
    offered: &[Quiet],
    chosen: &mut Option<usize>,
) -> bool {
    let names: Vec<String> = offered.iter().map(Quiet::label).collect();
    let mut choices: Vec<_> = names
        .iter()
        .enumerate()
        .map(|(place, name)| (name.as_str(), *chosen == Some(place), true))
        .collect();
    choices.push((NEVER, chosen.is_none(), true));
    let Some(clicked) = toggles(ui, id, PAD, &choices) else {
        return false;
    };
    *chosen = (clicked < offered.len()).then_some(clicked);
    true
}

/// How wide [`choose_hours`] is on one line.
pub(super) fn hours_width(ui: &Ui, offered: &[Quiet]) -> f32 {
    let names = offered.iter().map(Quiet::label).chain([NEVER.to_owned()]);
    let medium = font(13.0, Weight::Medium);
    let widths =
        names.map(|name| (widgets::text_width(ui, &name, medium.clone()) + 2.0 * PAD).ceil() + 4.0);
    widths.sum::<f32>().ceil()
}

/// `name` on a line that a button has room for.
fn short(name: &str) -> String {
    let mut name = one_line(name);
    if let Some((end, _)) = name.char_indices().nth(NAME) {
        name.truncate(end);
        name.push('\u{2026}');
    }
    name
}

/// The folder that tells the project at `root` from those at `others`, which look the same: the last
/// one of its path that none of them has in the same place, from the end.
fn folder_apart<'a>(root: &'a str, others: &[&str]) -> Option<&'a str> {
    let from_end = |path: &'a str| path.rsplit(['/', '\\']).filter(|part| !part.is_empty());
    let same = |other: &&str| {
        let other = other.rsplit(['/', '\\']).filter(|part| !part.is_empty());
        from_end(root)
            .zip(other)
            .take_while(|(a, b)| a == b)
            .count()
    };
    let shared = others.iter().map(same).max()?;
    from_end(root).nth(shared).or(Some(root))
}

impl App {
    pub(super) fn open_bot_settings(&mut self) {
        let state = self.bot.state.as_ref();
        let Some(settings) = state.and_then(|state| state.settings.as_ref()) else {
            return;
        };
        let zone = read_time_zone().unwrap_or_else(|| "UTC".to_owned());
        let trusts = state.is_some_and(|state| state.asks.is_some());
        let settings = Settings::new(settings, trusts.then(|| self.projects_of_code()), &zone);
        self.open_menu = None;
        self.bot.settings = Some(settings);
        self.send_request(format!("{PREFIX}{READERS}"), wakes::READERS, json!({}));
    }

    /// The ids and the names of the projects that can be entrusted, as their buttons say them.
    fn projects_of_code(&self) -> Vec<(String, String)> {
        let projects = self.state.projects.iter();
        let code = projects.filter(|project| !self.is_chats(project));
        let code: Vec<_> = code
            .map(|project| (project, short(&project.title)))
            .collect();
        let mut named: Vec<_> = (code.iter())
            .map(|(project, name)| {
                let alike =
                    |(other, named): &&(&Project, String)| named == name && other.id != project.id;
                let others = code.iter().filter(alike);
                let others: Vec<_> = others.map(|(other, _)| &*other.workspace_root).collect();
                let name = match folder_apart(&project.workspace_root, &others) {
                    Some(folder) => format!("{name}, in {}", short(folder)),
                    None => name.clone(),
                };
                (project.id.clone(), name)
            })
            .collect();
        named.sort_by_key(|(_, name)| name.to_lowercase());
        named
    }

    pub(super) fn bot_settings_dialog(&mut self, ui: &mut Ui) {
        let Some(mut settings) = self.bot.settings.take() else {
            return;
        };
        let listens = self.bot_listens();
        let busy = settings.sending.is_some();
        let away = "Not connected: this can be saved once the connection is back.";
        let left = settings.change().err();
        let notice = match (listens, busy) {
            (false, false) => Some(away),
            _ => left,
        };
        let problem = settings.problem.clone();
        let mut open = self.open_menu.take();
        let picking = open.as_deref() == Some(MODEL_MENU);
        let dialog = Dialog {
            id: "bot-settings",
            page: "",
            title: SETTINGS,
            about: ABOUT,
            width: 480.0,
            closes: !busy,
            covered: picking,
            notice,
            problem: problem.as_deref(),
            buttons: [
                ("Cancel", !busy),
                (
                    if busy { "Saving\u{2026}" } else { "Save" },
                    listens && !busy && left.is_none(),
                ),
            ],
        };
        let screen = ui.ctx().content_rect();
        let sends = listens && !busy && !picking && return_in(ui, &[NAME_LINE]);
        let woken = self.bot.state.as_ref().and_then(|state| state.woken);
        let mut anchor = None;
        let said = dialog.show(ui, screen, |ui| {
            if busy {
                ui.disable();
            }
            let first = settings.face(ui);
            settings.quiet_hours(ui);
            settings.trust(ui);
            // A server that cannot say what a model costs offers none.
            if !matches!(settings.readers, Readers::Unknown) {
                ui.add_space(GAP);
                anchor = settings.model(ui, woken, &mut open);
            }
            first.or(Some(Id::new((QUIET, 0_usize))))
        });
        self.open_menu = open;
        if let Some(anchor) = anchor {
            self.bot_model_picker(ui, anchor, &mut settings);
        }
        let said = said.or(sends.then_some(Said::Button(1)));
        // Once drawn: Return may come with the last letters of the name.
        match (said, settings.change()) {
            (Some(Said::Close | Said::Button(0)), _) => return,
            (Some(Said::Button(_)), Ok(change)) if change.is_none() => return,
            (Some(Said::Button(_)), Ok(change)) => {
                self.ask_bot(Call::ChangeSettings(change));
                settings.sending = Some(self.bot.sent);
                settings.problem = None;
            }
            _ => {}
        }
        self.bot.settings = Some(settings);
    }

    /// The models that the server says can be chosen, by the marks that they have elsewhere.
    fn bot_model_picker(&mut self, ui: &mut Ui, anchor: Rect, settings: &mut Settings) {
        if self.open_menu.as_deref() != Some(MODEL_MENU) {
            return;
        }
        let (instance_id, model) = settings.model.clone().unwrap_or_default();
        let current = ModelSelection {
            instance_id,
            model,
            ..ModelSelection::default()
        };
        let writers = self.writers(&current);
        let readers = settings.known();
        let offered: Vec<Value> = readers
            .iter()
            .map(|reader| {
                let known = writers
                    .iter()
                    .find(|one| one["instanceId"] == *reader.instance);
                // The picker drops an agent of no kind: one that the config does not name has "".
                let mut offered = known.cloned().unwrap_or_else(|| json!({"driver": ""}));
                offered["instanceId"] = json!(reader.instance);
                offered["displayName"] = json!(reader.name);
                offered["enabled"] = json!(true);
                offered["installed"] = json!(true);
                offered["status"] = json!(match reader.refusal {
                    Some(_) => "error",
                    None => "ready",
                });
                offered["message"] = json!(reader.refusal);
                let models = reader.models.iter();
                let models = models.map(|(id, name)| json!({"slug": id, "name": name}));
                offered["models"] = models.collect();
                offered
            })
            .collect();
        if self.picker_provider.is_none() && settings.reader().is_none_or(|(of, _)| of.is_none()) {
            let first = readers.iter().find(|reader| reader.refusal.is_none());
            self.picker_provider = first.map(|reader| reader.instance.clone());
        }
        if let Some(chosen) = self.picker_among(ui, anchor, MODEL_MENU, current, offered) {
            settings.model = Some((chosen.instance_id, chosen.model));
            settings.problem = None;
        }
    }
}
