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

/// Whether nothing can answer a chat, once the server looked at every agent.
pub fn has_none(providers: &[Value]) -> bool {
    let agents = agents(providers);
    let waits = |agent: &Agent| matches!(agent.state, State::Ready | State::Checking);
    !providers.is_empty() && !agents.iter().any(waits)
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
    })
}

fn told(provider: &Value) -> (State, String) {
    let auth = &provider["auth"];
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
        _ => return (State::Checking, "Looking for it\u{2026}".into()),
    }
    let version = words(&provider["version"]).map(|version| format!("version {version}"));
    let account = words(&auth["label"]).map(|account| format!("signed in with {account}"));
    let parts = [Some("Ready".to_owned()), version, account];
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
            "installed": true, "status": status, "auth": {"status": "unknown"}, "models": []});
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
            provider("cursor", "off", json!({})),
            provider("pi", "ready", json!({"enabled": false})),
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
        ];
        assert_eq!(told, expected);
        assert!(!has_none(&providers));
    }

    #[test]
    fn no_agent_is_said_only_once_the_server_looked() {
        let missing = provider("codex", "error", json!({"installed": false}));
        assert!(!has_none(&[]));
        assert!(has_none(std::slice::from_ref(&missing)));
        let looking = provider("claudeAgent", "", json!({}));
        assert!(!has_none(&[missing, looking]));
    }
}
