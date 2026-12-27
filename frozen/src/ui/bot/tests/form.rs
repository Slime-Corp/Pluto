//! The form as it is typed in: what each kind sends, the limits it says first, and what becomes of
//! it when the server refuses it or goes away.

use eframe::egui::{Key, Modifiers, Vec2};
use serde_json::{Value, json};

use super::{NARROW, STREAM, WIDE, asked, choose, opened, stays_inside, told, usable};
use crate::ui::chat::read_time_zone;
use crate::ui::settings_parts::testing::Client;

/// High enough for the whole form of any kind.
const TALL: Vec2 = Vec2::new(1000.0, 1000.0);
const TITLE: &str = "optional, 120 characters at most";

/// The page with the form open on `kind`.
fn form(size: Vec2, kind: &str) -> Client {
    let mut client = opened(size, told());
    client.click_named("Follow something");
    if kind != "Thread" {
        client.click_named(kind);
    }
    client
}

/// The text field that a screen reader calls `name` holds `text`, and nothing else.
fn fill(client: &mut Client, name: &str, text: &str) {
    client.click_named(name);
    let harness = &mut client.harness;
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    client.steps(1);
    client.press(Key::Backspace);
    if !text.is_empty() {
        client.type_text(text);
    }
}

/// Sends the form. Returns the key of its request and what is to be followed.
#[track_caller]
fn send(client: &mut Client) -> (String, Value) {
    client.click("Follow");
    asked(client, "bot.follow")
}

/// The same, once the server refused it: the form is there to go on with.
#[track_caller]
fn sent(client: &mut Client) -> Value {
    let (key, input) = send(client);
    client.answer(&key, Err("Not now"));
    input
}

#[test]
fn a_page_is_followed_as_it_was_typed() {
    let mut client = form(TALL, "Page");
    assert!(client.shows("from 15 minutes to 7 days") && client.shows(TITLE));
    fill(&mut client, "Address", "example.org/releases");
    let url = "https://example.org/releases";
    let changes = json!({"type": "page", "url": url, "when": {"type": "changes"},
        "everyMinutes": 60});
    assert_eq!(sent(&mut client), json!({"watch": changes}));
    assert!(!client.has_named("The text to look for"));
    client.click_named("It shows a text");
    assert!(client.shows("200 characters at most"));
    fill(&mut client, "The text to look for", "In stock");
    client.click_named("Look every");
    client.click("6 hours");
    fill(&mut client, "Name", "The shop");
    let shows = json!({"type": "page", "url": url, "when": {"type": "shows",
        "text": "In stock"}, "everyMinutes": 360});
    let named = json!({"title": "The shop", "watch": shows});
    assert_eq!(sent(&mut client), named);
    client.click_named("It stops showing a text");
    let stops = json!({"type": "stopsShowing", "text": "In stock"});
    assert_eq!(sent(&mut client)["watch"]["when"], stops);
}

/// Return in a line of the form sends it, once: its button needs no pointer.
#[test]
fn return_sends_what_was_typed() {
    let mut client = form(TALL, "Page");
    fill(&mut client, "Address", "example.org/releases");
    client.press(Key::Enter);
    let (key, input) = asked(&mut client, "bot.follow");
    assert_eq!(input["watch"]["url"], "https://example.org/releases");
    // It is on its way: nothing more leaves.
    client.press(Key::Enter);
    assert!(client.shows("Sending\u{2026}"));
    client.answer(&key, Err("Not now"));
    // On a button, it presses that one.
    client.click_named("It shows a text");
    client.press(Key::Enter);
    assert!(client.shows("Not now"), "nothing was sent");
}

#[test]
fn a_price_and_releases_are_followed_as_they_were_typed() {
    let mut client = form(TALL, "Price");
    fill(&mut client, "Address", "https://shop.example/tv");
    let any = json!({"type": "price", "url": "https://shop.example/tv", "everyMinutes": 360});
    assert_eq!(sent(&mut client), json!({"watch": any}));
    fill(&mut client, "Tell me under", "599,90");
    assert_eq!(sent(&mut client)["watch"]["below"], json!(599.9));

    // What was typed goes with the next kind, where it means the same.
    client.click_named("Releases");
    let releases = json!({"type": "release", "url": "https://shop.example/tv",
        "previews": false, "everyMinutes": 240});
    assert_eq!(sent(&mut client), json!({"watch": releases}));
    client.click_named("Previews too");
    assert_eq!(sent(&mut client)["watch"]["previews"], true);
}

