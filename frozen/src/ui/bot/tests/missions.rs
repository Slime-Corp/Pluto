//! The missions: their part of the list, the page of one in each of its states, the form that makes and
//! changes one, and what is asked of the server.

use eframe::egui::{Key, Vec2};
use pluto_core::bot::teller::Opens;
use pluto_core::bot::wakes::READERS;
use serde_json::{Value, json};

use super::wakes::{chosen, readers, with};
use super::{NARROW, STREAM, WIDE, ago, asked, opened, stays_inside, told, usable, waiting};
use crate::ui::settings_parts::testing::{Client, Sent};

const ERASE: &str = "Erase the mission";

pub(super) fn line(more: Value) -> Value {
    let mut line = json!({"id": "m1", "title": "Flat in Lyon", "state": "active", "version": 1,
        "counts": {"waiting": 2, "suits": 1, "check": 3, "others": 18, "unjudged": 1},
        "lookedAt": ago(20), "nextAt": ago(-40), "endsAt": ago(-90 * 24 * 60)});
    for (name, value) in more.as_object().expect("an object") {
        line[name] = value.clone();
    }
    line
}

/// The Bot with `missions`, and a model that may judge.
pub(super) fn holding(missions: Value) -> Value {
    let mut state = with(json!({"wakes": chosen(20)}));
    state["missions"] = missions;
    state
}

fn item(id: u64, standing: &str, text: &str, more: Value) -> Value {
    let mut item = json!({"id": id, "standing": standing, "text": text, "firstAt": ago(180),
        "seenAt": ago(20), "url": format!("https://flats.example/{id}")});
    for (name, value) in more.as_object().expect("an object") {
        item[name] = value.clone();
    }
    item
}

fn verdict(amount: Value, why: &str, quote: &str) -> Value {
    let mut verdict = json!({"at": ago(19), "model": "haiku", "why": why,
        "rests": [{"part": "card", "words": quote}]});
    if !amount.is_null() {
        verdict["amount"] = json!({"amount": amount, "currency": "€"});
    }
    json!({ "verdict": verdict })
}

/// What the server answers to `ask` about the mission.
pub(super) fn answer_to(method: &str, input: &Value) -> Value {
    let items = match input["standing"].as_str() {
        Some("suits") => json!([item(
            9,
            "suits",
            "2 rooms, 45 m² | 780 € with charges | Lyon 7",
            verdict(json!(780), "It has two rooms.", "780 € with charges")
        )]),
        Some("check") => json!([
            item(
                8,
                "check",
                "2 rooms, 41 m², 860 €",
                verdict(json!(860), "The floor is not given.", "860 €")
            ),
            item(
                7,
                "check",
                "3 rooms, 1 100 CHF",
                verdict(
                    Value::Null,
                    "Its price is in another currency.",
                    "1 100 CHF"
                )
            ),
            item(
                6,
                "check",
                "2 rooms, 38 m², 700 €",
                json!({"leftAt": ago(60), "looksLike": 8})
            ),
        ]),
        Some("unjudged") => json!([item(5, "unjudged", "Room | 400 €", json!({}))]),
        Some("waiting") => json!([
            item(
                11,
                "waiting",
                "4 rooms, 900 €",
                json!({"waitsForPage": true})
            ),
            item(10, "waiting", "1 room, 650 €", json!({}))
        ]),
        Some("others") => json!([
            item(
                4,
                "others",
                "1 room, 20 m², 500 €",
                json!({"corrected": false})
            ),
            item(
                3,
                "others",
                "5 rooms, 2 400 €",
                json!({"verdict": {"at": ago(100), "rests": [],
                    "amount": {"amount": 2400, "currency": "€"}}})
            ),
        ]),
        _ => Value::Null,
    };
    match method {
        "bot.mission" => json!({"version": 1, "url": "https://flats.example/lyon?rooms=2",
            "question": "Two rooms or more in Lyon, not on the ground floor",
            "most": {"amount": 900, "currency": "€"}, "keepInMind": ["A lift from the third floor up"],
            "everyMinutes": 60, "readings": 20, "read": 3,
            "model": {"instanceId": "claude", "model": "haiku"}, "madeAt": ago(9000),
            "endsAt": ago(-90 * 24 * 60)}),
        "bot.missionItems" => json!({"items": items}),
        "bot.missionJournal" => json!({"lines": [
            {"id": 3, "at": ago(19), "what": "judged", "detail": "1 suits, 1 to check"},
            {"id": 2, "at": ago(20), "what": "looked", "detail": "24 items, 2 new"},
            {"id": 1, "at": ago(1500), "what": "missed", "detail": "the site did not answer"}]}),
        "bot.missionPage" => list(3),
        READERS => readers(),
        _ => Value::Null,
    }
}

/// What a page shows of its list.
pub(super) fn list(count: u64) -> Value {
    json!({"url": "https://flats.example/lyon?rooms=2", "title": "Flats to rent in Lyon", "count": count,
        "first": [{"text": "2 rooms, 45 m² | 780 € with charges | Lyon 7"},
            {"text": "2 rooms, 41 m², 860 €"}, {"text": "3 rooms, 1 100 CHF"}],
        "needs": 4, "left": 18})
}

pub(super) fn requests(client: &mut Client) -> Vec<(&'static str, String, Value)> {
    let sent = client.sent().into_iter();
    sent.filter_map(|sent| match sent {
        Sent::Request(method, key, input) => Some((method, key, input)),
        _ => None,
    })
    .collect()
}

/// Answers all that is asked, until nothing is.
pub(super) fn serve(client: &mut Client) -> Vec<&'static str> {
    let mut methods = Vec::new();
    loop {
        let asked = requests(client);
        if asked.is_empty() {
            return methods;
        }
        for (method, key, input) in asked {
            methods.push(method);
            client.answer(&key, Ok(answer_to(method, &input)));
        }
        assert!(methods.len() < 200, "it never stops asking: {methods:?}");
    }
}

/// The page of the mission of `line`, with all that it asked for.
fn page(size: Vec2, line: Value) -> Client {
    let mut client = opened(size, holding(json!([line])));
    client.app().open_mission("m1");
    client.steps(3);
    serve(&mut client);
    client.steps(3);
    client
}

#[test]
fn a_server_without_missions_says_nothing_of_them() {
    let mut client = opened(WIDE, told());
    assert!(!client.mentions("ission"), "{:?}", client.texts());
    assert!(client.shows("Television"));
    client.answer(STREAM, Ok(json!({})));
    assert!(!client.mentions("ission"));
}

