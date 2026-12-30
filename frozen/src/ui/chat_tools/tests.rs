use std::sync::mpsc::Receiver;

use serde_json::Value;

use super::*;
use crate::protocol::Action;
use crate::ui::chat_mode::fixture::{chat, chats};
use crate::ui::memory_settings::MEMORY_PAGE;
use crate::ui::providers::testing::Client;

fn settings(search_key: &str) -> Value {
    json!({
        "enableProviderUpdateChecks": false,
        "mcpServers": {
            "calendar": {"transport": {"type": "http", "url": "https://calendar.test"}},
            "notes": {"transport": {"type": "stdio", "command": "notes", "args": []}},
        },
        "chatTools": {"mcpServers": ["calendar"], "accountConnectors": false,
            "braveApiKey": search_key},
    })
}

fn page(settings: Value) -> Client {
    let mut client = Client::new(settings, json!([]), "codex");
    client.harness.state_mut().open_settings_page(MEMORY_PAGE);
    client.harness.run_steps(4);
    client.sent();
    client
}

/// The patches of the settings that left since the last look.
fn patches(client: &mut Client) -> Vec<Value> {
    let sent = client.sent().into_iter().filter_map(|action| match action {
        Action::Request {
            method: "server.updateSettings",
            payload,
            ..
        } => Some(payload["patch"].clone()),
        _ => None,
    });
    sent.collect()
}

#[test]
fn an_older_server_has_no_such_settings() {
    let mut client = page(json!({"mcpServers": {}}));
    client.assert_hides("What chats may use");
    client.harness.state_mut().state.config["settings"] = settings("");
    client.harness.run_steps(2);
    client.assert_shows("What chats may use");
    client.assert_shows("Brave Search key");
    client.assert_hides("Search engine");
    client.assert_shows("https://calendar.test");
    client.assert_hides("No tool servers");
}

#[test]
fn a_tick_goes_with_the_other_ticked_servers() {
    let mut client = page(settings(""));
    let app = client.harness.state_mut();
    assert!(app.apply_chat_tools("chat-server:notes", &RowAction::Toggle(true)));
    assert!(app.apply_chat_tools(CONNECTORS_ROW, &RowAction::Toggle(true)));
    assert!(!app.apply_chat_tools("memory-enabled", &RowAction::Toggle(true)));
    let expected = [
        json!({"chatTools": {"mcpServers": ["calendar", "notes"]}}),
        json!({"chatTools": {"accountConnectors": true}}),
    ];
    assert_eq!(patches(&mut client), expected);
    // Refused, the switches show what the server has.
    let refused = "Settings are read-only.";
    for path in [SERVERS, CONNECTORS] {
        client.answer(&format!("server-settings:{path}"), Err(refused.into()));
    }
    let app = client.harness.state();
    let tools = chat_tools::read(&app.state.config["settings"]).unwrap();
    assert!(!tools.servers[1].ticked && !tools.account_connectors);
    client.assert_shows(refused);
}

#[test]
fn the_key_goes_to_the_server_and_does_not_stay_here() {
    let mut client = page(settings(""));
    client.type_in("Your key", "typed-key");
    client.click("Account connectors");
    let expected = [json!({"chatTools": {"braveApiKey": "typed-key"}})];
    assert_eq!(patches(&mut client), expected);
    let app = client.harness.state();
    assert!(!app.state.config.to_string().contains("typed-key"));
    assert!(!app.secret_fields.holds("typed-key"));
    client.assert_shows(REDACTED);

    let app = client.harness.state_mut();
    assert!(app.apply_chat_tools(KEY_ROW, &RowAction::Reset));
    client.harness.run_steps(2);
    assert_eq!(
        patches(&mut client),
        [json!({"chatTools": {"braveApiKey": ""}})]
    );
    client.assert_hides(REDACTED);
}

/// The agents that were asked to be ready since the last look.
fn asked(actions: &Receiver<Action>) -> Vec<String> {
    let sent = actions.try_iter().filter_map(|action| match action {
        Action::Request {
            method: "chats.keepReady",
            payload,
            ..
        } => payload["instanceId"].as_str().map(str::to_owned),
        _ => None,
    });
    sent.collect()
}

