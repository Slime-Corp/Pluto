//! What is asked of the Bot, and what it asks.

use super::*;

fn with_ask(ask: Value) -> Value {
    let mut state = told();
    state["asks"] = json!([ask]);
    let notices = state["notices"].as_array_mut().unwrap();
    notices.push(
        json!({"id": "n3", "seq": 3, "at": ago(1), "kind": "asks", "askId": "a1",
        "title": "Fix the build", "text": "It asks to write"}),
    );
    state
}

fn write() -> Value {
    json!({"id": "a1", "at": ago(1), "why": "This project is not entrusted to it.",
        "act": {"type": "write", "threadId": "t1", "threadTitle": "Fix the build",
            "projectId": "p", "projectTitle": "Demo", "text": "Run the tests again"}})
}

#[test]
fn what_it_asks_is_whole_and_answered_once() {
    let (core, server) = hearing(with_ask(write()));
    let view = core.bot_view();
    let ask = &view.asks[0];
    assert_eq!(ask.title, "Write to a thread");
    assert!(
        ask.parts
            .iter()
            .any(|part| part.label == "Run the tests again")
    );
    assert!(ask.can_yes && ask.can_no && ask.unknown.is_none());
    assert_eq!(view.news.len(), 2, "what waits is told once");
    core.bot_answer("a1".into(), true);
    core.bot_answer("a1".into(), true);
    let (key, payload) = asked(&server, "bot.answer");
    assert_eq!(payload, json!({"id": "a1", "yes": true}));
    let during = core.bot_view();
    assert!(!during.asks[0].can_yes && !during.asks[0].can_no);
    assert_ne!(during.asked, view.asked, "it is to be read again");
    server.replies(&core, &key, Err("This thread is archived"));
    assert_eq!(
        toast(&core),
        "Moon could not do it. This thread is archived."
    );
    assert!(core.bot_view().asks[0].can_yes);
}

#[test]
fn a_pause_and_what_cannot_be_shown_take_a_refusal_alone() {
    let mut paused = with_ask(write());
    paused["paused"] = json!(true);
    let (core, server) = hearing(paused);
    let ask = &core.bot_view().asks[0];
    assert!(!ask.can_yes && ask.can_no);
    let mut later = write();
    later["act"]["priority"] = json!("high");
    says(&core, &server, with_ask(later));
    let ask = &core.bot_view().asks[0];
    assert!(!ask.can_yes && ask.can_no && ask.unknown.is_some());
    server.hangs_up(&core);
    let ask = &core.bot_view().asks[0];
    assert!(!ask.can_yes && !ask.can_no);
    assert_eq!(ask.stands.as_deref(), Some("It is not heard now."));
}

/// Its yes is the form's, which the button opens: see `missions`.
#[test]
fn a_mission_is_agreed_to_in_its_form() {
    let mission = json!({"id": "a1", "at": ago(1), "why": "It follows nothing before you say yes.",
        "act": {"type": "mission", "title": "Flats", "url": "https://a.example/list",
            "question": "Two rooms", "everyMinutes": 60}});
    let (core, server) = hearing(with_ask(mission.clone()));
    let ask = &core.bot_view().asks[0];
    assert_eq!(ask.title, "Follow a list");
    assert!(ask.opens_form && ask.can_yes && ask.can_no && ask.unknown.is_none());
    let mut later = mission;
    later["act"]["sources"] = json!(["https://b.example"]);
    says(&core, &server, with_ask(later));
    assert!(!core.bot_view().asks[0].can_yes);
    assert!(!core.bot_mission_form_open_proposed("a1".into()));
    says(&core, &server, with_ask(write()));
    assert!(!core.bot_view().asks[0].opens_form);
    assert!(!core.bot_mission_form_open_proposed("a1".into()));
}

#[test]
fn a_yes_that_was_cut_may_have_been_done() {
    let (core, server) = hearing(with_ask(write()));
    core.bot_answer("a1".into(), true);
    server.hangs_up(&core);
    assert!(toast(&core).starts_with("It may not have been done. The connection dropped"));
}

#[test]
fn what_was_left_can_be_followed_again() {
    let (core, server) = hearing(told());
    core.bot_page(true);
    core.bot_unfollow("f1".into());
    assert!(core.bot_view().follows[0].stands.contains("stopping"));
    let (key, _) = asked(&server, "bot.unfollow");
    server.replies(&core, &key, Ok(Value::Null));
    assert_eq!(toast(&core), "No longer follows: Releases of a thing");
    assert_eq!(core.bot_view().left.as_deref(), Some("Releases of a thing"));
    core.bot_undo();
    let (key, payload) = asked(&server, "bot.follow");
    assert_eq!(
        (&payload["id"], &payload["watch"]["everyMinutes"]),
        (&json!("f1"), &json!(60))
    );
    server.replies(&core, &key, Ok(Value::Null));
    assert_eq!(core.bot_view().left, None);
}

#[test]
fn a_threads_menu_has_it_followed_or_left() {
    let (core, server) = hearing(told());
    let item = |id: &str| core.thread_menu(id.into()).unwrap().bot.unwrap();
    assert_eq!(item("t2").label, "Follow with Moon");
    core.bot_thread("t2".into());
    assert!(!item("t2").enabled, "once");
    let (key, payload) = asked(&server, "bot.follow");
    assert_eq!(
        payload,
        json!({"watch": {"type": "thread", "threadId": "t2"}})
    );
    server.replies(&core, &key, Ok(Value::Null));
    assert_eq!(toast(&core), "Moon follows: Write");
    assert_eq!(item("t1").label, "Stop following");
    core.bot_thread("t1".into());
    assert_eq!(asked(&server, "bot.unfollow").1, json!({"id": "f2"}));
}

#[test]
fn nothing_is_sent_without_a_connection() {
    let (core, server) = hearing(told());
    server.hangs_up(&core);
    core.bot_pause(true);
    assert!(toast(&core).starts_with("Could not pause Moon. Not connected"));
    assert!(core.read(|app| app.session.bot.calls.is_empty()));
}

#[test]
fn what_it_asks_is_said_in_the_words_of_the_phone() {
    let watch = json!({"type": "reminder", "text": "Call the shop", "at": ago(-60),
        "timeZone": "Europe/Paris", "repeat": "none"});
    let (core, _server) = hearing(with_ask(
        json!({"id": "a1", "at": ago(1), "act": {"type": "follow", "watch": watch}}),
    ));
    let parts = core.bot_view().asks.remove(0).parts;
    let names: Vec<&str> = parts.iter().map(|part| &*part.value).collect();
    assert!(names.contains(&"On this phone's clock"), "{names:?}");
}
