//! Chats with versions, on a server that the test holds.

use pluto_core::protocol::{Event, Route};
use serde_json::{Value, json};

use crate::Core;
use crate::session::fake_server::{Server, core, online_with};

const AT: &str = "2026-12-29T10:00:00.000Z";

fn chat(id: &str, title: &str, hour: u32) -> Value {
    let at = format!("2026-12-29T{hour:02}:00:00.000Z");
    json!({"id": id, "projectId": "c", "title": title, "createdAt": at, "updatedAt": at,
        "latestUserMessageAt": at, "status": "idle", "latestRunId": format!("{id}-last")})
}

/// Tea, with another version of its second message and one of its first, then a chat of its own.
fn listed() -> (std::sync::Arc<Core>, Server) {
    let (core, server) = unread();
    links_read(&core, &server);
    (core, server)
}

/// The same before the server said which chats are versions of one another.
fn unread() -> (std::sync::Arc<Core>, Server) {
    let core = core();
    let config = json!({"settings": {}, "scratchWorkspaceRoot": "/x/scratch",
        "environment": {"capabilities": {"chatsMadeFiles": true}}});
    let server = online_with(&core, config);
    let mut fork = chat("b", "Tea", 11);
    fork["forkedFrom"] = json!({"type": "run", "threadId": "a", "runId": "a-1"});
    let threads = [
        chat("a", "Tea", 10),
        fork,
        chat("c", "Tea", 9),
        chat("d", "Trains", 8),
    ];
    let list = json!({"kind": "snapshot", "snapshot": {"snapshotSequence": 1,
        "projects": [{"id": "c", "title": "Chats", "workspaceRoot": "/x/chats"}],
        "threads": threads}});
    server.says(&core, Event::Data(Route::Shell, list));
    (core, server)
}

/// The server gives them: asked as soon as it listed the chats, before any list is on screen.
fn links_read(core: &Core, server: &Server) {
    let mut requests = server.requests();
    requests.retain(|(_, method, _)| *method == "projects.readFile");
    let (key, _, payload) = requests.remove(0);
    assert_eq!(payload["relativePath"], ".pluto/versions.json");
    let file = json!({"version": 1, "roots": {"c": "a"}}).to_string();
    let read = json!({"relativePath": ".pluto/versions.json", "contents": file,
        "byteLength": file.len(), "truncated": false});
    server.replies(core, &key, Ok(read));
}

fn rows(core: &Core, query: &str) -> Vec<String> {
    let days = core.drawer(query.into()).days.into_iter();
    days.flat_map(|day| day.rows).map(|row| row.id).collect()
}

/// The commands sent since the last look: their type, and the thread of each.
fn sent(server: &Server) -> Vec<(String, String)> {
    let word = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    let commands = server.commands().into_iter();
    commands
        .map(|command| (word(&command["type"]), word(&command["threadId"])))
        .collect()
}

fn told(kind: &str, threads: &[&str]) -> Vec<(String, String)> {
    let threads = threads.iter();
    threads
        .map(|thread| (kind.to_owned(), (*thread).to_owned()))
        .collect()
}

#[test]
fn the_versions_of_a_chat_are_one_row_that_opens_the_one_used_last() {
    let (core, _server) = listed();
    assert_eq!(rows(&core, ""), ["b", "d"]);
    // The open one is the one that shows, in the same place.
    core.select(Some("c".into()));
    assert_eq!(rows(&core, ""), ["c", "d"]);
    let versions = core.thread_menu("c".into()).unwrap().versions.into_iter();
    let versions = versions.map(|version| (version.name, version.thread, version.current));
    let version = |name: &str, thread: &str, current| (name.to_owned(), thread.to_owned(), current);
    assert_eq!(
        versions.collect::<Vec<_>>(),
        [
            version("Version 1", "c", true),
            version("Version 2", "a", false),
            version("Version 3", "b", false)
        ]
    );
    let alone = core.thread_menu("d".into()).unwrap().versions;
    assert_eq!(alone, []);
}

