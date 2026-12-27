//! What the page, a thread's menu and a notice ask of the server, what its answers do, and what a
//! connection that drops leaves of them.

use eframe::egui::{Pos2, ViewportId};
use pluto_core::bot::teller::{GRACE, Opens};
use serde_json::{Value, json};

use super::{STREAM, WIDE, ago, asked, choose, opened, told, usable, waiting};
use crate::app::Page;
use crate::ui::settings_parts::testing::{Client, Sent};
use crate::ui::toasts;

const CUT: &str =
    "The connection dropped before the server answered, which may have done it all the same.";
const NO: &str = "The Bot is busy: try again in a moment.";

/// What the last notice at the top right says: its title, and what is under it.
fn notice(client: &mut Client) -> (String, Option<String>) {
    let toast = client.app().toasts.newest().expect("a notice");
    (toast.title.clone(), toast.description.clone())
}

/// The last notice is a failure that `title` names, for the reason `why`.
#[track_caller]
fn failed(client: &mut Client, title: &str, why: &str) {
    assert_eq!(notice(client), (title.to_owned(), Some(why.to_owned())));
    let toast = client.app().toasts.newest().expect("a notice");
    assert_eq!(toast.kind, toasts::Kind::Error);
}

/// The state without what is followed as `id`.
fn without(id: &str) -> Value {
    let mut state = told();
    let follows = state["follows"].as_array_mut().expect("a list");
    follows.retain(|follow| follow["id"] != id);
    state
}

/// The window has the keyboard, or another one does.
fn focus(client: &mut Client, focused: bool) {
    let input = client.harness.input_mut();
    input.focused = focused;
    input.viewports.entry(ViewportId::ROOT).or_default().focused = Some(focused);
    client.steps(2);
}

/// Opens the menu of the thread `id`, and chooses `item` there.
fn choose_for_thread(client: &mut Client, id: &str, item: &str) {
    client.app().open_thread_menu(id, Pos2::new(300.0, 200.0));
    client.steps(3);
    client.click(item);
    client.app().thread_menu = None;
    client.steps(1);
}

#[test]
fn the_bot_is_paused_and_resumed() {
    let mut client = opened(WIDE, told());
    client.click("Pause");
    let (key, input) = asked(&mut client, "bot.setPaused");
    assert_eq!(input, json!({"paused": true}));
    assert!(!usable(&client, "Pause"), "once is enough");
    client.answer(&key, Ok(json!({})));
    let mut state = told();
    state["paused"] = json!(true);
    client.answer(STREAM, Ok(state));
    assert!(client.mentions("Paused: the Bot looks at nothing"));
    assert!(!client.mentions("next in"), "nothing comes next");
    client.click("Resume");
    let (key, input) = asked(&mut client, "bot.setPaused");
    assert_eq!(input, json!({"paused": false}));
    client.answer(&key, Err(NO));
    failed(&mut client, "Could not resume the Bot", NO);
    assert!(usable(&client, "Resume"));
}

#[test]
fn something_is_looked_at_now() {
    let mut client = opened(WIDE, told());
    choose(&mut client, "New versions of T3 Code", "Look now");
    let (key, input) = asked(&mut client, "bot.look");
    assert_eq!(input, json!({"id": "f2"}));
    choose(&mut client, "New versions of T3 Code", "Look now");
    assert_eq!(client.sent(), [], "once is enough");
    client.press(eframe::egui::Key::Escape);
    client.answer(&key, Err(NO));
    failed(
        &mut client,
        "Could not look now: New versions of T3 Code",
        NO,
    );
    // It is being looked at, or nothing is while the Bot is paused.
    choose(&mut client, "Television", "Look now");
    assert_eq!(client.sent(), []);
    let mut state = told();
    state["paused"] = json!(true);
    let mut client = opened(WIDE, state);
    choose(&mut client, "New versions of T3 Code", "Look now");
    assert_eq!(client.sent(), []);
    // There is nothing to look at.
    for title in ["Glass: the blur", "Appeler le garage"] {
        let mut client = opened(WIDE, told());
        client.click_named(&format!("Actions for {title}"));
        assert!(!client.shows("Look now") && client.shows("Edit\u{2026}"));
    }
}

