//! The line under a chat's answer that says what it did: closed at first, then what it used and
//! kept, each to be opened, corrected or undone.

use super::*;

const MEMORY: &str = "memory:live";
const LINE: &str = "2 sources \u{b7} Used your memory, made a file, kept one thing";

fn entry(id: &str, text: &str, origin: Value) -> Value {
    json!({"id": id, "version": 1, "text": text, "origin": origin, "updatedAt": AT})
}

fn memory(kept: bool) -> Value {
    let from = json!({"type": "learned", "threadId": "k", "messageId": "u1"});
    let tea = entry("t", "Likes tea", from.clone());
    let owner = json!({"type": "owner"});
    let mut entries = vec![entry("l", "Lives in Lyon", owner.clone())];
    let mut change = json!({"id": "c1", "at": AT, "kind": "added", "origin": from,
        "items": [{"after": tea}]});
    let mut changes = Vec::new();
    if kept {
        entries.push(tea);
    } else {
        change["undoneBy"] = json!("c2");
        changes.push(
            json!({"id": "c2", "at": AT, "kind": "undone", "origin": owner,
            "items": [{"before": tea}]}),
        );
    }
    changes.push(change);
    json!({"enabled": true, "learn": true, "entries": entries, "changes": changes})
}

fn did(kind: &str, id: &str, fields: Value) -> Value {
    let mut did = said("k", "r1", id, "");
    did["type"] = json!(kind);
    for (field, value) in fields.as_object().expect("fields") {
        did[field] = value.clone();
    }
    did
}

/// The chat `k`, whose first answer did a little of everything, on a server that remembers.
fn traced() -> Desk {
    let answer = "It is in [the guide](https://guide.example/tea).\n\n[pluto-memories]: # (l.1)";
    let found = json!({"patterns": ["tea"], "results": [
        {"title": "The guide", "url": "https://guide.example/tea", "snippet": "All of tea"},
        {"title": "Another", "url": "https://other.example/"}]});
    let read = json!({"patterns": ["https://read.example/"], "results": [
        {"url": "https://read.example/", "snippet": "A page"}]});
    let ran = json!({"toolName": "mcp__t3-code__code_run", "input": {},
        "output": {"chatTool": {"ran": true, "files": ["/x/chats/.pluto/runs/k/tea.csv"]}}});
    let messages = vec![
        said("k", "r1", "u1", "Which tea?"),
        did("web_search", "w1", found),
        did("web_search", "w2", read),
        did("dynamic_tool", "d1", ran),
        said("k", "r1", "a1", answer),
        said("k", "r2", "u2", "And?"),
        said("k", "r2", "a2", "Nothing more."),
    ];
    let mut desk = again::on(messages);
    desk.app().state.config["environment"]["capabilities"]["memory"] = json!(true);
    desk.steps(2);
    desk.receive(Event::Data(Route::Rpc(MEMORY.into()), memory(true)));
    desk.steps(3);
    desk.sent();
    desk
}

pub(super) fn press_text(desk: &mut Desk, words: &str) {
    let texts = desk.texts();
    let text = texts.iter().find(|(text, _)| text == words);
    let at = text.unwrap_or_else(|| panic!("{words:?} is not shown: {texts:?}"));
    let at = at.1.center();
    desk.click_at(at);
    desk.steps(3);
}

fn asked_of_memory(desk: &mut Desk) -> Vec<Value> {
    let requests = desk.requests().into_iter();
    let changes = requests.filter(|(_, method, _)| *method == "memory.change");
    changes.map(|(_, _, payload)| payload).collect()
}

#[test]
fn a_line_under_an_answer_opens_what_it_used_and_kept() {
    let mut desk = traced();
    assert!(desk.shows(LINE), "{:?}", desk.texts());
    assert!(
        !desk.shows("pluto-memories"),
        "the mark is not for the reader"
    );
    assert!(!desk.shows("Likes tea"));
    press_text(&mut desk, LINE);
    for words in [
        "Lives in Lyon",
        "tea.csv",
        "Likes tea",
        "The guide",
        "All of tea",
    ] {
        assert!(desk.shows(words), "{words}: {:?}", desk.texts());
    }
    assert!(
        !desk.shows("Another"),
        "a page that the answer does not rest on"
    );
    press_text(&mut desk, LINE);
    assert!(!desk.shows("Likes tea"));
}

#[test]
fn what_was_kept_is_undone_and_brought_back_there() {
    let mut desk = traced();
    press_text(&mut desk, LINE);
    press_text(&mut desk, "Undo");
    let undo = |change: &str| json!({"type": "undo", "changeId": change});
    assert_eq!(asked_of_memory(&mut desk), [undo("c1")]);
    desk.receive(Event::Data(Route::Rpc(MEMORY.into()), memory(false)));
    desk.steps(3);
    assert!(desk.shows("2 sources \u{b7} Used your memory, made a file"));
    press_text(&mut desk, "Bring back");
    assert_eq!(asked_of_memory(&mut desk), [undo("c2")]);
}

#[test]
fn a_memory_that_was_used_is_corrected_there() {
    let mut desk = traced();
    press_text(&mut desk, LINE);
    press_text(&mut desk, "Correct");
    assert!(desk.shows("Correct a memory"), "{:?}", desk.texts());
}

/// Neither the line nor what it opened asks for a frame.
#[test]
fn nothing_is_drawn_again_at_rest_with_the_line_open() {
    let mut desk = traced();
    press_text(&mut desk, LINE);
    // The window has a slow clock of its own, for the times that it shows.
    let next = rests(&mut desk);
    assert!(next > std::time::Duration::from_secs(20), "{next:?}");
}

#[test]
fn what_an_answer_used_joins_its_line_for_who_asked_to_see_it() {
    let mut desk = traced();
    let asked = |desk: &mut Desk| {
        let mut requests = desk.requests();
        requests.retain(|(_, method, _)| *method == "chats.usage");
        requests
    };
    assert!(asked(&mut desk).is_empty());
    desk.app().state.config["settings"]["chatTools"] =
        json!({"searchEngine": "brave", "showsUsage": true});
    desk.steps(3);
    let requests = asked(&mut desk);
    let [(key, _, payload)] = &requests[..] else {
        panic!("asked once: {requests:?}");
    };
    assert_eq!(payload["threadId"], "k");
    let used = json!([
        {"runId": "r1", "costUsd": 0.041,
            "tokens": {"input": 12_400, "cached": 9_000, "output": 830, "isPartial": false}},
        {"runId": "r2", "costUsd": null, "tokens": null}]);
    desk.receive(Event::Data(Route::Rpc(key.clone()), used));
    desk.steps(3);
    let line = format!("{LINE} \u{b7} 13,230 tokens, about $0.04");
    assert!(desk.shows(&line), "{:?}", desk.texts());
    press_text(&mut desk, &line);
    let told = "12,400 tokens read, 830 written \u{b7} about $0.04 at list prices";
    assert!(desk.shows(told), "{:?}", desk.texts());
    // An answer that did nothing else, from a provider that does not tell.
    assert!(desk.shows("Tokens unknown"));
    desk.app().state.config["settings"]["chatTools"]["showsUsage"] = json!(false);
    desk.steps(3);
    assert!(desk.shows(LINE) && !desk.shows("Tokens unknown"));
    assert!(asked(&mut desk).is_empty());
}
