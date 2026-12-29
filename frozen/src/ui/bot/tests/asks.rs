//! What the Bot asks the owner's yes for: all of it is on the page, no press meant for something
//! else answers it, and each answer goes once.

use eframe::egui::Vec2;
use serde_json::{Value, json};

use super::{NARROW, STREAM, WIDE, ago, asked, opened, stays_inside, told, usable};
use crate::ui::settings_parts::testing::Client;

const YES: &str = "Yes, Write to a thread: Fix the build";
const NO: &str = "No, Write to a thread: Fix the build";
const WHY: &str = "This project is not entrusted to the Bot.";

fn ask(id: &str, act: Value) -> Value {
    json!({"id": id, "at": ago(2), "act": act, "why": WHY})
}

fn write(text: &str) -> Value {
    json!({"type": "write", "threadId": "t1", "threadTitle": "Fix the build", "projectId": "p",
        "projectTitle": "uwui", "text": text})
}

fn with(asks: Value) -> Value {
    let mut state = told();
    state["asks"] = asks;
    state["notices"]
        .as_array_mut()
        .expect("a list")
        .push(json!({"id": "n5", "seq": 5,
        "at": ago(2), "kind": "asks", "askId": "a1", "title": "Fix the build",
        "text": "The Bot asks to write \u{201c}Run the tests again\u{201d}", "bad": false}));
    state["readThrough"] = json!(5);
    state
}

/// The page once what it asks was there long enough to be read.
fn read(size: Vec2, state: Value) -> Client {
    let mut client = opened(size, state);
    client.read();
    client
}

#[test]
fn what_it_asks_is_shown_whole_and_answered_once() {
    let text = "Run the tests again,\nthen tell me what fails.";
    let mut client = read(WIDE, with(json!([ask("a1", write(text))])));
    for shown in [
        "Waits for your yes",
        "Write to a thread",
        WHY,
        "uwui",
        text,
        "1 to answer",
    ] {
        assert!(client.shows(shown), "{shown}: {:?}", client.texts());
    }
    assert!(!client.mentions("The Bot asks to write"), "it is told once");
    client.picture("asks");
    client.click_named(YES);
    let (key, input) = asked(&mut client, "bot.answer");
    assert_eq!(input, json!({"id": "a1", "yes": true}));
    assert!(client.mentions("Being done"));
    assert!(
        !usable(&client, YES) && !usable(&client, NO),
        "once is enough"
    );
    client.answer(&key, Err("This thread is archived."));
    let toast = client.app().toasts.newest().expect("a notice");
    assert_eq!(toast.title, "The Bot could not do it");
    assert_eq!(
        toast.description.as_deref(),
        Some("This thread is archived.")
    );
    client.read();
    client.click_named(NO);
    let (key, input) = asked(&mut client, "bot.answer");
    assert_eq!(input, json!({"id": "a1", "yes": false}));
    client.answer(&key, Ok(Value::Null));
    client.answer(STREAM, Ok(with(json!([]))));
    assert!(!client.shows("Waits for your yes"));
    assert!(
        client.mentions("The Bot asks to write"),
        "what it said stays"
    );
}

/// The second click of a double click would else agree to what took the place of the first.
#[test]
fn what_just_came_takes_no_press() {
    let mut client = opened(WIDE, with(json!([ask("a1", write("One"))])));
    assert!(!usable(&client, YES));
    client.click_named(YES);
    assert_eq!(client.sent(), []);
    client.read();
    assert!(usable(&client, YES));
    // Another one moves it.
    let other = json!({"type": "note", "text": "Likes tea"});
    client.answer(
        STREAM,
        Ok(with(json!([ask("a1", write("One")), ask("a2", other)]))),
    );
    client.click_named(YES);
    assert_eq!(client.sent(), []);
    client.read();
    client.click_named("Yes, Write in its notebook: Likes tea");
    let (_, input) = asked(&mut client, "bot.answer");
    assert_eq!(input, json!({"id": "a2", "yes": true}));
}

#[test]
fn a_pause_takes_a_no_and_no_yes() {
    let mut state = with(json!([ask("a1", write("One"))]));
    state["paused"] = json!(true);
    let mut client = read(WIDE, state);
    assert!(client.mentions("resume it to say yes"));
    assert!(!usable(&client, YES));
    client.click_named(NO);
    let (_, input) = asked(&mut client, "bot.answer");
    assert_eq!(input, json!({"id": "a1", "yes": false}));
}

