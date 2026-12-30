//! Settings → Plugins (`docs/rules/local-plugins.md`): the programs of the server's computer that
//! Pluto drives: Blender, OnlyOffice and Typst. What the server says of them is followed while connected; the
//! computer is looked at when the page opens on a plugin that was never checked, or on demand.

use std::collections::BTreeMap;

use eframe::egui;
use pluto_core::local_plugins::{
    self as lp, BLENDER, CAPABILITY, ONLYOFFICE, PROBE, SUBSCRIBE, State, Status, TYPST, UPDATE,
};
use serde_json::Value;

use crate::app::{App, Screen};
use crate::ui::followed::Followed;
use crate::ui::toasts::{Kind, Toast};

mod live;
mod page;
#[cfg(test)]
mod tests;

/// Index of the Plugins page in `settings::PAGES`.
pub const PLUGINS_PAGE: usize = 16;

const PREFIX: &str = "local-plugins:";
const LIVE: &str = "local-plugins:live";
const UPDATE_KEY: &str = "local-plugins:update";
/// A window that opens or closes.
const WINDOW_KEY: &str = "local-plugins:window";

const LOST: &str =
    "The connection dropped before the server answered, which may have done it all the same.";
const UNREADABLE: &str = "The server's answer is in a form that Pluto cannot read.";

/// What was asked of the server, one at a time for each key.
enum Call {
    /// A look at the computer for the program of this name.
    Probe(&'static str),
    /// A setting; with the plugin's path as it was typed, when that is what was sent.
    Change {
        path: Option<(&'static str, String)>,
    },
    OpenWindow,
    /// The window, by its session.
    CloseWindow(String),
}

impl Call {
    fn failure(&self) -> String {
        match self {
            Self::Probe(name) => format!("Could not check {name}"),
            Self::Change { .. } => "Could not change the plugin".into(),
            Self::OpenWindow => "Could not open Blender".into(),
            Self::CloseWindow(_) => "Could not close Blender".into(),
        }
    }
}

/// A plugin that the page has settings for.
struct Shown {
    id: &'static str,
    name: &'static str,
    /// The words of its switch.
    switch: &'static str,
    /// Where a computer usually has it.
    path_hint: &'static str,
    /// Where the search of the settings finds its card.
    target: &'static str,
    /// The call that has the server look at the computer for it.
    probe_key: &'static str,
}

/// Where the search of the settings leads.
pub(crate) const BLENDER_TARGET: &str = "local-plugins";
pub(crate) const ONLYOFFICE_TARGET: &str = "local-plugins-onlyoffice";
pub(crate) const TYPST_TARGET: &str = "local-plugins-typst";

/// In the order of the page.
const SHOWN: [Shown; 3] = [
    Shown {
        id: BLENDER,
        name: "Blender",
        switch: "Use Blender",
        path_hint: "/usr/bin/blender",
        target: BLENDER_TARGET,
        probe_key: "local-plugins:probe-blender",
    },
    Shown {
        id: ONLYOFFICE,
        name: "OnlyOffice",
        switch: "Use OnlyOffice",
        path_hint: "/usr/bin/onlyoffice-desktopeditors",
        target: ONLYOFFICE_TARGET,
        probe_key: "local-plugins:probe-onlyoffice",
    },
    Shown {
        id: TYPST,
        name: "Typst",
        switch: "Use Typst",
        path_hint: "/usr/bin/typst",
        target: TYPST_TARGET,
        probe_key: "local-plugins:probe-typst",
    },
];

/// What the page keeps of a plugin.
struct Program {
    of: &'static Shown,
    /// The page asked for the first check by itself, on this connection.
    checked_by_itself: bool,
    /// Its path as the field shows it, and whether it was typed and not saved.
    path: String,
    path_typed: bool,
}

pub(crate) struct PluginsSettings {
    live: Followed,
    state: Option<State>,
    calls: BTreeMap<&'static str, Call>,
    programs: [Program; SHOWN.len()],
}

impl Default for PluginsSettings {
    fn default() -> Self {
        Self {
            live: Followed::new(LIVE, SUBSCRIBE),
            state: None,
            calls: BTreeMap::new(),
            programs: SHOWN.each_ref().map(|of| Program {
                of,
                checked_by_itself: false,
                path: String::new(),
                path_typed: false,
            }),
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
        for program in self.programs.iter_mut().filter(|one| !one.path_typed) {
            if let Some(plugin) = state.plugin(program.of.id) {
                program.path.clone_from(&plugin.settings.binary_path);
            }
        }
        self.state = Some(state);
    }
}

impl App {
    pub(crate) fn has_local_plugins(&self) -> bool {
        self.capability(CAPABILITY)
    }

    /// Whether this server knows of the plugin `id`, here or not.
    pub(crate) fn has_plugin(&self, id: &str) -> bool {
        let state = self.plugins.state.as_ref();
        self.has_local_plugins() && state.is_some_and(|state| state.plugin(id).is_some())
    }

    /// Asks the server for one thing, unless the last of its kind is still on its way.
    fn ask_plugins(&mut self, key: &'static str, method: &'static str, payload: Value, call: Call) {
        if self.connected() && !self.plugins.waits_for(key) {
            self.plugins.calls.insert(key, call);
            self.send_request(key.to_owned(), method, payload);
        }
    }

    /// Has the server look at the computer for a program: again, or for the first time.
    fn check_program(&mut self, program: usize, again: bool) {
        let of = self.plugins.programs[program].of;
        let asked = lp::probe_payload(of.id, again);
        self.ask_plugins(of.probe_key, PROBE, asked, Call::Probe(of.name));
    }

    fn change_plugin(&mut self, change: Value, path: Option<(&'static str, String)>) {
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
        let state = self.plugins.state.as_ref().filter(|_| is_shown);
        let is_unknown = |id| {
            let plugin = state.and_then(|state| state.plugin(id));
            plugin.is_some_and(|p| p.enabled && p.probe.status == Status::Unprobed)
        };
        let first_looks = self
            .plugins
            .programs
            .each_ref()
            .map(|one| !one.checked_by_itself && is_unknown(one.of.id));
        for (program, _) in first_looks.iter().enumerate().filter(|(_, first)| **first) {
            self.plugins.programs[program].checked_by_itself = true;
            self.check_program(program, false);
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
            (Call::Probe(_) | Call::Change { .. }, Ok(value)) => {
                if let Call::Change {
                    path: Some((id, sent)),
                } = call
                {
                    // What was typed since then is kept.
                    let programs = self.plugins.programs.iter_mut();
                    for program in programs.filter(|one| one.of.id == *id && one.path == *sent) {
                        program.path_typed = false;
                    }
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
        for program in &mut self.plugins.programs {
            program.checked_by_itself = false;
        }
        for call in std::mem::take(&mut self.plugins.calls).into_values() {
            self.plugin_call_answered(&call, &Err(LOST.to_owned()));
        }
    }
}