/// Undo asks for the very same thing, under the same id.
#[test]
fn what_was_left_can_be_put_back() {
    let mut client = opened(WIDE, told());
    choose(&mut client, "Television", "Stop following");
    let (key, input) = asked(&mut client, "bot.unfollow");
    assert_eq!(input, json!({"id": "f5"}));
    assert!(client.shows("New \u{b7} stopping\u{2026}"));
    assert!(!usable(&client, "Actions for Television"));
    client.answer(&key, Ok(json!({})));
    client.answer(STREAM, Ok(without("f5")));
    assert!(!client.has_named("Actions for Television"));
    assert_eq!(notice(&mut client).0, "No longer follows: Television");
    client.read();
    client.click("Undo");
    let (key, input) = asked(&mut client, "bot.follow");
    let watch = told()["follows"][4]["watch"].clone();
    let again = json!({"id": "f5", "title": "Television", "watch": watch});
    assert_eq!(input, again);
    client.answer(&key, Err(NO));
    failed(&mut client, "Could not follow: Television", NO);
    client.read();
    client.click("Try again");
    let (key, input) = asked(&mut client, "bot.follow");
    assert_eq!(input, again);
    client.answer(&key, Ok(json!({"id": "f5"})));
    assert_eq!(notice(&mut client).0, "The Bot follows: Television");

    choose(&mut client, "Glass: the blur", "Stop following");
    let (key, _) = asked(&mut client, "bot.unfollow");
    client.answer(&key, Err(NO));
    failed(&mut client, "Could not stop following: Glass: the blur", NO);
    assert!(usable(&client, "Actions for Glass: the blur"));
}

/// What is offered to be put back waits for the Bot to be heard: it is refused with words until
/// then, and offered still.
#[test]
fn undo_and_try_again_wait_for_a_fresh_state() {
    const NOT_HEARD: &str = "Pluto does not hear the Bot for now. Try again once it does.";
    let press = |client: &mut Client, label: &str| {
        client.read();
        client.click(label);
        client.steps(3);
    };
    let mut client = opened(WIDE, told());
    choose(&mut client, "Television", "Stop following");
    let (key, _) = asked(&mut client, "bot.unfollow");
    client.answer(&key, Ok(json!({})));
    client.answer(STREAM, Ok(without("f5")));
    client.lose_connection();
    client.sent();
    press(&mut client, "Undo");
    failed(&mut client, "Could not follow: Television", NOT_HEARD);
    client.picture("undo-refused");
    client.reconnect();
    client.sent();
    // The connection is back, the state is not yet.
    press(&mut client, "Try again");
    failed(&mut client, "Could not follow: Television", NOT_HEARD);
    assert_eq!(client.toasts().len(), 1, "one offer is enough");
    assert_eq!(client.sent(), []);
    client.answer(STREAM, Ok(without("f5")));
    press(&mut client, "Try again");
    let (_, input) = asked(&mut client, "bot.follow");
    let watch = told()["follows"][4]["watch"].clone();
    let again = json!({"id": "f5", "title": "Television", "watch": watch});
    assert_eq!(input, again);
}

