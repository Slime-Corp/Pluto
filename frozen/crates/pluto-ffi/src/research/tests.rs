//! A research in the chat that is open, on a server that the test holds.

use super::*;
use crate::answer_traces::AnswerOpens;
use crate::session::fake_server::{Server, core, online_with};
use crate::views::Item;
use pluto_core::protocol::{Event, Route};

const AT: &str = "2026-12-29T10:00:00.000Z";
const STREAM: &str = "research:live:k";

fn research(fields: Value) -> Value {
    let mut research = json!({"id": "bees", "threadId": "k", "revision": 1, "title": "Bees",
        "steps": ["How many?", "Why?"], "state": "planned", "at": AT, "runIds": []});
    for (field, value) in fields.as_object().unwrap() {
        research[field] = value.clone();
    }
    research
}

fn list(status: &str) -> Value {
    let active = (status == "running").then_some("r");
    json!({"kind": "snapshot", "snapshot": {"snapshotSequence": 1,
        "projects": [{"id": "c", "title": "Chats", "workspaceRoot": "/x/chats"},
            {"id": "p", "title": "Code", "workspaceRoot": "/x/code"}],
        "threads": [{"id": "k", "projectId": "c", "title": "Bees", "createdAt": AT,
            "updatedAt": AT, "status": status, "latestRunId": "r", "activeRunId": active,
            "modelSelection": {"instanceId": "codex", "model": "gpt"},
            "runtime": {"status": status, "activeRunId": active}},
            {"id": "a", "projectId": "p", "title": "Code", "createdAt": AT, "updatedAt": AT,
            "status": "idle"}]}})
}

/// The chat `k`, open on a server that keeps the researches.
fn opened(status: &str) -> (Arc<Core>, Server) {
    let core = core();
    let server = online_with(
        &core,
        json!({"settings": {}, "scratchWorkspaceRoot": "/x/scratch",
            "environment": {"capabilities": {"research": true}},
            "providers": [{"instanceId": "codex", "driver": "codex", "status": "ready",
                "usageLimits": {"windows": [{"label": "Weekly", "usedPercent": 20}]}}]}),
    );
    server.says(&core, Event::Data(Route::Shell, list(status)));
    core.select(Some("k".into()));
    let run = json!({"id": "r", "threadId": "k", "ordinal": 1, "status": "completed",
        "userMessageId": "u", "requestedAt": AT, "completedAt": AT});
    let row = |id: &str, kind: &str, fields: Value| {
        let mut item = json!({"id": id, "threadId": "k", "runId": "r", "status": "completed",
            "startedAt": AT, "updatedAt": AT, "type": kind});
        for (field, value) in fields.as_object().unwrap() {
            item[field] = value.clone();
        }
        json!({"position": 0, "visibility": "local", "sourceThreadId": "k", "sourceItemId": id,
            "item": item})
    };
    let rows = [
        row(
            "1",
            "user_message",
            json!({"messageId": "u", "text": "Bees?"}),
        ),
        row("2", "web_search", json!({"patterns": ["bees"]})),
        row(
            "3",
            "assistant_message",
            json!({"messageId": "a", "text": "Fewer."}),
        ),
    ];
    let items: Vec<Value> = rows.iter().map(|row| row["item"].clone()).collect();
    let projection = json!({"thread": {"id": "k", "projectId": "c", "title": "Bees"},
        "updatedAt": AT, "runs": [run], "turnItems": items, "visibleTurnItems": rows});
    let detail = json!({"kind": "snapshot", "snapshotSequence": 1, "projection": projection});
    server.says(&core, Event::Data(Route::Thread("k".into()), detail));
    (core, server)
}

fn tell(core: &Core, server: &Server, research: Value) {
    server.replies(core, STREAM, Ok(json!([research])));
}

fn card(core: &Core) -> Option<ResearchCard> {
    core.thread("k".into()).research
}

fn asked(server: &Server) -> (String, &'static str, Value) {
    let requests = server.requests().into_iter();
    let mut asked: Vec<_> = requests
        .filter(|(_, method, _)| method.starts_with("research."))
        .collect();
    assert_eq!(asked.len(), 1, "{asked:?}");
    asked.remove(0)
}

