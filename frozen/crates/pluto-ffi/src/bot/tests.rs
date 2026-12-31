//! The Bot on the phone, against a server held by the test.

mod asked;
mod forms;
mod heard;
mod missions;
mod shown;

use std::sync::Arc;

use chrono::{Duration, SecondsFormat, Utc};
use pluto_core::protocol::{Action, Event, Route};
use serde_json::{Value, json};

use super::*;
use crate::session::fake_server::{Server, core, online_with};

fn ago(minutes: i64) -> String {
    (Utc::now() - Duration::minutes(minutes)).to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn config(has_bot: bool) -> Value {
    json!({"settings": {}, "scratchWorkspaceRoot": "/fixture/scratch",
        "environment": {"environmentId": "here", "capabilities": {"bot": has_bot}}})
}

/// A Bot that follows a page and a thread, and said two things, of which one is read.
fn told() -> Value {
    json!({
        "paused": false,
        "talks": true,
        "settings": {"face": {"name": "Moon", "colour": "black"}, "quiet": null, "wakes": null,
            "entrusted": []},
        "asks": [],
        "follows": [
            {"id": "f1", "title": "Releases of a thing", "state": "same", "say": "Version 2.0",
                "lookedAt": ago(5), "nextAt": ago(-10),
                "watch": {"type": "page", "url": "https://example.org/a",
                    "when": {"type": "changes"}, "everyMinutes": 60}},
            {"id": "f2", "title": "Fix the build", "state": "waiting", "say": "It works",
                "watch": {"type": "thread", "threadId": "t1"}},
        ],
        "notices": [
            {"id": "n1", "seq": 1, "at": ago(90), "kind": "page", "followId": "f1",
                "title": "Version 2.0 is out", "text": "It changed", "url": "https://example.org/a"},
            {"id": "n2", "seq": 2, "at": ago(3), "kind": "thread", "followId": "f2",
                "title": "Fix the build", "text": "It failed", "bad": true, "threadId": "t1"},
        ],
        "readThrough": 1,
        "journal": [{"at": ago(5), "title": "Releases of a thing", "outcome": "changed",
            "detail": "Version 2.0"}],
    })
}

fn says(core: &Core, server: &Server, state: Value) {
    server.replies(core, LIVE, Ok(state));
}

/// The stream that was asked for since the last look.
fn streams(server: &Server) -> Vec<String> {
    let actions = server.actions.try_iter();
    let streams = actions.filter_map(|action| match action {
        Action::Stream { key, .. } => Some(key),
        _ => None,
    });
    streams.collect()
}

/// A phone that hears a Bot in the state `state`, beside a thread and its conversation.
fn hearing(state: Value) -> (Arc<Core>, Server) {
    let core = core();
    let server = online_with(&core, config(true));
    assert_eq!(streams(&server), [LIVE]);
    lists(&core, &server, true);
    says(&core, &server, state);
    server.requests();
    (core, server)
}

fn lists(core: &Core, server: &Server, with_talk: bool) {
    let thread = |id: &str, project: &str, title: &str| {
        json!({"id": id, "projectId": project, "title": title, "status": "idle",
            "createdAt": ago(90), "updatedAt": ago(5), "lineage": {"rootThreadId": id}})
    };
    let mut threads = vec![
        thread("t1", "p", "Fix the build"),
        thread("t2", "p", "Write"),
    ];
    if with_talk {
        threads.push(thread("talk", "b", "Conversation"));
    }
    let list = json!({"kind": "snapshot", "snapshot": {"snapshotSequence": 1, "projects": [
        {"id": "p", "title": "Demo", "workspaceRoot": "/fixture/demo"},
        {"id": "c", "title": "Chats", "workspaceRoot": "/fixture/chats"},
        {"id": "b", "title": "Bot", "workspaceRoot": "/fixture/bot-space"}],
        "threads": threads}});
    server.says(core, Event::Data(Route::Shell, list));
}

/// The one request of `method` sent since the last look: its key and what it asks.
fn asked(server: &Server, method: &str) -> (String, Value) {
    let requests = server.requests().into_iter();
    let mut requests = requests.filter(|(_, asked, _)| *asked == method);
    let (key, _, payload) = requests.next().expect("it is asked");
    assert_eq!(requests.next(), None, "once");
    (key, payload)
}

fn toast(core: &Core) -> String {
    core.read(|app| app.session.toast.clone().unwrap_or_default().0)
}
