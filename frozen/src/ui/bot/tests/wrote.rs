//! What the Bot wrote when nobody asked: under it, where it comes from; on the page, what leads to
//! it; and when it may, which the settings say.

use eframe::egui::Vec2;
use serde_json::{Value, json};

use super::conversation::{MODEL, talking};
use super::wakes::{chosen, settings, with};
use super::{NARROW, STREAM, WIDE, ago, asked, opened, stays_inside, told, usable};
use crate::app::Page;
use crate::protocol::{Event, Route};
use crate::ui::settings_parts::testing::Client;

const NEWS: &str = "The chair is back in stock.";
const IDEA: &str = "Shall I write the tests of the login?";
const WHY: &str = "The Bot wrote this by itself \u{b7} Why";
const WHY_IDEA: &str = "An idea of the Bot's own \u{b7} Why";
const FEWER: &str = "Fewer like this";

fn state(fewer: bool) -> Value {
    let reading = json!({"model": "claude-haiku-5-5", "called": true, "inputTokens": 5000,
        "outputTokens": 90, "costUsd": 0.031});
    let memory = "Your memory and its notebook";
    let mut state = told();
    state["talks"] = json!(true);
    state["wrote"] = json!([
        {"id": "w1", "at": ago(50), "woke": ["Shop: 120 euros"], "read": [memory],
            "reading": reading, "outside": true},
        {"id": "w2", "at": ago(20), "woke": ["Its own look at your threads, at 15:00"],
            "read": [memory, "The thread \u{201c}Fix the build\u{201d}"], "reading": reading,
            "idea": true, "threadId": "t1"},
    ]);
    if fewer {
        state["wrote"][1]["fewer"] = json!(true);
    }
    let notices = state["notices"].as_array_mut().expect("a list");
    notices.push(json!({"id": "n5", "seq": 5, "at": ago(20), "kind": "idea",
        "title": "An idea of its own", "text": IDEA, "bad": false, "threadId": "t1",
        "messageId": "w2"}));
    state["readThrough"] = json!(5);
    state["journal"].as_array_mut().expect("a list").extend([
        json!({"at": ago(20), "title": "An idea of its own", "outcome": "wrote",
            "detail": IDEA, "read": reading}),
        json!({"at": ago(21), "title": "Shop", "outcome": "silent",
            "detail": "It found nothing worth a message", "read": reading}),
    ]);
    state
}

/// The conversation: a question, its answer, then the two messages of no turn.
fn conversation(size: Vec2, state: Value) -> Client {
    let said = [
        ("u", Some("r"), "Watch the chair"),
        ("a", Some("r"), "I watch it."),
        ("w1", None, NEWS),
        ("w2", None, IDEA),
    ];
    conversation_of(size, state, &said)
}

/// A conversation of these messages: the id of each, its turn, its text.
fn conversation_of(size: Vec2, state: Value, said: &[(&str, Option<&str>, &str)]) -> Client {
    let mut client = talking();
    client.harness.set_size(size);
    client.answer(STREAM, Ok(state));
    let item = |(place, &(id, run, text)): (usize, &(&str, Option<&str>, &str))| {
        let kind = if id == "u" {
            "user_message"
        } else {
            "assistant_message"
        };
        let at = ago(60 - place as i64 * 10);
        let item = json!({"id": id, "messageId": id, "threadId": "bot", "type": kind,
            "ordinal": place + 1, "status": "completed", "text": text, "runId": run,
            "inputIntent": "turn_start", "startedAt": at, "updatedAt": at});
        json!({"position": place, "visibility": "local", "sourceThreadId": "bot",
            "sourceItemId": id, "item": item})
    };
    let projection = json!({"thread": {"id": "bot"},
        "runs": [{"id": "r", "threadId": "bot", "ordinal": 1, "status": "completed",
            "startedAt": ago(60)}],
        "visibleTurnItems": said.iter().enumerate().map(item).collect::<Vec<_>>()});
    client.receive(Event::Data(
        Route::Thread("bot".into()),
        json!({"kind": "snapshot", "snapshotSequence": 1, "projection": projection}),
    ));
    client.steps(5);
    client.sent();
    client
}

