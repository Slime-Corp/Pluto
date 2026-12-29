//! The settings: what is chosen, what is sent, and what stays when the server refuses it. What the
//! quiet hours keep is said on the page.

use pluto_core::bot::settings::Quiet;
use pluto_core::bot::wakes::READERS;
use serde_json::{Value, json};

use super::{NARROW, STREAM, WIDE, ago, asked, opened, stays_inside, told};
use crate::ui::chat::read_time_zone;
use crate::ui::settings_parts::testing::Client;

const SETTINGS: &str = "Bot settings";

fn with(settings: Value) -> Value {
    let mut state = told();
    state["settings"] = settings;
    state
}

fn hours(place: usize) -> Value {
    let zone = read_time_zone().unwrap_or_else(|| "UTC".into());
    let (from, to) = Quiet::OFFERED[place];
    json!({"from": from, "to": to, "timeZone": zone})
}

fn settings(size: eframe::egui::Vec2, state: Value) -> Client {
    let mut client = opened(size, state);
    open(&mut client);
    client
}

/// Opens the settings; the models that they ask for are in `wakes`.
fn open(client: &mut Client) {
    client.click_named(SETTINGS);
    asked(client, READERS);
}

#[test]
fn quiet_hours_are_chosen_then_turned_off() {
    let mut client = settings(WIDE, with(json!({})));
    client.click_named("23:00 to 08:00");
    client.click("Save");
    let (key, input) = asked(&mut client, "bot.changeSettings");
    assert_eq!(input, json!({"quiet": hours(0)}));
    client.answer(&key, Ok(Value::Null));
    assert!(!client.shows("Quiet hours"));

    client.answer(STREAM, Ok(with(json!({"quiet": hours(0)}))));
    open(&mut client);
    client.click_named("Never");
    client.click("Save");
    let (_, input) = asked(&mut client, "bot.changeSettings");
    assert_eq!(input, json!({"quiet": null}));
}

#[test]
fn a_refusal_leaves_the_choice_there() {
    let mut client = settings(WIDE, with(json!({})));
    client.click_named("22:00 to 09:00");
    client.click("Save");
    let (key, _) = asked(&mut client, "bot.changeSettings");
    client.answer(&key, Err("The Bot could not save this."));
    assert!(client.shows("The Bot could not save this."));
    client.click("Save");
    let (_, input) = asked(&mut client, "bot.changeSettings");
    assert_eq!(input, json!({"quiet": hours(1)}));
}

#[test]
fn nothing_is_sent_when_nothing_changed() {
    let own = json!({"from": "21:30", "to": "07:00", "timeZone": "Europe/Paris"});
    let mut client = settings(WIDE, with(json!({ "quiet": own })));
    assert!(client.has_named("21:30 to 07:00"));
    client.click("Save");
    assert!(client.sent().is_empty());
    assert!(!client.shows("Quiet hours"));
}

#[test]
fn a_server_without_settings_offers_none() {
    assert!(!opened(WIDE, told()).has_named(SETTINGS));
}

#[test]
fn what_waits_is_said_on_the_page() {
    let mut state = with(json!({"quiet": hours(0)}));
    state["waits"] = json!({"count": 2, "until": ago(-60)});
    for size in [WIDE, NARROW] {
        let mut client = opened(size, state.clone());
        assert!(client.mentions("2 things wait until"));
        open(&mut client);
        stays_inside(&client, SETTINGS);
        client.picture("settings");
    }
}

#[test]
fn projects_are_entrusted_one_by_one() {
    let mut state = with(json!({}));
    state["asks"] = json!([]);
    let mut client = settings(WIDE, state.clone());
    assert!(client.shows("Projects entrusted to it"));
    client.click("uwui");
    client.picture("entrusted");
    client.click("Save");
    let (key, input) = asked(&mut client, "bot.changeSettings");
    assert_eq!(input, json!({"entrusted": ["p"]}));
    client.answer(&key, Ok(Value::Null));
    state["settings"]["entrusted"] = json!(["p"]);
    client.answer(STREAM, Ok(state));
    open(&mut client);
    client.click("uwui");
    client.click("Save");
    let (_, input) = asked(&mut client, "bot.changeSettings");
    assert_eq!(input, json!({"entrusted": []}));
}

#[test]
fn a_bot_that_does_nothing_by_itself_is_entrusted_with_nothing() {
    let client = settings(WIDE, with(json!({})));
    assert!(!client.shows("Projects entrusted to it"));
}

/// Entrusting one for the other would let the Bot write where nobody meant it to.
#[test]
fn two_projects_of_one_name_are_told_apart_by_their_folders() {
    let mut state = with(json!({}));
    state["asks"] = json!([]);
    let mut client = opened(WIDE, state);
    let long = "/home/someone/a-client-with-a-long-name/2026/website-and-shop/packages";
    let mut twin = client.app().state.projects[0].clone();
    client.app().state.projects[0].workspace_root = format!("{long}/one/uwui");
    (twin.id, twin.workspace_root) = ("twin".into(), format!("{long}/two/uwui"));
    client.app().state.projects.push(twin);
    open(&mut client);
    assert!(client.shows("uwui, in one"));
    client.click("uwui, in two");
    client.click("Save");
    let (_, input) = asked(&mut client, "bot.changeSettings");
    assert_eq!(input, json!({"entrusted": ["twin"]}));
}
