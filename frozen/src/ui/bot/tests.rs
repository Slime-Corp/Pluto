//! The Bot before a server that answers what a test says: what its page shows in each state, and
//! what is not there without one. The pictures are saved in the folder that
//! `PLUTO_SETTINGS_SNAPSHOT_DIR` names.

mod alerts;
mod asking;
mod asks;
mod conversation;
mod face;
mod form;
mod notebook;
mod reach;
mod settings;
mod wakes;
mod wrote;

use chrono::{Duration, Local, NaiveDate, SecondsFormat, TimeZone, Utc};
use eframe::egui::{Event, Modifiers, MouseWheelUnit, TouchPhase, Vec2};
use egui_kittest::kittest::NodeT;
use serde_json::{Value, json};

use super::parts::{Line, by_day, day_name};
use crate::app::Page;
use crate::ui::settings_parts::testing::{Client, Sent};

const WIDE: Vec2 = Vec2::new(1280.0, 800.0);
const NARROW: Vec2 = Vec2::new(360.0, 720.0);
const STREAM: &str = "bot:live";

/// The time so many minutes ago, or to come for less than none.
fn ago(minutes: i64) -> String {
    let at = Utc::now() - Duration::minutes(minutes);
    at.to_rfc3339_opts(SecondsFormat::Millis, true)
}

/// The line over what was so many minutes ago: yesterday's for a while after midnight.
fn day(minutes: i64) -> String {
    let now = Utc::now();
    let at = now - Duration::minutes(minutes);
    day_name(Some(at.with_timezone(&Local).date_naive()), now)
}

/// The client on a server that has a Bot, whose state did not come yet.
fn waiting(size: Vec2) -> Client {
    let mut client = Client::new("bot:", size, None);
    client.app().state.config["environment"]["capabilities"]["bot"] = json!(true);
    // Off, as at first, the page has a line more.
    client.app().client_settings["notificationMode"] = json!("notifications");
    let at = "2026-12-01T10:00:00Z";
    let shell = json!({"kind": "snapshot", "snapshot": {"snapshotSequence": 2,
        "projects": [{"id": "p", "title": "uwui", "workspaceRoot": "/srv/uwui"}],
        "threads": [
            {"id": "t1", "projectId": "p", "title": "Fix the build", "createdAt": at,
                "updatedAt": at},
            {"id": "t6", "projectId": "p", "title": "Glass: the blur", "createdAt": at,
                "updatedAt": "2026-12-02T10:00:00Z"}]}});
    client.app().state.shell(&shell).expect("the shell loads");
    client.steps(3);
    let stream = Sent::Stream("bot.subscribe", STREAM.into(), json!({}));
    assert_eq!(client.sent(), [stream]);
    client
}

/// The same once the state came, on the Bot's page.
fn opened(size: Vec2, state: Value) -> Client {
    let mut client = waiting(size);
    client.app().open_bot();
    client.answer(STREAM, Ok(state));
    client
}

