//! A chat whose answer used and kept something, on a server that the test holds.

use super::*;
use crate::library_made::tests::serves;
use crate::session::fake_server::{Server, core, online_at, silent};
use crate::views::Item;
use pluto_core::protocol::{Event, Route};

const AT: &str = "2026-12-29T10:00:00.000Z";
const FILE: &str = "/x/chats/.pluto/runs/k/tea.csv";

/// The thread `k`, open in the project whose folder is `root`, answered once.
fn opened(address: &str, root: &str) -> (Arc<Core>, Server) {
    let core = core();
    let server = online_at(
        &core,
        address,
        json!({"settings": {}, "scratchWorkspaceRoot": "/x/scratch",
            "environment": {"capabilities": {"memory": true}}}),
    );
    let run = json!({"id": "r", "threadId": "k", "ordinal": 1, "status": "completed",
        "userMessageId": "u", "requestedAt": AT, "completedAt": AT});
    let list = json!({"kind": "snapshot", "snapshot": {"snapshotSequence": 1,
        "projects": [{"id": "c", "title": "Chats", "workspaceRoot": root}],
        "threads": [{"id": "k", "projectId": "c", "title": "Tea", "createdAt": AT,
            "updatedAt": AT, "status": "idle", "latestRunId": "r"}]}});
    server.says(&core, Event::Data(Route::Shell, list));
    core.select(Some("k".into()));
    let item = |id: &str, kind: &str, fields: Value| {
        let mut item = json!({"id": id, "threadId": "k", "runId": "r", "status": "completed",
            "startedAt": AT, "updatedAt": AT, "type": kind});
        for (field, value) in fields.as_object().unwrap() {
            item[field] = value.clone();
        }
        json!({"position": 0, "visibility": "local", "sourceThreadId": "k", "sourceItemId": id,
            "item": item})
    };
    let found = json!([{"title": "The guide", "url": "https://guide.example/tea",
        "snippet": "All of tea"}]);
    let answer = "In [the guide](https://guide.example/tea).\n\n[pluto-memories]: # (l.1)";
    let rows = [
        item(
            "1",
            "user_message",
            json!({"messageId": "u", "text": "Which tea?"}),
        ),
        item(
            "2",
            "web_search",
            json!({"patterns": ["tea"], "results": found}),
        ),
        item(
            "3",
            "dynamic_tool",
            json!({"toolName": "mcp__t3-code__code_run", "input": {},
                "output": {"chatTool": {"ran": true, "files": [FILE]}}}),
        ),
        item(
            "4",
            "assistant_message",
            json!({"messageId": "a", "text": answer}),
        ),
    ];
    let items: Vec<Value> = rows.iter().map(|row| row["item"].clone()).collect();
    let projection = json!({"thread": {"id": "k", "projectId": "c", "title": "Tea"},
        "updatedAt": AT, "runs": [run], "turnItems": items, "visibleTurnItems": rows});
    let detail = json!({"kind": "snapshot", "snapshotSequence": 1, "projection": projection});
    server.says(&core, Event::Data(Route::Thread("k".into()), detail));
    core.watch_memory();
    (core, server)
}

fn line(core: &Core) -> Option<AnswerLine> {
    let items = core.thread("k".into()).items.into_iter();
    let mut lines = items.filter_map(|item| match item {
        Item::Answer { did, .. } => Some(did),
        _ => None,
    });
    lines.next().expect("an answer")
}

fn toast(core: &Core) -> String {
    let app = core.hub.lock();
    let toast = app.session.toast.clone();
    toast.map(|(text, _)| text).unwrap_or_default()
}

