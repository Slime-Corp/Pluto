//! A mission that the Bot proposes: its form alone says yes to it, on whichever device that is, and what
//! was typed there is never lost.

use eframe::egui::{Key, Vec2};
use serde_json::{Value, json};

use super::missions::{holding, line, list, made_of, serve};
use super::{NARROW, STREAM, WIDE, ago, asked, opened, stays_inside, usable};
use crate::ui::settings_parts::testing::Client;

const OPEN: &str = "Open the form, Follow a list: Flats by the sea";
const NO: &str = "No, Follow a list: Flats by the sea";
const WHY: &str = "It follows nothing before you say yes to what its page shows.";
const ID: &str = "0123456789abcdef";
const ADDRESS: &str = "https://flats.example/sea?rooms=2";

fn act() -> Value {
    json!({"type": "mission", "title": "Flats by the sea", "url": ADDRESS, "question": "Two rooms",
        "most": {"amount": 900, "currency": "CHF"}, "everyMinutes": 120})
}

/// The Bot with `missions`, that proposes `act`.
fn proposing(missions: Value, act: Value) -> Value {
    let mut state = holding(missions);
    state["asks"] = json!([{"id": ID, "at": ago(2), "act": act, "why": WHY}]);
    state
}

/// The page once the proposal was there long enough to be read.
fn read(size: Vec2, act: Value) -> Client {
    let mut client = opened(size, proposing(json!([]), act));
    client.read();
    client
}

/// The form of the proposal, with the models that can judge.
fn filled() -> Client {
    let mut client = read(WIDE, act());
    client.click_named(OPEN);
    serve(&mut client);
    client
}

/// The same, once the page was read and shown.
fn agreeing() -> Client {
    let mut client = filled();
    client.click("Read the page");
    let (key, _) = asked(&mut client, "bot.readList");
    client.answer(&key, Ok(list(3)));
    client.read();
    client
}

/// What another device made of the proposal, `other` being what was changed there before the yes.
fn made_elsewhere(client: &mut Client, other: fn(&mut Value)) {
    let mut making = json!({"id": ID, "title": "Flats by the sea", "url": ADDRESS,
        "question": "Two rooms", "most": {"amount": 900, "currency": "CHF"}, "keepInMind": [],
        "everyMinutes": 120, "readings": 20, "read": 0, "madeAt": ago(1),
        "endsAt": ago(-90 * 24 * 60), "model": {"instanceId": "claude", "model": "haiku"}});
    other(&mut making);
    made_of(client, &making, |_| ());
}

#[test]
fn a_proposal_opens_its_form_and_starts_nothing() {
    let mut client = read(WIDE, act());
    for shown in [
        "Waits for your yes",
        "Follow a list",
        WHY,
        "Two rooms",
        ADDRESS,
        "900\u{a0}CHF",
        "2 hours",
    ] {
        assert!(client.shows(shown), "{shown}: {:?}", client.texts());
    }
    client.picture("proposal");
    client.click_named(OPEN);
    let asked_for = serve(&mut client);
    assert_eq!(asked_for, ["bot.readers"], "the page is not read yet");
    client.picture("proposal-form");
    client.click("Read the page");
    let (key, input) = asked(&mut client, "bot.readList");
    let most = json!({"amount": 900, "currency": "CHF"});
    assert_eq!(input, json!({"url": ADDRESS, "most": most}));
    client.answer(&key, Ok(list(3)));
    client.read();
    client.click("Follow this list");
    let (key, input) = asked(&mut client, "bot.makeMission");
    assert_eq!(
        input,
        json!({"id": ID, "url": ADDRESS, "title": "Flats by the sea", "question": "Two rooms",
            "most": most, "keepInMind": [], "everyMinutes": 120, "readings": 20,
            "endsAt": input["endsAt"], "model": {"instanceId": "claude", "model": "haiku"}})
    );
    client.answer(&key, Ok(json!({"id": ID})));
    client.answer(STREAM, Ok(holding(json!([line(json!({"id": ID}))]))));
    serve(&mut client);
    assert!(client.shows("Suits (1)"), "{:?}", client.texts());
    assert!(!client.has_named(OPEN), "the server took the question away");
}

#[test]
fn a_no_refuses_it_and_a_pause_takes_that_alone() {
    let mut paused = proposing(json!([]), act());
    paused["paused"] = json!(true);
    let mut client = opened(WIDE, paused);
    client.read();
    assert!(!usable(&client, OPEN));
    client.click_named(NO);
    let (_, input) = asked(&mut client, "bot.answer");
    assert_eq!(input, json!({"id": ID, "yes": false}));
}

/// A form that would leave part of it out is not opened.
#[test]
fn what_the_form_cannot_hold_can_only_be_refused() {
    let mut later = act();
    later["sources"] = json!(["https://other.example"]);
    let mut client = read(WIDE, later);
    assert!(client.mentions("cannot show all of this"));
    assert!(!usable(&client, OPEN));
    client.click_named(NO);
    asked(&mut client, "bot.answer");
}