#[test]
fn a_plan_is_corrected_on_the_phone_then_started() {
    let (core, server) = opened("idle");
    assert_eq!(card(&core), None);
    tell(&core, &server, research(json!({})));
    let card = card(&core).unwrap();
    assert_eq!(card.press, Some(ResearchPress::Plan));
    assert!(!crate::icon_paths("file-search".into()).is_empty());
    server.requests();
    let sheet = core.open_research(card.id, false).unwrap();
    assert_eq!(sheet.text, "Bees\nHow many?\nWhy?");
    assert!(sheet.about.contains("Weekly 80%"), "{}", sheet.about);
    core.write_research("Bees".into());
    let refusal = core.research_writing().refusal.unwrap();
    assert!(refusal.contains("a step"), "{refusal}");
    core.write_research("Bees\nWhere?".into());
    let (key, method, payload) = asked(&server);
    assert_eq!(method, "research.start");
    let plan = json!({"id": "bees", "revision": 1, "title": "Bees", "steps": ["Where?"]});
    assert_eq!(payload, plan);
    let before = core.research_writing();
    assert!(before.writing && before.refusal.is_none());
    server.replies(&core, &key, Err("The plan changed."));
    let refused = core.research_writing();
    assert_eq!(refused.refusal.as_deref(), Some("The plan changed."));
    assert_eq!(refused.written, before.written);
    core.write_research("Bees\nWhere?".into());
    let (key, ..) = asked(&server);
    server.replies(&core, &key, Ok(json!({})));
    assert_eq!(core.research_writing().written, before.written + 1);
}

#[test]
fn where_it_is_is_said_and_the_message_being_written_stays() {
    let (core, server) = opened("running");
    let started = json!({"state": "started", "runIds": ["r"], "step": 1});
    tell(&core, &server, research(started));
    let going = card(&core).unwrap();
    assert_eq!(going.title, "Deep research: step 1 of 2 \u{b7} 1 search");
    assert_eq!(
        (going.about.as_deref(), going.press),
        (Some("How many?"), None)
    );
    server.says(&core, Event::Data(Route::Shell, list("idle")));
    assert_eq!(card(&core).unwrap().press, Some(ResearchPress::GoOn));
    core.go_on_with_research("k".into());
    let sent = server.commands().into_iter();
    let sent: Vec<_> = sent
        .filter(|one| one["type"] == "message.dispatch")
        .collect();
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(sent[0]["text"], research::GO_ON);
}

#[test]
fn its_report_and_what_is_left_for_its_quotes_are_under_the_answer() {
    let (core, server) = opened("idle");
    let quote = |state: &str| json!({"id": state, "url": format!("https://{state}.example/"), "text": "Bees", "state": state});
    let quotes = ["found", "unreadable", "waits"].map(quote);
    let report = json!({"at": AT, "checking": false, "quotes": quotes, "madeId": "published:bees"});
    let done = research(json!({"state": "done", "runIds": ["r"], "report": report}));
    tell(&core, &server, done);
    let waits = card(&core).unwrap();
    assert_eq!(waits.press, Some(ResearchPress::Pages));
    let mut items = core.thread("k".into()).items.into_iter();
    let line = items.find_map(|item| match item {
        Item::Answer { did, .. } => did,
        _ => None,
    });
    let steps = || {
        let trace = core.answer_trace("k".into(), "r".into()).unwrap();
        let opens = trace.steps.into_iter().map(|step| step.opens.unwrap());
        opens.collect::<Vec<_>>()
    };
    assert!(line.unwrap().text.contains("Wrote a report"));
    let bees = || "bees".to_owned();
    let opens = [
        AnswerOpens::Made {
            id: "published:bees".into(),
        },
        AnswerOpens::LookAgain { research: bees() },
        AnswerOpens::Pages { research: bees() },
    ];
    assert_eq!(steps(), opens);
    server.requests();
    core.look_for_quotes_again(bees());
    let (_, method, payload) = asked(&server);
    assert_eq!(
        (method, payload),
        ("research.check", json!({"id": "bees", "open": []}))
    );
    let sheet = core.open_research(bees(), true).unwrap();
    assert_eq!(sheet.text, "https://waits.example/");
    core.write_research(sheet.text);
    let (_, _, payload) = asked(&server);
    assert_eq!(
        payload,
        json!({"id": "bees", "open": ["https://waits.example/"]})
    );
    // The connection drops: what was known stays, and what was sent may be sent again.
    server.hangs_up(&core);
    assert_eq!(steps(), opens);
    let left = core.research_writing();
    assert!(!left.writing && left.refusal.unwrap().contains("Try again"));
}

#[test]
fn only_the_open_chat_is_followed() {
    let (core, server) = opened("idle");
    let followed = |core: &Core| core.hub.lock().session.research.followed.clone();
    assert_eq!(followed(&core).as_deref(), Some("k"));
    tell(&core, &server, research(json!({})));
    core.select(Some("a".into()));
    assert_eq!(followed(&core), None);
    core.select(Some("k".into()));
    assert_eq!(followed(&core).as_deref(), Some("k"));
}
