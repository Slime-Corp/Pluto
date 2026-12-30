//! What every chat's agent may use besides the chat's own tools (`settings.chatTools`, Pluto's
//! server): the tool servers and the account's connectors that the owner ticked, what searches the web
//! for them, and what they show or ask.

use serde_json::{Value, json};

use crate::mcp_servers;

/// Where each setting stands in the server's settings.
pub const SERVERS: &str = "chatTools.mcpServers";
pub const CONNECTORS: &str = "chatTools.accountConnectors";
pub const ENGINE: &str = "chatTools.searchEngine";
pub const MONTHLY_SEARCHES: &str = "chatTools.monthlySearches";
pub const SHOWS_USAGE: &str = "chatTools.showsUsage";
pub const ASKS_BEFORE_RESEARCH: &str = "chatTools.asksBeforeResearch";

/// How many searches this computer made this month, by engine.
pub const SEARCH_USE: &str = "chats.searchUse";
/// Makes one search with the owner's engine and key, and says what came of it.
pub const TRY_SEARCH: &str = "chats.trySearch";
/// The most that [`MONTHLY_SEARCHES`] takes.
pub const MOST_SEARCHES: u64 = 1_000_000;

/// A service that searches the web with the owner's key, for the agents that cannot by themselves
/// (`ChatSearchEngine`).
#[derive(Debug, PartialEq, Eq)]
pub struct Engine {
    pub id: &'static str,
    pub name: &'static str,
    /// Where its key stands in the server's settings.
    pub key: &'static str,
    /// Where its maker gives one.
    pub keys_page: &'static str,
}

pub const ENGINES: [Engine; 3] = [
    Engine {
        id: "brave",
        name: "Brave Search",
        key: "chatTools.braveApiKey",
        keys_page: "https://api-dashboard.search.brave.com",
    },
    Engine {
        id: "tavily",
        name: "Tavily",
        key: "chatTools.tavilyApiKey",
        keys_page: "https://app.tavily.com",
    },
    Engine {
        id: "exa",
        name: "Exa",
        key: "chatTools.exaApiKey",
        keys_page: "https://dashboard.exa.ai",
    },
];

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
    /// What searches the web with the owner's key.
    pub engine: &'static Engine,
    /// Whether the server holds the key of that engine.
    pub has_search_key: bool,
    /// None from a server older than these choices, which knows Brave alone.
    pub choices: Option<Choices>,
}

/// What came with the choice of the engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choices {
    /// The searches a month that the owner's plan covers, as they say; 0 warns of nothing.
    pub monthly_searches: u64,
    /// Under each answer, the tokens that it used.
    pub shows_usage: bool,
    /// A deep research waits until the owner read its plan.
    pub asks_before_research: bool,
}

/// Whether the owner asked to see what each answer used.
pub fn shows_usage(settings: &Value) -> bool {
    settings["chatTools"]["showsUsage"] == true
}

/// "312 searches this month", from an answer to [`SEARCH_USE`] or the `use` of one to [`TRY_SEARCH`].
pub fn searches_told(engine: &Engine, answer: &Value) -> Option<String> {
    let used = answer["used"][engine.id].as_u64()?;
    let noun = if used == 1 { "search" } else { "searches" };
    let used = crate::chat_usage::grouped(used);
    Some(format!("{used} {noun} with {} this month", engine.name))
}

/// What a try of the engine came to.
pub fn try_told(engine: &Engine, answer: &Result<Value, String>) -> Result<String, String> {
    let name = engine.name;
    match answer {
        Err(why) => Err(why.clone()),
        Ok(answer) => match answer["results"].as_u64() {
            Some(0) => Err(format!("{name} answered, but found nothing.")),
            Some(_) => Ok(format!("{name} answers: your key works.")),
            None => Err("The server's answer cannot be read.".into()),
        },
    }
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
    let engine = ENGINES.iter().find(|one| chosen["searchEngine"] == one.id);
    let engine = engine.unwrap_or(&ENGINES[0]);
    let key = settings.pointer(&format!("/{}", engine.key.replace('.', "/")));
    let choices = chosen.get("searchEngine").map(|_| Choices {
        monthly_searches: chosen["monthlySearches"].as_u64().unwrap_or(0),
        shows_usage: shows_usage(settings),
        asks_before_research: chosen["asksBeforeResearch"] != false,
    });
    Some(ChatTools {
        servers,
        account_connectors: chosen["accountConnectors"] == true,
        engine,
        has_search_key: key.and_then(Value::as_str).is_some_and(|k| !k.is_empty()),
        choices,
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
    fn a_server_from_before_the_choice_of_an_engine_has_brave_alone() {
        let tools = read(&settings(json!([]))).unwrap();
        assert_eq!((tools.engine.id, tools.choices), ("brave", None));
        assert!(!shows_usage(&settings(json!([]))));
    }

    #[test]
    fn the_key_is_that_of_the_engine_that_was_chosen() {
        let chosen = |engine: &str| {
            json!({"chatTools": {"searchEngine": engine, "braveApiKey": "k", "tavilyApiKey": "",
                "monthlySearches": 500, "showsUsage": true, "asksBeforeResearch": false}})
        };
        let brave = read(&chosen("brave")).unwrap();
        assert!(brave.has_search_key);
        let choices = Choices {
            monthly_searches: 500,
            shows_usage: true,
            asks_before_research: false,
        };
        assert_eq!(brave.choices, Some(choices));
        let tavily = read(&chosen("tavily")).unwrap();
        assert_eq!(
            (tavily.engine.name, tavily.has_search_key),
            ("Tavily", false)
        );
        // One that a later server knows.
        assert_eq!(read(&chosen("another")).unwrap().engine.id, "brave");
    }

    #[test]
    fn a_try_says_what_came_of_it() {
        let tavily = &ENGINES[1];
        let told = |answer: Value| try_told(tavily, &Ok(answer));
        assert_eq!(
            told(json!({"results": 3})).unwrap(),
            "Tavily answers: your key works."
        );
        assert!(told(json!({"results": 0})).unwrap_err().contains("nothing"));
        assert!(told(json!({})).is_err());
        assert_eq!(
            try_told(tavily, &Err("No key.".into())),
            Err("No key.".into())
        );
        let used = json!({"month": "2026-12", "used": {"brave": 0, "tavily": 1, "exa": 1_204}});
        let one = searches_told(tavily, &used);
        assert_eq!(one.unwrap(), "1 search with Tavily this month");
        let many = searches_told(&ENGINES[2], &used);
        assert_eq!(many.unwrap(), "1,204 searches with Exa this month");
        assert_eq!(searches_told(tavily, &json!({})), None);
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