#[test]
fn the_missions_stand_over_what_is_followed() {
    for size in [WIDE, NARROW] {
        let halted = line(
            json!({"id": "m2", "title": "Cargo bike", "counts": {"suits": 0},
            "halt": {"kind": "other"}}),
        );
        let over =
            line(json!({"id": "m3", "title": "Desk", "state": "ended", "counts": {"suits": 4}}));
        let mut client = opened(size, holding(json!([line(json!({})), halted, over])));
        for shown in [
            "Missions",
            "Flat in Lyon",
            "1 suits, 4 to check",
            "Cargo bike",
        ] {
            assert!(client.shows(shown), "{shown}: {:?}", client.texts());
        }
        client.picture("missions");
        client.click_named("New mission");
        assert!(client.shows("Address of the list"));
        let mut client = opened(size, holding(json!([])));
        assert!(client.mentions("None yet. Give the Bot the address of a list"));
        client.picture("no-mission");
        stays_inside(&client, "no mission");
        // Nothing at all is there: both can be begun.
        let mut client = opened(size, json!({"missions": []}));
        client.click("New mission");
        assert!(client.shows("Address of the list"));
    }
}

#[test]
fn the_page_shows_what_was_asked_and_what_was_found() {
    for size in [WIDE, NARROW, Vec2::new(3840.0, 2160.0)] {
        let mut client = opened(size, holding(json!([line(json!({}))])));
        client.click("Flat in Lyon");
        client.steps(3);
        let asked = serve(&mut client);
        let items = "bot.missionItems";
        assert_eq!(
            asked,
            ["bot.mission", items, items, items],
            "what is closed is not asked for"
        );
        client.picture("mission");
        assert!(client.shows("Two rooms or more in Lyon, not on the ground floor"));
        assert!(client.mentions("Every hour, 25 items read, 3 of 20 readings in 24 hours"));
        assert!(client.shows("Suits (1)"), "{:?}", client.texts());
        assert!(client.shows("2 rooms, 45 m²"));
        assert!(client.mentions("780\u{a0}€ of 900\u{a0}€. It has two rooms."));
        stays_inside(&client, "the mission");
    }
    let mut client = page(Vec2::new(1280.0, 2400.0), line(json!({})));
    client.click_named("Not judged yet (2)");
    client.click_named("Others (18)");
    client.click_named("Journal");
    let asked = serve(&mut client);
    let items = "bot.missionItems";
    assert_eq!(
        asked,
        [items, items, "bot.missionJournal"],
        "each as it opens"
    );
    for shown in [
        "It waits for its own page to be read.",
        "You said that it does not suit.",
        "Could not look: the site did not answer",
        "24 items, 2 new",
    ] {
        assert!(client.shows(shown), "{shown}: {:?}", client.texts());
    }
    client.picture("mission-whole");
}

/// Each thing that stops a mission is said, with what the person can do about it.
#[test]
fn each_state_is_drawn() {
    let halt = |kind: &str, why: &str| {
        line(json!({"halt": {"kind": kind, "why": why, "until": ago(-60)}}))
    };
    let mut paused = halt(
        "paused",
        "Its file was damaged, and the copy of yesterday took its place.",
    );
    paused["state"] = json!("paused");
    let states = [
        ("working", line(json!({"working": true})), "At work now"),
        (
            "near",
            line(json!({"near": "Its file nears 100 MB."})),
            "Its file nears 100 MB.",
        ),
        ("person-paused", line(json!({"state": "paused"})), "Paused"),
        ("ended", line(json!({"state": "ended"})), "Ended"),
        (
            "paused-itself",
            paused,
            "Paused by itself. Its file was damaged",
        ),
        (
            "full",
            halt("full", "The disk has less than 1 GB left."),
            "The disk has less than 1 GB left.",
        ),
        (
            "model",
            halt("model", ""),
            "the Bot no longer has the model that you agreed to",
        ),
        (
            "other",
            halt("other", ""),
            "Its page no longer shows its list.",
        ),
        (
            "unread",
            halt("unread", "The site refuses."),
            "Its list could not be read. The site refuses.",
        ),
        ("silent", halt("silent", ""), "Its model does not answer."),
        (
            "readings",
            halt("readings", ""),
            "2 items wait: the readings of the day are used.",
        ),
        (
            "pages",
            halt("pages", ""),
            "2 items wait for a page to be read.",
        ),
        (
            "ends-soon",
            line(json!({"endsAt": ago(-2 * 24 * 60)})),
            "It can go on until",
        ),
        (
            "later-server",
            halt("strike", "The site is closed."),
            "The site is closed.",
        ),
    ];
    for (name, line, says) in states {
        for size in [WIDE, NARROW] {
            let mut client = page(size, line.clone());
            assert!(client.mentions(says), "{name}: {:?}", client.texts());
            stays_inside(&client, name);
            client.picture(&format!("mission-{name}"));
        }
    }
    let damaged = json!({"id": "m1", "title": "Flat in Lyon", "state": "unreadable", "version": 1,
        "halt": {"kind": "file", "why": "Its file is damaged, and no copy of it is good."}});
    let mut client = page(WIDE, damaged);
    assert!(client.mentions("no copy of it is good."));
    assert!(client.has_named(ERASE) && !client.has_named("Pause") && !client.has_named("Change"));
    assert!(!client.mentions("Suits"));
    client.picture("mission-unreadable");
}