/// Undo is of the server that it was offered on, as is what an alert opens.
#[test]
fn undo_goes_to_no_other_server() {
    let mut client = opened(WIDE, told());
    choose(&mut client, "Television", "Stop following");
    let (key, _) = asked(&mut client, "bot.unfollow");
    client.answer(&key, Ok(json!({})));
    for opens in [Opens::Bot, Opens::Thread("t1".into())] {
        let mut toast = toasts::Toast::new(toasts::Kind::Info, "Something ended");
        toast.action = Some(("Open".into(), toasts::Action::OpenAlert(opens)));
        client.app().toasts.add(toast);
    }
    client
        .app()
        .notify(toasts::Kind::Info, "Nothing of the server's");
    client.steps(3);
    assert_eq!(client.toasts().len(), 4);
    // Another server, which has a Bot too.
    client.app().forget_server();
    let config = json!({"type": "snapshot", "config": {"settings": {}, "providers": [],
        "environment": {"environmentId": "other", "label": "Other",
            "capabilities": {"bot": true}}}});
    let shell = json!({"kind": "snapshot", "snapshot": {"snapshotSequence": 1, "projects": [],
        "threads": []}});
    let app = client.app();
    app.load_offline(&config, &shell).expect("the shell loads");
    client.reconnect();
    client.answer(
        STREAM,
        Ok(json!({"follows": [], "notices": [], "journal": []})),
    );
    client.sent();
    client.read();
    assert!(!client.shows("Undo") && !client.shows("Open"));
    assert_eq!(client.toasts(), ["Nothing of the server's"]);
}

#[test]
fn a_thread_is_followed_from_its_menu() {
    let mut client = opened(WIDE, told());
    client.app().page = None;
    choose_for_thread(&mut client, "t1", "Follow with the Bot");
    let (key, input) = asked(&mut client, "bot.follow");
    let watch = json!({"type": "thread", "threadId": "t1"});
    assert_eq!(input, json!({"watch": watch}));
    choose_for_thread(&mut client, "t1", "Follow with the Bot");
    assert_eq!(client.sent(), [], "once is enough");
    client.answer(&key, Err(NO));
    failed(&mut client, "Could not follow: Fix the build", NO);
    choose_for_thread(&mut client, "t1", "Follow with the Bot");
    let (key, _) = asked(&mut client, "bot.follow");
    client.answer(&key, Ok(json!({"id": "f9"})));
    assert_eq!(notice(&mut client).0, "The Bot follows: Fix the build");

    // The other one is followed already.
    choose_for_thread(&mut client, "t6", "Stop following");
    let (key, input) = asked(&mut client, "bot.unfollow");
    assert_eq!(input, json!({"id": "f3"}));
    client.answer(&key, Ok(json!({})));
    client.answer(STREAM, Ok(without("f3")));
    assert_eq!(notice(&mut client).0, "No longer follows: Glass: the blur");
    let item = client.app().bot_thread_item("t6").expect("the item");
    assert_eq!(item.label, "Follow with the Bot");
}

/// The end of a cut says what was on its way, and nothing is sent again by itself.
#[test]
fn a_cut_in_the_middle_of_a_request_is_said() {
    type Ask = fn(&mut Client);
    let asks: [(&str, Ask, &str); 6] = [
        (
            "bot.setPaused",
            |client| {
                client.click("Pause");
            },
            "Could not pause the Bot",
        ),
        (
            "bot.look",
            |client| choose(client, "Tests of uwui, on main", "Look now"),
            "Could not look now: Tests of uwui, on main",
        ),
        (
            "bot.unfollow",
            |client| choose(client, "Television", "Stop following"),
            "Could not stop following: Television",
        ),
        (
            "bot.follow",
            |client| choose_for_thread(client, "t1", "Follow with the Bot"),
            "Could not follow: Fix the build",
        ),
        (
            "bot.unfollow",
            |client| choose_for_thread(client, "t6", "Stop following"),
            "Could not stop following: Glass: the blur",
        ),
        // The page marks what it shows as read: a cut there is no news.
        ("bot.markRead", |_| {}, ""),
    ];
    for (method, ask, title) in asks {
        let mut state = told();
        if title.is_empty() {
            state["readThrough"] = json!(1);
        }
        let mut client = opened(WIDE, state);
        ask(&mut client);
        let (key, _) = asked(&mut client, method);
        client.lose_connection();
        match title {
            "" => assert_eq!(client.toasts(), [""; 0]),
            title => failed(&mut client, title, CUT),
        }
        let before = client.toasts().len();
        // Its answer comes too late, or never.
        client.app().bot_result(&key, &Ok(json!({})));
        assert_eq!(client.toasts().len(), before);
        client.reconnect();
        client.app().reconnected();
        client.steps(3);
        let stream = Sent::Stream("bot.subscribe", STREAM.into(), json!({}));
        assert_eq!(client.sent(), [stream], "{method}");
        client.answer(STREAM, Ok(told()));
        assert!(usable(&client, "Pause") && usable(&client, "Actions for Television"));
        assert_eq!(client.sent(), []);
    }
}