/// Nobody said yes here: the mission is only opened, and nothing speaks of a yes that was lost.
#[test]
fn a_mission_that_another_device_made_of_it_is_opened() {
    // As soon as the form is open too: the keyboard does not begin in an address that is there already, where
    // it would be taken for being typed.
    for mut client in [filled(), agreeing()] {
        made_elsewhere(&mut client, |making| {
            making["question"] = json!("Three rooms");
        });
        for button in ["Read the page", "Follow this list", "Save"] {
            assert!(!client.shows(button), "{button}: {:?}", client.texts());
        }
        assert!(client.shows("Suits (1)") && client.mentions("Three rooms"));
    }
}

#[test]
fn what_was_typed_here_is_kept_when_another_device_makes_it() {
    let mut client = filled();
    client.click_named("What you look for");
    client.press(Key::End);
    client.type_text(" with a lift");
    made_elsewhere(&mut client, |making| making["title"] = json!("By the sea"));
    assert!(client.shows("Change the mission"), "{:?}", client.texts());
    assert!(client.mentions("another device") && !client.mentions("lost"));
    client.picture("proposal-made-elsewhere");
    client.click("Save");
    let (_, input) = asked(&mut client, "bot.changeMission");
    let question = "Two rooms with a lift";
    assert_eq!(input, json!({"id": ID, "from": 1, "question": question}));
}

/// The form that nobody touched offers no second mission of one proposal.
#[test]
fn an_address_corrected_on_another_device_closes_the_form_too() {
    let mut client = agreeing();
    made_elsewhere(&mut client, |making| {
        making["url"] = json!("https://flats.example/sea?rooms=2&lift=1");
    });
    assert!(!client.shows("Follow this list"), "{:?}", client.texts());
    assert!(client.shows("Suits (1)"));
}

/// A yes that was refused is none: what was typed for it is still to be saved.
#[test]
fn a_refused_yes_leaves_what_was_typed_to_be_saved() {
    let mut client = filled();
    client.click_named("What you look for");
    client.press(Key::End);
    client.type_text(" with a lift");
    client.click("Read the page");
    let (key, _) = asked(&mut client, "bot.readList");
    client.answer(&key, Ok(list(3)));
    client.read();
    client.click("Follow this list");
    let (key, _) = asked(&mut client, "bot.makeMission");
    client.answer(
        &key,
        Err("This mission was made already, of something else."),
    );
    made_elsewhere(&mut client, |_| ());
    assert!(client.shows("Change the mission"), "{:?}", client.texts());
    client.click("Save");
    let (_, input) = asked(&mut client, "bot.changeMission");
    assert_eq!(input["question"], "Two rooms with a lift");
}

/// Another address is of another mission, whatever became of the proposal.
#[test]
fn another_address_makes_another_mission_once_it_was_made_elsewhere() {
    let mut client = filled();
    client.click_named("Address of the list");
    client.press(Key::End);
    client.type_text("&lift=1");
    client.click_named("What you look for");
    made_elsewhere(&mut client, |_| ());
    assert!(client.shows("New mission") && client.mentions("for another mission"));
    assert!(!client.mentions("lost"), "{:?}", client.texts());
    client.click("Read the page");
    let (key, _) = asked(&mut client, "bot.readList");
    client.answer(&key, Ok(list(3)));
    client.read();
    client.click("Follow this list");
    let (_, input) = asked(&mut client, "bot.makeMission");
    assert_ne!(input["id"], ID);
}

/// A no on another device takes the question away, not the form in front of the person.
#[test]
fn a_form_stays_when_the_proposal_is_refused_elsewhere() {
    let mut client = agreeing();
    client.answer(STREAM, Ok(holding(json!([]))));
    client.read();
    client.click("Follow this list");
    let (_, input) = asked(&mut client, "bot.makeMission");
    assert_eq!(input["id"], ID);
}

#[test]
fn it_fits_every_width() {
    let mut long = act();
    long["question"] =
        json!("تنبيه: انخفض سعر التلفاز إلى أقل من ستمائة يورو في المتجر ".repeat(16));
    let mut long_address = long.clone();
    long_address["url"] = json!(format!("https://a.example/?q={}", "x".repeat(600)));
    for size in [WIDE, NARROW, Vec2::new(768.0, 700.0)] {
        let mut client = read(size, long_address.clone());
        stays_inside(&client, "proposal");
        client.picture("proposal-long");
        // In its field, a long address is scrolled to.
        let mut client = read(size, long.clone());
        client.click_named(OPEN);
        serve(&mut client);
        stays_inside(&client, "proposal-form");
        client.picture("proposal-form-long");
    }
}