/// What a Bot that has run for a while says, everything being read.
fn told() -> Value {
    json!({
        "paused": false,
        "readThrough": 4,
        "follows": [
            {"id": "f1", "title": "Tests of uwui, on main", "state": "changed",
                "say": "Failing on Windows", "lookedAt": ago(5), "nextAt": ago(-10),
                "createdAt": ago(9000),
                "watch": {"type": "tests", "repository": "owner/uwui", "branch": "main",
                    "everyMinutes": 15}},
            {"id": "f2", "title": "New versions of T3 Code", "state": "same",
                "say": "Nothing new since 0.1.17", "lookedAt": ago(47), "nextAt": ago(-190),
                "createdAt": ago(9000),
                "watch": {"type": "release", "url": "https://github.com/pingdotgg/t3code",
                    "previews": false, "everyMinutes": 240}},
            {"id": "f3", "title": "Glass: the blur", "state": "waiting", "say": "At work",
                "createdAt": ago(300), "watch": {"type": "thread", "threadId": "t6"}},
            {"id": "f4", "title": "Ouverture de la billetterie", "state": "unreachable",
                "say": "Could not look: the page asks to sign in", "lookedAt": ago(180),
                "nextAt": ago(-60), "createdAt": ago(9000),
                "watch": {"type": "page", "url": "https://tickets.example.org/opening",
                    "when": {"type": "shows", "text": "Open"}, "everyMinutes": 60}},
            {"id": "f5", "title": "Television", "state": "new", "say": "Not looked at yet",
                "looking": true, "createdAt": ago(1),
                "watch": {"type": "price", "url": "https://shop.example/tv", "below": 599.9,
                    "everyMinutes": 360}},
            {"id": "f6", "title": "Appeler le garage", "state": "ended", "say": "Said today",
                "createdAt": ago(1500),
                "watch": {"type": "reminder", "text": "Appeler le garage", "at": ago(30),
                    "timeZone": "Europe/Paris", "repeat": "none"}},
        ],
        "notices": [
            {"id": "n1", "seq": 1, "at": ago(1500), "kind": "release", "followId": "f2",
                "title": "T3 Code 0.1.17 is out", "text": "Scheduled tasks can run once.",
                "bad": false, "url": "https://github.com/pingdotgg/t3code/releases"},
            {"id": "n2", "seq": 2, "at": ago(70), "kind": "summary", "title": "The computer woke",
                "text": "It slept for seven hours. Four things were looked at again: nothing new.",
                "bad": false},
            {"id": "n3", "seq": 3, "at": ago(55), "kind": "thread", "title": "Fix the build",
                "text": "It has finished.", "bad": false, "threadId": "t1"},
            {"id": "n4", "seq": 4, "at": ago(5), "kind": "tests", "followId": "f1",
                "title": "Tests of uwui, on main",
                "text": "The tests no longer pass on Windows since the last commit. Linux and \
                         macOS are fine.",
                "bad": true, "url": "https://github.com/owner/uwui/actions/runs/1"},
        ],
        "journal": [
            {"at": ago(5), "followId": "f1", "title": "Tests of uwui, on main",
                "outcome": "changed", "detail": "Failing on Windows"},
            {"at": ago(47), "followId": "f2", "title": "New versions of T3 Code",
                "outcome": "same", "detail": ""},
            {"at": ago(180), "followId": "f4", "title": "Ouverture de la billetterie",
                "outcome": "unreachable", "detail": "The page asks to sign in"},
            {"at": ago(1500), "title": "The Bot", "outcome": "started", "detail": ""},
        ],
    })
}

/// What was asked under `method` since the last look, alone: its key and its input.
#[track_caller]
fn asked(client: &mut Client, method: &str) -> (String, Value) {
    match &client.sent()[..] {
        [Sent::Request(sent, key, input)] if *sent == method => (key.clone(), input.clone()),
        sent => panic!("{method} alone was wanted: {sent:?}"),
    }
}

/// Whether the button that a screen reader calls `name` can be pressed.
fn usable(client: &Client, name: &str) -> bool {
    let button = client.named(name);
    !button.accesskit_node().is_disabled()
}

/// Opens the menu of what is followed as `title`, and chooses `item` there.
fn choose(client: &mut Client, title: &str, item: &str) {
    client.click_named(&format!("Actions for {title}"));
    client.click(item);
}

#[test]
fn without_a_bot_nothing_says_a_word_of_it() {
    let mut client = Client::new("bot:", WIDE, None);
    assert_eq!(client.sent(), [], "nothing is followed");
    assert!(!client.has_named("Bot"));
    let item = client.app().bot_thread_item("t1").is_some();
    assert!(!item, "a thread's menu says nothing of it");
    client.app().toggle_palette(crate::ui::palette::View::Root);
    client.steps(3);
    client.type_text("open the bot");
    assert!(!client.shows("Open the Bot"));
    // Its page was open on another version of the server.
    let mut client = Client::new("bot:", WIDE, None);
    client.app().open_bot();
    client.steps(3);
    assert!(
        client.shows("This server has no Bot"),
        "{:?}",
        client.texts()
    );
}

