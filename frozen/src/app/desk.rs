//! The server is told that the owner is at the computer, so that the phone waits a little before it
//! rings (`PLUTO.md`, *The phone's alerts*): when they use this window, once in a while. Whoever
//! uses another program only is not seen.

use std::time::{Duration, Instant};

use eframe::egui;
use pluto_core::phone_alerts::CAPABILITY;
use serde_json::{Value, json};

use super::App;

const KEY: &str = "at-desk";
/// The server believes it for three minutes.
const PAUSE: Duration = Duration::from_secs(60);

/// When it was last told.
#[derive(Default)]
pub(crate) struct AtDesk(Option<Instant>);

impl App {
    /// Nothing wakes the window for it: it is looked at when the window draws for another reason.
    pub(super) fn tell_at_desk(&mut self, ctx: &egui::Context) {
        let is_used = |event: &egui::Event| {
            use egui::Event::{Key, MouseWheel, Paste, PointerButton, PointerMoved, Text, Touch};
            matches!(
                event,
                Key { .. }
                    | MouseWheel { .. }
                    | Paste(_)
                    | PointerButton { .. }
                    | PointerMoved(_)
                    | Text(_)
                    | Touch { .. }
            )
        };
        if !self.focused || !ctx.input(|input| input.events.iter().any(is_used)) {
            return;
        }
        if self.at_desk.0.is_some_and(|told| told.elapsed() < PAUSE)
            || !self.link.synced()
            || self.state.config["environment"]["capabilities"][CAPABILITY] != true
        {
            return;
        }
        self.at_desk.0 = Some(Instant::now());
        self.send_request(KEY.to_owned(), "phoneAlerts.atDesk", json!({}));
    }

    /// Whether `key` is that request, whose answer says nothing: refused, the phone rings at once.
    pub(super) fn desk_result(&self, key: &str, _: &Result<Value, String>) -> bool {
        key == KEY
    }
}