#[test]
fn the_line_under_a_chats_answer_opens_what_it_did() {
    let (core, server) = opened("nowhere", "/x/chats");
    let text = |core: &Core| line(core).map(|line| line.text);
    assert_eq!(text(&core).as_deref(), Some("1 source \u{b7} Made a file"));
    // The memory comes: it says what the answer names, and what was kept from it.
    let entry = |id: &str, text: &str, origin: &Value| json!({"id": id, "version": 1, "text": text, "origin": origin, "updatedAt": AT});
    let kept = json!({"type": "learned", "threadId": "k", "messageId": "u"});
    let tea = entry("t", "Likes tea", &kept);
    let state = json!({"enabled": true, "learn": true,
        "entries": [entry("l", "Lives in Lyon", &json!({"type": "owner"})), tea],
        "changes": [{"id": "c1", "at": AT, "kind": "added", "origin": kept,
            "items": [{"after": tea}]}]});
    server.replies(&core, "memory:live", Ok(state));
    let line = line(&core).expect("a line");
    let said = "1 source \u{b7} Used your memory, made a file, kept one thing";
    assert_eq!(line.text, said);

    let trace = core.answer_trace("k".into(), line.run).expect("a trace");
    let steps: Vec<_> = trace.steps.iter().collect();
    let words = steps
        .iter()
        .map(|step| (step.word.as_str(), step.text.as_str()));
    assert_eq!(
        words.collect::<Vec<_>>(),
        [
            ("Remembered", "Lives in Lyon"),
            ("Made", "tea.csv"),
            ("Kept", "Likes tea")
        ]
    );
    assert_eq!(steps[0].memory.as_deref(), Some("l"));
    let file = AnswerOpens::File { path: FILE.into() };
    assert_eq!(steps[1].opens, Some(file));
    assert_eq!(steps[2].undo.as_deref(), Some("c1"));
    let source = AnswerSource {
        url: "https://guide.example/tea".into(),
        title: "The guide".into(),
        about: "guide.example".into(),
        extract: Some("All of tea".into()),
    };
    assert_eq!(trace.sources, [source]);
    assert_eq!(core.answer_trace("another".into(), "r".into()), None);
}

#[test]
fn an_answer_about_code_has_no_line() {
    let (core, _server) = opened("nowhere", "/src/tea");
    assert_eq!(line(&core), None);
}

#[test]
fn a_file_that_an_answer_made_comes_to_the_phone_or_says_why_not() {
    let (listener, address) = silent();
    let (core, server) = opened(&address, "/x/chats");
    server.requests();
    let folder = std::env::temp_dir().join(format!("pluto-answer-{}", uuid::Uuid::new_v4()));
    let save = || {
        let folder = folder.to_string_lossy().into_owned();
        core.save_answer_file("k".into(), FILE.into(), folder);
        let mut requests = server.requests();
        assert_eq!(requests.len(), 1, "{requests:?}");
        requests.remove(0)
    };
    let (key, method, payload) = save();
    assert_eq!(method, "assets.createUrl");
    let resource = json!({"_tag": "media-file", "threadId": "k", "path": FILE,
        "disposition": "attachment"});
    assert_eq!(payload, json!({"resource": resource}));
    server.replies(&core, &key, Err("Media file was not found."));
    assert_eq!(
        toast(&core),
        "Could not open the file: Media file was not found."
    );
    // An address on another host is not followed.
    let (key, ..) = save();
    let elsewhere = json!({"relativeUrl": "https://elsewhere.example/tea.csv"});
    server.replies(&core, &key, Ok(elsewhere));
    assert_eq!(
        toast(&core),
        "Could not open the file: The server's answer cannot be read."
    );
    let (key, ..) = save();
    let asked_for = serves(listener, "a,b");
    server.replies(
        &core,
        &key,
        Ok(json!({"relativeUrl": "/api/assets/x/tea.csv"})),
    );
    asked_for.join().unwrap();
    let since = std::time::Instant::now();
    let file = loop {
        if let Some(file) = core.take_made_file() {
            break file;
        }
        assert!(since.elapsed() < std::time::Duration::from_secs(20));
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    assert_eq!(
        (file.name.as_str(), file.mime.as_str()),
        ("tea.csv", "text/csv")
    );
    assert_eq!(std::fs::read_to_string(&file.path).unwrap(), "a,b");
    let _ = std::fs::remove_dir_all(&folder);
    save();
    server.hangs_up(&core);
    assert_eq!(
        toast(&core),
        "Could not open the file: the connection dropped."
    );
    assert_eq!(core.take_made_file(), None);
}