#[test]
fn a_server_that_loses_its_bot_is_followed_no_more() {
    let mut client = opened(WIDE, told());
    client.app().state.config["environment"]["capabilities"]["bot"] = json!(false);
    client.steps(3);
    assert_eq!(client.sent(), [Sent::Stop(STREAM.into())]);
    assert!(client.shows("This server has no Bot"));
    client.app().page = None;
    client.steps(3);
    assert!(!client.has_named("Bot"));
}

/// The state is followed whatever shows: the row counts what is new from it.
#[test]
fn the_row_says_how_much_is_new_or_that_it_is_paused() {
    let mut client = waiting(WIDE);
    let mut state = told();
    assert!(client.has_named("Bot"), "nothing is known yet");
    state["readThrough"] = json!(1);
    client.answer(STREAM, Ok(state.clone()));
    assert!(client.shows("3 new") && client.has_named("Bot, 3 new"));
    state["paused"] = json!(true);
    client.answer(STREAM, Ok(state.clone()));
    assert!(client.shows("Paused") && client.has_named("Bot, Paused"));
    state["paused"] = json!(false);
    state["readThrough"] = json!(4);
    client.answer(STREAM, Ok(state));
    let row = client.named("Bot").rect();
    let above = client.named("New thread").rect();
    assert!(
        (row.top() - above.bottom()).abs() < 1.0,
        "right under New thread"
    );
    client.click_named("Bot");
    assert_eq!(client.app().page, Some(Page::Bot));
    assert_eq!(client.sent(), [], "everything was read already");

    // The chats have it too.
    client.app().set_chat_mode(true);
    client.steps(3);
    let row = client.named("Bot").rect();
    let above = client.named("New chat").rect();
    assert!(
        (row.top() - above.bottom()).abs() < 1.0,
        "right under New chat"
    );
}

#[test]
fn the_page_says_what_it_follows_and_what_it_said() {
    let state = told();
    let at = state["notices"][3]["at"].as_str();
    let at = at.and_then(crate::timeline::parse_time);
    let mut client = opened(WIDE, state);
    for shown in [
        "Follows 5 things",
        "Pause",
        "Follow something",
        // What it said, under its days.
        &day(5),
        &day(1500),
        "Releases, github.com",
        "Tests, owner/uwui, main",
        "Problem",
        "It has finished.",
        "Open the thread",
        "Open the page",
        // What it follows.
        "Television",
        "Failing on Windows",
        "Changed \u{b7} looked 5m ago \u{b7} next in 10m",
        "Could not look \u{b7} looked 3h ago \u{b7} next in 1h",
        "New \u{b7} looking now",
        "Waiting",
        "Ended",
    ] {
        assert!(client.shows(shown), "{shown}: {:?}", client.texts());
    }
    let hour = at.expect("a time").with_timezone(&Local);
    assert!(client.shows(&crate::ui::widgets::hour_minute(hour)));
    client.click("Journal");
    for shown in [
        "Changed: Failing on Windows",
        "No change",
        "Could not look: The page asks to sign in",
        "Started",
    ] {
        assert!(client.shows(shown), "{shown}: {:?}", client.texts());
    }
    assert!(
        !client.shows("Television"),
        "the journal took the place of the list"
    );
}

