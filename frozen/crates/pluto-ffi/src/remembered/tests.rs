//! The memory against a server that keeps it and that the test holds.

use super::*;
use crate::session::fake_server::{Server, core, online_with};

const CHANGED: &str = "This memory changed meanwhile. It now says: Lives in Lyon";

fn told() -> Value {
    let entry = |id: &str, text: &str, origin: Value| {
        json!({"id": id, "version": 3, "text": text, "origin": origin,
            "createdAt": "2026-12-01T10:00:00.000Z", "updatedAt": "2026-12-01T10:00:00.000Z"})
    };
    let owner = json!({"type": "owner"});
    let mut tea = entry(
        "b",
        "Likes tea",
        json!({"type": "learned", "threadId": "gone"}),
    );
    tea["subject"] = json!("Tastes");
    tea["guessed"] = json!(true);
    let mut novel = entry("c", "Write in the present", owner.clone());
    novel["projectId"] = json!("n");
    json!({"enabled": true, "learn": true, "sensitive": false,
        "entries": [entry("a", "Lives in Lyon", owner.clone()), tea, novel],
        "changes": [{"id": "c1", "at": "2026-12-01T10:00:00.000Z", "kind": "deleted",
            "origin": owner, "items": [{"before": entry("x", "Has a cat", owner.clone())}]}],
        "withheldFrom": ["codex"], "privateProjects": ["p"],
        "readings": {"chats": 0, "tokens": 0}})
}

fn config(memory: bool) -> Value {
    let agent = |id: &str| json!({"instanceId": id, "driver": id, "enabled": true, "installed": true, "models": []});
    json!({"environment": {"environmentId": "home", "capabilities": {"memory": memory}},
        "providers": [agent("codex"), agent("claudeAgent")], "settings": {}})
}

/// The page open, on a server that told its memory.
fn opened(core: &Core) -> Server {
    let server = online_with(core, config(true));
    server.lists(core, json!([]));
    core.watch_memory();
    server.replies(core, LIVE, Ok(told()));
    server.requests();
    core.open_memory_text();
    server
}

fn page(core: &Core) -> RememberedView {
    core.remembered().expect("a memory")
}

/// The one request since the last look: its key, its method and its input.
#[track_caller]
fn asked(server: &Server) -> (String, &'static str, Value) {
    let mut requests = server.requests();
    assert_eq!(requests.len(), 1, "{requests:?}");
    requests.remove(0)
}

fn toast(core: &Core) -> String {
    let app = core.hub.lock();
    let toast = app.session.toast.clone();
    toast.map(|(text, _)| text).unwrap_or_default()
}

fn follows(server: &Server) -> bool {
    let ours = |action| matches!(action, Action::Stream { key, .. } if key == LIVE);
    server.actions.try_iter().any(ours)
}

#[test]
fn a_server_without_a_memory_keeps_its_files() {
    let core = core();
    let server = online_with(&core, config(false));
    server.lists(&core, json!([]));
    core.watch_memory();
    assert!(!follows(&server));
    assert_eq!(core.remembered(), None);
}

#[test]
fn the_page_shows_what_the_server_tells() {
    let core = core();
    let server = online_with(&core, config(true));
    server.lists(&core, json!([]));
    assert!(!follows(&server), "nothing is asked before the page opens");
    core.watch_memory();
    assert!(follows(&server) && page(&core).loading);
    server.replies(&core, LIVE, Ok(told()));
    let view = page(&core);
    let names: Vec<_> = view.subjects.iter().map(|subject| &subject.name).collect();
    assert_eq!(names, ["About you", "Tastes"]);
    let tea = &view.subjects[1].entries[0];
    assert!(tea.from.starts_with("Guessed, from a chat that is gone, "));
    assert_eq!(view.forgotten[0].text, "Has a cat");
    let on: Vec<_> = view.agents.iter().map(|agent| agent.on).collect();
    assert_eq!(on, [false, true]);
    assert_eq!(
        (view.projects[0].id.as_str(), view.projects[0].on),
        ("p", true)
    );
    let files = core.memory_files();
    assert_eq!(files.len(), 3);
}

#[test]
fn the_sheet_stays_until_the_server_took_its_text() {
    let core = core();
    let server = opened(&core);
    core.write_memory(
        MemoryText::Added { project: None },
        "Runs on Sundays".into(),
    );
    let (key, method, first) = asked(&server);
    assert_eq!((method, page(&core).writing), ("memory.change", true));
    server.replies(&core, &key, Err("The disk is full"));
    let view = page(&core);
    assert_eq!(view.refusal.as_deref(), Some("The disk is full."));
    assert_eq!((view.writing, view.written), (false, 0));
    // Tried again, it is the same memory: the server adds it once.
    core.write_memory(
        MemoryText::Added { project: None },
        "Runs on Sundays".into(),
    );
    let (key, _, again) = asked(&server);
    assert_eq!(again, first);
    server.replies(&core, &key, Ok(json!({"changeId": "c2", "left": []})));
    assert_eq!((page(&core).written, page(&core).refusal), (1, None));
}