#[test]
fn a_mission_is_made_once_its_page_was_read_and_agreed_to() {
    let mut client = opened(WIDE, holding(json!([])));
    client.click_named("New mission");
    let (key, _) = asked(&mut client, READERS);
    client.answer(&key, Ok(readers()));
    client.picture("mission-form");
    client.click("Read the page");
    assert!(
        client.mentions("page with the list"),
        "{:?}",
        client.texts()
    );
    assert_eq!(client.sent(), []);
    client.click_named("Address of the list");
    client.type_text("https://flats.example/lyon?rooms=2");
    client.click_named("What you look for");
    client.type_text("Two rooms");
    client.click_named("Amount at most");
    client.type_text("900");
    client.click_named("Its currency");
    client.steps(3);
    client.picture("mission-currency");
    client.click("CHF, Swiss franc");
    client.click("Read the page");
    let (key, input) = asked(&mut client, "bot.readList");
    let most = json!({"amount": 900, "currency": "CHF"});
    assert_eq!(
        input,
        json!({"url": "https://flats.example/lyon?rooms=2", "most": most})
    );
    assert!(client.shows("Reading the page\u{2026}"));
    client.answer(&key, Ok(list(24)));
    assert!(
        !usable(&client, "Follow this list"),
        "it was not there to be read yet"
    );
    client.read();
    client.picture("mission-agreement");
    for said in [
        "24 items on it.",
        "2 rooms, 45 m²",
        "To judge them takes 4 readings at most. The Bot has 18 left",
        "Haiku 5.5, Claude",
        "Your Claude Max plan.",
        "It gets your question",
    ] {
        assert!(client.mentions(said), "{said}: {:?}", client.texts());
    }
    client.click("Follow this list");
    let (key, input) = asked(&mut client, "bot.makeMission");
    assert_eq!(
        input,
        json!({"id": input["id"], "url": "https://flats.example/lyon?rooms=2", "title": "Flats to rent in Lyon",
            "question": "Two rooms", "most": most, "keepInMind": [], "everyMinutes": 60, "readings": 20,
            "endsAt": input["endsAt"], "model": {"instanceId": "claude", "model": "haiku"}})
    );
    // Its page opens, whichever of the answer and the state comes first.
    client.answer(&key, Ok(json!({"id": "m1"})));
    assert!(client.shows("Loading\u{2026}") && !client.shows("Follow this list"));
    client.answer(STREAM, Ok(holding(json!([line(json!({}))]))));
    serve(&mut client);
    assert!(client.shows("Suits (1)"), "{:?}", client.texts());
}

/// The form, up to the question whether `read` is the list.
fn agreeing(size: Vec2, state: Value, read: Value) -> Client {
    let mut client = opened(size, state);
    client.click_named("New mission");
    serve(&mut client);
    client.click_named("Address of the list");
    client.type_text("https://flats.example/lyon");
    client.click_named("What you look for");
    client.type_text("Two rooms");
    client.click("Read the page");
    let (key, _) = asked(&mut client, "bot.readList");
    client.answer(&key, Ok(read));
    client.read();
    client
}

#[test]
fn a_page_without_a_list_cannot_be_agreed_to() {
    for size in [WIDE, NARROW] {
        let mut client = agreeing(size, holding(json!([])), list(0));
        assert!(client.mentions("No list was found on this page."));
        assert!(!usable(&client, "Follow this list"));
        client.picture("mission-no-list");
        // One that is empty for now is a list.
        let mut empty = list(0);
        empty["saysNone"] = json!("No flat matches your search");
        empty["first"] = json!([]);
        client.click("Back");
        assert!(
            client.mentions("Two rooms"),
            "what was typed is still there"
        );
        client.click("Read the page");
        let (key, _) = asked(&mut client, "bot.readList");
        client.answer(&key, Ok(empty));
        client.read();
        assert!(
            client.mentions("No flat matches your search") && usable(&client, "Follow this list")
        );
        stays_inside(&client, "the agreement");
    }
}

/// Without a model nothing would judge: the form leads to where one is chosen, and stays.
#[test]
fn without_a_model_no_mission_starts() {
    let mut state = holding(json!([]));
    state["settings"] = json!({});
    let mut client = opened(WIDE, state);
    client.click_named("New mission");
    serve(&mut client);
    client.click_named("What you look for");
    client.type_text("Two rooms");
    assert!(client.mentions("The Bot has no model"));
    client.picture("mission-no-model");
    client.click("Choose a model");
    client.steps(3);
    assert!(client.shows("Bot settings"), "{:?}", client.texts());
    serve(&mut client);
    client.click("Cancel");
    client.steps(3);
    assert!(client.mentions("Two rooms"), "{:?}", client.texts());
    client.answer(STREAM, Ok(holding(json!([]))));
    assert!(client.shows("Read the page"));
}

/// The yes is to a model that was read, with who pays for it.
#[test]
fn a_model_that_cannot_be_asked_is_not_agreed_to() {
    let mut state = holding(json!([]));
    state["settings"]["wakes"]["instanceId"] = json!("codex");
    let mut client = agreeing(WIDE, state, list(3));
    assert!(client.mentions("Codex is not signed in."));
    assert!(!usable(&client, "Follow this list"));
    // Another model takes its place while the question is read.
    client.answer(STREAM, Ok(holding(json!([]))));
    assert!(client.mentions("Haiku 5.5, Claude"));
    assert!(!usable(&client, "Follow this list"));
    client.read();
    assert!(usable(&client, "Follow this list"));
}

#[test]
fn what_was_typed_stays_when_the_server_refuses_or_is_lost() {
    let mut client = agreeing(WIDE, holding(json!([])), list(3));
    client.click("Follow this list");
    let (key, _) = asked(&mut client, "bot.makeMission");
    client.answer(&key, Err("The Bot has 20 missions at most."));
    assert!(client.shows("The Bot has 20 missions at most."));
    client.click("Follow this list");
    asked(&mut client, "bot.makeMission");
    client.lose_connection();
    assert!(client.mentions("which may have done it all the same."));
    assert!(client.mentions("Not connected") && !usable(&client, "Follow this list"));
    client.reconnect();
    client.answer(STREAM, Ok(holding(json!([]))));
    assert!(
        serve(&mut client).contains(&READERS),
        "who pays is asked again"
    );
    client.read();
    assert!(usable(&client, "Follow this list"));
}

/// The answer to the yes was lost: the mission that it made is there with the next state.
#[test]
fn a_mission_that_was_made_all_the_same_is_opened() {
    let mut client = agreeing(WIDE, holding(json!([])), list(3));
    client.click("Follow this list");
    let (_, input) = asked(&mut client, "bot.makeMission");
    client.lose_connection();
    client.reconnect();
    made_of(&mut client, &input, |_| ());
    assert!(!client.shows("Follow this list"), "it would make another");
    assert!(!client.shows("Cancel"), "nothing was typed since");
    assert!(client.shows("Suits (1)"), "{:?}", client.texts());
}

/// The state has the mission that the yes `making` made, and says what was asked of it, which `other` alters.
pub(super) fn made_of(client: &mut Client, making: &Value, other: fn(&mut Value)) {
    let made = line(json!({"id": making["id"], "title": making["title"]}));
    client.answer(STREAM, Ok(holding(json!([made]))));
    client.steps(2);
    for (method, key, input) in requests(client) {
        let mut answer = answer_to(method, &input);
        if method == "bot.mission" {
            answer = making.clone();
            answer["version"] = json!(1);
            other(&mut answer);
        }
        client.answer(&key, Ok(answer));
    }
    client.steps(3);
}

