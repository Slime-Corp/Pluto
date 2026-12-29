//! The memory before a server that keeps it itself: its page, the form, and what is asked of the
//! server. The pictures are saved in the folder that `PLUTO_SETTINGS_SNAPSHOT_DIR` names.

use eframe::egui::Vec2;
use serde_json::{Value, json};

use super::*;
use crate::ui::memory_settings::MEMORY_PAGE;
use crate::ui::settings::RowAction;
use crate::ui::settings_parts::testing::{Client, Sent};

const WIDE: Vec2 = Vec2::new(1280.0, 4000.0);
const NARROW: Vec2 = Vec2::new(480.0, 4000.0);
const CHANGED: &str = "This memory changed meanwhile. It now says: Lives in Lyon.";

fn entry(id: &str, text: &str, origin: Value) -> Value {
    json!({"id": id, "version": 3, "text": text, "origin": origin,
        "createdAt": "2026-12-01T10:00:00.000Z", "updatedAt": "2026-12-01T10:00:00.000Z"})
}

fn told() -> Value {
    let owner = json!({"type": "owner"});
    let lyon = entry("a", "Lives in Lyon", owner.clone());
    let mut tea = entry(
        "b",
        "Likes tea",
        json!({"type": "learned", "threadId": "t1"}),
    );
    tea["subject"] = json!("Tastes");
    tea["guessed"] = json!(true);
    let mut novel = entry("c", "Write in the present", owner.clone());
    novel["projectId"] = json!("n");
    let change = |id: &str, kind: &str, items: Value| {
        json!({"id": id, "at": "2026-12-01T10:00:00.000Z", "kind": kind, "origin": owner,
            "items": items})
    };
    json!({"enabled": true, "learn": true, "sensitive": false,
        "entries": [lyon, tea, novel],
        "changes": [change("c1", "added", json!([{"after": lyon}])),
            change("c2", "deleted", json!([{"before": entry("x", "Has a cat", owner.clone())}]))],
        "withheldFrom": ["codex"], "privateProjects": ["p"],
        "readings": {"chats": 2, "tokens": 5_100}})
}

/// The client on a server that keeps the memory, which has not told it yet.
fn waiting(size: Vec2) -> Client {
    let mut client = Client::new("memory:", size, None);
    let app = client.app();
    app.state.config["environment"]["capabilities"]["memory"] = json!(true);
    app.state.config["scratchWorkspaceRoot"] = json!("/data/scratch");
    let agent = |id: &str, name: &str| {
        json!({"instanceId": id, "driver": id, "displayName": name, "enabled": true,
            "installed": true, "models": []})
    };
    app.state.config["providers"] =
        json!([agent("codex", "Codex"), agent("claudeAgent", "Claude")]);
    let at = "2026-12-01T10:00:00Z";
    let shell = json!({"kind": "snapshot", "snapshot": {"snapshotSequence": 2, "projects": [
        {"id": "p", "title": "Taxes", "workspaceRoot": "/srv/taxes"},
        {"id": "u", "title": "uwui", "workspaceRoot": "/srv/uwui"},
        {"id": "c", "title": "Chats", "workspaceRoot": "/data/chats"},
        {"id": "n", "title": "Novel", "workspaceRoot": "/data/chat-projects/novel"}],
        "threads": [{"id": "t1", "projectId": "c", "title": "Dinner", "createdAt": at,
            "updatedAt": at, "modelSelection": {"instanceId": "codex", "model": "gpt-6"}}]}});
    app.state.shell(&shell).expect("the shell loads");
    client.steps(3);
    client
}

/// The same on Settings, Personalization, once it was told.
fn opened(size: Vec2) -> Client {
    let mut client = waiting(size);
    let stream = Sent::Stream("memory.subscribe", LIVE.into(), json!({}));
    assert_eq!(client.sent(), [stream]);
    client.answer(LIVE, Ok(told()));
    client.open(MEMORY_PAGE);
    client
}

/// The one request sent since the last look: its key, its method and its input.
#[track_caller]
fn asked(client: &mut Client) -> (String, &'static str, Value) {
    let sent = client.sent();
    match &sent[..] {
        [Sent::Request(method, key, input)] => (key.clone(), method, input.clone()),
        _ => panic!("{sent:?}"),
    }
}

fn press(client: &mut Client, row: &str) {
    let ctx = client.harness.ctx.clone();
    client.app().apply_memory(&ctx, row, RowAction::Click);
    client.steps(3);
}

fn toggle(client: &mut Client, row: &str, on: bool) {
    let ctx = client.harness.ctx.clone();
    client.app().apply_memory(&ctx, row, RowAction::Toggle(on));
    client.steps(2);
}

