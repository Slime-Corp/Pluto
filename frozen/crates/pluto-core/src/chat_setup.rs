//! Whether an agent is there to answer a chat: what the server says of each one that is switched on
//! (`config.providers`), in words for someone who sets Pluto up. Installing one and signing in stay
//! where they are, on the page of its provider, with its maker's own program.

use serde_json::Value;

use crate::agent_names::driver_label;
use crate::model::is_retired;

/// The first message that a try puts in the composer: the owner sends it, or not.
pub const FIRST_MESSAGE: &str = "Hello! In one sentence, what can you help me with?";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Agent {
    pub instance: String,
    pub driver: String,
    pub name: String,
    pub state: State,
    /// "Ready · version 2.1.88 · signed in as Claude Max".
    pub told: String,
    has_models: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Ready,
    /// The server is still looking.
    Checking,
    /// Its program is not on the computer.
    Missing,
    SignedOut,
    /// It is there, and does not work.
    Failing,
}

/// The agents that are switched on, those that can answer first, in the server's order.
pub fn agents(providers: &[Value]) -> Vec<Agent> {
    let on = providers
        .iter()
        .filter(|one| one["enabled"] != false && one["status"] != "disabled" && !is_retired(one));
    let mut agents: Vec<Agent> = on.filter_map(agent).collect();
    agents.sort_by_key(|agent| agent.state != State::Ready);
    agents
}

/// Whether nothing can answer a chat, once the server looked at every agent. One whose check failed
/// or took too long may answer all the same, as long as it has a model.
pub fn has_none(providers: &[Value]) -> bool {
    let may_answer = |agent: &Agent| match agent.state {
        State::Checking => true,
        State::Ready | State::Failing => agent.has_models,
        State::Missing | State::SignedOut => false,
    };
    !providers.is_empty() && !agents(providers).iter().any(may_answer)
}

fn agent(provider: &Value) -> Option<Agent> {
    let instance = provider["instanceId"].as_str()?.to_owned();
    let driver = provider["driver"].as_str().unwrap_or_default().to_owned();
    let name = words(&provider["displayName"]).unwrap_or_else(|| driver_label(&driver));
    let name = name.to_owned();
    let (state, told) = told(provider);
    Some(Agent {
        instance,
        driver,
        name,
        state,
        told,
        has_models: has_models(provider),
    })
}

fn has_models(provider: &Value) -> bool {
    let models = provider["models"].as_array();
    models.is_some_and(|models| !models.is_empty())
}

/// What the server says of every agent as it starts, before it looks. One of the ACP registry that
/// is not installed says the same.
fn is_unchecked(provider: &Value) -> bool {
    provider["installed"] == false
        && provider["status"] == "warning"
        && provider["auth"]["status"] == "unknown"
        && provider["driver"] != "acpRegistry"
}

fn told(provider: &Value) -> (State, String) {
    let auth = &provider["auth"];
    let checking = (State::Checking, "Looking for it\u{2026}".into());
    if is_unchecked(provider) {
        return checking;
    }
    let why = |without: &str| words(&provider["message"]).unwrap_or(without).to_owned();
    if provider["installed"] == false {
        let missing = "Its program is not on this computer yet.";
        return (State::Missing, missing.into());
    }
    if auth["status"] == "unauthenticated" {
        return (State::SignedOut, "Installed, but not signed in.".into());
    }
    match provider["status"].as_str() {
        Some("ready") => {}
        Some("warning" | "error") => return (State::Failing, why("It does not answer.")),
        _ => return checking,
    }
    if !has_models(provider) {
        return (State::Failing, why("It offers no model to answer with."));
    }
    let version = words(&provider["version"]).map(|version| format!("version {version}"));
    let account = words(&auth["label"]).map(|account| format!("signed in with {account}"));
    // Some agents say that they are signed out with their first answer only.
    let ready = match auth["status"].as_str() {
        Some("authenticated") => "Ready",
        _ => "Installed, its sign-in cannot be checked: try it",
    };
    let parts = [Some(ready.to_owned()), version, account];
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    (State::Ready, parts.join(" \u{b7} "))
}

fn words(value: &Value) -> Option<&str> {
    value
        .as_str()
        .map(str::trim)
        .filter(|said| !said.is_empty())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn provider(id: &str, status: &str, more: Value) -> Value {
        let mut provider = json!({"instanceId": id, "driver": id, "enabled": true,
            "installed": true, "status": status, "auth": {"status": "unknown"}, "models": [{"slug": "small"}]});
        for (key, value) in more.as_object().unwrap() {
            provider[key] = value.clone();
        }
        provider
    }

    #[test]
    fn each_agent_says_what_it_lacks() {
        let providers = [
            provider("codex", "error", json!({"installed": false})),
            provider(
                "opencode",
                "error",
                json!({"auth": {"status": "unauthenticated"}}),
            ),
            provider("grok", "error", json!({"message": "It crashed."})),
            provider("cursor", "warning", json!({"installed": false})),
            provider(
                "kilo",
                "warning",
                json!({"driver": "acpRegistry", "installed": false}),
            ),
            provider("pi", "ready", json!({"enabled": false})),
            provider("muse", "ready", json!({})),
            provider("fx", "ready", json!({"models": []})),
            provider(
                "claudeAgent",
                "ready",
                json!({"version": "2.1.88",
                "auth": {"status": "authenticated", "label": "Claude Max"}}),
            ),
        ];
        let agents = agents(&providers);
        let told: Vec<_> = agents
            .iter()
            .map(|agent| (agent.instance.as_str(), agent.state, agent.told.as_str()))
            .collect();
        let expected = [
            (
                "muse",
                State::Ready,
                "Installed, its sign-in cannot be checked: try it",
            ),
            (
                "claudeAgent",
                State::Ready,
                "Ready \u{b7} version 2.1.88 \u{b7} signed in with Claude Max",
            ),
            (
                "codex",
                State::Missing,
                "Its program is not on this computer yet.",
            ),
            (
                "opencode",
                State::SignedOut,
                "Installed, but not signed in.",
            ),
            ("grok", State::Failing, "It crashed."),
            ("cursor", State::Checking, "Looking for it\u{2026}"),
            (
                "kilo",
                State::Missing,
                "Its program is not on this computer yet.",
            ),
            ("fx", State::Failing, "It offers no model to answer with."),
        ];
        assert_eq!(told, expected);
        assert!(!has_none(&providers));
    }

    #[test]
    fn no_agent_is_said_only_once_the_server_looked() {
        let missing = provider("codex", "error", json!({"installed": false}));
        assert!(!has_none(&[]));
        assert!(has_none(std::slice::from_ref(&missing)));
        let with = |more: Value| [missing.clone(), more];
        let looking = provider("claudeAgent", "warning", json!({"installed": false}));
        assert!(!has_none(&with(looking)));
        let too_long = json!({"message": "Timed out while running command."});
        assert!(!has_none(&with(provider("claudeAgent", "error", too_long))));
        let without = json!({"message": "Timed out.", "models": []});
        assert!(has_none(&with(provider("claudeAgent", "error", without))));
    }
}