#[test]
fn what_is_done_to_a_chat_is_done_to_all_its_versions() {
    let (core, server) = listed();
    server.commands();
    core.thread_command("b".into(), "thread.pin".into());
    assert_eq!(sent(&server), told("thread.pin", &["b"]));
    core.rename_thread("b".into(), "Green tea".into());
    assert_eq!(
        sent(&server),
        told("thread.metadata.update", &["c", "a", "b"])
    );
    core.thread_command("b".into(), "thread.settle".into());
    assert_eq!(sent(&server), told("thread.settle", &["c", "a", "b"]));
    core.thread_command("b".into(), "thread.unsettle".into());
    assert_eq!(sent(&server), []);
    core.select(Some("a".into()));
    server.commands();
    let key = core.delete_thread("b".into());
    assert!(key.starts_with("command:"));
    assert_eq!(sent(&server), told("thread.delete", &["c", "a", "b"]));
    // Another version was on screen.
    core.leave_deleted("b".into());
    assert_eq!(core.shell().selected, None);
}

#[test]
fn a_search_looks_into_what_was_said_and_tells_a_conversation_once() {
    let (core, server) = listed();
    server.requests();
    core.search_older("osaka".into());
    assert!(core.drawer("osaka".into()).searching);
    let (key, method, payload) = server.requests().remove(0);
    assert_eq!(method, "orchestration.searchThreads");
    assert_eq!(
        payload,
        json!({"query": "osaka", "projectIds": ["c"], "limit": 50})
    );
    let found = |thread: &str, source: &str, words: &str| {
        json!({"threadId": thread, "projectId": "c", "source": source, "snippet": words,
            "messageId": format!("m-{thread}"), "messageCreatedAt": AT})
    };
    let matches = json!({"matches": [found("a", "assistant", "Tea of\nOsaka"),
        found("c", "user", "Osaka?"), found("d", "user", "trains to Osaka"),
        found("gone", "user", "Osaka")]});
    server.replies(&core, &key, Ok(matches));
    let view = core.drawer("osaka".into());
    let said = view.said.iter();
    let said = said.map(|row| {
        (
            row.id.as_str(),
            row.excerpt.as_str(),
            row.message.as_deref(),
        )
    });
    assert_eq!(
        said.collect::<Vec<_>>(),
        [
            ("a", "Answer: Tea of Osaka", Some("m-a")),
            ("d", "You: trains to Osaka", Some("m-d"))
        ]
    );
    assert!(!view.searching && !view.empty);
    // Other words: what was found for the last ones says nothing of them.
    assert_eq!(core.drawer("osak".into()).said, []);
}

/// The chat `a` open on its last turn, whose agent wrote before its answer, with more before it.
fn read(core: &Core, server: &Server) {
    core.select(Some("a".into()));
    let item = |id: &str, kind: &str, run: &str| {
        json!({"position": 0, "visibility": "local", "sourceThreadId": "a", "sourceItemId": id,
            "item": {"id": id, "threadId": "a", "runId": run, "status": "completed",
                "startedAt": AT, "updatedAt": AT, "type": kind, "messageId": id, "text": id}})
    };
    let rows = [
        item("u2", "user_message", "a-last"),
        item("half", "assistant_message", "a-last"),
        item("whole", "assistant_message", "a-last"),
    ];
    let run = json!({"id": "a-last", "threadId": "a", "ordinal": 2, "status": "completed",
        "userMessageId": "u2", "requestedAt": AT, "completedAt": AT});
    let projection = json!({"thread": {"id": "a", "projectId": "c", "title": "Tea"},
        "updatedAt": AT, "runs": [run], "visibleTurnItems": rows});
    let detail = json!({"kind": "snapshot", "snapshotSequence": 1, "projection": projection,
        "historyCursor": "older", "hasMoreHistory": true});
    server.says(core, Event::Data(Route::Thread("a".into()), detail));
}

fn toast(core: &Core) -> String {
    let app = core.hub.lock();
    let toast = app.session.toast.clone();
    toast.map(|(text, _)| text).unwrap_or_default()
}

#[test]
fn a_message_found_is_unfolded_and_gone_to_once() {
    let (core, server) = listed();
    core.select(Some("a".into()));
    // Asked before the chat is there.
    core.show_message("a".into(), "half".into());
    assert_eq!(core.take_shown_message("a".into()), None);
    read(&core, &server);
    assert_eq!(core.take_shown_message("b".into()), None);
    let row = core.take_shown_message("a".into());
    assert_eq!(row.as_deref(), Some("a:half"));
    assert_eq!(core.take_shown_message("a".into()), None);
    let items = core.thread("a".into()).items.into_iter();
    let mut keys = items.filter_map(|item| match item {
        crate::views::Item::Answer { key, .. } => Some(key),
        _ => None,
    });
    assert!(keys.any(|key| key == "a:half"));
}

