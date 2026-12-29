//! Settings → Plugins (`docs/rules/local-plugins.md`): the programs of the server's computer that
//! Pluto drives, Blender first. What the server says of them is followed while connected; the
//! computer is looked at when the page opens on a plugin that was never checked, or on demand.

use std::collections::BTreeMap;

use eframe::egui;
use pluto_core::local_plugins::{self as lp, CAPABILITY, PROBE, SUBSCRIBE, State, Status, UPDATE};
use serde_json::Value;

use crate::app::{App, Screen};
use crate::ui::followed::Followed;
use crate::ui::toasts::{Kind, Toast};

mod live;
mod page;
#[cfg(test)]
mod tests;

pub(crate) use page::PLUGINS_TARGET;

/// Index of the Plugins page in `settings::PAGES`.
pub const PLUGINS_PAGE: usize = 16;

const PREFIX: &str = "local-plugins:";
const LIVE: &str = "local-plugins:live";
const PROBE_KEY: &str = "local-plugins:probe";
const UPDATE_KEY: &str = "local-plugins:update";
/// A window that opens or closes.
const WINDOW_KEY: &str = "local-plugins:window";

const LOST: &str =
    "The connection dropped before the server answered, which may have done it all the same.";
const UNREADABLE: &str = "The server's answer is in a form that Pluto cannot read.";

/// What was asked of the server, one at a time for each key.
enum Call {
    Probe,
    /// A setting; with the path of Blender as it was typed, when that is what was sent.
    Change {
        path: Option<String>,
    },
    OpenWindow,
    /// The window, by its session.
    CloseWindow(String),
}

impl Call {
    fn failure(&self) -> &'static str {
        match self {
            Self::Probe => "Could not check Blender",
            Self::Change { .. } => "Could not change the plugin",
            Self::OpenWindow => "Could not open Blender",
            Self::CloseWindow(_) => "Could not close Blender",
        }
    }
}

pub(crate) struct PluginsSettings {
    live: Followed,
    state: Option<State>,
    /// The page asked for the first check by itself, on this connection.
    checked_by_itself: bool,
    calls: BTreeMap<&'static str, Call>,
    /// The path of Blender as the field shows it, and whether it was typed and not saved.
    path: String,
    path_typed: bool,
}

impl Default for PluginsSettings {
    fn default() -> Self {
        Self {
            live: Followed::new(LIVE, SUBSCRIBE),
            state: None,
            checked_by_itself: false,
            calls: BTreeMap::new(),
            path: String::new(),
            path_typed: false,
        }
    }
}

impl PluginsSettings {
    pub(crate) fn forget_server(&mut self) {
        *self = Self::default();
    }

    fn waits_for(&self, key: &'static str) -> bool {
        self.calls.contains_key(key)
    }

    fn is_told(&mut self, state: State) {
        if !self.path_typed
            && let Some(blender) = state.blender()
        {
            self.path.clone_from(&blender.settings.binary_path);
        }
        self.state = Some(state);
    }
}

impl App {
    pub(crate) fn has_local_plugins(&self) -> bool {
        self.capability(CAPABILITY)
    }

    /// Asks the server for one thing, unless the last of its kind is still on its way.
    fn ask_plugins(&mut self, key: &'static str, method: &'static str, payload: Value, call: Call) {
        if self.connected() && !self.plugins.waits_for(key) {
            self.plugins.calls.insert(key, call);
            self.send_request(key.to_owned(), method, payload);
        }
    }

    /// Has the server look at the computer: again, or for the first time.
    fn check_blender(&mut self, again: bool) {
        let asked = lp::probe_payload(lp::BLENDER, again);
        self.ask_plugins(PROBE_KEY, PROBE, asked, Call::Probe);
    }

    fn change_plugin(&mut self, change: Value, path: Option<String>) {
        self.ask_plugins(UPDATE_KEY, UPDATE, change, Call::Change { path });
    }

    pub(crate) fn watch_plugins(&mut self, ctx: &egui::Context) {
        if !self.has_local_plugins() {
            if self.plugins.live.is_followed() {
                let stop = self.plugins.live.forget();
                self.plugins.forget_server();
                self.send(stop);
            }
            return;
        }
        if !self.connected() {
            return;
        }
        if let Some(ask) = self.plugins.live.watch(ctx) {
            self.send(ask);
        }
        let is_shown = self.screen == Screen::Main && self.settings_page == Some(PLUGINS_PAGE);
        let blender = self.plugins.state.as_ref().and_then(State::blender);
        let is_unknown = blender.is_some_and(|p| p.enabled && p.probe.status == Status::Unprobed);
        if is_shown && is_unknown && !self.plugins.checked_by_itself {
            self.plugins.checked_by_itself = true;
            self.check_blender(false);
        }
    }

    pub(crate) fn plugins_result(&mut self, key: &str, result: &Result<Value, String>) -> bool {
        if !key.starts_with(PREFIX) {
            return false;
        }
        if key == LIVE {
            if let Some(state) = self.plugins.live.hear(result, State::read) {
                self.plugins.is_told(state);
            }
            if self.plugins.live.is_over() {
                self.streams.retain(|(open, ..)| open != LIVE);
            }
            return true;
        }
        if let Some(call) = self.plugins.calls.remove(key) {
            self.plugin_call_answered(&call, result);
        }
        true
    }

    fn plugin_call_answered(&mut self, call: &Call, result: &Result<Value, String>) {
        let failure = match (call, result) {
            (_, Err(error)) => Some(error.as_str()),
            // The stream says which windows are open.
            (Call::OpenWindow, Ok(_)) => None,
            (Call::CloseWindow(window), Ok(value)) => {
                self.blender_answered_closing(window, lp::Closing::read(value));
                None
            }
            (Call::Probe | Call::Change { .. }, Ok(value)) => {
                // What was typed since then is kept.
                if matches!(call, Call::Change { path: Some(path) } if *path == self.plugins.path) {
                    self.plugins.path_typed = false;
                }
                match State::read(value) {
                    Some(state) => {
                        self.plugins.is_told(state);
                        None
                    }
                    None => Some(UNREADABLE),
                }
            }
        };
        if let Some(failure) = failure {
            let toast = Toast::new(Kind::Error, call.failure()).description(failure);
            self.toasts.add(toast);
        }
    }

    /// The connection dropped: nothing tells whether what was on its way arrived, until the state
    /// comes again.
    pub(crate) fn plugins_lost(&mut self) {
        self.plugins.live.lose();
        // A server that started again has nothing checked.
        self.plugins.checked_by_itself = false;
        for call in std::mem::take(&mut self.plugins.calls).into_values() {
            self.plugin_call_answered(&call, &Err(LOST.to_owned()));
        }
    }
}