/// What is known stays to be read, and what would ask waits for the state to come again.
#[test]
fn nothing_is_asked_while_the_server_is_away() {
    let mut client = opened(WIDE, told());
    client.lose_connection();
    client.sent();
    for _ in 0..2 {
        assert!(client.shows("Television") && client.shows("Tests, owner/uwui, main"));
        for name in ["Pause", "Follow something"] {
            assert!(!usable(&client, name), "{name}");
        }
        choose(&mut client, "Tests of uwui, on main", "Look now");
        client.click("Edit\u{2026}");
        client.click("Stop following");
        assert!(client.app().bot.form.is_none());
        client.press(eframe::egui::Key::Escape);
        choose_for_thread(&mut client, "t1", "Follow with the Bot");
        assert!(client.sent().is_empty());
        // The connection is back, the state is not yet.
        client.reconnect();
    }
    assert!(!client.mentions("is not connected"));
    client.answer(STREAM, Ok(told()));
    assert!(usable(&client, "Pause") && usable(&client, "Follow something"));

    // It never came before the cut.
    let mut client = waiting(WIDE);
    client.app().open_bot();
    client.steps(2);
    assert!(client.shows("Loading\u{2026}"));
    client.lose_connection();
    assert!(
        client.shows("Workshop is not connected"),
        "{:?}",
        client.texts()
    );
}

#[test]
fn what_is_in_sight_is_marked_as_read_once() {
    let mut state = told();
    state["readThrough"] = json!(1);
    let mut client = waiting(WIDE);
    client.answer(STREAM, Ok(state.clone()));
    assert_eq!(client.sent(), [], "another page shows");
    focus(&mut client, false);
    client.app().open_bot();
    client.steps(3);
    assert_eq!(client.sent(), [], "nobody looks");
    focus(&mut client, true);
    let (key, input) = asked(&mut client, "bot.markRead");
    assert_eq!(input, json!({"seq": 4}));
    client.steps(5);
    assert_eq!(client.sent(), []);
    client.answer(&key, Err(NO));
    client.steps(5);
    assert_eq!(client.sent(), [], "it does not insist");
    assert_eq!(client.toasts(), [""; 0], "nor does it complain");
    // One more comes before the eyes of the owner.
    let more = json!({"id": "n5", "seq": 5, "at": ago(0), "kind": "page", "title": "It changed",
        "text": "", "bad": false});
    state["notices"].as_array_mut().expect("a list").push(more);
    client.answer(STREAM, Ok(state.clone()));
    let (key, input) = asked(&mut client, "bot.markRead");
    assert_eq!(input, json!({"seq": 5}));
    client.answer(&key, Ok(json!({})));
    // The server did not hear of it, being away: it is told again.
    client.lose_connection();
    client.reconnect();
    client.sent();
    client.answer(STREAM, Ok(state.clone()));
    let (key, _) = asked(&mut client, "bot.markRead");
    client.answer(&key, Ok(json!({})));
    state["readThrough"] = json!(5);
    client.answer(STREAM, Ok(state));
    assert_eq!(client.sent(), []);
    assert_eq!(client.app().bot.badge(), None, "nothing is new");
}