#[test]
fn tests_are_followed_as_they_were_typed() {
    let mut client = form(TALL, "Tests");
    assert!(client.shows("from 5 minutes to 7 days"));
    fill(&mut client, "Repository", "owner/uwui");
    let tests = json!({"type": "tests", "repository": "owner/uwui", "everyMinutes": 15});
    assert_eq!(sent(&mut client), json!({"watch": tests}));
    fill(&mut client, "Branch", "main");
    client.click_named("Look every");
    client.click("5 minutes");
    let watch = &sent(&mut client)["watch"];
    assert_eq!(
        (&watch["branch"], &watch["everyMinutes"]),
        (&json!("main"), &json!(5))
    );
}

/// The day and the hour are this computer's, whose time zone the form shows.
#[test]
fn a_reminder_is_set_in_the_time_of_this_computer() {
    let mut client = form(TALL, "Reminder");
    assert!(!client.has_named("Look every"), "it looks at nothing");
    fill(&mut client, "Remind me", "To call the garage");
    fill(&mut client, "Day", "2035-01-31");
    fill(&mut client, "Hour", "14:30");
    client.click_named("Every week");
    let Some(zone) = read_time_zone() else {
        // A machine that does not name it cannot say when that is.
        client.click("Follow");
        assert_eq!(client.sent(), []);
        let why = "Pluto cannot read the time zone of this computer.";
        assert!(client.has_named(why), "{:?}", client.texts());
        return;
    };
    assert!(client.shows(&zone));
    // As if the computer had been in another zone when the form opened.
    let open = client.app().bot.form.as_mut().expect("the form");
    open.zone = Some("Mars/Olympus".into());
    let watch = &sent(&mut client)["watch"];
    assert_eq!(watch["type"], "reminder");
    assert_eq!(watch["text"], "To call the garage");
    assert_eq!(
        (&watch["repeat"], &watch["timeZone"]),
        (&json!("weekly"), &json!(zone))
    );
    let at = crate::timeline::parse_time(watch["at"].as_str().expect("a time"));
    let at = at.expect("a time").with_timezone(&chrono::Local);
    assert_eq!(at.format("%Y-%m-%d %H:%M").to_string(), "2035-01-31 14:30");
}

/// As after a journey: `TZ` names another zone than the system's setting, or none that has a name.
/// The program reads it as it starts, so each is another run of this one test. The offsets say that
/// `chrono` reads the hours in the zone that is named.
#[test]
fn a_reminders_zone_is_the_one_its_hour_was_read_in() {
    const NAME: &str = "PLUTO_TEST_ZONE_NAME";
    const OFFSET: &str = "PLUTO_TEST_ZONE_OFFSET";
    if let (Ok(name), Ok(offset)) = (std::env::var(NAME), std::env::var(OFFSET)) {
        assert_eq!(read_time_zone().unwrap_or_default(), name);
        let noon = "2035-01-31T12:00:00Z".parse::<chrono::DateTime<chrono::Local>>();
        let read = noon.expect("a time").offset().to_string();
        assert!(offset.is_empty() || read == offset, "{read}");
        a_reminder_is_set_in_the_time_of_this_computer();
        return;
    }
    if pluto_core::time_zone::name(Some("Asia/Tokyo"), || None).is_none() {
        // Without the tz database, no zone is known by its name here.
        return;
    }
    let test = std::thread::current();
    let program = std::env::current_exe().expect("this program");
    for (tz, name, offset) in [
        ("Asia/Tokyo", "Asia/Tokyo", "+09:00"),
        (":America/St_Johns", "America/St_Johns", "-03:30"),
        ("", "UTC", "+00:00"),
        ("<+11>-11:17", "", "+11:17"),
        // Here `chrono` takes another zone, which depends on the computer.
        ("Mars/Olympus", "", ""),
    ] {
        let run = std::process::Command::new(&program)
            .args([test.name().expect("a name"), "--exact"])
            .env(NAME, name)
            .env(OFFSET, offset)
            .env("TZ", tz)
            .output()
            .expect("it runs");
        let said = String::from_utf8_lossy(&run.stdout);
        assert!(
            run.status.success() && said.contains("1 passed"),
            "{tz}: {said}"
        );
    }
}