/// A yes whose answer is lost, then `typed` in the place of the question, or of the address.
fn typed_after_a_lost_yes(field: &str, typed: &str) -> (Client, Value) {
    let mut client = agreeing(WIDE, holding(json!([])), list(3));
    client.click("Follow this list");
    let (_, making) = asked(&mut client, "bot.makeMission");
    client.lose_connection();
    client.click("Back");
    client.click_named(field);
    client.press(Key::End);
    client.type_text(typed);
    client.reconnect();
    (client, making)
}

/// What was typed after a yes whose answer was lost is of the mission that it made.
#[test]
fn what_was_typed_after_a_lost_yes_changes_the_mission_that_it_made() {
    let (mut client, making) = typed_after_a_lost_yes("What you look for", " with a lift");
    made_of(&mut client, &making, |_| ());
    assert!(client.shows("Change the mission"), "{:?}", client.texts());
    assert!(client.mentions("whose answer was lost") && client.mentions("judged again"));
    client.picture("mission-made-all-the-same");
    client.click("Save");
    let (key, input) = asked(&mut client, "bot.changeMission");
    let question = "Two rooms with a lift";
    assert_eq!(
        input,
        json!({"id": making["id"], "from": 1, "question": question})
    );
    client.answer(&key, Ok(Value::Null));
    assert!(client.shows("Suits (1)") && !client.shows("Save"));
}

/// Another address is of another mission.
#[test]
fn another_address_after_a_lost_yes_makes_another_mission() {
    let (mut client, making) = typed_after_a_lost_yes("Address of the list", "-and-paris");
    made_of(&mut client, &making, |_| ());
    assert!(client.shows("New mission") && client.mentions("for another mission"));
    client.click("Read the page");
    let (key, input) = asked(&mut client, "bot.readList");
    assert_eq!(input["url"], "https://flats.example/lyon-and-paris");
    client.answer(&key, Ok(list(3)));
    client.read();
    client.click("Follow this list");
    let (_, second) = asked(&mut client, "bot.makeMission");
    assert_ne!(second["id"], making["id"]);
}

/// Another device changed it before this one knew that it was made: nothing is to be saved, nor undone.
#[test]
fn what_another_device_changed_after_a_lost_yes_is_not_undone() {
    let mut client = agreeing(WIDE, holding(json!([])), list(3));
    client.click("Follow this list");
    let (_, making) = asked(&mut client, "bot.makeMission");
    client.lose_connection();
    client.reconnect();
    made_of(&mut client, &making, |asked| {
        asked["question"] = json!("Three rooms");
        asked["version"] = json!(2);
    });
    assert!(!client.shows("Save") && client.shows("Suits (1)"));
    assert!(client.mentions("Three rooms"), "{:?}", client.texts());
}

/// A yes that was refused is none: what is compared is the one that may have been heard.
#[test]
fn going_back_to_the_words_of_a_refused_yes_is_a_change() {
    let mut client = agreeing(WIDE, holding(json!([])), list(3));
    client.click("Follow this list");
    let (key, _) = asked(&mut client, "bot.makeMission");
    client.answer(&key, Err("This could not be saved. Is the disk full?"));
    client.click("Back");
    client.click_named("What you look for");
    client.press(Key::End);
    client.type_text(" lift");
    client.click("Read the page");
    let (key, _) = asked(&mut client, "bot.readList");
    client.answer(&key, Ok(list(3)));
    client.read();
    client.click("Follow this list");
    let (_, making) = asked(&mut client, "bot.makeMission");
    assert_eq!(making["question"], "Two rooms lift");
    client.lose_connection();
    client.click("Back");
    client.click_named("What you look for");
    client.press(Key::End);
    for _ in " lift".chars() {
        client.press(Key::Backspace);
    }
    client.reconnect();
    made_of(&mut client, &making, |_| ());
    assert!(client.mentions("whose answer was lost") && !client.mentions("changed elsewhere"));
    client.click("Save");
    let (_, input) = asked(&mut client, "bot.changeMission");
    assert_eq!(input["question"], "Two rooms");
}

/// An address that is on its way from one to another is not taken for the first.
#[test]
fn an_address_being_typed_is_left_to_be_typed() {
    let (mut client, making) = typed_after_a_lost_yes("Address of the list", "-");
    made_of(&mut client, &making, |_| ());
    assert!(client.mentions("for another mission"));
    client.press(Key::Backspace);
    assert!(client.shows("New mission"), "it may go on");
    client.type_text("s");
    assert!(client.mentions("for another mission"));
    client.press(Key::Backspace);
    client.click("Read the page");
    client.steps(3);
    // It is the first one after all, and nothing else was typed.
    assert!(!client.shows("New mission") && client.shows("Suits (1)"));
    assert!(
        requests(&mut client)
            .iter()
            .all(|(method, ..)| *method != "bot.readList")
    );
}

/// What is typed while the mission is read is of it too.
#[test]
fn what_is_typed_while_the_mission_is_read_is_kept() {
    let (mut client, making) = typed_after_a_lost_yes("What you look for", " with");
    let made = line(json!({"id": making["id"], "title": making["title"]}));
    client.answer(STREAM, Ok(holding(json!([made]))));
    client.steps(2);
    client.type_text(" a lift");
    made_of(&mut client, &making, |_| ());
    client.click("Save");
    let (_, input) = asked(&mut client, "bot.changeMission");
    assert_eq!(input["question"], "Two rooms with a lift");
}

/// The file of the mission is damaged before this device knew that it was made: its text is not lost.
#[test]
fn what_was_typed_for_a_mission_that_cannot_be_read_stays() {
    let (mut client, making) = typed_after_a_lost_yes("What you look for", " with a lift");
    let spoilt = json!({"id": making["id"], "title": "Flats", "state": "unreadable", "version": 1,
        "halt": {"kind": "file", "why": "It is damaged."}});
    client.answer(STREAM, Ok(holding(json!([spoilt]))));
    client.steps(3);
    assert!(
        client.mentions("cannot read it any more"),
        "{:?}",
        client.texts()
    );
    assert!(client.mentions("Two rooms with a lift"));
    serve(&mut client);
    client.click("Read the page");
    let (key, _) = asked(&mut client, "bot.readList");
    client.answer(&key, Ok(list(3)));
    client.read();
    client.click("Follow this list");
    let (_, second) = asked(&mut client, "bot.makeMission");
    assert_ne!(second["id"], making["id"]);
}