#[test]
fn a_message_of_its_own_says_what_woke_it_what_it_read_and_what_it_cost() {
    let mut client = conversation(WIDE, state(false));
    assert!(
        client.shows(NEWS) && client.shows(IDEA),
        "{:?}",
        client.texts()
    );
    assert!(client.has_named(WHY) && client.has_named(WHY_IDEA));
    assert!(!client.shows("Woken by"), "closed at first");
    let when = |minutes| {
        let at = chrono::Utc::now() - chrono::Duration::minutes(minutes);
        crate::ui::widgets::hour_minute(at.with_timezone(&chrono::Local))
    };
    let hour = [when(20), when(21)];
    assert!(hour.iter().any(|hour| client.mentions(hour)), "{hour:?}");
    client.picture("wrote");
    client.click_named(WHY);
    client.steps(3);
    for shown in [
        "Woken by",
        "Shop: 120 euros",
        "Read",
        "Your memory and its notebook",
        "Cost",
        "$0.031, 5.09K tokens of claude-haiku-5-5",
        "Careful",
    ] {
        assert!(client.shows(shown), "{shown}: {:?}", client.texts());
    }
    client.picture("wrote-why");
    client.click_named(WHY);
    client.steps(3);
    assert!(!client.shows("Woken by"));
}

#[test]
fn it_opens_under_the_name_of_the_bot_and_not_of_the_model_that_answers_there() {
    let named = |said: &[(&str, Option<&str>, &str)], name: &str| {
        let client = conversation_of(WIDE, state(false), said);
        let texts = client.texts();
        texts.iter().filter(|(text, _)| text == name).count()
    };
    let asked = ("u", Some("r"), "Watch the chair");
    let answer = ("a", Some("r"), "I watch it.");
    let answers = [asked, answer];
    let (bot, by_model) = (named(&answers, "Bot"), named(&answers, MODEL));
    // The composer names it too.
    assert_eq!(by_model, 2);
    // Each has its own: no question separates them from what comes before.
    let both = [asked, answer, ("w1", None, NEWS), ("w2", None, IDEA)];
    assert_eq!(named(&both, "Bot"), bot + 2);
    // So has one whose why is not known: not yet, or no more.
    let unknown = [asked, answer, ("w0", None, NEWS)];
    assert_eq!(named(&unknown, "Bot"), bot + 1);
    // The rest of an answer that it came in the middle of is of the model again: what was before
    // is folded with the turn's work.
    let rest = ("b", Some("r"), "And the table.");
    let between = [asked, answer, ("w1", None, NEWS), rest];
    assert_eq!(
        (named(&between, "Bot"), named(&between, MODEL)),
        (bot + 1, by_model)
    );
}

#[test]
fn an_answer_says_nothing_of_the_kind() {
    let mut state = state(false);
    state["wrote"] = json!([]);
    let client = conversation(WIDE, state);
    assert!(client.shows("I watch it.") && client.shows(NEWS));
    assert!(!client.has_named(WHY) && !client.has_named(WHY_IDEA));
}

#[test]
fn an_idea_leads_to_its_thread_and_can_be_wanted_less() {
    let mut client = conversation(WIDE, state(false));
    client.click_named(FEWER);
    let (key, input) = asked(&mut client, "bot.fewer");
    assert_eq!(input, json!({"id": "w2"}));
    assert!(!usable(&client, FEWER), "once is enough");
    client.answer(&key, Err("The Bot does not know this idea any more."));
    assert!(
        client
            .toasts()
            .contains(&"Could not tell the Bot".to_owned())
    );
    assert!(usable(&client, FEWER));
    client.answer(STREAM, Ok(state(true)));
    assert!(!client.has_named(FEWER));
    assert!(client.shows("Noted: fewer ideas like this"));
    client.click_named("Open the thread");
    assert_eq!(client.app().selected.as_deref(), Some("t1"));
}

#[test]
fn the_page_leads_to_what_it_wrote() {
    let mut client = opened(WIDE, state(false));
    client.sent();
    assert!(client.shows("Its own idea") && client.shows(IDEA));
    client.picture("idea");
    client.click_named("Read its message, An idea of its own");
    asked(&mut client, "bot.openConversation");
    client.click_named("Journal");
    client.steps(3);
    let cost = "$0.031, 5.09K tokens of claude-haiku-5-5";
    for shown in [
        &format!("Wrote to you: {IDEA}"),
        "Said nothing: It found nothing worth a message",
        cost,
    ] {
        assert!(client.shows(shown), "{shown}: {:?}", client.texts());
    }
}

