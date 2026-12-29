//! What every chat's agent may use besides the chat's own tools (`settings.chatTools`, Pluto's
//! server): the tool servers and the account's connectors that the owner ticked, and their key for
//! searching the web.

use serde_json::{Value, json};

use crate::mcp_servers;

/// Where each setting stands in the server's settings.
pub const SERVERS: &str = "chatTools.mcpServers";
pub const CONNECTORS: &str = "chatTools.accountConnectors";
pub const SEARCH_KEY: &str = "chatTools.braveApiKey";

/// A tool server of the environment, and whether chats reach it.
#[derive(Clone, Debug, PartialEq)]
pub struct Server {
    pub name: String,
    /// Its command line or its address.
    pub summary: String,
    pub ticked: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChatTools {
    /// In the order of their names.
    pub servers: Vec<Server>,
    pub account_connectors: bool,
    pub has_search_key: bool,
}

/// None from a server without these settings, whose chats use what its other threads do.
pub fn read(settings: &Value) -> Option<ChatTools> {
    let chosen = settings.get("chatTools").filter(|c| c.is_object())?;
    let ticked = |name: &str| {
        let names = chosen["mcpServers"].as_array().into_iter().flatten();
        names.into_iter().any(|ticked| ticked == name)
    };
    let servers = mcp_servers::environment_servers(settings);
    let mut servers: Vec<Server> = servers
        .into_iter()
        .flatten()
        .map(|(name, entry)| Server {
            name: name.clone(),
            summary: mcp_servers::summary(&entry["transport"]),
            ticked: ticked(name),
        })
        .collect();
    servers.sort_by(|a, b| a.name.cmp(&b.name));
    Some(ChatTools {
        servers,
        account_connectors: chosen["accountConnectors"] == true,
        has_search_key: chosen["braveApiKey"]
            .as_str()
            .is_some_and(|k| !k.is_empty()),
    })
}

/// The ticked servers once `name` is ticked or not, as `SERVERS` holds them. Those that the
/// environment no longer has are left out: one added later under the same name is not ticked.
pub fn ticked_servers(settings: &Value, name: &str, on: bool) -> Value {
    let servers = read(settings).map(|tools| tools.servers);
    let servers = servers.into_iter().flatten();
    let ticked = servers.filter(|s| if s.name == name { on } else { s.ticked });
    json!(ticked.map(|server| server.name).collect::<Vec<_>>())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(ticked: Value) -> Value {
        json!({
            "mcpServers": {
                "notes": {"transport": {"type": "stdio", "command": "notes", "args": ["--read"]}},
                "calendar": {"enabled": false,
                    "transport": {"type": "http", "url": "https://calendar.test"}},
            },
            "chatTools": {"mcpServers": ticked, "accountConnectors": false, "braveApiKey": ""},
        })
    }

    #[test]
    fn a_server_without_the_settings_has_no_chat_tools() {
        assert_eq!(read(&json!({"mcpServers": {}})), None);
        assert_eq!(read(&json!({"chatTools": null})), None);
        assert_eq!(read(&Value::Null), None);
    }

    #[test]
    fn every_server_is_listed_whatever_its_switch_for_other_threads() {
        let tools = read(&settings(json!(["calendar"]))).unwrap();
        let server = |name: &str, summary: &str, ticked| Server {
            name: name.into(),
            summary: summary.into(),
            ticked,
        };
        let expected = [
            server("calendar", "https://calendar.test", true),
            server("notes", "notes --read", false),
        ];
        assert_eq!(tools.servers, expected);
        assert!(!tools.account_connectors);
        assert!(!tools.has_search_key);
    }

    #[test]
    fn settings_of_the_wrong_kind_allow_nothing() {
        let malformed = json!({"mcpServers": [1], "chatTools": {"mcpServers": "notes",
            "accountConnectors": "yes", "braveApiKey": 3}});
        let tools = read(&malformed).unwrap();
        assert!(tools.servers.is_empty());
        assert!(!tools.account_connectors && !tools.has_search_key);
    }

    #[test]
    fn a_tick_keeps_the_others_and_drops_a_server_that_is_gone() {
        let settings = settings(json!(["gone", "calendar"]));
        let both = json!(["calendar", "notes"]);
        assert_eq!(ticked_servers(&settings, "notes", true), both);
        assert_eq!(ticked_servers(&settings, "calendar", false), json!([]));
        assert_eq!(
            ticked_servers(&settings, "unknown", true),
            json!(["calendar"])
        );
    }
}