/// Until what was asked is known, what was typed waits; it does not hold whoever wants to leave.
#[test]
fn what_was_typed_waits_for_what_the_mission_asks() {
    let (mut client, making) = typed_after_a_lost_yes("What you look for", " with a lift");
    let made = line(json!({"id": making["id"]}));
    client.answer(STREAM, Ok(holding(json!([made]))));
    client.steps(2);
    assert!(!usable(&client, "Loading\u{2026}"), "{:?}", client.texts());
    for (method, key, input) in requests(&mut client) {
        let answer = match method {
            "bot.mission" => Err("The disk is slow."),
            _ => Ok(answer_to(method, &input)),
        };
        client.answer(&key, answer);
    }
    client.steps(2);
    assert!(client.mentions("The disk is slow."));
    client.picture("mission-made-and-not-known");
    client.click("Read it again");
    let (key, _) = asked(&mut client, "bot.mission");
    client.answer(&key, Err("The disk is slow."));
    client.click("Cancel");
    client.steps(3);
    assert!(!client.shows("Cancel") && !client.shows("What you look for"));
    assert!(client.shows("Suits (1)"));
}

/// The state that has the mission comes before the answer: the answer is waited for.
#[test]
fn the_state_that_comes_before_the_answer_changes_nothing() {
    let mut client = agreeing(WIDE, holding(json!([])), list(3));
    client.click("Follow this list");
    let (key, making) = asked(&mut client, "bot.makeMission");
    let made = line(json!({"id": making["id"]}));
    client.answer(STREAM, Ok(holding(json!([made]))));
    client.steps(2);
    assert!(client.shows("Sending\u{2026}"));
    client.answer(&key, Ok(json!({"id": making["id"]})));
    serve(&mut client);
    client.steps(2);
    assert!(client.shows("Suits (1)") && !client.shows("Cancel"));
}

/// The Bot is opened anew, by a notice or a shortcut, while a mission is changed.
#[test]
fn a_form_that_changes_a_mission_keeps_its_page() {
    let mut client = page(WIDE, line(json!({})));
    client.click("Change");
    serve(&mut client);
    client.click_named("Name");
    client.press(Key::End);
    client.type_text(" 7");
    client.app().open_bot();
    client.steps(3);
    assert!(client.app().bot.mission.is_some());
    assert_eq!(client.sent(), [], "its page was not left");
    let state = |client: &mut Client, version: u64| {
        let line = line(json!({"version": version}));
        client.answer(STREAM, Ok(holding(json!([line]))));
        client.steps(3);
        serve(client)
    };
    assert!(state(&mut client, 2).contains(&"bot.mission"));
    client.click("Save");
    let (_, input) = asked(&mut client, "bot.changeMission");
    assert_eq!(input, json!({"id": "m1", "title": "Flat in Lyon 7"}));
    // One that is erased elsewhere opens no page.
    client.answer(STREAM, Ok(holding(json!([]))));
    client.steps(3);
    assert!(client.app().bot.mission.is_none());
}

/// A list changes: the yes is to what was just read.
#[test]
fn what_was_read_long_ago_is_read_again_before_the_yes() {
    let long_ago = |client: &mut Client| {
        let form = client.app().bot.mission_form.as_mut().expect("the form");
        let old = chrono::Utc::now() - chrono::Duration::minutes(11);
        form.form.read = pluto_core::bot::mission::ListRead::read(&list(3), old);
    };
    let mut client = agreeing(WIDE, holding(json!([])), list(3));
    long_ago(&mut client);
    client.steps(2);
    client.read();
    client.click("Follow this list");
    let (key, _) = asked(&mut client, "bot.readList");
    client.answer(&key, Ok(list(5)));
    assert!(client.mentions("5 items on it.") && client.mentions("It was read again"));
    client.read();
    client.picture("mission-read-again");
    client.click("Follow this list");
    asked(&mut client, "bot.makeMission");

    let halted = line(json!({"halt": {"kind": "other"}}));
    let mut client = page(WIDE, halted);
    let old = chrono::Utc::now() - chrono::Duration::minutes(11);
    let open = client.app().bot.mission.as_mut().expect("its page");
    open.page.look_again();
    open.page.take(
        &pluto_core::bot::mission::Ask::Page("m1".into()),
        &Ok(list(3)),
        old,
    );
    client.steps(2);
    client.read();
    client.click("Yes, this is my list");
    let (key, _) = asked(&mut client, "bot.missionPage");
    assert!(client.mentions("It is read again"), "{:?}", client.texts());
    client.answer(&key, Ok(list(3)));
    client.read();
    client.click("Yes, this is my list");
    asked(&mut client, "bot.keepMissionPage");
}

/// Another device adds a sentence while the form is open: to save does not lose it.
#[test]
fn a_change_made_elsewhere_is_not_undone() {
    let mut client = page(WIDE, line(json!({})));
    client.click("Change");
    serve(&mut client);
    client.click_named("Amount at most");
    client.press(Key::End);
    client.type_text("0");
    client.answer(STREAM, Ok(holding(json!([line(json!({"version": 2}))]))));
    client.steps(3);
    for (method, key, input) in requests(&mut client) {
        let mut answer = answer_to(method, &input);
        if method == "bot.mission" {
            answer["version"] = json!(2);
            answer["keepInMind"] = json!(["A lift from the third floor up", "Near a school"]);
        }
        client.answer(&key, Ok(answer));
    }
    client.steps(3);
    assert!(client.mentions("changed elsewhere"), "{:?}", client.texts());
    client.picture("mission-changed-elsewhere");
    client.click("Save");
    let (_, input) = asked(&mut client, "bot.changeMission");
    let most = json!({"amount": 9000, "currency": "€"});
    assert_eq!(input, json!({"id": "m1", "from": 2, "most": most}));
}