/// The newest is in view as the page opens, and what comes next comes under it.
#[test]
fn it_opens_on_the_last_thing_it_said() {
    let mut state = told();
    let notice = |seq: u64| {
        json!({"id": format!("m{seq}"), "seq": seq, "at": ago(400 - seq as i64), "kind": "page",
            "title": format!("Notice {seq}"), "text": "Something changed", "bad": false})
    };
    state["notices"] = (1..=60).map(notice).collect();
    state["readThrough"] = json!(60);
    let mut client = opened(WIDE, state.clone());
    client.steps(5);
    assert!(client.shows("Notice 60"), "{:?}", client.texts());
    assert!(!client.shows("Notice 1"));
    state["notices"]
        .as_array_mut()
        .expect("a list")
        .push(notice(61));
    client.answer(STREAM, Ok(state.clone()));
    client.steps(5);
    assert!(client.shows("Notice 61"));
    // Who reads from higher is left there as more comes; opened again, it is at its end.
    let turn = |client: &mut Client, delta: f32| {
        let place = client.harness.ctx.content_rect().center();
        client.harness.event(Event::PointerMoved(place));
        client.harness.event(Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: Vec2::new(0.0, delta),
            phase: TouchPhase::Move,
            modifiers: Modifiers::NONE,
        });
        client.steps(60);
    };
    turn(&mut client, 9000.0);
    assert!(client.shows("Notice 1"), "{:?}", client.texts());
    state["notices"]
        .as_array_mut()
        .expect("a list")
        .push(notice(62));
    client.answer(STREAM, Ok(state.clone()));
    client.steps(5);
    assert!(client.shows("Notice 1") && !client.shows("Notice 62"));
    // Back at the end, it goes on with what comes.
    turn(&mut client, -9000.0);
    assert!(client.shows("Notice 62"), "{:?}", client.texts());
    state["notices"]
        .as_array_mut()
        .expect("a list")
        .push(notice(63));
    client.answer(STREAM, Ok(state));
    client.steps(5);
    assert!(client.shows("Notice 63"));
    turn(&mut client, 9000.0);
    client.app().page = None;
    client.steps(3);
    client.app().open_bot();
    client.steps(5);
    assert!(client.shows("Notice 63"), "{:?}", client.texts());
}

#[test]
fn a_bot_that_follows_nothing_says_what_it_can() {
    let mut client = opened(
        WIDE,
        json!({"paused": false, "follows": [], "notices": [],
        "journal": [], "readThrough": 0}),
    );
    assert!(client.shows("The Bot follows nothing yet"));
    assert!(client.shows("Follows nothing yet"));
    let button = client
        .texts()
        .iter()
        .rposition(|(text, _)| text == "Follow something");
    assert!(button.is_some());
    client.click("Follow something");
    assert!(client.shows("What to follow"));
    client.picture("form-thread");

    // It once said something: the list alone is empty.
    let mut state = told();
    state["follows"] = json!([]);
    let mut client = opened(WIDE, state);
    assert!(client.shows("The Bot follows nothing yet") && client.shows("It has finished."));
    client.picture("nothing-followed");
}

#[test]
fn a_paused_bot_says_so_on_its_page() {
    let mut state = told();
    state["paused"] = json!(true);
    let mut client = opened(WIDE, state);
    assert!(client.mentions("Paused: the Bot looks at nothing"));
    assert!(client.shows("Resume") && !client.shows("Pause"));
    client.picture("paused");
}

/// Alerts are off until the owner turns them on: the page does not let them wait for some.
#[test]
fn a_page_whose_alerts_are_off_says_so() {
    const OFF: &str =
        "Notifications are off: what the Bot finds shows here, and not on your desktop.";
    for (mode, off) in [
        (json!("off"), true),
        // What a later version may write asks nothing of the desktop.
        (json!("vibrate"), true),
        (Value::Null, true),
        (json!("notifications"), false),
        (json!("sound"), false),
        (json!("notifications-and-sound"), false),
    ] {
        for state in [told(), json!({})] {
            let mut client = waiting(WIDE);
            client.app().client_settings["notificationMode"] = mode.clone();
            client.app().open_bot();
            client.answer(STREAM, Ok(state));
            assert_eq!(client.has_named(OFF), off, "{mode}: {:?}", client.texts());
            assert_eq!(client.shows("Open settings"), off, "{mode}");
        }
    }
    for size in [WIDE, NARROW] {
        let mut client = waiting(size);
        client.app().client_settings["notificationMode"] = json!("off");
        client.app().open_bot();
        client.answer(STREAM, Ok(told()));
        stays_inside(&client, "notifications off");
        client.picture("notifications-off");
        client.answer(STREAM, Ok(json!({})));
        client.picture("notifications-off-nothing-yet");
        assert!(client.mentions("and on your desktop if notifications are on."));
        client.click("Open settings");
        assert_eq!(client.app().settings_page, Some(0));
        let target = client.app().settings_target.as_ref();
        assert!(target.is_some_and(|target| target.id == "thread-notifications"));
        client.steps(5);
        assert!(client.shows("Thread notifications"), "{:?}", client.texts());
        // Turned on, it is said no more.
        client.app().client_settings["notificationMode"] = json!("notifications");
        client.app().settings_page = None;
        client.steps(3);
        assert!(!client.has_named(OFF) && !client.shows("Open settings"));
    }
}