#[test]
fn a_correction_replaces_what_changed_only_once_it_was_told() {
    let core = core();
    let server = opened(&core);
    let correction = MemoryText::Correction {
        id: "a".into(),
        version: 3,
    };
    core.write_memory(correction.clone(), "Lives in Nantes".into());
    let (key, _, input) = asked(&server);
    assert_eq!(input["version"], 3);
    server.replies(&core, &key, Err(CHANGED));
    let mut now = told();
    now["entries"][0]["version"] = json!(4);
    server.replies(&core, LIVE, Ok(now.clone()));
    core.write_memory(correction.clone(), "Lives in Nantes".into());
    let (_, _, input) = asked(&server);
    assert_eq!(input["version"], 4);

    // Changed under the sheet, it is shown before it is replaced, and so is each later change.
    core.open_memory_text();
    let shown = |text: &str| {
        core.write_memory(correction.clone(), "Lives in Nantes".into());
        assert_eq!(server.requests(), []);
        let refusal = page(&core).refusal.expect("why");
        assert!(refusal.contains(text), "{refusal}");
    };
    shown("Lives in Lyon");
    now["entries"][0]["version"] = json!(5);
    now["entries"][0]["text"] = json!("Lives in Nice");
    server.replies(&core, LIVE, Ok(now));
    shown("Lives in Nice");
    core.write_memory(correction.clone(), "Lives in Nantes".into());
    let (_, _, input) = asked(&server);
    assert_eq!(input["version"], 5);
}

#[test]
fn a_lost_connection_keeps_the_sheet() {
    let core = core();
    let server = opened(&core);
    core.write_memory(MemoryText::Sentence, "I moved".into());
    let (_, method, input) = asked(&server);
    assert_eq!(
        (method, input),
        ("memory.say", json!({"sentence": "I moved"}))
    );
    server.hangs_up(&core);
    let view = page(&core);
    assert_eq!((view.writing, view.refusal.as_deref()), (false, Some(LOST)));
    core.write_memory(MemoryText::Sentence, "I moved".into());
    assert_eq!(page(&core).refusal.as_deref(), Some(AWAY));
}

#[test]
fn what_is_forgotten_can_be_brought_back() {
    let core = core();
    let server = opened(&core);
    core.forget_memory("a".into());
    let (key, _, input) = asked(&server);
    let expected = json!({"type": "delete", "entries": [{"id": "a", "version": 3}]});
    assert_eq!(input, expected);
    server.replies(&core, &key, Ok(json!({"changeId": "c2", "left": []})));
    assert_eq!(toast(&core), "Forgotten");
    core.undo_memory("c1".into());
    let (key, _, input) = asked(&server);
    assert_eq!(input, json!({"type": "undo", "changeId": "c1"}));
    server.replies(&core, &key, Err("It is too late"));
    assert_eq!(toast(&core), "The memory was not changed: It is too late.");
    core.forget_every_memory();
    let (_, _, input) = asked(&server);
    assert_eq!(input["entries"].as_array().map(Vec::len), Some(2));
}

#[test]
fn another_assistants_answer_is_kept_line_by_line() {
    let core = core();
    let server = opened(&core);
    assert!(!core.bring_memories("Here it is:".into()));
    assert!(page(&core).refusal.is_some());
    assert!(core.bring_memories("- Runs\n- Hates cheese".into()));
    core.keep_brought_line(1, false);
    core.end_bringing(true);
    let (key, _, input) = asked(&server);
    assert_eq!(input["entries"][0]["text"], "Runs");
    assert_eq!(input["entries"].as_array().map(Vec::len), Some(1));
    server.replies(&core, &key, Err("The memory is full"));
    assert_eq!(
        page(&core).brought.len(),
        2,
        "they are there to be tried again"
    );
    core.end_bringing(true);
    let (key, ..) = asked(&server);
    server.replies(&core, &key, Ok(json!({"changeId": "c2", "left": []})));
    assert_eq!(page(&core).brought, []);
}

#[test]
fn a_switch_asks_for_itself() {
    let core = core();
    let server = opened(&core);
    core.set_memory(MemorySwitch::Private { id: "u".into() }, true);
    let (_, method, input) = asked(&server);
    let expected = json!({"type": "private", "projectId": "u", "on": true});
    assert_eq!((method, input), ("memory.set", expected));
}