/// A page that is long to come can be left.
#[test]
fn the_form_can_be_closed_while_the_page_is_read() {
    let mut client = opened(WIDE, holding(json!([])));
    client.click_named("New mission");
    serve(&mut client);
    client.click_named("Address of the list");
    client.type_text("https://flats.example/lyon");
    client.click_named("What you look for");
    client.type_text("Two rooms");
    client.click("Read the page");
    let (key, _) = asked(&mut client, "bot.readList");
    client.click("Cancel");
    client.answer(&key, Ok(list(3)));
    assert!(!client.shows("Follow this list") && !client.shows("Read the page"));
}

#[test]
fn a_mission_is_corrected_paused_changed_ended_and_erased() {
    let mut client = page(Vec2::new(1280.0, 1400.0), line(json!({})));
    client.click_named("Not this one, 2 rooms, 45 m²");
    let (key, input) = asked(&mut client, "bot.correctItem");
    assert_eq!(input, json!({"id": "m1", "item": 9, "suits": false}));
    assert!(
        !usable(&client, "Not this one, 2 rooms, 45 m²"),
        "it is on its way"
    );
    assert!(usable(&client, "This one suits, 2 rooms, 41 m², 860 €"));
    client.answer(&key, Ok(Value::Null));
    client.click_named("This one suits, 2 rooms, 41 m², 860 €");
    let (key, input) = asked(&mut client, "bot.correctItem");
    assert_eq!(input, json!({"id": "m1", "item": 8, "suits": true}));
    client.answer(&key, Err("The disk is full"));
    assert!(client.shows("Could not correct this item") && client.shows("The disk is full"));

    client.click_named("Open, 2 rooms, 45 m²");
    assert_eq!(client.app().prs.browsed, ["https://flats.example/9"]);

    client.click("Pause");
    let (key, input) = asked(&mut client, "bot.setMission");
    assert_eq!(input, json!({"id": "m1", "state": "paused"}));
    client.answer(&key, Ok(Value::Null));
    client.answer(
        STREAM,
        Ok(holding(json!([line(
            json!({"state": "paused", "version": 2})
        )]))),
    );
    assert!(client.shows("Resume") && client.shows("Paused"));
    let again = serve(&mut client);
    assert_eq!(
        again.len(),
        4,
        "it changed: what is open is asked for again: {again:?}"
    );

    client.click("Change");
    assert!(client.shows("Change the mission"));
    serve(&mut client);
    client.picture("mission-change");
    client.click("Save");
    assert_eq!(client.sent(), [], "nothing was changed");
    client.click("Change");
    serve(&mut client);
    client.click_named("Amount at most");
    client.press(Key::End);
    client.type_text("0");
    assert!(
        client.mentions("will be judged again"),
        "{:?}",
        client.texts()
    );
    client.click("Save");
    let (key, input) = asked(&mut client, "bot.changeMission");
    assert_eq!(
        input,
        json!({"id": "m1", "from": 1, "most": {"amount": 9000, "currency": "€"}})
    );
    client.answer(&key, Ok(Value::Null));
    assert!(!client.shows("Change the mission"));

    client.click("End");
    assert_eq!(client.sent(), [], "it is asked first");
    client.picture("mission-end");
    client.click("End it");
    let (_, input) = asked(&mut client, "bot.setMission");
    assert_eq!(input, json!({"id": "m1", "state": "ended"}));

    let mut client = page(WIDE, line(json!({"state": "ended"})));
    assert!(!client.shows("Pause") && !client.shows("End"));
    client.click_named(ERASE);
    client.click("Erase it");
    let (key, _) = asked(&mut client, "bot.eraseMission");
    client.answer(&key, Ok(Value::Null));
    client.answer(STREAM, Ok(holding(json!([]))));
    assert!(client.shows("The mission is erased"));
    assert!(
        client.mentions("None yet."),
        "the page is left: {:?}",
        client.texts()
    );
}

/// What damaged files may still hold of it is told.
#[test]
fn an_item_is_erased_once_the_person_said_so() {
    let mut client = page(WIDE, line(json!({})));
    client.click_named("Erase, 2 rooms, 45 m²");
    client.click("Cancel");
    assert_eq!(client.sent(), []);
    client.click_named("Erase, 2 rooms, 45 m²");
    client.picture("mission-erase-item");
    client.click("Erase it");
    let (key, input) = asked(&mut client, "bot.eraseItem");
    assert_eq!(input, json!({"id": "m1", "item": 9}));
    client.answer(&key, Ok(json!({"damaged": ["m1.damaged.sqlite"]})));
    assert!(client.mentions("m1.damaged.sqlite"), "{:?}", client.texts());
}

#[test]
fn the_person_says_whether_its_page_is_still_the_list() {
    let halted = line(json!({"halt": {"kind": "other"}}));
    let mut client = page(WIDE, halted.clone());
    assert!(client.shows("Flats to rent in Lyon") && client.mentions("3 items on it."));
    client.read();
    client.click("Yes, this is my list");
    let (_, input) = asked(&mut client, "bot.keepMissionPage");
    assert_eq!(input, json!({"id": "m1"}));
    // What it shows is no list, or cannot be read: it can only be read again, or ended.
    for wrong in [Ok(list(0)), Err("The site refuses.")] {
        let mut client = opened(WIDE, holding(json!([halted])));
        client.app().open_mission("m1");
        client.steps(3);
        for (method, key, input) in requests(&mut client) {
            let answer = match method {
                "bot.missionPage" => wrong.clone(),
                _ => Ok(answer_to(method, &input)),
            };
            client.answer(&key, answer);
        }
        client.read();
        assert!(!usable(&client, "Yes, this is my list"));
        client.picture("mission-other-page");
        client.click("Read it again");
        asked(&mut client, "bot.missionPage");
    }
}

#[test]
fn the_model_is_chosen_again_on_the_page() {
    let mut client = page(WIDE, line(json!({"halt": {"kind": "model"}})));
    assert!(
        client.mentions("Your Claude Max plan."),
        "{:?}",
        client.texts()
    );
    client.read();
    client.click("Have Haiku 5.5, Claude judge");
    let (_, input) = asked(&mut client, "bot.changeMission");
    let model = json!({"instanceId": "claude", "model": "haiku"});
    assert_eq!(input, json!({"id": "m1", "model": model}));
    // The Bot has none.
    let mut state = holding(json!([line(json!({"halt": {"kind": "model"}}))]));
    state["settings"] = json!({});
    let mut client = opened(WIDE, state);
    client.app().open_mission("m1");
    client.steps(3);
    serve(&mut client);
    client.read();
    client.picture("mission-model-none");
    client.click_named("Choose the Bot's model");
    client.steps(3);
    assert!(client.shows("Bot settings"), "{:?}", client.texts());
}