#[test]
fn a_server_that_keeps_no_memory_is_asked_nothing() {
    let mut client = Client::new("memory:", WIDE, None);
    client.open(MEMORY_PAGE);
    assert_eq!(client.sent(), []);
    assert!(client.shows("No chats yet"));
}

#[test]
fn the_page_says_all_that_is_kept_and_where_it_comes_from() {
    for size in [WIDE, NARROW] {
        let mut client = opened(size);
        for text in [
            "About you",
            "Lives in Lyon",
            "Tastes",
            "Likes tea",
            "Forgotten",
            "Has a cat",
            "Added: Lives in Lyon",
            "Taxes",
        ] {
            assert!(client.mentions(text), "{text}: {:?}", client.texts());
        }
        assert!(client.mentions("Told by you, "));
        assert!(client.mentions("Guessed, from \u{201c}Dinner\u{201d}"));
        assert!(client.mentions("2 chats read in the last 30 days, for about 5,000 tokens."));
        assert!(!client.mentions("Write in the present"), "a project's");
        client.picture("memory");
        assert!(client.rest() > std::time::Duration::from_secs(1), "at rest");
    }
}

#[test]
fn a_correction_names_the_version_that_was_read() {
    let mut client = opened(WIDE);
    press(&mut client, "remembered:a");
    client.picture("memory-form");
    client.type_text("!");
    client.click("Save");
    let (key, method, input) = asked(&mut client);
    assert_eq!(method, "memory.change");
    let edit = json!({"type": "edit", "id": "a", "version": 3, "text": "Lives in Lyon!"});
    assert_eq!(input, edit);
    // Refused, what was typed stays, and is asked again on the version of now.
    client.answer(&key, Err(CHANGED));
    assert!(client.shows(CHANGED));
    let mut now = told();
    now["entries"][0]["version"] = json!(4);
    client.answer(LIVE, Ok(now));
    client.click("Save");
    let (key, _, input) = asked(&mut client);
    assert_eq!(
        (&input["version"], &input["text"]),
        (&json!(4), &edit["text"])
    );
    client.answer(&key, Ok(json!({"changeId": "c9", "left": []})));
    assert!(!client.shows("Correct a memory"), "it is done");
}

#[test]
fn what_changed_while_it_was_corrected_is_shown_before_it_is_replaced() {
    let mut client = opened(WIDE);
    press(&mut client, "remembered:a");
    let mut now = told();
    now["entries"][0]["version"] = json!(4);
    now["entries"][0]["text"] = json!("Lives in Nantes");
    client.answer(LIVE, Ok(now));
    client.click("Save");
    assert_eq!(client.sent(), []);
    assert!(client.mentions("\u{201c}Lives in Nantes\u{201d}. Save again to replace it."));
    // Again while that is read: it was never seen, so it is shown too.
    let mut later = told();
    later["entries"][0]["version"] = json!(5);
    later["entries"][0]["text"] = json!("Lives in Nice");
    client.answer(LIVE, Ok(later));
    client.click("Save");
    assert_eq!(client.sent(), []);
    assert!(client.mentions("Lives in Nice"));
    client.click("Save");
    assert_eq!(asked(&mut client).2["version"], json!(5));
}

#[test]
fn a_new_memory_is_added_once_however_often_it_is_tried() {
    let mut client = opened(WIDE);
    press(&mut client, "memory-add");
    client.click("Add");
    // The page has a button of that name too, under the form.
    assert_eq!(client.sent(), []);
    assert!(client.shows("Write something first."));
    client.type_text("Runs on Sundays");
    client.steps(2);
    client.app().send_written();
    client.steps(2);
    let (key, _, first) = asked(&mut client);
    assert_eq!(first["entries"][0]["text"], "Runs on Sundays");
    client.answer(&key, Err("The disk is full."));
    assert!(client.shows("The disk is full."));
    client.app().send_written();
    client.steps(2);
    assert_eq!(asked(&mut client).2, first);
}

#[test]
fn what_was_typed_stays_when_the_connection_drops() {
    let mut client = opened(WIDE);
    press(&mut client, "memory-say");
    client.type_text("I moved to Nantes");
    client.click("Change");
    let (_, method, input) = asked(&mut client);
    assert_eq!(method, "memory.say");
    assert_eq!(input, json!({"sentence": "I moved to Nantes"}));
    client.lose_connection();
    assert!(client.shows("I moved to Nantes") && client.shows(LOST));
    client.click("Change");
    assert_eq!(client.sent(), [], "nobody hears it");
    assert!(client.shows(AWAY));
}

#[test]
fn a_sentence_that_changes_nothing_says_so() {
    let mut client = opened(WIDE);
    press(&mut client, "memory-say");
    client.type_text("Hello");
    client.click("Change");
    let (key, ..) = asked(&mut client);
    client.answer(&key, Ok(json!({"left": []})));
    assert_eq!(client.toasts(), ["Nothing had to change in the memory"]);
}

