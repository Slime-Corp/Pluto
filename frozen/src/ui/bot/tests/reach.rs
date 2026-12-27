//! The keyboard, a screen reader, long lists and a page at rest.

use std::time::Duration;

use eframe::egui::Key;
use eframe::egui::accesskit::Toggled;
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use super::{NARROW, STREAM, WIDE, ago, asked, opened, told};
use crate::app::Page;
use crate::ui::settings_parts::testing::Client;

/// As full as the server lets it be: 100 follows, 200 notices, 300 entries.
fn full() -> Value {
    let watch = json!({"type": "page", "url": "https://example.org/", "when": {"type": "changes"},
        "everyMinutes": 60});
    let follow = |place: i64| {
        json!({"id": format!("f{place}"), "title": format!("Follow {place}"), "state": "same",
            "say": "Nothing new", "lookedAt": ago(5), "nextAt": ago(-55), "watch": watch})
    };
    let notice = |place: i64| {
        json!({"id": format!("n{place}"), "seq": place + 1, "at": ago(20 * (200 - place)),
            "kind": "page", "followId": format!("f{}", place % 100),
            "title": format!("Notice {place}"), "text": "It changed. ".repeat(20), "bad": false,
            "url": "https://example.org/"})
    };
    let entry = |place: i64| {
        json!({"at": ago(10 * place), "title": format!("Entry {place}"), "outcome": "same",
            "detail": ""})
    };
    json!({"paused": false, "readThrough": 200, "follows": (0..100).map(follow).collect::<Vec<_>>(),
        "notices": (0..200).map(notice).collect::<Vec<_>>(),
        "journal": (0..300).map(entry).collect::<Vec<_>>()})
}

/// Tab goes on until the control that a screen reader calls `name`.
#[track_caller]
fn tab_to(client: &mut Client, name: &str) {
    let mut reached = Vec::new();
    for _ in 0..60 {
        let at = client.tabs(1).remove(0);
        if at == name {
            return;
        }
        reached.push(at);
    }
    panic!("no {name} among {reached:?}");
}

#[test]
fn the_keyboard_goes_through_the_page_in_the_order_it_is_read() {
    let mut client = opened(WIDE, told());
    client.app().sidebar_open = false;
    client.steps(3);
    tab_to(&mut client, "Pause");
    assert_eq!(
        client.tabs(9),
        [
            "Follow something",
            "Open the page, T3 Code 0.1.17 is out",
            "Open the thread, Fix the build",
            "Open the page, Tests of uwui, on main",
            "Follows",
            "Journal",
            "Actions for Tests of uwui, on main",
            "Actions for New versions of T3 Code",
            "Actions for Glass: the blur",
        ]
    );
}

#[test]
fn the_menu_of_what_is_followed_answers_to_the_keys() {
    let mut client = opened(WIDE, told());
    let button = "Actions for New versions of T3 Code";
    tab_to(&mut client, button);
    client.press(Key::Enter);
    assert!(client.shows("Look now"));
    assert_eq!(client.sent(), [], "the press that opened it chose nothing");
    client.press(Key::Escape);
    client.steps(2);
    assert!(!client.shows("Look now"));
    assert_eq!(client.focused().as_deref(), Some(button));
    assert_eq!(client.app().page, Some(Page::Bot));
    client.press(Key::Space);
    client.press(Key::ArrowDown);
    client.press(Key::ArrowDown);
    client.press(Key::ArrowDown);
    client.press(Key::Enter);
    let (_, input) = asked(&mut client, "bot.unfollow");
    assert_eq!(input, json!({"id": "f2"}));
}

/// The dialog has the keyboard from its first control to its last, and gives it back.
#[test]
fn the_form_is_filled_with_the_keys_alone() {
    let mut client = opened(WIDE, told());
    tab_to(&mut client, "Follow something");
    client.press(Key::Enter);
    client.steps(3);
    assert_eq!(client.focused().as_deref(), Some("Thread"));
    tab_to(&mut client, "Tests");
    client.press(Key::Space);
    tab_to(&mut client, "Repository");
    client.type_text("owner/uwui");
    tab_to(&mut client, "Look every");
    client.press(Key::Enter);
    client.press(Key::Escape);
    assert_eq!(client.focused().as_deref(), Some("Look every"));
    tab_to(&mut client, "Follow");
    client.press(Key::Enter);
    let (key, input) = asked(&mut client, "bot.follow");
    assert_eq!(input["watch"]["repository"], "owner/uwui");
    client.answer(&key, Err("Not now"));
    client.press(Key::Escape);
    client.steps(3);
    assert!(!client.shows("What to follow"));
}

#[test]
fn the_row_and_the_page_are_reached_by_the_keyboard() {
    let mut client = opened(WIDE, told());
    client.app().page = Some(Page::Workflows);
    client.steps(3);
    tab_to(&mut client, "New thread");
    assert_eq!(client.tabs(1), ["Bot"]);
    client.press(Key::Enter);
    assert_eq!(client.app().page, Some(Page::Bot));
}