/// The Bot took a model of an agent that was not there when the models were last listed.
#[test]
fn the_models_are_listed_again_once_for_an_agent_that_is_new() {
    let halted = line(json!({"halt": {"kind": "model"}}));
    let mut client = page(WIDE, halted.clone());
    let mut state = holding(json!([halted]));
    state["settings"]["wakes"]["instanceId"] = json!("newcomer");
    client.answer(STREAM, Ok(state.clone()));
    client.steps(3);
    let (key, _) = asked(&mut client, READERS);
    let mut now = readers();
    let mut newcomer = now["readers"][0].clone();
    newcomer["instanceId"] = json!("newcomer");
    newcomer["name"] = json!("Newcomer");
    now["readers"]
        .as_array_mut()
        .expect("a list")
        .push(newcomer);
    client.answer(&key, Ok(now));
    client.read();
    assert!(usable(&client, "Have Haiku 5.5, Newcomer judge"));
    // One that no list has is not asked about for ever.
    state["settings"]["wakes"]["instanceId"] = json!("nobody");
    client.answer(STREAM, Ok(state));
    client.steps(3);
    let (key, _) = asked(&mut client, READERS);
    client.answer(&key, Ok(readers()));
    client.steps(3);
    assert_eq!(client.sent(), []);
    assert!(client.mentions("This model is no longer there."));
}

#[test]
fn the_end_is_put_off() {
    let mut client = page(WIDE, line(json!({"endsAt": ago(-2 * 24 * 60)})));
    client.read();
    client.click("Three more months");
    let (_, input) = asked(&mut client, "bot.changeMission");
    let ends = input["endsAt"]
        .as_str()
        .and_then(crate::timeline::parse_time);
    let days = (ends.expect("a date") - chrono::Utc::now()).num_days();
    assert!((85..=96).contains(&days), "{days}");
}

/// Fifty more come under the others.
#[test]
fn a_long_part_goes_on_when_it_is_asked_to() {
    let many = |from: u64| {
        let items = (from - 49..=from).rev();
        let items: Vec<Value> = items
            .map(|id| item(id, "suits", &format!("Flat {id}"), json!({})))
            .collect();
        json!({"items": items, "hasMore": true})
    };
    let mut client = opened(WIDE, holding(json!([line(json!({}))])));
    client.app().open_mission("m1");
    client.steps(3);
    for (method, key, input) in requests(&mut client) {
        let answer = match input["standing"] == "suits" {
            true => many(1000),
            false => answer_to(method, &input),
        };
        client.answer(&key, Ok(answer));
    }
    assert!(client.shows("Flat 1000"));
    // By the keyboard, as who cannot see where it is.
    client
        .app()
        .bot
        .mission
        .as_mut()
        .expect("its page")
        .page
        .go_further(&pluto_core::bot::mission::Standing::Suits);
    client.steps(3);
    let (key, input) = asked(&mut client, "bot.missionItems");
    assert_eq!(
        input,
        json!({"id": "m1", "standing": "suits", "before": 951})
    );
    client.answer(&key, Ok(many(950)));
    let open = client.app().bot.mission.as_ref().expect("its page");
    let mut parts = open.page.parts(Default::default());
    let (.., suits) = parts.next().expect("what suits");
    assert_eq!(suits.rows.len(), 100);
}

/// Nothing moves on a page that says all that it knows, whichever stands.
#[test]
fn a_page_at_rest_asks_for_no_frame() {
    let least = std::time::Duration::from_secs(20);
    for line in [
        line(json!({})),
        line(json!({"halt": {"kind": "other"}})),
        line(json!({"halt": {"kind": "model"}})),
        line(json!({"working": true})),
    ] {
        let mut client = page(WIDE, line);
        assert!(client.rest() >= least, "{:?}", client.texts());
        assert_eq!(client.sent(), []);
    }
    let mut client = opened(WIDE, holding(json!([line(json!({}))])));
    assert!(client.rest() >= least);
}

#[test]
fn a_connection_that_drops_leaves_what_is_known() {
    let mut client = page(WIDE, line(json!({})));
    client.lose_connection();
    assert!(client.shows("2 rooms, 45 m²") && client.mentions("is not connected"));
    assert!(!usable(&client, "Pause") && !usable(&client, "Not this one, 2 rooms, 45 m²"));
    client.picture("mission-not-connected");
    client.reconnect();
    // The versions of another run of the server say nothing of what was read.
    client.answer(STREAM, Ok(holding(json!([line(json!({}))]))));
    assert_eq!(serve(&mut client).len(), 4);
    assert!(usable(&client, "Pause"));
}

/// The answer that comes for a page that was left and opened again is not for the new one.
#[test]
fn a_late_answer_is_not_taken_for_another() {
    let mut client = opened(WIDE, holding(json!([line(json!({}))])));
    client.app().open_mission("m1");
    client.steps(3);
    let late = requests(&mut client);
    client.click_named("Back to the Bot");
    assert!(client.shows("Missions"));
    client.app().open_mission("m1");
    client.steps(3);
    let fresh = requests(&mut client);
    assert_eq!((late.len(), fresh.len()), (4, 4));
    for (method, key, input) in late {
        client.answer(&key, Ok(answer_to(method, &input)));
    }
    assert!(!client.shows("2 rooms, 45 m²"));
    for (method, key, input) in fresh {
        client.answer(&key, Ok(answer_to(method, &input)));
    }
    assert!(client.shows("2 rooms, 45 m²"));
}

#[test]
fn a_notice_opens_the_mission_that_it_tells_of() {
    let mut state = holding(json!([line(json!({}))]));
    state["notices"] = json!([
        {"id": "a", "seq": 1, "at": ago(9), "kind": "page", "title": "Flat in Lyon",
            "text": "1 suits, 3 to check.", "bad": false, "missions": ["m1"]},
        {"id": "b", "seq": 2, "at": ago(8), "kind": "page", "title": "Gone", "text": "x", "bad": false,
            "missions": ["m7"]}]);
    state["readThrough"] = json!(2);
    let mut client = opened(WIDE, state);
    assert!(client.shows("Mission") && !client.has_named("Open the mission, Gone"));
    client.picture("mission-notice");
    client.click_named("Open the mission, Flat in Lyon");
    client.steps(3);
    serve(&mut client);
    assert!(client.shows("Suits (1)"));
}

