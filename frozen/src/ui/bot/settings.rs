//! The dialog of what the owner sets of the Bot: its name and its colour, its quiet hours, the projects entrusted to it, the
//! model that it may wake, when that one writes first, and its limit for a day. A choice is sent as the dialog is saved, and
//! stays there until the server took it.
//!
//! `pluto_core::bot::settings_form` says what can be chosen and what is sent.

use eframe::egui::{Id, Rect, Ui};
use pluto_core::bot::Call;
use pluto_core::bot::face;
use pluto_core::bot::settings::{self, Quiet};
use pluto_core::bot::settings_form::{
    AT_NIGHT, FIRST, First, NEVER, NO_MODEL, NO_PROJECT, ONLY_READS, Readers, SENT, SettingsForm,
    TRUST, named_projects,
};
use pluto_core::bot::wakes::{self, Woken};
use serde_json::{Value, json};

use super::face::colours;
use super::form::return_in;
use super::{PREFIX, READERS};
use crate::app::App;
use crate::model::ModelSelection;
use crate::theme::{self, Weight, font};
use crate::ui::chat::read_time_zone;
use crate::ui::scheduled_tasks::parts::{
    CONTROL, Dialog, Field, GAP, Said, label, labeled, line, note, toggles, trigger, warning,
};
use crate::ui::widgets;

pub(super) const SETTINGS: &str = "Bot settings";
const NAME_LINE: &str = "bot-name";
const QUIET: &str = "bot-quiet";
const WAKES: &str = "bot-wakes";
const MODEL_MENU: &str = "bot-model";
const LIMIT: &str = "bot-limit";
const LEVEL: &str = "bot-level";
const ENTRUSTED: &str = "bot-entrusted";
const ABOUT: &str = "How it shows itself, when it may tell you things, what it may do, and the model that \
                     it may wake.";

pub(super) struct Settings {
    form: SettingsForm,
    /// Why it was not taken, in the server's own words.
    problem: Option<String>,
    /// The number of its request on its way.
    sending: Option<u64>,
}

impl Settings {
    fn new(form: SettingsForm) -> Self {
        Self {
            form,
            problem: None,
            sending: None,
        }
    }

    pub(super) fn waits_for(&self, number: u64) -> bool {
        self.sending == Some(number)
    }

    /// The server says what is set now: what was not touched here takes it.
    pub(super) fn follow(&mut self, known: &settings::Settings) {
        if self.sending.is_none() {
            self.form.follow(known);
        }
    }

    /// The server did not take it: it is there to be sent again.
    pub(super) fn refused(&mut self, error: &str) {
        self.sending = None;
        self.problem = Some(error.to_owned());
    }

    pub(super) fn take_readers(&mut self, result: &Result<Value, String>) {
        self.form.take_readers(result);
    }

    pub(super) fn lose_readers(&mut self) {
        self.form.lose_readers();
    }

    /// How the Bot shows itself, for a server that lets the owner choose. Returns its first control.
    fn face(&mut self, ui: &mut Ui) -> Option<Id> {
        let form = &mut self.form;
        let colour = form.colour.as_mut()?;
        let name = Field {
            id: Id::new(NAME_LINE),
            name: "Name",
            example: face::NAME,
            secret: false,
        };
        let hint = format!("optional, {} characters at most", face::LONGEST_NAME);
        let before = form.name.len();
        labeled(ui, name.name, &hint, &name, &mut form.name);
        ui.add_space(GAP);
        label(ui, "Colour", "");
        let clicked = colours(ui, "bot-colour", colour);
        if clicked.is_some() || form.name.len() != before {
            self.problem = None;
        }
        if let Some(clicked) = clicked {
            *colour = clicked;
        }
        ui.add_space(GAP);
        Some(name.id)
    }

    fn quiet_hours(&mut self, ui: &mut Ui) {
        label(ui, "Quiet hours", "");
        if choose_hours(ui, QUIET, &self.form.offered, &mut self.form.chosen) {
            self.problem = None;
        }
        ui.add_space(6.0);
        note(ui, AT_NIGHT, 12.0, theme::muted_foreground());
    }