#[test]
fn nothing_is_answered_while_the_bot_is_not_heard_or_does_it() {
    let mut client = read(WIDE, with(json!([ask("a1", write("One"))])));
    client.lose_connection();
    client.sent();
    client.read();
    assert!(!usable(&client, YES) && !usable(&client, NO));
    assert!(client.mentions("not heard now"));
    let mut doing = ask("a1", write("One"));
    doing["doing"] = json!(true);
    let client = read(WIDE, with(json!([doing])));
    assert!(!usable(&client, YES) && !usable(&client, NO));
    assert!(client.mentions("Being done"));
}

/// A later server may ask for what this version cannot show.
#[test]
fn what_cannot_be_shown_whole_can_only_be_refused() {
    let mut act = write("One");
    act["attachments"] = json!(["secret.txt"]);
    let mut client = read(WIDE, with(json!([ask("a1", act)])));
    assert!(client.mentions("cannot show all of this"));
    assert!(!usable(&client, YES));
    client.click_named(NO);
    asked(&mut client, "bot.answer");
}

#[test]
fn the_thread_that_it_is_about_opens() {
    let mut client = read(WIDE, with(json!([ask("a1", write("One"))])));
    client.click_named("Open the thread, Write to a thread: Fix the build");
    assert_eq!(client.app().page, None);
}

#[test]
fn a_bot_that_only_asks_has_a_page_that_says_it() {
    let state = json!({"paused": false, "follows": [], "notices": [], "journal": [],
        "readThrough": 0, "asks": [ask("a1", write("One"))]});
    let client = read(WIDE, state);
    assert!(client.shows("Waits for your yes") && client.has_named(YES));
}

/// The longest text that the server takes, a word without a space, and Arabic.
#[test]
fn it_fits_every_width() {
    let long = "A line that is read. ".repeat(190);
    let word = "x".repeat(600);
    let arabic = "تنبيه: انخفض سعر التلفاز إلى أقل من ستمائة يورو في المتجر ".repeat(6);
    let start = json!({"type": "start", "projectId": "p", "projectTitle": word, "title": arabic,
        "text": arabic, "modelSelection": {"instanceId": "claude", "model": "opus"},
        "runtimeMode": "auto-accept-edits"});
    let url = format!("https://a.example/?q={word}");
    let follow = json!({"type": "follow", "watch": {"type": "page", "url": url,
        "when": {"type": "changes"}, "everyMinutes": 60}});
    for (act, name) in [(write(&long), "long"), (start, "start"), (follow, "follow")] {
        for size in [WIDE, NARROW, Vec2::new(768.0, 700.0)] {
            let mut client = read(size, with(json!([ask("a1", act.clone())])));
            stays_inside(&client, name);
            client.picture(&format!("asks-{name}"));
        }
    }
}

/// The second click of a double click would else agree again to what came back, its new reason unread.
#[test]
fn what_comes_back_waits_to_be_read_again() {
    let back = |why: &str| {
        let mut back = ask("a1", write("Deploy"));
        back["why"] = json!(why);
        with(json!([back]))
    };
    let mut client = read(WIDE, back(WHY));
    client.click_named(YES);
    let (key, _) = asked(&mut client, "bot.answer");
    client.answer(STREAM, Ok(back("It is not known whether it was done.")));
    client.answer(&key, Err("The message was not sent."));
    client.click_named(YES);
    assert_eq!(client.sent(), []);
    client.read();
    client.click_named(YES);
    asked(&mut client, "bot.answer");
    client.lose_connection();
    client.sent();
    let toast = client.app().toasts.newest().expect("a notice");
    assert_eq!(toast.title, "It may not have been done");
    client.reconnect();
    client.sent();
    client.answer(STREAM, Ok(back(WHY)));
    assert!(!usable(&client, YES));
}

#[test]
fn a_run_of_blanks_does_not_hide_the_start() {
    let gap = "\t".repeat(3_000);
    let text = format!("Remove the folder first.{gap}Then run the tests.");
    let client = read(WIDE, with(json!([ask("a1", write(&text))])));
    assert!(client.shows("Remove the folder first.[3000 blanks]Then run the tests."));
}