/// The state in which nothing was read, but the notices of `read`, one by one.
fn unread_but(read: &[usize]) -> Value {
    let mut state = told();
    state["readThrough"] = json!(0);
    for place in read {
        state["notices"][*place]["read"] = json!(true);
    }
    state
}

/// The thread is before the eyes of the owner, so what the Bot said of it needs no reading.
#[test]
fn a_thread_on_the_screen_marks_what_was_said_of_it() {
    let mut client = waiting(WIDE);
    client.answer(STREAM, Ok(unread_but(&[])));
    assert_eq!(client.app().bot.badge().as_deref(), Some("4 new"));
    focus(&mut client, false);
    client.app().open_thread_route("t1".into());
    client.steps(3);
    assert_eq!(client.sent(), [], "nobody looks");
    focus(&mut client, true);
    let (key, input) = asked(&mut client, "bot.markRead");
    assert_eq!(input, json!({"id": "n3"}), "of this thread alone");
    client.steps(5);
    client.answer(STREAM, Ok(unread_but(&[])));
    assert_eq!(client.sent(), [], "once, though the state comes again");
    client.answer(&key, Err(NO));
    client.steps(5);
    assert_eq!(client.sent(), [], "it does not insist");
    assert_eq!(client.toasts(), [""; 0], "nor does it complain");
    client.answer(STREAM, Ok(unread_but(&[2])));
    assert_eq!(client.app().bot.badge().as_deref(), Some("3 new"));
    // Another notice of the same thread is another request; one that is read already is none.
    let mut state = unread_but(&[2]);
    let more = json!({"id": "n5", "seq": 5, "at": ago(0), "kind": "thread", "threadId": "t1",
        "title": "Fix the build", "text": "It failed.", "bad": true});
    state["notices"].as_array_mut().expect("a list").push(more);
    client.answer(STREAM, Ok(state));
    let (_, input) = asked(&mut client, "bot.markRead");
    assert_eq!(input, json!({"id": "n5"}));

    // A page or the settings over it hide the thread.
    let mut client = waiting(WIDE);
    client.app().open_thread_route("t1".into());
    client.app().settings_page = Some(0);
    client.answer(STREAM, Ok(unread_but(&[])));
    assert_eq!(client.sent(), []);
    client.app().settings_page = None;
    client.app().page = Some(Page::Workflows);
    client.steps(3);
    assert_eq!(client.sent(), []);
}

/// The desktop may not give the window the keyboard: what was opened was read all the same.
#[test]
fn an_alert_that_is_opened_marks_what_it_told() {
    let mut client = waiting(WIDE);
    client.answer(STREAM, Ok(unread_but(&[])));
    focus(&mut client, false);
    client.app().open_alert(Opens::Thread("t1".into()));
    client.steps(3);
    let (_, input) = asked(&mut client, "bot.markRead");
    assert_eq!(input, json!({"id": "n3"}));
    focus(&mut client, true);
    client.steps(3);
    assert_eq!(client.sent(), [], "once");
    // An alert about several leads to the page, which shows them all.
    client.app().open_alert(Opens::Bot);
    client.steps(3);
    let (_, input) = asked(&mut client, "bot.markRead");
    assert_eq!(input, json!({"seq": 4}));

    // Nothing is asked while the server is away; it is once the state is back.
    let mut client = waiting(WIDE);
    client.answer(STREAM, Ok(unread_but(&[])));
    client.lose_connection();
    client.app().open_alert(Opens::Thread("t1".into()));
    client.steps(3);
    assert_eq!(client.sent(), []);
    client.reconnect();
    client.sent();
    client.answer(STREAM, Ok(unread_but(&[])));
    let (_, input) = asked(&mut client, "bot.markRead");
    assert_eq!(input, json!({"id": "n3"}));
}