/// What a later version of the server says shows by its own words.
#[test]
fn what_is_not_known_shows_as_it_is_called() {
    let mut client = opened(
        WIDE,
        json!({
            "follows": [{"id": "f", "title": "Rain in Lyon", "state": "dozing", "say": "Dry",
                "watch": {"type": "weather", "city": "Lyon"}}],
            "notices": [{"id": "n", "seq": 1, "at": ago(5), "kind": "weather", "title": "Umbrella",
                "text": "It rains"}],
            "journal": [{"at": ago(5), "title": "Rain in Lyon", "outcome": "guessed", "detail": "x"}],
            "readThrough": 1,
        }),
    );
    for shown in ["Rain in Lyon", "dozing", "weather", "Umbrella", "It rains"] {
        assert!(client.shows(shown), "{shown}: {:?}", client.texts());
    }
    client.click_named("Actions for Rain in Lyon");
    for shown in ["Look now", "Stop following"] {
        assert!(client.shows(shown));
    }
    client.click("Edit\u{2026}");
    assert!(!client.shows("Save"), "nothing here can edit it");
    client.click("Stop following");
    assert_eq!(client.sent().len(), 1);
    client.click("Journal");
    assert!(client.shows("guessed: x"));
}

/// Whatever comes, the page shows what it can and says what it cannot.
#[test]
fn a_malformed_state_breaks_nothing() {
    let mut client = waiting(WIDE);
    client.app().open_bot();
    client.answer(STREAM, Ok(json!("no state")));
    assert!(
        client.shows("Could not read the Bot"),
        "{:?}",
        client.texts()
    );
    client.click("Try again");
    let again = Sent::Stream("bot.subscribe", STREAM.into(), json!({}));
    assert_eq!(client.sent(), [Sent::Stop(STREAM.into()), again]);
    let wrong = json!({"id": 7, "title": ["x"], "watch": "x", "state": {}, "say": 1, "seq": "x",
        "at": "soon", "kind": null, "text": 5, "url": 3, "outcome": false, "threadId": {}});
    let state = json!({"follows": [wrong, wrong, 3], "notices": [wrong, wrong, "x"],
        "journal": [wrong, wrong], "readThrough": {}});
    client.answer(STREAM, Ok(state));
    assert!(client.shows("Unknown"), "{:?}", client.texts());
    assert!(client.shows("On an unknown day"));
    assert!(
        !client.has_named("Actions for Unknown"),
        "nothing is asked of what has no id"
    );
    client.click("Journal");
    client.picture("malformed");
    // What was known stays when what comes next cannot be read, and the page says so.
    client.answer(STREAM, Ok(json!(null)));
    assert!(client.shows("The Bot") && client.mentions("What follows may be old."));
}

#[test]
fn a_stream_that_the_server_ends_is_said_and_tried_again() {
    let mut client = opened(WIDE, told());
    client.answer(STREAM, Err("The Bot's file could not be read"));
    assert!(client.mentions("What follows may be old. The Bot's file could not be read"));
    assert!(client.shows("Television"), "what is known stays");
    choose(&mut client, "Television", "Stop following");
    assert_eq!(client.sent(), [], "nothing is asked from an old state");
    client.press(eframe::egui::Key::Escape);
    client.click("Try again");
    let again = Sent::Stream("bot.subscribe", STREAM.into(), json!({}));
    assert_eq!(client.sent(), [again]);
    client.answer(STREAM, Ok(told()));
    assert!(!client.mentions("may be old"));
    // It never came, on a server that says that it has one.
    let mut client = waiting(WIDE);
    client.app().open_bot();
    client.answer(STREAM, Err(crate::protocol::UNKNOWN_REQUEST));
    assert!(
        client.shows("This version of the server cannot say."),
        "{:?}",
        client.texts()
    );
}

