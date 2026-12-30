//! Its page, its journal and its conversation.

use super::*;

#[test]
fn its_page_shows_what_it_said_and_follows() {
    let (core, _server) = hearing(told());
    let view = core.bot_view();
    assert_eq!((&*view.name, &*view.summary), ("Moon", "Follows 2 things"));
    assert_eq!((view.blank, view.meeting), (None, None));
    let news = &view.news[0];
    assert_eq!(
        (&*news.title, news.bad, news.unread),
        ("Fix the build", true, true)
    );
    assert_eq!(news.thread.as_deref(), Some("t1"));
    assert_eq!(view.news[1].source, "Page, example.org");
    let [page, thread] = &view.follows[..] else {
        panic!("two")
    };
    let stands = "No change \u{b7} looked 5m ago \u{b7} next in 10m";
    assert_eq!((&*page.stands, page.look), (stands, Some(true)));
    assert!(page.can_edit && page.can_leave);
    assert_eq!(thread.look, None, "the server hears of a thread by itself");
    let days = core.bot_journal();
    assert_eq!(days[0].looks[0].said, "Changed: Version 2.0");
}

#[test]
fn a_pause_plans_nothing() {
    let mut state = told();
    state["paused"] = json!(true);
    let (core, _server) = hearing(state);
    let view = core.bot_view();
    assert_eq!(view.follows[0].stands, "No change \u{b7} looked 5m ago");
    assert_eq!(view.follows[0].look, Some(false));
    let text = "Paused: Moon looks at nothing and tells you nothing until you resume it.";
    assert_eq!(view.banners[0].text, text);
}

#[test]
fn quiet_hours_say_what_waits() {
    let mut state = told();
    state["waits"] = json!({"count": 2, "until": ago(-60)});
    let (core, _server) = hearing(state);
    let banner = &core.bot_view().banners[0];
    assert!(banner.text.starts_with("Quiet hours: 2 things wait until "));
}

#[test]
fn a_bot_that_follows_nothing_says_what_it_can() {
    let mut state = told();
    for list in ["follows", "notices", "journal"] {
        state[list] = json!([]);
    }
    let (core, _server) = hearing(state);
    let blank = core.bot_view().blank.unwrap();
    assert_eq!(blank.value, "Moon follows nothing yet");
}

#[test]
fn the_first_meeting_sets_its_hours() {
    let (core, server) = hearing(json!({"unmet": true, "settings": {"face": {}}}));
    let meeting = core.bot_view().meeting.unwrap();
    assert_eq!(meeting.hours, ["23:00 to 08:00", "22:00 to 09:00", "Never"]);
    assert!(meeting.can_start);
    core.bot_start(0, "Europe/Paris".into());
    let (key, payload) = asked(&server, "bot.changeSettings");
    let hours = json!({"from": "23:00", "to": "08:00", "timeZone": "Europe/Paris"});
    assert_eq!(payload, json!({"quiet": hours}));
    assert!(!core.bot_view().meeting.unwrap().can_start, "once");
    server.replies(&core, &key, Err("No."));
    core.bot_start(2, "Europe/Paris".into());
    let (_, payload) = asked(&server, "bot.changeSettings");
    assert_eq!(payload, json!({"quiet": null}), "never is sent too");
}

#[test]
fn its_conversation_opens_once_the_phone_knows_it() {
    let (core, server) = hearing(told());
    core.bot_page(true);
    lists(&core, &server, false);
    core.bot_talk();
    assert_eq!(core.bot_view().talk, Some(false));
    let (key, _) = asked(&server, "bot.openConversation");
    server.replies(&core, &key, Ok(json!({"threadId": "talk"})));
    assert_eq!(core.take_bot_conversation(), None, "it is not listed yet");
    lists(&core, &server, true);
    assert_eq!(core.take_bot_conversation().as_deref(), Some("talk"));
    assert_eq!(core.take_bot_conversation(), None, "once");
    // The owner went elsewhere before the answer.
    core.bot_talk();
    let (key, _) = asked(&server, "bot.openConversation");
    core.bot_page(false);
    server.replies(&core, &key, Ok(json!({"threadId": "talk"})));
    assert_eq!(core.take_bot_conversation(), None);
}

#[test]
fn its_conversation_is_under_its_name_and_in_no_list() {
    let (core, _server) = hearing(told());
    let view = core.thread("talk".into());
    assert_eq!(view.title, "Moon");
    let talk = view.bot.unwrap();
    assert_eq!(talk.prompt, "Write to Moon");
    assert_eq!(core.thread("t1".into()).bot, None);
    let menu = core.thread_menu("talk".into()).unwrap();
    assert!(menu.of_bot && menu.versions.is_empty() && menu.bot.is_none());
    core.set_chat(true);
    assert!(core.drawer(String::new()).empty);
}

#[test]
fn what_it_wrote_by_itself_says_why() {
    let mut state = told();
    state["wrote"] = json!([{"id": "m1", "at": ago(4), "woke": ["Releases of a thing"],
        "read": ["Its page"], "idea": true, "threadId": "t1"}]);
    let (core, server) = hearing(state);
    let wrote = core.read(|app| talk::wrote(app, "m1")).unwrap();
    assert_eq!(wrote.what, "An idea of Moon's own");
    assert_eq!(wrote.origin[0].value, "Woken by");
    assert_eq!(wrote.origin[0].label, "Releases of a thing");
    assert_eq!(wrote.thread.as_deref(), Some("t1"));
    assert!(wrote.can_say && !wrote.fewer);
    server.requests();
    core.bot_fewer("m1".into());
    assert_eq!(asked(&server, "bot.fewer").1, json!({"id": "m1"}));
    assert!(!core.read(|app| talk::wrote(app, "m1")).unwrap().can_say);
}

#[test]
fn what_its_conversation_asks_waits_for_the_owner_too() {
    let (core, server) = hearing(told());
    let mut asking = json!({"id": "talk", "projectId": "b", "title": "Conversation",
        "status": "running", "createdAt": ago(90), "updatedAt": ago(5), "latestRunId": "run",
        "activeRunId": "run", "activityRunStatus": "running", "lineage": {"rootThreadId": "talk"}});
    asking["pendingRuntimeRequest"] = json!({"id": "r", "kind": "command", "createdAt": ago(5)});
    let list = json!({"kind": "snapshot", "snapshot": {"snapshotSequence": 2, "projects": [
        {"id": "b", "title": "Bot", "workspaceRoot": "/fixture/bot-space"}], "threads": [asking]}});
    server.says(&core, Event::Data(Route::Shell, list));
    let waiting = core.waiting();
    assert_eq!((waiting.len(), &*waiting[0].title), (1, "Moon"));
}
