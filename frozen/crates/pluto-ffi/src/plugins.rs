//! The server's local plugins (`docs/rules/local-plugins.md`), which the phone shows and cannot
//! change: they belong to the server's computer.

use pluto_core::local_plugins::{BLENDER, CAPABILITY, Plugin, SUBSCRIBE, State};
use pluto_core::protocol::Action;
use serde_json::{Value, json};

use crate::Core;
use crate::session::Session;

const LIVE: &str = "local-plugins:live";
const UNREADABLE: &str = "The server's answer is in a form that Pluto cannot read.";

#[derive(Default)]
pub struct Plugins {
    state: Option<State>,
    followed: bool,
    failure: Option<String>,
}

pub fn is_kept(session: &Session) -> bool {
    session.state.config["environment"]["capabilities"][CAPABILITY] == true
}

fn follow(session: &mut Session) {
    if !is_kept(session) {
        return;
    }
    session.plugins.followed = true;
    session.plugins.failure = None;
    session.send(Action::Stream {
        key: LIVE.into(),
        method: SUBSCRIBE,
        payload: json!({}),
    });
}

pub fn connected(session: &mut Session) {
    if !is_kept(session) {
        session.plugins.state = None;
        session.plugins.followed = false;
    } else if session.plugins.followed {
        follow(session);
    }
}

pub fn answered(session: &mut Session, key: &str, result: &Result<Value, String>) -> bool {
    if key != LIVE {
        return false;
    }
    let state = result
        .as_ref()
        .map_err(String::clone)
        .and_then(|value| State::read(value).ok_or_else(|| UNREADABLE.into()));
    match state {
        Ok(state) => {
            session.plugins.state = Some(state);
            session.plugins.followed = true;
            session.plugins.failure = None;
        }
        Err(failure) => {
            session.plugins.followed = false;
            session.plugins.failure = Some(failure);
        }
    }
    true
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PluginDefaultRow {
    pub label: String,
    pub selected: String,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PluginRow {
    pub name: String,
    /// "Available · Blender 5.3.1".
    pub status: String,
    pub enabled: bool,
    /// What renders use now; none for a plugin that this version does not know.
    pub renders_with: Option<String>,
    /// What is to be known: why it is not available, what stands in for the graphics card.
    pub notes: Vec<String>,
    pub defaults: Vec<PluginDefaultRow>,
}

fn row(plugin: &Plugin) -> PluginRow {
    let probe = &plugin.probe;
    let version = probe.version.as_ref();
    let version = version.map(|version| format!(" · {} {version}", plugin.name));
    let is_known = plugin.id == BLENDER;
    let stands_in = plugin.stands_in().filter(|_| is_known);
    let notes = probe.reason.iter().cloned();
    let several = plugin.defaults.iter().filter(|of| of.engines.len() > 1);
    PluginRow {
        name: plugin.name.clone(),
        status: probe.status.label().to_owned() + &version.unwrap_or_default(),
        enabled: plugin.enabled,
        renders_with: is_known.then(|| plugin.renders_with().to_owned()),
        notes: notes.chain(stands_in.map(str::to_owned)).collect(),
        defaults: several
            .map(|of| PluginDefaultRow {
                label: of.label.clone(),
                selected: of.selected_name().to_owned(),
            })
            .collect(),
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PluginsView {
    pub plugins: Option<Vec<PluginRow>>,
    pub failure: Option<String>,
    pub problem: Option<String>,
}

#[uniffi::export]
impl Core {
    pub fn has_local_plugins(&self) -> bool {
        self.read(|app| is_kept(&app.session))
    }

    /// Follows them, for their page; again after a failure.
    pub fn watch_plugins(&self) {
        self.update(|app, _| {
            if !app.session.plugins.followed {
                follow(&mut app.session);
            }
        });
    }

    pub fn plugins(&self) -> PluginsView {
        self.read(|app| {
            let plugins = &app.session.plugins;
            let state = plugins.state.as_ref();
            PluginsView {
                plugins: state.map(|state| state.plugins.iter().map(row).collect()),
                failure: plugins.failure.clone(),
                problem: state.and_then(|state| state.problem.clone()),
            }
        })
    }
}

#[cfg(test)]
mod tests;
