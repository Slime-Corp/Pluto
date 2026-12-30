//! What is heard of the Bot, and what is said to be read.

use super::*;

#[test]
fn a_server_without_a_bot_shows_none() {
    let core = core();
    let server = online_with(&core, config(false));
    lists(&core, &server, false);
    assert_eq!(streams(&server), Vec::<String>::new());
    assert_eq!(core.drawer(String::new()).bot, None);
    assert_eq!(core.thread_menu("t1".into()).unwrap().bot, None);
}

#[test]
fn the_drawer_says_its_name_and_what_is_new() {
    let (core, server) = hearing(told());
    let row = core.drawer(String::new()).bot.unwrap();
    assert_eq!((&*row.name, row.badge.as_deref()), ("Moon", Some("1 new")));
    assert_eq!(row.face.mood, BotMood::Tell);
    assert!(row.face.dark);
    let mut paused = told();
    paused["paused"] = json!(true);
    says(&core, &server, paused);
    let row = core.drawer(String::new()).bot.unwrap();
    assert_eq!(row.badge.as_deref(), Some("Paused"));
    assert_eq!(row.face.mood, BotMood::Sleep);
}

#[test]
fn what_is_known_stays_to_be_read_while_nothing_can_be_asked() {
    let (core, server) = hearing(told());
    server.hangs_up(&core);
    let view = core.bot_view();
    assert_eq!((&*view.name, view.face.mood), ("Moon", BotMood::Sleep));
    assert_eq!((view.news.len(), view.follows.len()), (2, 2));
    assert!(!view.listens && !view.can_pause && view.talk == Some(false));
    assert!(
        view.follows
            .iter()
            .all(|one| !one.can_edit && !one.can_leave)
    );
    assert!(view.banners[0].text.starts_with("Not connected."));
    // A new connection asks for it again, and until it came nothing is asked of it.
    let server = online_with(&core, config(true));
    assert_eq!(streams(&server), [LIVE]);
    assert!(!core.bot_view().listens);
    says(&core, &server, told());
    assert!(core.bot_view().listens);
}

#[test]
fn a_stream_that_ends_is_said_and_asked_for_again() {
    let (core, server) = hearing(told());
    server.replies(&core, LIVE, Err("It broke."));
    let view = core.bot_view();
    assert!(!view.listens);
    assert!(view.banners[0].retry && view.banners[0].text.ends_with("It broke."));
    assert_eq!(
        core.drawer(String::new()).bot.unwrap().badge.as_deref(),
        Some("Not heard")
    );
    core.bot_retry();
    assert_eq!(streams(&server), [LIVE]);
    says(&core, &server, told());
    assert_eq!(core.bot_view().banners, []);
}

#[test]
fn an_older_server_is_not_asked_twice() {
    let (core, server) = hearing(told());
    server.replies(&core, LIVE, Err(UNKNOWN_REQUEST));
    assert_eq!(core.read(|app| app.session.bot.stream), Stream::Refused);
}

#[test]
fn what_cannot_be_read_leaves_what_was_known() {
    let (core, server) = hearing(told());
    says(&core, &server, json!(3));
    let view = core.bot_view();
    assert_eq!(view.news.len(), 2);
    assert!(view.banners[0].text.contains(UNREADABLE));
}

#[test]
fn its_page_marks_all_read_once() {
    let (core, server) = hearing(told());
    core.bot_seen();
    core.bot_seen();
    let (_, payload) = asked(&server, "bot.markRead");
    assert_eq!(payload, json!({"seq": 2}));
    // The next connection says it again: the server may not have heard it.
    server.hangs_up(&core);
    core.bot_seen();
    let server = online_with(&core, config(true));
    core.bot_seen();
    assert_eq!(server.requests(), []);
    says(&core, &server, told());
    core.bot_seen();
    asked(&server, "bot.markRead");
}

#[test]
fn a_thread_that_is_read_marks_what_was_said_of_it() {
    let mut state = told();
    let notices = state["notices"].as_array_mut().unwrap();
    notices.push(
        json!({"id": "n3", "seq": 3, "at": ago(1), "kind": "idea", "title": "An idea",
        "threadId": "t1", "messageId": "m1"}),
    );
    let (core, server) = hearing(state);
    core.thread_shown("t2".into());
    assert_eq!(server.requests(), []);
    // An idea about a thread is not in that thread.
    core.thread_shown("t1".into());
    core.thread_shown("t1".into());
    assert_eq!(asked(&server, "bot.markRead").1, json!({"id": "n2"}));
    core.thread_shown("talk".into());
    assert_eq!(asked(&server, "bot.markRead").1, json!({"id": "n3"}));
}
