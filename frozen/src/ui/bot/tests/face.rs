//! Its name, its colour, what its eyes say, and the first meeting.

use std::time::Duration;

use eframe::egui::{Key, Modifiers};
use pluto_core::bot::face::Mood;
use pluto_core::bot::settings::Quiet;
use pluto_core::bot::wakes::READERS;
use serde_json::{Value, json};

use super::conversation::talking;
use super::{NARROW, STREAM, WIDE, asked, opened, stays_inside, told, usable, waiting};
use crate::ui::chat::read_time_zone;
use crate::ui::settings_parts::testing::Client;

const SETTINGS: &str = "Bot settings";
const CHANGE: &str = "bot.changeSettings";
const NOVA: &str = "Nova";

/// A Bot at work, on a server that gives it a face: this one.
fn with_face(face: Value) -> Value {
    let mut state = told();
    state["settings"] = json!({ "face": face });
    state["talks"] = json!(true);
    state
}

/// What a Bot that never did anything says.
fn unmet() -> Value {
    json!({"paused": false, "unmet": true, "settings": {"face": {}}, "talks": true, "asks": [],
        "follows": [], "notices": [], "journal": [], "readThrough": 0})
}

fn settings(state: Value) -> Client {
    let mut client = opened(WIDE, state);
    client.click_named(SETTINGS);
    asked(&mut client, READERS);
    client
}

fn mood(client: &mut Client) -> Mood {
    let ctx = client.harness.ctx.clone();
    client.app().bot_face(&ctx).mood
}

#[test]
fn a_name_and_a_colour_are_chosen_and_sent_whole() {
    let mut client = settings(with_face(json!({})));
    client.picture("face-settings");
    client.click_named("Name");
    client.type_text("  Nova ");
    client.click_named("Violet");
    client.click("Save");
    let (key, input) = asked(&mut client, CHANGE);
    let face = json!({"name": NOVA, "colour": "violet"});
    assert_eq!(input, json!({ "face": face }));
    client.answer(&key, Ok(Value::Null));
    client.answer(STREAM, Ok(with_face(face)));
    assert!(client.has_named(NOVA) && !client.has_named("Bot"));
    assert_eq!(mood(&mut client), Mood::Joy);
    client.pass(1.0);
    assert_ne!(mood(&mut client), Mood::Joy, "a moment is enough");
    client.picture("named");
}

#[test]
fn a_name_taken_back_leaves_the_colour() {
    let mut client = settings(with_face(json!({"name": NOVA, "colour": "blue"})));
    client.click_named("Name");
    let all = (Modifiers::COMMAND, Key::A);
    client.harness.key_press_modifiers(all.0, all.1);
    client.steps(2);
    client.type_text("Bot");
    client.click("Save");
    let (_, input) = asked(&mut client, CHANGE);
    assert_eq!(input, json!({"face": {"colour": "blue"}}));
}

#[test]
fn a_name_too_long_cannot_be_saved() {
    let mut client = settings(with_face(json!({})));
    client.click_named("Name");
    client.type_text(&"é".repeat(24));
    assert!(usable(&client, "Save"));
    client.type_text("é");
    assert!(!usable(&client, "Save"));
    assert!(client.shows("A name has 24 characters at most."));
}

#[test]
fn a_server_that_gives_it_no_face_offers_none() {
    let mut state = told();
    state["settings"] = json!({});
    let client = settings(state);
    assert!(client.shows("Quiet hours"));
    assert!(!client.shows("Colour") && !client.has_named("Violet"));
}

#[test]
fn its_name_stands_where_one_looks_for_it() {
    let mut state = with_face(json!({"name": NOVA}));
    let mut client = opened(WIDE, state.clone());
    assert!(client.has_named(NOVA) && !client.has_named("Bot"));
    state["paused"] = json!(true);
    client.answer(STREAM, Ok(state));
    assert!(client.has_named("Nova, Paused"));
    assert!(client.mentions("Paused: Nova looks at nothing"));

    let mut client = talking();
    client.answer(STREAM, Ok(with_face(json!({"name": NOVA}))));
    assert!(client.shows(NOVA), "{:?}", client.texts());
    assert_eq!(client.app().bot_prompt(), "Write to Nova");
    assert!(client.has_named("Pause Nova"));
    let item = client.app().bot_thread_item("t1").expect("an item");
    assert_eq!(item.label, "Follow with Nova");
    client.picture("named-conversation");
}

