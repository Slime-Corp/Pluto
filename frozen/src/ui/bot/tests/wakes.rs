//! The model that the Bot may wake: none until the owner chooses one, who pays said beside it, the
//! limit, and what the journal says of each reading.

use pluto_core::bot::wakes::READERS;
use serde_json::{Value, json};

use super::{NARROW, WIDE, asked, opened, stays_inside, told, usable};
use crate::ui::settings_parts::testing::{Client, Sent};

const SETTINGS: &str = "Bot settings";
const PLAN: &str = "Your Claude Max plan. Each reading uses the same allowance as your own work.";

pub(super) fn with(settings: Value) -> Value {
    let mut state = told();
    state["settings"] = settings;
    state
}

pub(super) fn chosen(limit: u64) -> Value {
    json!({"instanceId": "claude", "model": "haiku", "limit": limit})
}

pub(super) fn readers() -> Value {
    json!({"readers": [
        {"instanceId": "claude", "name": "Claude", "pays": PLAN,
            "terms": "Anthropic sets a plan's limits for ordinary, individual use.",
            "models": [{"model": "haiku", "name": "Haiku 5.5"},
                {"model": "sonnet", "name": "Sonnet 5.6"}]},
        {"instanceId": "codex", "name": "Codex", "pays": "Your ChatGPT plan.",
            "terms": "OpenAI calls an API key the right default.",
            "refusal": "Codex is not signed in.", "models": []},
    ]})
}

/// The settings open, before the server said which models there are; and the key of its answer.
fn asking(size: eframe::egui::Vec2, state: Value) -> (Client, String) {
    let mut client = opened(size, state);
    client.click_named(SETTINGS);
    let (key, _) = asked(&mut client, READERS);
    (client, key)
}

pub(super) fn settings(size: eframe::egui::Vec2, state: Value, readers: Value) -> Client {
    let (mut client, key) = asking(size, state);
    client.answer(&key, Ok(readers));
    client
}

#[test]
fn no_model_is_chosen_for_the_owner() {
    let mut client = settings(WIDE, with(json!({})), readers());
    assert!(client.mentions("without a model, and never writes to you first."));
    client.click_named("A model");
    assert!(client.mentions("Choose a model"));
    assert!(!usable(&client, "Save"), "none is chosen yet");
    client.click_named("Model");
    client.steps(3);
    client.click("Haiku 5.5");
    client.steps(3);
    assert!(client.shows(PLAN));
    assert!(client.mentions("ordinary, individual use"));
    client.click("Save");
    let (key, input) = asked(&mut client, "bot.changeSettings");
    assert_eq!(input, json!({"wakes": chosen(20)}));
    client.answer(&key, Err("Claude is not signed in."));
    assert!(client.shows("Claude is not signed in."));
}

#[test]
fn the_limit_is_changed_alone_and_the_model_taken_back() {
    let mut state = with(json!({"wakes": chosen(7)}));
    state["woken"] = json!({"count": 3, "costUsd": 0.0123});
    let mut client = settings(WIDE, state.clone(), readers());
    assert!(client.shows("3 of 7 wakes in the last 24 hours, about $0.012."));
    client.click("Save");
    assert!(client.sent().is_empty(), "nothing changed");

    let mut client = settings(WIDE, state.clone(), readers());
    client.click_named("5");
    client.click("Save");
    let (_, input) = asked(&mut client, "bot.changeSettings");
    assert_eq!(input, json!({"wakes": chosen(5)}));

    let mut client = settings(WIDE, state, readers());
    client.click_named("No model");
    client.click("Save");
    let (_, input) = asked(&mut client, "bot.changeSettings");
    assert_eq!(input, json!({"wakes": null}));
}

#[test]
fn a_model_that_is_gone_is_said_and_not_replaced() {
    let gone = json!({"instanceId": "old", "model": "gone", "limit": 20});
    let client = settings(WIDE, with(json!({ "wakes": gone })), readers());
    assert!(client.mentions("This model is no longer there. Nothing is asked of another one."));
}

#[test]
fn the_models_that_do_not_come_leave_the_rest() {
    let on = with(json!({"wakes": chosen(20)}));
    let (mut client, key) = asking(WIDE, on.clone());
    client.answer(&key, Err("Too busy."));
    assert!(client.mentions("The models could not be listed: Too busy."));

    // The server of before knows no model: nothing is said of them.
    let (mut client, key) = asking(WIDE, with(json!({})));
    client.answer(&key, Err(crate::protocol::UNKNOWN_REQUEST));
    assert!(client.shows("Quiet hours") && !client.mentions("The model that it may wake"));

    let (mut client, _) = asking(WIDE, on);
    client.lose_connection();
    client.steps(3);
    assert!(client.mentions("The connection dropped before they came."));
}

#[test]
fn the_journal_says_what_each_reading_came_to() {
    let mut state = with(json!({"wakes": chosen(20)}));
    state["journal"][0]["read"] = json!({"model": "haiku", "called": true, "milliseconds": 1900,
        "inputTokens": 866, "outputTokens": 23, "costUsd": 0.001_962});
    state["journal"][1]["read"] = json!({"model": "haiku", "called": false,
        "failed": "the limit of 20 wakes in 24 hours is reached"});
    let mut client = opened(WIDE, state);
    client.click_named("Journal");
    assert!(client.shows("Read by haiku, 889 tokens, $0.0020"));
    assert!(client.shows("Not read by haiku: the limit of 20 wakes in 24 hours is reached"));
    client.picture("journal-read");
}

#[test]
fn the_dialog_stays_in_the_window() {
    let mut state = with(json!({"wakes": chosen(20)}));
    state["woken"] = json!({"count": 3, "costUsd": 0.0123});
    for (name, size) in [("wakes-wide", WIDE), ("wakes-narrow", NARROW)] {
        let mut client = settings(size, state.clone(), readers());
        stays_inside(&client, SETTINGS);
        client.picture(name);
        client.click_named("Model");
        client.steps(3);
        assert!(client.mentions("Sonnet 5.6"), "the picker is open");
        client.picture(&format!("{name}-picker"));
    }
    // What the test asked is what the page asked, and nothing else.
    let mut client = settings(WIDE, state, readers());
    let requests = client.sent().into_iter();
    assert_eq!(
        requests
            .filter(|one| matches!(one, Sent::Request(..)))
            .count(),
        0
    );
}
