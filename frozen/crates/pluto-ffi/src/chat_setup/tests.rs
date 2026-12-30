//! The chats' settings, on a server that the test holds.

use pluto_core::protocol::{Event, Route};

use super::*;
use crate::session::fake_server::{Server, core, online_with};

const AT: &str = "2026-12-30T10:00:00.000Z";

fn config(chat_tools: Value) -> Value {
    json!({"scratchWorkspaceRoot": "/x/scratch",
        "settings": {"chatTools": chat_tools, "mcpServers": {
            "notes": {"transport": {"type": "stdio", "command": "notes", "args": []}}}},
        "providers": [
            {"instanceId": "codex", "driver": "codex", "status": "ready", "installed": true,
                "auth": {"status": "authenticated"}, "models": [{"slug": "gpt", "name": "GPT"}]},
            {"instanceId": "claudeAgent", "driver": "claudeAgent", "status": "error",
                "installed": false, "auth": {"status": "unknown"}, "models": []}]})
}

fn tools(more: Value) -> Value {
    let mut tools = json!({"mcpServers": [], "accountConnectors": false, "searchEngine": "tavily",
        "braveApiKey": "", "tavilyApiKey": "", "exaApiKey": "", "monthlySearches": 1_000,
        "showsUsage": false, "asksBeforeResearch": true});
    for (key, value) in more.as_object().unwrap() {
        tools[key] = value.clone();
    }
    tools
}

fn patches(server: &Server) -> Vec<Value> {
    let sent = server.requests().into_iter();
    let sent = sent.filter(|(_, method, _)| *method == "server.updateSettings");
    sent.map(|(_, _, payload)| payload["patch"]["chatTools"].clone())
        .collect()
}

fn answers(core: &Core, server: &Server, key: &str, result: Result<Value, String>) {
    let route = Route::Rpc(key.into());
    server.says(
        core,
        match result {
            Ok(value) => Event::Data(route, value),
            Err(why) => Event::Failed(route, why),
        },
    );
}

#[test]
fn the_page_says_who_can_answer_and_what_searches() {
    let core = core();
    let server = online_with(&core, config(tools(json!({}))));
    let view = core.chat_setup();
    let states: Vec<_> = view
        .agents
        .iter()
        .map(|one| (&*one.name, one.state))
        .collect();
    let expected = [
        ("Codex", AgentState::Ready),
        ("Claude", AgentState::Lacking),
    ];
    assert_eq!(states, expected);
    assert!(!core.has_no_agent());
    let shown = view.tools.unwrap();
    assert_eq!(shown.search.key_name, "Tavily key");
    assert_eq!(shown.choices.unwrap().monthly, "1000");
    assert_eq!(shown.servers[0].name, "notes");

    server.requests();
    core.save_search_key("typed".into());
    core.set_asks_before_research(false);
    core.set_chat_server("notes".into(), true);
    core.pick_setting("searchEngine".into(), "exa".into());
    assert!(core.set_monthly_searches(" 200 ".into()));
    assert!(!core.set_monthly_searches("many".into()));
    let expected = [
        json!({"tavilyApiKey": "typed"}),
        json!({"asksBeforeResearch": false}),
        json!({"mcpServers": ["notes"]}),
        json!({"searchEngine": "exa"}),
        json!({"monthlySearches": 200}),
    ];
    assert_eq!(patches(&server), expected);
    let held = core.read(|app| app.session.settings().to_string());
    assert!(!held.contains("typed"), "the key stays on the server");
    // Refused, a setting is again what it was, and the others stay.
    answers(
        &core,
        &server,
        "settings:chatTools.asksBeforeResearch",
        Err("No.".into()),
    );
    let choices = core.chat_setup().tools.unwrap().choices.unwrap();
    assert!(choices.asks_before_research);
    assert_eq!((&*choices.engine, &*choices.monthly), ("Exa", "200"));
}

#[test]
fn a_server_without_these_settings_has_none_to_show() {
    let core = core();
    let _server = online_with(&core, json!({"settings": {}}));
    assert_eq!(core.chat_setup().tools, None);
}

#[test]
fn the_search_is_tried_and_counted() {
    let core = core();
    let server = online_with(&core, config(tools(json!({"tavilyApiKey": "held"}))));
    core.count_chat_searches();
    let used = |tavily: u64| json!({"used": {"brave": 0, "tavily": tavily, "exa": 0}});
    answers(&core, &server, SEARCH_USE, Ok(used(4)));
    core.try_chat_search();
    assert!(core.chat_setup().tools.unwrap().search.trying);
    let result = json!({"results": 3, "use": used(5)});
    answers(&core, &server, TRY_SEARCH, Ok(result));
    let search = core.chat_setup().tools.unwrap().search;
    assert_eq!(
        search.tried.as_deref(),
        Some("Tavily answers: your key works.")
    );
    let told = "5 searches with Tavily this month";
    assert_eq!(search.used.as_deref(), Some(told));

    core.try_chat_search();
    core.update(|app, _| {
        let settings = &mut app.session.state.config["settings"]["chatTools"];
        settings["searchEngine"] = json!("exa");
    });
    answers(&core, &server, TRY_SEARCH, Ok(json!({"results": 3})));
    let tried = core.chat_setup().tools.unwrap().search.tried;
    let told = "Tavily answers: your key works.";
    assert_eq!(tried.as_deref(), Some(told), "the one that was tried");
}

#[test]
fn what_an_answer_used_is_asked_once_it_is_over() {
    let core = core();
    let server = online_with(&core, config(tools(json!({"showsUsage": true}))));
    let list = |status: &str| {
        let active = (status == "running").then_some("r");
        json!({"kind": "snapshot", "snapshot": {"snapshotSequence": 1,
            "projects": [{"id": "c", "title": "Chats", "workspaceRoot": "/x/chats"}],
            "threads": [{"id": "k", "projectId": "c", "title": "Bees", "createdAt": AT,
                "updatedAt": AT, "status": status, "latestRunId": "r", "activeRunId": active,
                "runtime": {"status": status, "activeRunId": active}}]}})
    };
    server.says(&core, Event::Data(Route::Shell, list("running")));
    core.select(Some("k".into()));
    let asked = |server: &Server| {
        let sent = server.requests().into_iter();
        sent.filter(|(_, method, _)| *method == chat_usage::READ)
            .count()
    };
    assert_eq!(asked(&server), 0);
    server.says(&core, Event::Data(Route::Shell, list("completed")));
    assert_eq!(asked(&server), 1);
    let told = json!([{"runId": "r", "tokens": null, "costUsd": null}]);
    answers(&core, &server, "chat-usage:k", Ok(told));
    let used = core.read(|app| app.session.setup.used("k")).unwrap();
    assert_eq!(used["r"].label(), "Tokens unknown");
    server.says(&core, Event::Data(Route::Shell, list("completed")));
    assert_eq!(asked(&server), 0);
}

#[test]
fn a_try_opens_a_chat_with_that_agent() {
    let core = core();
    let server = online_with(&core, config(tools(json!({}))));
    core.set_chat(false);
    server.requests();
    assert_eq!(core.try_chat_agent("codex".into()), FIRST_MESSAGE);
    assert!(core.home().chat);
    assert_eq!(core.composer(Target::Chat).model_label, "GPT");
    let sent = server.requests();
    assert!(
        sent.iter().all(|(_, method, _)| !method.contains("launch")),
        "{sent:?}"
    );
}