/// What a screen reader says of what is drawn: whole, with the word of each mark.
#[test]
fn a_screen_reader_hears_all_that_is_drawn() {
    let mut state = told();
    let long = "A very long title that goes on and on, ".repeat(12);
    state["follows"][0]["title"] = json!(long);
    let mut client = opened(WIDE, state);
    let heard = |client: &Client, name: &str| {
        let found = client.harness.query_all_by_label(name).count();
        assert!(found > 0, "{name} is not said");
    };
    for name in [
        long.trim(),
        "Failing on Windows",
        "Changed \u{b7} looked 5m ago \u{b7} next in 10m",
        "Could not look \u{b7} looked 3h ago \u{b7} next in 1h",
        "Tests, owner/uwui, main",
        "Problem",
        &super::day(5),
        "It has finished.",
        "Follows 5 things",
    ] {
        heard(&client, name);
    }
    let tab = client.named("Follows");
    assert_eq!(tab.accesskit_node().toggled(), Some(Toggled::True));
    client.click_named("Journal");
    for name in ["Changed: Failing on Windows", "Started"] {
        heard(&client, name);
    }
    // A failure of the form is said as it comes.
    client.click_named("Follow something");
    client.click("Follow");
    heard(&client, "Choose the thread to follow.");
}

/// The rows out of sight are neither laid out nor drawn, and the arrows bring them into view.
#[test]
fn long_lists_draw_what_is_in_sight() {
    let mut client = opened(WIDE, full());
    client.steps(5);
    let count = |client: &Client, start: &str| {
        let texts = client.texts().into_iter();
        texts.filter(|(text, _)| text.starts_with(start)).count()
    };
    assert!(client.shows("Notice 199"), "{:?}", client.texts());
    let (notices, follows) = (count(&client, "Notice "), count(&client, "Follow "));
    assert!((3..20).contains(&notices), "{notices}");
    assert!((5..25).contains(&follows), "{follows}");
    client.click_named("Journal");
    let entries = count(&client, "Entry ");
    assert!((8..40).contains(&entries), "{entries}");
    assert!(client.shows("Entry 0"));

    let mut state = full();
    state["notices"] = json!([]);
    let mut client = opened(WIDE, state);
    client.click_named("Journal");
    tab_to(&mut client, "Journal");
    client.press(Key::Tab);
    assert_eq!(
        client.focused().as_deref(),
        Some("Journal"),
        "the list itself"
    );
    client.press(Key::End);
    client.steps(5);
    assert!(client.shows("Entry 299"), "{:?}", client.texts());
    client.press(Key::Home);
    client.steps(5);
    assert!(client.shows("Entry 0"));

    // Tab goes through what is followed, one after the other, out of the view as well.
    client.click_named("Follows");
    tab_to(&mut client, "Actions for Follow 0");
    for place in 1..40 {
        let name = format!("Actions for Follow {place}");
        assert_eq!(client.tabs(1), [name]);
    }
}

/// How many frames the client asks for in five minutes, once nothing happens to it.
fn frames_at_rest(client: &mut Client) -> u32 {
    let mut wait = client.rest();
    let mut left = Duration::from_secs(300);
    let mut frames = 0;
    while wait <= left {
        left -= wait;
        frames += 1;
        assert!(frames < 100, "{left:?} left, the next in {wait:?}");
        wait = client.frame(wait.as_secs_f64());
    }
    frames
}

/// Nothing asks for a frame but the whole window's, twice a minute, which turns the times too.
#[test]
fn a_page_at_rest_draws_nothing_more() {
    for size in [WIDE, NARROW] {
        let mut client = opened(size, json!({}));
        assert_eq!(frames_at_rest(&mut client), 10, "nothing followed");
        client.answer(STREAM, Ok(told()));
        // One is being looked at: nothing turns.
        assert_eq!(frames_at_rest(&mut client), 10);
        client.click_named("Journal");
        assert_eq!(frames_at_rest(&mut client), 10, "the journal");
        client.click_named("Follow something");
        // No text field is chosen: no cursor blinks.
        assert_eq!(frames_at_rest(&mut client), 10, "the form");
        client.press(Key::Escape);
        // Another page shows, and the state is still followed.
        client.app().page = Some(Page::Workflows);
        client.answer(STREAM, Ok(full()));
        assert_eq!(frames_at_rest(&mut client), 10, "the row");
        let mut state = full();
        state["paused"] = json!(true);
        let mut client = opened(size, state);
        assert_eq!(
            frames_at_rest(&mut client),
            10,
            "paused, as full as it gets"
        );
        client.lose_connection();
        assert_eq!(frames_at_rest(&mut client), 10, "away");
    }
}