/// The press may come before the window has the keyboard, and lead out of it.
#[test]
fn the_button_of_a_notice_marks_it() {
    for (button, id) in [("Open the page", "n4"), ("Open the thread", "n3")] {
        let mut client = waiting(WIDE);
        focus(&mut client, false);
        client.app().open_bot();
        client.answer(STREAM, Ok(unread_but(&[])));
        assert_eq!(client.sent(), []);
        client.click(button);
        let (_, input) = asked(&mut client, "bot.markRead");
        assert_eq!(input, json!({ "id": id }));
        client.steps(3);
        assert_eq!(client.sent(), [], "once");
    }
    // The page marked them all: its buttons have nothing to add.
    let mut client = opened(WIDE, unread_but(&[]));
    let (_, input) = asked(&mut client, "bot.markRead");
    assert_eq!(input, json!({"seq": 4}));
    client.click("Open the page");
    client.click("Open the thread");
    client.steps(3);
    assert_eq!(client.sent(), []);
}

/// Read one by one, they are read: neither counted nor marked again.
#[test]
fn what_was_read_one_by_one_is_not_new() {
    let mut client = waiting(WIDE);
    client.answer(STREAM, Ok(unread_but(&[0, 1, 2, 3])));
    assert_eq!(client.app().bot.badge(), None);
    client.app().open_bot();
    client.steps(3);
    assert_eq!(client.sent(), []);
}

#[test]
fn what_it_said_leads_to_the_thread_or_to_the_page() {
    let mut client = opened(WIDE, told());
    client.click("Open the page");
    let run = "https://github.com/owner/uwui/actions/runs/1";
    assert_eq!(client.app().prs.browsed, [run]);
    assert_eq!(client.app().page, Some(Page::Bot));
    client.click("Open the thread");
    assert_eq!(client.app().page, None);
    assert_eq!(client.app().selected.as_deref(), Some("t1"));

    // It was deleted since, and an address that a browser does not open leads nowhere.
    let mut state = told();
    state["notices"][2]["threadId"] = json!("gone");
    state["notices"][0]["url"] = json!("file:///etc/passwd");
    state["notices"][3]["url"] = json!("javascript:alert(1)");
    let mut client = opened(WIDE, state);
    assert!(!client.shows("Open the page"));
    client.click("Open the thread");
    assert_eq!(client.app().page, Some(Page::Bot));
    assert_eq!(client.toasts(), ["This thread is no longer in the list."]);
}

/// A notice of the Bot leads to what it is about, from any page.
#[test]
fn a_notice_that_is_clicked_opens_what_it_tells() {
    let mut client = opened(WIDE, told());
    client.app().page = None;
    client.app().settings_page = Some(0);
    let mut toast = toasts::Toast::new(toasts::Kind::Info, "The page changed");
    toast.action = Some(("Open the Bot".into(), toasts::Action::OpenAlert(Opens::Bot)));
    client.app().toasts.add(toast);
    client.steps(3);
    client.read();
    client.click("Open the Bot");
    assert_eq!(client.app().page, Some(Page::Bot));
    assert_eq!(client.app().settings_page, None);
}

/// The alert of a thread that is gone would open on nothing: the Bot's page has what was said.
#[test]
fn an_alert_of_a_thread_that_is_gone_says_so() {
    let mut client = waiting(WIDE);
    client.app().client_settings["inAppNotificationsEnabled"] = json!(true);
    client.app().client_settings["notificationMode"] = json!("off");
    client.answer(
        STREAM,
        Ok(
            json!({"notices": [{"id": "n", "seq": 1, "kind": "thread", "threadId": "gone",
            "title": "Gone", "text": "It ended."}], "readThrough": 0}),
        ),
    );
    client.pass(GRACE.as_secs_f64());
    client.app().settings_page = Some(0);
    client.read();
    client.click("Open thread");
    assert_ne!(client.app().selected.as_deref(), Some("gone"));
    assert_eq!(client.app().page, Some(Page::Bot));
    assert_eq!(client.app().settings_page, None);
    client.steps(2);
    assert_eq!(client.toasts(), ["This thread is no longer in the list."]);
}