/// Draws the frames that the client asks for, until it asks for the state again or `seconds` went
/// by. Returns how long it took and how many frames.
fn asked_again_within(client: &mut Client, seconds: f64) -> Option<(f64, u32)> {
    let again = Sent::Stream("bot.subscribe", STREAM.into(), json!({}));
    let (mut spent, mut frames) = (0.0, 0);
    let mut wait = client.frame(0.0).as_secs_f64();
    while spent + wait <= seconds {
        // The clock goes on, however soon the next frame is asked for.
        let next = wait.max(1.0 / 240.0);
        spent += next;
        frames += 1;
        wait = client.frame(next).as_secs_f64();
        match &client.sent()[..] {
            [] => {}
            [sent] if *sent == again => return Some((spent, frames)),
            sent => panic!("{sent:?}"),
        }
    }
    None
}

/// Whatever ends the stream, the alerts do not stop without a word: the row says it, and the state
/// is asked for again, less and less often.
#[test]
fn a_bot_that_is_not_heard_is_asked_for_again() {
    for end in [Err("The Bot's file could not be read"), Ok(Value::Null)] {
        let mut client = waiting(WIDE);
        client.app().page = Some(Page::Workflows);
        client.answer(STREAM, Ok(told()));
        client.rest();
        for failure in 1..=11 {
            client.answer(STREAM, end.clone());
            assert!(client.shows("Not heard") && client.has_named("Bot, Not heard"));
            let most = f64::from(1 << failure.min(9)).min(300.0);
            let (spent, frames) = asked_again_within(&mut client, 400.0).expect("a new try");
            // Three frames go by as the answer comes.
            let expected = most / 2.0 - 0.1..=most + 0.1;
            assert!(expected.contains(&spent), "{failure}: {spent}");
            // Its eyes close the first time, in 0.2 s of 240 images a second.
            let closing = if failure == 1 { 48 } else { 0 };
            // Those that the window draws by itself, and the one of the try.
            let most = (spent / 30.0) as u32 + 3 + closing;
            assert!(frames <= most, "{failure}: {frames}");
            assert!(client.shows("Not heard"), "until the state comes");
        }
        client.answer(STREAM, Ok(told()));
        assert!(!client.shows("Not heard") && client.has_named("Bot"));
        assert_eq!(asked_again_within(&mut client, 600.0), None);
        // It was heard for a while: the next end is a first one.
        client.answer(STREAM, end.clone());
        let (spent, _) = asked_again_within(&mut client, 400.0).expect("a new try");
        assert!(spent <= 2.1, "{spent}");
        // One that says the state and ends each time is not.
        client.answer(STREAM, Ok(told()));
        client.answer(STREAM, end);
        let (spent, _) = asked_again_within(&mut client, 400.0).expect("a new try");
        assert!((1.9..=4.1).contains(&spent), "{spent}");
    }
}

/// A new connection asks at once, and once.
#[test]
fn a_new_connection_asks_for_a_bot_that_was_not_heard() {
    for end in [
        Err("The Bot's file could not be read"),
        Err(crate::protocol::UNKNOWN_REQUEST),
        Ok(Value::Null),
    ] {
        let mut client = opened(WIDE, told());
        for _ in 0..8 {
            client.answer(STREAM, end.clone());
        }
        client.sent();
        client.lose_connection();
        assert_eq!(asked_again_within(&mut client, 900.0), None, "it is away");
        // What is left there, the new connection opens too.
        let left = &client.app().streams;
        assert!(left.iter().all(|(key, ..)| key != STREAM));
        client.reconnect();
        let again = Sent::Stream("bot.subscribe", STREAM.into(), json!({}));
        assert_eq!(client.sent(), [again], "{end:?}");
        client.answer(STREAM, Ok(told()));
        assert!(!client.shows("Not heard") && !client.mentions("may be old"));
    }
}