/// The idea is in the conversation, and not in the thread that it is about.
#[test]
fn an_idea_is_read_where_it_is_written() {
    let mut new = state(false);
    new["readThrough"] = json!(4);
    let mut client = talking();
    client.app().open_thread_route("t1".into());
    client.steps(3);
    client.sent();
    client.answer(STREAM, Ok(new.clone()));
    assert_eq!(client.sent(), [], "its thread does not show it");
    client.app().open_thread_route("bot".into());
    client.steps(3);
    let (_, input) = asked(&mut client, "bot.markRead");
    assert_eq!(input, json!({"id": "n5"}));
    assert_eq!(client.app().page, None::<Page>);
}

#[test]
fn it_fits_every_width() {
    let word = "x".repeat(400);
    let mut long = state(false);
    long["wrote"][0]["woke"] = json!([word, "تنبيه: انخفض سعر التلفاز ".repeat(12)]);
    for (name, size) in [("wrote-wide", WIDE), ("wrote-narrow", NARROW)] {
        let mut client = conversation(size, long.clone());
        client.click_named(WHY);
        client.steps(3);
        assert!(client.mentions("xxx"), "{name}: {:?}", client.texts());
        stays_inside(&client, name);
        client.picture(name);
    }
    let client = opened(NARROW, state(false));
    stays_inside(&client, "idea-narrow");
}

/// The readers, of which the first can be the Bot's agent.
fn may_act() -> Value {
    let mut readers = super::wakes::readers();
    readers["readers"][0]["acts"] = json!(true);
    readers["readers"]
        .as_array_mut()
        .expect("a list")
        .push(json!({"instanceId": "key",
        "name": "A key", "pays": "The key.", "terms": "",
        "models": [{"model": "small", "name": "Small 1"}]}));
    readers
}

fn at(level: &str) -> Value {
    let mut wakes = chosen(20);
    wakes["initiative"] = json!(level);
    wakes
}

#[test]
fn the_owner_chooses_when_it_writes_first() {
    // The first level is offered with the first model, under the owner's eyes.
    let mut client = settings(WIDE, with(json!({})), may_act());
    assert!(
        !client.shows("When it writes first"),
        "no model, no message"
    );
    client.click_named("A model");
    client.click_named("Model");
    client.steps(3);
    client.click("Haiku 5.5");
    client.steps(3);
    assert!(client.shows("When it writes first"));
    assert!(client.mentions("and nothing else."));
    assert!(client.mentions("Its provider then gets your memory"));
    client.click("Save");
    let (_, input) = asked(&mut client, "bot.changeSettings");
    assert_eq!(input, json!({"wakes": at("asked")}));

    // One who had it sum up only is not moved to another level without a word.
    let mut client = settings(WIDE, with(json!({"wakes": chosen(20)})), may_act());
    assert!(client.mentions("It writes to you only in answer."));
    client.click("Save");
    assert!(client.sent().is_empty(), "nothing changed");
    let mut client = settings(WIDE, with(json!({"wakes": chosen(20)})), may_act());
    client.click_named("Free");
    assert!(client.mentions("It gains no other right."));
    client.picture("levels");
    client.click("Save");
    let (_, input) = asked(&mut client, "bot.changeSettings");
    assert_eq!(input, json!({"wakes": at("free")}));
}

#[test]
fn a_model_that_only_reads_never_writes_first() {
    let mut client = settings(WIDE, with(json!({"wakes": at("suggests")})), may_act());
    client.click_named("Model");
    client.steps(3);
    client.click_named("A key");
    client.steps(3);
    client.click("Small 1");
    client.steps(3);
    assert!(client.mentions("This model can only sum up what changed."));
    client.click("Save");
    let (_, input) = asked(&mut client, "bot.changeSettings");
    let only = json!({"instanceId": "key", "model": "small", "limit": 20});
    assert_eq!(input, json!({ "wakes": only }));
}