#[test]
fn the_agent_of_the_chat_in_use_is_asked_to_be_ready() {
    let on = |instance: &str| json!({"modelSelection": {"instanceId": instance, "model": "m"}});
    let threads = [
        chat("c", "chats", on("codex")),
        chat("d", "chats", on("claudeAgent")),
        chat("t", "code", on("codex")),
    ];
    let (mut harness, actions, _events) = chats(&threads);
    harness.state_mut().state.config["settings"] = settings("");
    harness.run_steps(2);
    asked(&actions);

    harness.state_mut().select_thread(Some("c".into()));
    harness.run_steps(4);
    assert_eq!(asked(&actions), ["codex"], "once, when the chat opens");
    harness.state_mut().composer = "He".into();
    harness.run_steps(2);
    harness.state_mut().composer = "Hello".into();
    harness.run_steps(2);
    assert_eq!(asked(&actions), ["codex"], "again when the user writes");
    harness.state_mut().composer.clear();
    harness.run_steps(2);
    assert_eq!(asked(&actions), [""; 0]);
    harness.state_mut().select_thread(Some("d".into()));
    harness.run_steps(2);
    assert_eq!(asked(&actions), ["claudeAgent"]);

    // A thread of code, and a server that does not know the request.
    harness.state_mut().select_thread(Some("t".into()));
    harness.run_steps(2);
    harness.state_mut().state.config["settings"] = json!({});
    harness.state_mut().select_thread(Some("c".into()));
    harness.run_steps(2);
    assert_eq!(asked(&actions), [""; 0]);
}

/// The settings of a server where the engine is chosen, with `more` over them.
fn chosen(more: Value) -> Value {
    let mut settings = settings("");
    let chat_tools = &mut settings["chatTools"];
    let since = json!({"searchEngine": "brave", "tavilyApiKey": "", "exaApiKey": "",
        "monthlySearches": 1_000, "showsUsage": false, "asksBeforeResearch": true});
    for (key, value) in since
        .as_object()
        .unwrap()
        .iter()
        .chain(more.as_object().unwrap())
    {
        chat_tools[key] = value.clone();
    }
    settings
}

#[test]
fn the_key_typed_is_that_of_the_engine_chosen() {
    let mut client = page(chosen(json!({"searchEngine": "tavily"})));
    client.assert_shows("Tavily key");
    client.assert_hides("Try the search");
    client.type_in("Your key", "typed-key");
    client.click("Account connectors");
    let expected = [json!({"chatTools": {"tavilyApiKey": "typed-key"}})];
    assert_eq!(patches(&mut client), expected);
    let app = client.harness.state_mut();
    assert!(app.apply_chat_tools(ENGINE_ROW, &RowAction::Select("exa".into())));
    assert!(app.apply_chat_tools(MONTHLY_ROW, &RowAction::Number(-3)));
    assert!(app.apply_chat_tools(USAGE_ROW, &RowAction::Toggle(true)));
    assert!(app.apply_chat_tools(ASKS_ROW, &RowAction::Toggle(false)));
    let expected = [
        json!({"chatTools": {"searchEngine": "exa"}}),
        json!({"chatTools": {"monthlySearches": 0}}),
        json!({"chatTools": {"showsUsage": true}}),
        json!({"chatTools": {"asksBeforeResearch": false}}),
    ];
    assert_eq!(patches(&mut client), expected);
}

fn methods(client: &mut Client) -> Vec<&'static str> {
    let sent = client.sent().into_iter().filter_map(|action| match action {
        Action::Request { method, .. } if method.starts_with("chats.") => Some(method),
        _ => None,
    });
    sent.collect()
}

#[test]
fn the_search_is_counted_and_tried() {
    let settings = chosen(json!({"braveApiKey": REDACTED}));
    let mut client = Client::new(settings, json!([]), "codex");
    client.harness.state_mut().open_settings_page(MEMORY_PAGE);
    client.harness.run_steps(4);
    assert_eq!(
        methods(&mut client),
        [SEARCH_USE],
        "once, as the page opens"
    );
    let used =
        |brave: u64| json!({"month": "2026-12", "used": {"brave": brave, "tavily": 0, "exa": 0}});
    client.answer(SEARCH_USE, Ok(used(312)));
    let shows = |client: &Client, wanted: &str| {
        client.texts().iter().any(|(text, _)| text.contains(wanted))
    };
    assert!(shows(&client, "312 searches with Brave Search this month"));

    client.click("Try it");
    assert_eq!(methods(&mut client), [TRY_SEARCH]);
    client.answer(TRY_ROW, Ok(json!({"results": 3, "use": used(313)})));
    client.assert_shows("Brave Search answers: your key works.");
    assert!(shows(&client, "313 searches"));
    client.click("Try it");
    client.answer(TRY_ROW, Err("Brave Search refused the key.".into()));
    client.assert_shows("Brave Search refused the key.");

    client.click("Try it");
    let settings = &mut client.harness.state_mut().state.config["settings"]["chatTools"];
    settings["searchEngine"] = json!("tavily");
    settings["tavilyApiKey"] = json!(REDACTED);
    client.answer(TRY_ROW, Ok(json!({"results": 3, "use": used(314)})));
    client.assert_shows("Brave Search answers: your key works.");
}