/// A server that does not know the request would refuse it for ever.
#[test]
fn a_refusal_for_good_is_not_insisted_on() {
    let mut client = waiting(WIDE);
    // Where no cursor blinks.
    client.app().page = Some(Page::Workflows);
    client.answer(STREAM, Err(crate::protocol::UNKNOWN_REQUEST));
    client.rest();
    assert_eq!(asked_again_within(&mut client, 24.0 * 3600.0), None);
    assert!(client.shows("Not heard"));
    client.app().open_bot();
    client.steps(3);
    client.picture("not-heard");
    client.click("Try again");
    let again = Sent::Stream("bot.subscribe", STREAM.into(), json!({}));
    assert_eq!(client.sent(), [again]);
}

/// The pictures to look at, each in a wide and in a narrow window: Pluto has no light theme.
#[test]
fn the_page_in_pictures() {
    for size in [WIDE, NARROW] {
        let mut client = opened(size, told());
        client.picture("page");
        client.click("Journal");
        client.picture("journal");
        client.click("Follows");
        client.click_named("Actions for Tests of uwui, on main");
        client.picture("menu");
        client.press(eframe::egui::Key::Escape);
        client.lose_connection();
        client.picture("not-connected");
        let mut client = opened(size, json!({}));
        client.picture("nothing-yet");
    }
    let mut client = opened(Vec2::new(3840.0, 2160.0), told());
    client.picture("page");
}

/// Nothing of the page is cut by the window or drawn over its neighbour.
#[track_caller]
fn stays_inside(client: &Client, what: &str) {
    let window = client.harness.ctx.content_rect();
    for (text, at) in client.texts() {
        let inside = at.left() >= window.left() - 0.5 && at.right() <= window.right() + 0.5;
        assert!(inside, "{what}: {text:?} at {at:?}");
    }
}

#[test]
fn it_fits_every_width_with_long_and_right_to_left_titles() {
    let long = "A very long title that goes on and on, ".repeat(12);
    let word = "x".repeat(400);
    let arabic = "تنبيه: انخفض سعر التلفاز إلى أقل من ستمائة يورو في المتجر ".repeat(6);
    let mut state = told();
    for (place, title) in [&long, &word, &arabic].into_iter().enumerate() {
        for list in ["follows", "notices", "journal"] {
            state[list][place]["title"] = json!(title);
        }
        state["follows"][place]["say"] = json!(title.chars().take(200).collect::<String>());
        state["notices"][place]["text"] = json!(title);
        state["journal"][place]["detail"] = json!(title);
    }
    for (width, height) in [
        (360.0, 640.0),
        (767.0, 700.0),
        (768.0, 700.0),
        (1100.0, 700.0),
        (3840.0, 2160.0),
    ] {
        let mut client = opened(Vec2::new(width, height), state.clone());
        stays_inside(&client, &format!("{width}"));
        client.picture("long");
        client.click("Journal");
        stays_inside(&client, &format!("the journal at {width}"));
        client.picture("long-journal");
        client.app().open_bot_form(None);
        client.steps(3);
        stays_inside(&client, &format!("the form at {width}"));
    }
}

#[test]
fn what_it_said_stands_under_the_day_it_was_said() {
    // Noon, for no time zone to move the days.
    let noon = |day: u32| {
        let at = Local.with_ymd_and_hms(2026, 12, day, 12, 0, 0).single();
        at.expect("a time").to_utc()
    };
    let now = noon(27);
    let times = [
        None,
        Some(noon(5)),
        Some(noon(26)),
        Some(noon(27)),
        Some(now),
    ];
    let lines = by_day(times.into_iter())
        .into_iter()
        .map(|line| match line {
            Line::Day(day) => day_name(day, now),
            Line::One(place) => place.to_string(),
        });
    let expected = [
        "On an unknown day",
        "0",
        "Saturday 5 December",
        "1",
        "Yesterday",
        "2",
        "Today",
        "3",
        "4",
    ];
    assert_eq!(lines.collect::<Vec<_>>(), expected);
    let before = NaiveDate::from_ymd_opt(2025, 12, 27);
    assert_eq!(day_name(before, now), "Saturday 27 December 2025");
}
