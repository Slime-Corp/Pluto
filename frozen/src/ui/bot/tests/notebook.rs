//! The notebook: what the owner reads and corrects, and what stays of it when the Bot wrote in it
//! meanwhile.

use eframe::egui::{Key, Vec2};
use serde_json::{Value, json};

use super::{NARROW, WIDE, asked, opened, stays_inside, told, usable};
use crate::ui::settings_parts::testing::Client;

const NOTEBOOK: &str = "Bot notebook";
const STALE: &str = "The notebook has changed since you opened it.";

fn book(text: &str) -> Value {
    json!({"text": text, "version": format!("of {text}"), "path": "/srv/bot/notebook.md"})
}

fn asking(size: Vec2) -> (Client, String) {
    let mut state = told();
    state["asks"] = json!([]);
    let mut client = opened(size, state);
    client.click_named(NOTEBOOK);
    let (key, input) = asked(&mut client, "bot.notebook");
    assert_eq!(input, json!({}));
    (client, key)
}

fn reading(size: Vec2, text: &str) -> Client {
    let (mut client, key) = asking(size);
    client.answer(&key, Ok(book(text)));
    client.steps(3);
    client
}

#[test]
fn it_is_read_then_corrected() {
    let mut client = reading(WIDE, "Likes tea.");
    assert!(client.shows("Likes tea.") && client.mentions("/srv/bot/notebook.md"));
    assert!(client.shows("10 of 8,000 characters"));
    client.click_named("What it holds");
    client.type_text("Never writes at night. ");
    client.click("Save");
    let (key, input) = asked(&mut client, "bot.writeNotebook");
    assert_eq!(input["version"], "of Likes tea.");
    let sent = input["text"].as_str().expect("a text").to_owned();
    assert!(sent.contains("Never writes at night.") && sent.contains("Likes tea."));
    client.answer(&key, Ok(book(&sent)));
    assert!(!client.shows(NOTEBOOK));
}

#[test]
fn nothing_is_sent_when_nothing_changed() {
    let mut client = reading(WIDE, "Likes tea.");
    client.click("Save");
    assert_eq!(client.sent(), []);
    assert!(!client.shows(NOTEBOOK));
}

/// Neither text is lost: what was typed stays, with what the notebook holds now under it.
#[test]
fn a_correction_of_a_text_that_changed_is_kept() {
    let mut client = reading(WIDE, "Likes tea.");
    client.click_named("What it holds");
    client.type_text("Mine. ");
    client.click("Save");
    let (key, sent) = asked(&mut client, "bot.writeNotebook");
    client.answer(&key, Err(STALE));
    let (key, _) = asked(&mut client, "bot.notebook");
    client.answer(&key, Ok(book("Likes tea. Has a cat.")));
    client.steps(3);
    assert!(client.mentions("The notebook changed since you opened it."));
    assert!(client.shows("Likes tea. Has a cat.") && client.mentions("Mine."));
    client.picture("notebook-changed");
    client.click("Save");
    let (_, again) = asked(&mut client, "bot.writeNotebook");
    assert_eq!(again["text"], sent["text"]);
    assert_eq!(again["version"], "of Likes tea. Has a cat.");
}

#[test]
fn a_refusal_that_changed_nothing_says_why() {
    let mut client = reading(WIDE, "Likes tea.");
    client.click_named("What it holds");
    client.type_text("Mine. ");
    client.click("Save");
    let (key, _) = asked(&mut client, "bot.writeNotebook");
    client.answer(
        &key,
        Err("The notebook could not be saved. Is the disk full?"),
    );
    let (key, _) = asked(&mut client, "bot.notebook");
    client.answer(&key, Ok(book("Likes tea.")));
    client.steps(3);
    assert!(client.mentions("Is the disk full?") && client.mentions("Mine."));
    assert!(!client.shows("What it holds now") && usable(&client, "Save"));
}

/// The answer was lost, not the text: nothing says then that it changed.
#[test]
fn a_correction_that_was_saved_as_the_connection_dropped_is_no_change() {
    let mut client = reading(WIDE, "Likes tea.");
    client.click_named("What it holds");
    client.type_text("Mine. ");
    client.click("Save");
    let (_, sent) = asked(&mut client, "bot.writeNotebook");
    client.lose_connection();
    client.sent();
    assert!(client.mentions("Mine.") && !usable(&client, "Save"));
    client.reconnect();
    client.sent();
    let mut state = told();
    state["asks"] = json!([]);
    client.answer(super::STREAM, Ok(state));
    client.click("Save");
    let (key, again) = asked(&mut client, "bot.writeNotebook");
    assert_eq!(again, sent, "the server takes the same text twice");
    client.answer(&key, Ok(Value::Null));
    assert!(!client.shows(NOTEBOOK));
}

#[test]
fn one_that_cannot_be_read_is_asked_for_again() {
    let (mut client, key) = asking(WIDE);
    client.answer(
        &key,
        Err("The Bot's notebook cannot be read. Check its rights."),
    );
    assert!(client.mentions("Check its rights."));
    client.click("Try again");
    let (key, _) = asked(&mut client, "bot.notebook");
    client.answer(&key, Ok(book("")));
    client.steps(3);
    assert!(client.mentions("Nothing yet."));
}

#[test]
fn too_much_is_said_before_the_server_refuses_it() {
    let client = reading(WIDE, &"a".repeat(8_001));
    assert!(client.shows("8,001 of 8,000 characters"));
    assert!(!usable(&client, "Save"));
}

#[test]
fn a_server_without_one_offers_none() {
    assert!(!opened(WIDE, told()).has_named(NOTEBOOK));
}

#[test]
fn it_fits_every_width() {
    for size in [WIDE, NARROW] {
        let mut client = reading(
            size,
            &"The owner likes tea, and their cat too.\n".repeat(60),
        );
        stays_inside(&client, NOTEBOOK);
        client.picture("notebook");
    }
}

/// What the owner typed goes only when they say so.
#[test]
fn what_was_typed_is_not_left_without_a_word() {
    let typed = || {
        let mut client = reading(WIDE, "Likes tea.");
        client.click_named("What it holds");
        client.type_text("Mine. ");
        client
    };
    let mut client = typed();
    for _ in 0..2 {
        client.press(Key::Escape);
        client.steps(3);
        assert!(client.mentions("Mine.") && client.mentions("What you typed is not saved."));
    }
    client.read();
    client.click("Discard");
    assert!(!client.shows(NOTEBOOK));
    let mut client = typed();
    client.click("Cancel");
    // The second of a double click.
    client.click("Discard");
    assert!(client.mentions("Mine."));
    client.click("Save");
    let (_, input) = asked(&mut client, "bot.writeNotebook");
    assert!(input["text"].as_str().expect("a text").contains("Mine."));
    // Nothing was typed: nothing to ask.
    let mut client = reading(WIDE, "Likes tea.");
    client.press(Key::Escape);
    client.steps(3);
    assert!(!client.shows(NOTEBOOK));
}

/// Its server comes back an older one for a while, or its settings have no Bot.
#[test]
fn what_was_typed_outlives_a_server_without_a_bot() {
    let mut client = reading(WIDE, "Likes tea.");
    client.click_named("What it holds");
    client.type_text("Mine. ");
    for has in [false, true] {
        client.app().state.config["environment"]["capabilities"]["bot"] = json!(has);
        client.steps(3);
    }
    assert!(client.mentions("Mine."));
}
