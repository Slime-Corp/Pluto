//! The dialog of what the owner sets of the Bot: its quiet hours. A choice is sent as the dialog is
//! saved, and stays there until the server took it.

use eframe::egui::{Id, Ui};
use pluto_core::bot::Call;
use pluto_core::bot::settings::Quiet;

use crate::app::App;
use crate::ui::chat::read_time_zone;
use crate::ui::scheduled_tasks::parts::{Dialog, Said, label, toggles};

pub(super) const SETTINGS: &str = "Bot settings";
const QUIET: &str = "bot-quiet";
const NEVER: &str = "Never";
const ABOUT: &str = "In the quiet hours the Bot tells you reminders alone. The rest comes when they \
                     end, in one message.";

pub(super) struct Settings {
    /// The hours to choose from: those that a client offers, and the owner's when they are others.
    offered: Vec<Quiet>,
    /// By its place among `offered`; none is never.
    chosen: Option<usize>,
    before: Option<usize>,
    /// Why it was not taken, in the server's own words.
    problem: Option<String>,
    /// The number of its request on its way.
    sending: Option<u64>,
}

impl Settings {
    fn new(quiet: Option<&Quiet>, time_zone: &str) -> Self {
        let offered = Quiet::OFFERED.map(|hours| Quiet::new(hours, time_zone));
        let mut offered = Vec::from(offered);
        let chosen = quiet.map(|quiet| {
            let same = |one: &Quiet| one.hours() == quiet.hours();
            offered.iter().position(same).unwrap_or_else(|| {
                offered.push(quiet.clone());
                offered.len() - 1
            })
        });
        Self {
            offered,
            chosen,
            before: chosen,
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
}

impl App {
    pub(super) fn open_bot_settings(&mut self) {
        let state = self.bot.state.as_ref();
        let Some(settings) = state.and_then(|state| state.settings.as_ref()) else {
            return;
        };
        let zone = read_time_zone().unwrap_or_else(|| "UTC".to_owned());
        self.open_menu = None;
        self.bot.settings = Some(Settings::new(settings.quiet.as_ref(), &zone));
    }

    pub(super) fn bot_settings_dialog(&mut self, ui: &mut Ui) {
        let Some(mut settings) = self.bot.settings.take() else {
            return;
        };
        let listens = self.bot_listens();
        let busy = settings.sending.is_some();
        let away = "Not connected: this can be saved once the connection is back.";
        let problem = settings.problem.clone();
        let dialog = Dialog {
            id: "bot-settings",
            page: "",
            title: SETTINGS,
            about: ABOUT,
            width: 440.0,
            closes: !busy,
            covered: false,
            notice: (!listens && !busy).then_some(away),
            problem: problem.as_deref(),
            buttons: [
                ("Cancel", !busy),
                (
                    if busy { "Saving\u{2026}" } else { "Save" },
                    listens && !busy,
                ),
            ],
        };
        let screen = ui.ctx().content_rect();
        let said = dialog.show(ui, screen, |ui| {
            if busy {
                ui.disable();
            }
            label(ui, "Quiet hours", "");
            let names: Vec<String> = settings.offered.iter().map(Quiet::label).collect();
            let mut choices: Vec<_> = names
                .iter()
                .enumerate()
                .map(|(place, name)| (name.as_str(), settings.chosen == Some(place), true))
                .collect();
            choices.push((NEVER, settings.chosen.is_none(), true));
            if let Some(clicked) = toggles(ui, QUIET, 10.0, &choices) {
                settings.chosen = (clicked < settings.offered.len()).then_some(clicked);
                settings.problem = None;
            }
            Some(Id::new((QUIET, 0_usize)))
        });
        match said {
            Some(Said::Close | Said::Button(0)) => return,
            Some(Said::Button(_)) if settings.chosen == settings.before => return,
            Some(Said::Button(_)) => {
                let quiet = settings.chosen.map(|place| settings.offered[place].clone());
                self.ask_bot(Call::SetQuiet(quiet));
                settings.sending = Some(self.bot.sent);
                settings.problem = None;
            }
            None => {}
        }
        self.bot.settings = Some(settings);
    }
}