#[test]
fn what_is_forgotten_is_brought_back_by_the_notice_or_the_page() {
    let mut client = opened(WIDE);
    press(&mut client, "remembered:a");
    client.click("Forget");
    let (key, _, input) = asked(&mut client);
    let expected = json!({"type": "delete", "entries": [{"id": "a", "version": 3}]});
    assert_eq!(input, expected);
    client.answer(&key, Ok(json!({"changeId": "c3", "left": []})));
    assert_eq!(client.toasts(), ["Forgotten"]);
    client.read();
    let undo = client
        .app()
        .toasts
        .newest()
        .and_then(|toast| toast.action.clone());
    let call = Call::Undo {
        change: "c3".into(),
    };
    assert_eq!(
        undo,
        Some((
            "Undo".into(),
            toasts::Action::AskMemory(Box::new(call.clone()))
        ))
    );
    client.app().ask_memory_again(call);
    client.steps(2);
    let expected = json!({"type": "undo", "changeId": "c3"});
    assert_eq!(asked(&mut client).2, expected);

    press(&mut client, "memory-undo:c2");
    let expected = json!({"type": "undo", "changeId": "c2"});
    assert_eq!(asked(&mut client).2, expected);
}

#[test]
fn everything_is_forgotten_but_the_projects() {
    let mut client = opened(WIDE);
    press(&mut client, "memory-clear");
    client.read();
    client.click("Forget all");
    let (_, _, input) = asked(&mut client);
    let expected = json!([{"id": "b", "version": 3}, {"id": "a", "version": 3}]);
    assert_eq!(input["entries"], expected);
}

#[test]
fn what_another_assistant_says_is_kept_line_by_line() {
    let mut client = opened(WIDE);
    press(&mut client, "memory-answer");
    client.type_text("Here it is:\n- Runs on Sundays\n- Hates cheese\n- Speaks Breton");
    client.click("Read it");
    assert_eq!(client.sent(), [], "nothing is kept yet");
    assert!(client.shows("3 of 3 to keep"));
    client.picture("memory-brought");
    toggle(&mut client, "memory-brought:1", false);
    assert!(client.shows("2 of 3 to keep"));
    press(&mut client, "memory-keep");
    let (key, _, input) = asked(&mut client);
    let texts = [&input["entries"][0]["text"], &input["entries"][1]["text"]];
    assert_eq!(texts, [&json!("Runs on Sundays"), &json!("Speaks Breton")]);
    assert_eq!(input["imported"], true);
    assert_eq!(input["entries"].as_array().map(Vec::len), Some(2));
    // Asked again after a refusal, the same ones are added.
    client.answer(&key, Err("The memory is full."));
    press(&mut client, "memory-keep");
    let (key, _, again) = asked(&mut client);
    assert_eq!(again, input);
    client.answer(&key, Ok(json!({"changeId": "c5", "left": []})));
    assert!(!client.mentions("of 3 to keep"));
}

#[test]
fn each_switch_asks_for_itself_alone() {
    let mut client = opened(WIDE);
    let switches = [
        (
            "memory-enabled",
            false,
            json!({"type": "enabled", "on": false}),
        ),
        ("memory-auto", false, json!({"type": "learn", "on": false})),
        (
            "memory-sensitive",
            true,
            json!({"type": "sensitive", "on": true}),
        ),
        (
            "memory-agent:codex",
            true,
            json!({"type": "agent", "instanceId": "codex", "on": true}),
        ),
        (
            "memory-private:p",
            false,
            json!({"type": "private", "projectId": "p", "on": false}),
        ),
    ];
    for (row, on, expected) in switches {
        toggle(&mut client, row, on);
        let (_, method, input) = asked(&mut client);
        assert_eq!((method, input), ("memory.set", expected), "{row}");
    }
    let ctx = client.harness.ctx.clone();
    let choose = RowAction::Select("u".into());
    client.app().apply_memory(&ctx, "memory-private", choose);
    client.steps(2);
    let expected = json!({"type": "private", "projectId": "u", "on": true});
    assert_eq!(asked(&mut client).2, expected);
}

#[test]
fn a_chat_project_has_its_own() {
    let mut client = opened(WIDE);
    let app = client.app();
    app.add_remembered(Some("n".into()));
    client.steps(3);
    client.type_text("Two narrators");
    client.click("Add");
    let (key, _, input) = asked(&mut client);
    assert_eq!(input["projectId"], "n");
    client.answer(&key, Ok(json!({"changeId": "c7", "left": []})));
    client.app().clear_project_memory("n");
    client.steps(2);
    let expected = json!({"type": "delete", "entries": [{"id": "c", "version": 3}]});
    assert_eq!(asked(&mut client).2, expected);
}