    fn trust(&mut self, ui: &mut Ui) {
        let Some(projects) = &self.form.projects else {
            return;
        };
        ui.add_space(GAP);
        label(ui, "Projects entrusted to it", "");
        let muted = theme::muted_foreground();
        if projects.is_empty() {
            note(ui, NO_PROJECT, 12.0, muted);
            return;
        }
        let choices: Vec<_> = projects
            .iter()
            .map(|(id, name)| (name.as_str(), self.form.entrusted.contains(id), true))
            .collect();
        if let Some(clicked) = toggles(ui, ENTRUSTED, 10.0, &choices) {
            let id = projects[clicked].0.clone();
            let entrusts = !self.form.entrusted.contains(&id);
            self.form.entrust(&id, entrusts);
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
            ("No model", !self.form.wakes, true),
            ("A model", self.form.wakes, true),
        ];
        if let Some(clicked) = toggles(ui, WAKES, 10.0, &choices) {
            self.form.wakes = clicked == 1;
            self.problem = None;
        }
        ui.add_space(6.0);
        if !self.form.wakes {
            note(ui, NO_MODEL, 12.0, muted);
            return None;
        }
        note(ui, SENT, 12.0, muted);
        ui.add_space(GAP);
        label(ui, "Model", "");
        let place = line(ui, CONTROL);
        let value = self.form.model_said();
        let listed = !self.form.known().is_empty();
        if trigger(ui, place, Id::new(MODEL_MENU), "Model", &value, None) && listed {
            *open = Some(MODEL_MENU.into());
        }
        ui.add_space(6.0);
        let mut problem = self.form.model_problem();
        if let Some((Some(reader), _)) = self.form.reader() {
            note(ui, &reader.pays, 12.0, muted);
            ui.add_space(4.0);
            note(ui, &reader.terms, 12.0, muted);
            if let Some(problem) = problem.take() {
                ui.add_space(4.0);
                warning(ui, &problem);
            }
        }
        if let Some(problem) = problem {
            warning(ui, &problem);
        }
        self.first(ui);
        ui.add_space(GAP);
        label(ui, "Limit for a day", "wakes in any 24 hours");
        let names: Vec<String> = self.form.limits.iter().map(u64::to_string).collect();
        let choices: Vec<_> = names
            .iter()
            .zip(&self.form.limits)
            .map(|(name, limit)| (name.as_str(), *limit == self.form.limit, true))
            .collect();
        if let Some(clicked) = toggles(ui, LIMIT, 14.0, &choices) {
            self.form.limit = self.form.limits[clicked];
            self.problem = None;
        }
        ui.add_space(6.0);
        note(ui, &wakes::used(woken, self.form.limit), 12.0, muted);
        listed.then_some(place)
    }

    /// When the model chosen writes first, or why it cannot.
    fn first(&mut self, ui: &mut Ui) {
        let muted = theme::muted_foreground();
        match self.form.first() {
            First::Unsaid => return,
            First::OnlyReads => {
                ui.add_space(GAP);
                label(ui, "When it writes first", "");
                note(ui, ONLY_READS, 12.0, muted);
                return;
            }
            First::Chosen => {}
        }
        ui.add_space(GAP);
        label(ui, "When it writes first", "");
        let levels = self.form.levels();
        let mut choices: Vec<_> = levels
            .iter()
            .map(|level| (level.label(), self.form.level.as_ref() == Some(level), true))
            .collect();
        choices.push((NEVER, self.form.level.is_none(), true));
        if let Some(clicked) = toggles(ui, LEVEL, 10.0, &choices) {
            self.form.level = levels.get(clicked).cloned();
            self.problem = None;
        }
        ui.add_space(6.0);
        note(ui, self.form.level_about(), 12.0, muted);
        if self.form.level.is_some() {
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

impl App {
    pub(super) fn open_bot_settings(&mut self) {
        let state = self.bot.state.as_ref();
        let Some(settings) = state.and_then(|state| state.settings.as_ref()) else {
            return;
        };
        let zone = read_time_zone().unwrap_or_else(|| "UTC".to_owned());
        let trusts = state.is_some_and(|state| state.asks.is_some());
        let projects = self.state.projects.iter();
        let projects = projects.filter(|project| !self.is_chats(project));
        let projects = trusts.then(|| named_projects(projects));
        let settings = Settings::new(SettingsForm::new(settings, projects, &zone));
        self.open_menu = None;
        self.bot.settings = Some(settings);
        self.send_request(format!("{PREFIX}{READERS}"), wakes::READERS, json!({}));
    }

    pub(super) fn bot_settings_dialog(&mut self, ui: &mut Ui) {
        let Some(mut settings) = self.bot.settings.take() else {
            return;
        };
        let listens = self.bot_listens();
        let busy = settings.sending.is_some();
        let away = "Not connected: this can be saved once the connection is back.";
        let left = settings.form.change().err();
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
            if !matches!(settings.form.readers, Readers::Unknown) {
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
        match (said, settings.form.change()) {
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
        let (instance_id, model) = settings.form.model.clone().unwrap_or_default();
        let current = ModelSelection {
            instance_id,
            model,
            ..ModelSelection::default()
        };
        let writers = self.writers(&current);
        let readers = settings.form.known();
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
        if self.picker_provider.is_none()
            && settings.form.reader().is_none_or(|(of, _)| of.is_none())
        {
            let first = readers.iter().find(|reader| reader.refusal.is_none());
            self.picker_provider = first.map(|reader| reader.instance.clone());
        }
        if let Some(chosen) = self.picker_among(ui, anchor, MODEL_MENU, current, offered) {
            settings.form.model = Some((chosen.instance_id, chosen.model));
            settings.problem = None;
        }
    }
}