/// What is told of `mission`, by its number.
fn of_mission(seq: u64, mission: &str) -> Value {
    json!({"id": format!("n{seq}"), "seq": seq, "at": ago(9), "kind": "page", "title": "Flat in Lyon",
        "text": "1 suits.", "bad": false, "missions": [mission]})
}

/// Answers what a mission's page asks; returns what was marked as read meanwhile.
fn marked(client: &mut Client) -> Vec<Value> {
    let mut marked = Vec::new();
    client.steps(3);
    loop {
        let asked = requests(client);
        if asked.is_empty() {
            return marked;
        }
        for (method, key, input) in asked {
            let marks = method == "bot.markRead";
            let answer = if marks {
                json!({})
            } else {
                answer_to(method, &input)
            };
            client.answer(&key, Ok(answer));
            marked.extend(marks.then_some(input));
        }
    }
}

/// An alert leads to its mission, whose page hides what else the Bot said: that stays to be read.
#[test]
fn an_alert_opens_its_mission_and_marks_what_is_of_it_alone() {
    let mut state = holding(json!([line(json!({})), line(json!({"id": "m2"}))]));
    let price = json!({"id": "n1", "seq": 1, "at": ago(10), "kind": "price", "title": "Television",
        "text": "549", "bad": false});
    state["notices"] = json!([price, of_mission(2, "m1"), of_mission(3, "m2")]);
    state["readThrough"] = json!(0);
    let mut client = waiting(WIDE);
    client.answer(STREAM, Ok(state.clone()));
    client.app().open_alert(Opens::Mission("m1".into()));
    assert_eq!(marked(&mut client), [json!({"id": "n2"})]);
    assert!(client.shows("Suits (1)"));

    // What it tells while its page shows is read there.
    let notices = state["notices"].as_array_mut().expect("a list");
    notices[1]["read"] = json!(true);
    notices.push(of_mission(4, "m1"));
    client.answer(STREAM, Ok(state));
    assert_eq!(marked(&mut client), [json!({"id": "n4"})]);

    // Erased since, it would open on nothing: the Bot's page has what was said.
    client.app().open_alert(Opens::Mission("gone".into()));
    assert_eq!(marked(&mut client), [json!({"seq": 4})]);
    assert!(client.shows("Television"));
}

/// What is being typed stays on the screen, over the mission that it changes: what the alert told of
/// was not seen.
#[test]
fn an_alert_leaves_a_form_that_is_open_where_it_is() {
    for opens in [Opens::Mission("m2".into()), Opens::Bot] {
        let mut state = holding(json!([line(json!({})), line(json!({"id": "m2"}))]));
        state["notices"] = json!([]);
        let mut client = opened(WIDE, state.clone());
        client.app().open_mission("m1");
        assert!(marked(&mut client).is_empty());
        client.click("Change");
        state["notices"] = json!([of_mission(1, "m2")]);
        state["readThrough"] = json!(0);
        client.answer(STREAM, Ok(state));
        client.app().open_alert(opens);
        assert!(marked(&mut client).is_empty());
        assert!(client.shows("Change the mission"));
        client.click("Cancel");
        assert!(marked(&mut client).is_empty());
        assert_eq!(client.app().bot.badge().as_deref(), Some("1 new"));
    }
}

#[test]
fn what_cannot_be_read_is_said_and_breaks_nothing() {
    let strange = json!([{"id": "m1", "title": ["x"], "state": 4, "version": "x", "halt": 3,
        "counts": {"suits": -1, "check": "x"}, "endsAt": "soon"}, 3, null, {"id": 4}]);
    let mut client = opened(WIDE, holding(strange));
    client.click("A mission");
    client.steps(3);
    for (_, key, _) in requests(&mut client) {
        client.answer(&key, Ok(json!("no answer")));
    }
    client.steps(3);
    assert!(client.mentions("Could not read this. The server's answer"));
    assert_eq!(client.sent(), [], "it is not insisted on");
    assert!(
        !usable(&client, "Change"),
        "a form filled from nothing would change all of it"
    );
    client.picture("mission-malformed");
    client.click("Try again");
    client.steps(3);
    assert_eq!(requests(&mut client).len(), 4);
}

#[test]
fn it_fits_every_width_with_long_and_right_to_left_texts() {
    let long = "A very long title that goes on and on, ".repeat(12);
    let word = "x".repeat(400);
    let arabic = "شقة من غرفتين في ليون مع مصعد وشرفة صغيرة ".repeat(6);
    for text in [&long, &word, &arabic] {
        for size in [Vec2::new(360.0, 640.0), Vec2::new(767.0, 700.0), WIDE] {
            let named = line(json!({"title": text, "halt": {"kind": "unread", "why": text}}));
            let mut client = opened(size, holding(json!([named])));
            stays_inside(&client, "the list");
            client.app().open_mission("m1");
            client.steps(3);
            for (method, key, input) in requests(&mut client) {
                let answer = match method {
                    "bot.missionItems" => {
                        json!({"items": [item(1, "suits", &format!("{text} | {text}"),
                        verdict(json!(5), text, text))]})
                    }
                    _ => answer_to(method, &input),
                };
                client.answer(&key, Ok(answer));
            }
            client.steps(3);
            stays_inside(&client, &format!("the page at {}", size.x));
            client.picture("mission-long");
            let mut read = list(3);
            // Its title is not long: the field of the name, which takes it, scrolls to its end.
            read["cut"] = json!(text);
            read["first"][0]["text"] = json!(format!("{text} | {text}"));
            let client = agreeing(size, holding(json!([])), read);
            stays_inside(&client, &format!("the agreement at {}", size.x));
        }
    }
}

/// The last of the currencies is within reach in the smallest window.
#[test]
fn every_currency_can_be_chosen_in_a_small_window() {
    let mut client = opened(Vec2::new(360.0, 480.0), holding(json!([])));
    client.click_named("New mission");
    serve(&mut client);
    // It is under what the window shows: the keyboard brings it there.
    let reached = client.tabs(3);
    assert_eq!(reached.last().map(String::as_str), Some("Its currency"));
    client.press(Key::Space);
    client.steps(3);
    client.picture("mission-currency");
    client.type_text("rand");
    client.picture("mission-currency-sought");
    client.press(Key::Enter);
    client.steps(3);
    assert!(client.shows("ZAR, rand") && client.shows("Address of the list"));
}