/// The longest name, in the widest letters, on the narrowest page.
#[test]
fn a_long_name_leaves_the_buttons_their_room() {
    for size in [WIDE, NARROW] {
        let mut client = opened(size, with_face(json!({"name": "W".repeat(24)})));
        stays_inside(&client, "Resume it");
        assert!(usable(&client, "Pause"));
        client.picture("long-name");
    }
}

#[test]
fn its_eyes_say_how_it_is() {
    let mut client = waiting(WIDE);
    assert_eq!(mood(&mut client), Mood::Sleep, "not heard yet");
    client.answer(STREAM, Ok(with_face(json!({}))));
    assert_eq!(mood(&mut client), Mood::Watch);
    let mut state = with_face(json!({}));
    state["readThrough"] = json!(3);
    client.answer(STREAM, Ok(state));
    assert_eq!(mood(&mut client), Mood::Tell);
    client.lose_connection();
    assert_eq!(mood(&mut client), Mood::Sleep);
}

#[test]
fn it_smiles_at_a_yes_and_not_at_a_no() {
    for (yes, wanted) in [(true, Mood::Joy), (false, Mood::Watch)] {
        let mut client = opened(WIDE, with_face(json!({})));
        let id = "a".to_owned();
        client
            .app()
            .ask_bot(pluto_core::bot::Call::Answer { id, yes });
        client.steps(1);
        let (key, _) = asked(&mut client, "bot.answer");
        client.answer(&key, Ok(Value::Null));
        assert_eq!(mood(&mut client), wanted);
    }
}

/// The eyes are drawn again while they move, and no more once they are there.
#[test]
fn eyes_at_rest_ask_for_no_frame() {
    let mut client = opened(WIDE, with_face(json!({})));
    client.rest();
    let mut state = with_face(json!({}));
    state["paused"] = json!(true);
    client.answer(STREAM, Ok(state));
    client.pass(1.0);
    let wait = client.rest();
    assert!(wait >= Duration::from_secs(1), "{wait:?}");
}

#[test]
fn the_first_meeting_offers_the_quiet_hours_and_sets_nothing_before() {
    let zone = read_time_zone().unwrap_or_else(|| "UTC".into());
    let (from, to) = Quiet::OFFERED[0];
    let night = json!({"from": from, "to": to, "timeZone": zone});
    for (choice, quiet) in [(None, night), (Some("Never"), Value::Null)] {
        let mut client = opened(WIDE, unmet());
        assert!(client.has_named("Bot, Set up"));
        assert!(client.has_named("Meet your Bot"), "{:?}", client.texts());
        assert!(!client.has_named(SETTINGS) && !client.has_named("Follow something"));
        assert_eq!(client.sent(), []);
        if let Some(choice) = choice {
            client.click_named(choice);
        }
        client.click("Start");
        let (key, input) = asked(&mut client, CHANGE);
        assert_eq!(input, json!({ "quiet": quiet }));
        assert!(!usable(&client, "Start"), "once is enough");
        client.answer(&key, Ok(Value::Null));
        let mut met = unmet();
        met["unmet"] = Value::Null;
        client.answer(STREAM, Ok(met));
        assert!(client.shows("The Bot follows nothing yet"));
        assert_eq!(mood(&mut client), Mood::Joy);
    }
}

#[test]
fn a_meeting_that_is_refused_can_be_started_again() {
    let mut client = opened(WIDE, unmet());
    client.click_named("22:00 to 09:00");
    client.click("Start");
    let (key, first) = asked(&mut client, CHANGE);
    client.answer(&key, Err("The Bot could not save this. Is the disk full?"));
    assert_eq!(client.toasts(), ["Could not save the change"]);
    client.click("Start");
    let (_, again) = asked(&mut client, CHANGE);
    assert_eq!(again, first, "what was chosen stays");
}

#[test]
fn the_first_meeting_waits_for_the_connection() {
    let mut client = opened(WIDE, unmet());
    client.lose_connection();
    assert!(!usable(&client, "Start"));
    assert!(client.has_named("Not connected: it can start once the connection is back."));
}

#[test]
fn the_first_meeting_fits_every_window() {
    for size in [WIDE, NARROW, eframe::egui::Vec2::new(360.0, 320.0)] {
        let mut client = opened(size, unmet());
        stays_inside(&client, "Quiet hours");
        client.picture(&format!("meeting-{}x{}", size.x, size.y));
    }
}

#[test]
fn a_bot_at_work_is_not_met_again() {
    let client = opened(WIDE, with_face(json!({})));
    assert!(!client.has_named("Meet your Bot") && client.has_named(SETTINGS));
}