#[test]
fn a_thread_is_chosen_in_a_list_that_is_searched() {
    let mut client = form(TALL, "Thread");
    client.click("Follow");
    assert!(client.shows("Choose the thread to follow."));
    assert!(client.shows("Choose a thread"));
    client.click("Choose a thread");
    // One is followed already, and cannot be again.
    assert!(client.shows("Followed"), "{:?}", client.texts());
    client.type_text("glass");
    client.press(Key::Enter);
    assert!(client.shows("Followed"), "the list waits for another");
    for _ in 0..5 {
        client.press(Key::Backspace);
    }
    client.type_text("nothing like that");
    assert!(client.shows("No thread is named so."));
    // Escape closes the list alone, and the keyboard is back where it opened.
    client.press(Key::Escape);
    assert!(!client.shows("No thread is named so."));
    assert_eq!(client.focused().as_deref(), Some("Thread"));
    assert!(client.shows("What to follow"));
    client.press(Key::Enter);
    client.type_text("uwui build");
    client.press(Key::Enter);
    let watch = json!({"type": "thread", "threadId": "t1"});
    assert_eq!(sent(&mut client), json!({"watch": watch}));
}

/// The server's words are shown as they are, and the form is there to be sent again.
#[test]
fn a_refusal_is_shown_and_the_form_kept() {
    let mut client = form(TALL, "Page");
    client.click("Follow");
    assert!(client.shows("Write the address of the page."));
    assert_eq!(client.sent(), []);
    fill(&mut client, "Address", "https://10.0.0.1/");
    let (key, first) = send(&mut client);
    assert!(client.shows("Sending\u{2026}"));
    // It is held until the answer: nothing is typed, sent twice or closed.
    assert!(!usable(&client, "Address") && !usable(&client, "Cancel"));
    client.click("Sending\u{2026}");
    client.press(Key::Escape);
    assert_eq!(client.sent(), []);
    let refusal = "This address is on your own network: the Bot looks at public pages alone.";
    client.answer(&key, Err(refusal));
    assert!(client.shows(refusal) && client.shows("https://10.0.0.1/"));
    assert_eq!(client.toasts(), [""; 0], "it is said once");
    client.picture("form-refused");
    let (key, again) = send(&mut client);
    assert_eq!(first, again);
    assert!(!client.shows(refusal));
    client.answer(&key, Ok(json!({"id": "f7"})));
    assert!(!client.shows("What to follow"), "it is done");
    assert_eq!(client.focused().as_deref(), None);
}

#[test]
fn a_cut_keeps_the_form_until_it_can_be_sent() {
    let mut client = form(TALL, "Page");
    fill(&mut client, "Address", "https://example.org/");
    let (_, first) = send(&mut client);
    client.lose_connection();
    client.sent();
    assert!(client.mentions("The connection dropped before the server answered"));
    assert!(client.mentions("Not connected: this can be sent once"));
    assert!(!usable(&client, "Follow"));
    assert_eq!(client.toasts(), [""; 0], "the form says it");
    fill(&mut client, "Name", "Example");
    client.reconnect();
    assert!(!usable(&client, "Follow"), "the state did not come yet");
    client.answer(STREAM, Ok(told()));
    client.sent();
    let (key, again) = send(&mut client);
    assert_eq!(first["watch"], again["watch"]);
    assert_eq!(again["title"], "Example");
    client.answer(&key, Ok(json!({"id": "f7"})));
    assert!(client.app().bot.form.is_none());
}