#[test]
fn a_message_further_back_is_read_back_to() {
    let (core, server) = listed();
    read(&core, &server);
    core.show_message("a".into(), "u1".into());
    assert!(core.thread("a".into()).loading_history);
    let route = || Route::History {
        thread_id: "a".into(),
        cursor: "older".into(),
        complete: true,
    };
    server.says(&core, Event::Failed(route(), "Busy".into()));
    assert!(toast(&core).starts_with("Could not load the message found."));
    // Another chat opens: it is sought no more.
    core.show_message("a".into(), "u1".into());
    core.select(Some("d".into()));
    core.select(Some("a".into()));
    assert_eq!(core.take_shown_message("a".into()), None);
}

#[test]
fn a_chat_is_not_deleted_before_its_versions_are_known() {
    let (core, server) = unread();
    let key = core.delete_thread("a".into());
    let state = core.reply_state(key);
    assert_eq!(state.error.as_deref(), Some(crate::sheets::VERSIONS_UNREAD));
    assert!(core.hub.lock().session.deleted_chat.is_empty());
    links_read(&core, &server);
    core.delete_thread("a".into());
    assert_eq!(sent(&server), told("thread.delete", &["c", "a", "b"]));
}

/// What Delete says of the files, and whether it asks first with the question turned off.
fn files_said(core: &Core) -> (bool, bool, Option<String>) {
    let menu = core.thread_menu("a".into()).unwrap();
    (menu.confirm_delete, menu.counts_files, menu.files_warning)
}

#[test]
fn a_chat_with_files_is_not_deleted_without_a_question() {
    let (core, server) = listed();
    core.set_setting_flag("confirmThreadDelete".into(), false);
    server.requests();
    assert_eq!(files_said(&core), (false, false, None));
    let count = |core: &Core, server: &Server| {
        core.count_made_files("a".into());
        let mut requests = server.requests();
        requests.retain(|(_, method, _)| *method == "chats.madeFiles");
        let (key, _, payload) = requests.pop().expect("they are counted");
        let mut threads: Vec<_> = payload["threadIds"].as_array().unwrap().clone();
        threads.sort_by_key(Value::to_string);
        assert_eq!(threads, ["a", "b", "c"], "with all its versions");
        key
    };
    let key = count(&core, &server);
    assert_eq!(files_said(&core), (true, true, None));
    let told = |count: u64| Ok(json!({"count": count, "isMore": false}));
    server.replies(&core, &key, told(2));
    let warning = "The 2 files that were made there are deleted too.";
    assert_eq!(files_said(&core), (true, false, Some(warning.into())));
    // Another chat's menu says nothing of them.
    assert_eq!(core.thread_menu("d".into()).unwrap().files_warning, None);

    let key = count(&core, &server);
    server.replies(&core, &key, told(0));
    assert_eq!(files_said(&core), (false, false, None));
    count(&core, &server);
    server.says(&core, Event::Disconnected("gone".into()));
    let unknown = "The files that were made there, if any, are deleted too.";
    assert_eq!(files_said(&core), (true, false, Some(unknown.into())));
    // Opened while the server cannot be reached: not taken for none either.
    core.count_made_files("d".into());
    core.count_made_files("a".into());
    assert_eq!(files_said(&core), (true, false, Some(unknown.into())));
}

/// No Python ever ran in a thread of code: nothing is asked, nor said, even without a connection.
#[test]
fn a_thread_of_code_says_nothing_of_files() {
    let (core, server) = listed();
    let code = json!({"kind": "snapshot", "snapshot": {"snapshotSequence": 9,
        "projects": [{"id": "p", "title": "Code", "workspaceRoot": "/w/code"}],
        "threads": [chat("a", "Fix", 11)]}});
    server.says(&core, Event::Data(Route::Shell, code));
    core.set_setting_flag("confirmThreadDelete".into(), false);
    server.requests();
    core.count_made_files("a".into());
    let mut requests = server.requests();
    requests.retain(|(_, method, _)| *method == "chats.madeFiles");
    assert!(requests.is_empty());
    server.says(&core, Event::Disconnected("gone".into()));
    core.count_made_files("a".into());
    assert_eq!(files_said(&core), (false, false, None));
}

#[test]
fn files_of_versions_that_are_not_known_yet_are_not_left_out() {
    let (core, server) = unread();
    core.count_made_files("a".into());
    let mut requests = server.requests();
    requests.retain(|(_, method, _)| *method == "chats.madeFiles");
    assert!(requests.is_empty());
    assert!(files_said(&core).2.is_some());
}