#[test]
fn what_is_followed_can_be_changed() {
    let mut client = opened(TALL, told());
    choose(&mut client, "Tests of uwui, on main", "Edit\u{2026}");
    assert!(client.shows("Edit what the Bot follows") && client.shows("owner/uwui"));
    assert!(!client.shows("What to follow"), "it stays what it is");
    fill(&mut client, "Branch", "release");
    client.click("Save");
    let (key, input) = asked(&mut client, "bot.edit");
    let watch = json!({"type": "tests", "repository": "owner/uwui", "branch": "release",
        "everyMinutes": 15});
    assert_eq!(input, json!({"id": "f1", "watch": watch}));
    client.answer(&key, Err("The Bot does not follow this any more."));
    assert!(client.shows("The Bot does not follow this any more."));
    fill(&mut client, "Branch", "main");
    fill(&mut client, "Name", "Tests");
    client.click("Save");
    let (key, input) = asked(&mut client, "bot.edit");
    assert_eq!(input, json!({"id": "f1", "title": "Tests"}));
    client.answer(&key, Ok(json!({})));
    assert!(client.app().bot.form.is_none());
    // Without a name, it takes its own again.
    choose(&mut client, "Tests of uwui, on main", "Edit\u{2026}");
    client.click_named("Name");
    client
        .harness
        .key_press_modifiers(Modifiers::COMMAND, Key::A);
    client.press(Key::Delete);
    client.click("Save");
    let (key, input) = asked(&mut client, "bot.edit");
    assert_eq!(input, json!({"id": "f1", "title": ""}));
    client.answer(&key, Ok(json!({})));
    assert!(client.app().bot.form.is_none());
    // Nothing to change asks nothing.
    choose(&mut client, "Ouverture de la billetterie", "Edit\u{2026}");
    assert!(client.shows("Open") && client.shows("1 hour"));
    client.click("Save");
    assert!(client.app().bot.form.is_none());
    assert_eq!(client.sent(), []);
    // A thread that left the list since is said so.
    let mut state = told();
    state["follows"][2]["watch"]["threadId"] = json!("gone");
    let mut client = opened(TALL, state);
    choose(&mut client, "Glass: the blur", "Edit\u{2026}");
    assert!(client.shows("A thread that is no longer in the list"));
}

/// The form says that it is full; the server has the last word.
#[test]
fn a_hundred_things_are_all_that_it_follows() {
    let follow = |place: usize| {
        json!({"id": format!("f{place}"), "title": format!("Thing {place}"), "state": "same",
            "say": "", "watch": {"type": "page", "url": "https://example.org/",
                "when": {"type": "changes"}, "everyMinutes": 60}})
    };
    let ended = |place: usize| {
        let mut follow = follow(place);
        follow["state"] = json!("ended");
        follow
    };
    // What has ended is followed no more.
    let mut state = told();
    state["follows"] = (0..99).map(follow).chain((99..149).map(ended)).collect();
    let mut client = opened(TALL, state.clone());
    client.click_named("Follow something");
    assert!(!client.mentions("things at most"));
    state["follows"] = (0..100).map(follow).chain((100..150).map(ended)).collect();
    client.answer(STREAM, Ok(state));
    let full = "The Bot follows 100 things at most: stop following one of them first.";
    assert!(client.shows(full), "{:?}", client.texts());
    client.click_named("Cancel");
    choose(&mut client, "Thing 0", "Edit\u{2026}");
    assert!(!client.shows(full), "one that is there can be changed");
}

/// The pictures to look at: every kind, in a wide and in a narrow window.
#[test]
fn the_form_in_pictures() {
    let kinds = ["Thread", "Page", "Price", "Releases", "Tests", "Reminder"];
    for size in [WIDE, NARROW] {
        for kind in kinds {
            let mut client = form(size, kind);
            if kind == "Page" {
                client.click_named("It shows a text");
            }
            stays_inside(&client, kind);
            client.picture(&format!("form-{}", kind.to_lowercase()));
            if kind == "Thread" {
                client.click("Choose a thread");
                client.picture("form-choosing");
            }
        }
        let mut client = form(size, "Page");
        client.click("Follow");
        client.click_named("Look every");
        client.picture("form-every");
    }
}
