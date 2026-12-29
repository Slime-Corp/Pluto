//! Comments on a page that the test's browser shows, before a server that answers what a test says.

use std::sync::Arc;

use base64::Engine as _;
use eframe::egui::{self, Color32, ColorImage, Pos2};
use pluto_core::library_made::comments::Area;
use serde_json::{Value, json};

use super::super::LIVE;
use super::super::tests::{asked, given, key_of, showing};
use super::page::cut;
use super::*;
use crate::app::Page;
use crate::preview::{FakeBrowser, Located};
use crate::ui::settings_parts::testing::{Client, Sent};

const LOST: &str = "The connection was lost.";

fn comment(id: &str, more: Value) -> Value {
    let mut comment = json!({"id": id, "at": "2026-12-28T10:00:00.000Z", "text": "Bigger",
        "file": "index.html", "width": 800, "state": "toSend",
        "box": {"x": 0, "y": 0, "width": 10, "height": 10},
        "element": {"selector": "#title", "tag": "h1", "text": "Welcome"}});
    let more = more.as_object().unwrap().clone();
    comment.as_object_mut().unwrap().extend(more);
    comment
}

fn list(comments: &[Value]) -> Result<Value, &'static str> {
    Ok(json!({"comments": comments}))
}

/// The design open on its page, drawn, with `comments`, and the panel open.
fn commented(comments: &[Value]) -> (Client, FakeBrowser, u64) {
    let (mut client, browser) = showing();
    client.app().allow_turn_starts();
    client.answer(LIVE, Ok(json!(2)));
    let (key, input) = asked(&mut client, "libraryMade.comments");
    assert_eq!(input, json!({"id": "design:p"}));
    client.answer(&key, list(comments));
    client.click_named("Comments");
    let tab = client.app().library.tabs().next().expect("a page");
    draw(&mut client, &browser, tab, 1);
    (client, browser, tab)
}

/// The page is drawn, as the document `documents` of its tab.
fn draw(client: &mut Client, browser: &FakeBrowser, tab: u64, documents: u64) {
    browser.change(tab, |tab| {
        tab.documents = documents;
        tab.frame = Some(Arc::new(ColorImage::filled([800, 600], Color32::RED)));
        tab.frame_seq += 1;
        tab.display_size = Some((800.0, 600.0));
        tab.content_width = Some((800.0, 800.0));
    });
    client.steps(3);
}

/// What the page says of the element that was picked.
fn told(region: Value) -> Value {
    json!({"x": 100, "y": 50, "width": 200, "height": 100, "region": region, "scrollX": 0,
        "scrollY": 0, "pageWidth": 800, "tag": "h1", "selector": "#title", "text": "Welcome",
        "html": "<h1>Welcome</h1>", "styles": "color: red;"})
}

/// Clicks the page, which answers with its title, then writes `text`.
fn write(client: &mut Client, browser: &FakeBrowser, tab: u64, text: &str) {
    browser.comments();
    client.click_at(Pos2::new(300.0, 400.0));
    let (picked, _) = browser.comments();
    assert!(matches!(picked[..], [(.., None)]), "{picked:?}");
    browser.change(tab, |tab| tab.picked.push(told(json!(null))));
    client.steps(3);
    assert!(client.shows("On h1 \u{201c}Welcome\u{201d}"));
    client.type_text(text);
}

/// Clicks "Add comment", and waits for its picture; the key and the input of the request.
fn add(client: &mut Client) -> (String, Value) {
    client.click("Add comment");
    client.wait(|app| {
        let mut calls = app.library.made.calls.values();
        calls.any(|call| matches!(call, Call::AddComment { .. }))
    });
    asked(client, "libraryMade.addComment")
}

#[test]
fn a_comment_is_put_on_an_element_and_kept_once() {
    let (mut client, browser, tab) = commented(&[]);
    assert!(client.shows("Click an element, or drag over a part of the page."));
    write(&mut client, &browser, tab, "Bigger");
    client.picture("library-made-comment");
    let (key, input) = add(&mut client);
    let first = input["comment"].clone();
    assert_eq!(input["id"], "design:p");
    assert_eq!(
        (&first["text"], &first["file"]),
        (&json!("Bigger"), &json!("index.html"))
    );
    assert_eq!(
        first["box"],
        json!({"x": 100.0, "y": 50.0, "width": 200.0, "height": 100.0})
    );
    assert_eq!(first["element"]["selector"], "#title");
    let picture = first["picture"].as_str().expect("a picture");
    let picture = base64::engine::general_purpose::STANDARD.decode(picture);
    let picture = image::load_from_memory(&picture.unwrap()).expect("a PNG");
    assert_eq!((picture.width(), picture.height()), (200, 100));
    // Its answer was cut: the same is asked, under the same name.
    client.answer(&key, Err(LOST));
    assert!(client.shows(LOST) && client.shows("Bigger"));
    let (key, input) = add(&mut client);
    assert_eq!(input["comment"], first);
    let id = first["id"].as_str().unwrap();
    client.answer(&key, list(&[comment(id, json!({}))]));
    assert!(!client.shows("Add comment") && client.shows("1. h1 \u{201c}Welcome\u{201d}"));
    assert!(client.shows("Send 1 comment") && client.shows("Comments (1)"));
}

#[test]
fn a_region_is_drawn_on_the_page() {
    let (mut client, browser, tab) = commented(&[]);
    browser.comments();
    let drag = [(300.0, 300.0), (350.0, 330.0), (420.0, 360.0)].map(Pos2::from);
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    client.harness.event(egui::Event::PointerMoved(drag[0]));
    client.steps(1);
    client.harness.event(button(drag[0], true));
    client.steps(1);
    for at in &drag[1..] {
        client.harness.event(egui::Event::PointerMoved(*at));
        client.steps(1);
    }
    client.harness.event(button(drag[2], false));
    client.steps(2);
    let (picked, _) = browser.comments();
    assert!(
        matches!(picked[..], [(_, _, Some((120.0, 60.0)))]),
        "{picked:?}"
    );
    let region = json!({"x": 150, "y": 100, "width": 50, "height": 25});
    browser.change(tab, |tab| tab.picked.push(told(region)));
    client.steps(3);
    assert!(client.shows("On a part of h1 \u{201c}Welcome\u{201d}"));
    client.type_text("Tighter");
    let (_, input) = add(&mut client);
    let wanted = json!({"x": 0.25, "y": 0.5, "width": 0.25, "height": 0.25});
    assert_eq!(input["comment"]["region"], wanted);
}

#[test]
fn what_is_written_stays_though_the_page_is_left() {
    let (mut client, browser, tab) = commented(&[]);
    write(&mut client, &browser, tab, "Bigger");
    client.click_named("Back to the Library");
    client.click_named("Shop front, Website, First ideas");
    let sent = client.sent();
    let (get, _) = key_of(&sent, "libraryMade.get");
    client.answer(
        &get,
        Ok(super::super::tests::whole(super::super::tests::made(
            "design:p",
            "Shop front",
        ))),
    );
    client.click_named("Comments");
    assert!(client.shows("Bigger"), "{:?}", client.texts());
    // Kept, then written on before the answer came: what is new changes the one that is kept.
    let (key, input) = add(&mut client);
    client.click_named("Comment");
    client.press(egui::Key::End);
    client.type_text(" and red");
    let id = input["comment"]["id"].as_str().unwrap();
    client.answer(&key, list(&[comment(id, json!({}))]));
    client.click("Save");
    let (key, input) = asked(&mut client, "libraryMade.changeComment");
    assert_eq!(
        input,
        json!({"id": "design:p", "comment": id, "text": "Bigger and red"})
    );
    let changed = comment(id, json!({"text": "Bigger and red"}));
    client.answer(&key, list(&[changed]));
    assert!(!client.shows("Save") && client.shows("Bigger and red"));
}

#[test]
fn a_comments_picture_is_loaded_when_it_shows() {
    let pictured = json!({"picture": "/api/library/9/a.png"});
    let (mut client, _browser, _) = commented(&[comment("pictured", pictured)]);
    let key = format!("comment:{}:pictured", client.app().connect.server);
    assert!(attachments::media_state(&key).is_some(), "asked for");
}

#[test]
fn only_the_rows_near_what_is_in_view_are_drawn_again() {
    let many: Vec<_> = (0..300)
        .map(|n| comment(&format!("c{n}"), json!({"text": format!("Remark {n}")})))
        .collect();
    let (mut client, ..) = commented(&many);
    client.steps(2);
    assert!(client.has_named("Comment 1") && !client.has_named("Comment 200"));
    // Their places are kept: the end of the list is where it was.
    let over = client.named("Comment 1").rect().center();
    client.harness.event(egui::Event::PointerMoved(over));
    client.harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::Vec2::new(0.0, -1_000_000.0),
        phase: egui::TouchPhase::Move,
        modifiers: egui::Modifiers::NONE,
    });
    client.steps(20);
    assert!(client.shows("Remark 299") && !client.has_named("Comment 1"));
}

/// What the server gathers for one message.
fn batch(comments: &[Value]) -> Result<Value, &'static str> {
    Ok(
        json!({"threadId": "t1", "messageId": "m1", "commandId": "c1", "title": "Shop front",
        "comments": comments, "left": 0}),
    )
}

#[test]
fn comments_leave_in_one_message_and_are_not_sent_twice() {
    let both = [
        comment("a", json!({})),
        comment("b", json!({"text": "Red"})),
    ];
    let (mut client, _browser, _) = commented(&both);
    client.click("Send 2 comments");
    let (key, input) = asked(&mut client, "libraryMade.gatherComments");
    assert_eq!(input, json!({"id": "design:p"}));
    assert!(client.shows("Sending\u{2026}"));
    client.click("Sending\u{2026}");
    assert_eq!(client.sent(), [], "one message is on its way");
    client.answer(&key, batch(&both));
    let commands = client.commands();
    let [message] = &commands[..] else {
        panic!("one message: {commands:?}")
    };
    assert_eq!(
        (&message["commandId"], &message["messageId"]),
        (&json!("c1"), &json!("m1"))
    );
    assert_eq!(
        (&message["type"], &message["threadId"]),
        (&json!("message.dispatch"), &json!("t1"))
    );
    assert_eq!(message["modelSelection"]["instanceId"], "codex");
    client.answer_command("c1", Ok(()));
    assert_eq!(client.toasts(), ["Comments sent"]);
    let (key, _) = asked(&mut client, "libraryMade.comments");
    let sent = json!({"state": "sent", "sentAt": "2026-12-28T10:00:00.000Z"});
    client.answer(
        &key,
        list(&[comment("a", sent.clone()), comment("b", sent)]),
    );
    assert!(client.shows("Comments") && !client.mentions("Send "));
}

#[test]
fn a_message_that_is_refused_gives_its_comments_back() {
    let one = [comment("a", json!({}))];
    let (mut client, _browser, _) = commented(&one);
    client.click("Send 1 comment");
    let (key, _) = asked(&mut client, "libraryMade.gatherComments");
    client.answer(&key, batch(&one));
    client.answer_command("c1", Err("The agent is gone."));
    assert_eq!(client.toasts(), ["Comments not sent"]);
    let (key, input) = asked(&mut client, "libraryMade.releaseComments");
    assert_eq!(input, json!({"id": "design:p", "messageId": "m1"}));
    client.answer(&key, list(&one));
    assert!(client.shows("Send 1 comment"));
    // The images of another one could not be stored: nothing left.
    client.click("Send 1 comment");
    let (key, _) = asked(&mut client, "libraryMade.gatherComments");
    client.answer(&key, batch(&[comment("a", json!({"picture": "QUJD"}))]));
    assert_eq!(client.commands(), [json!(null); 0]);
    client.answer("persist:m1", Err("The disk is full."));
    asked(&mut client, "libraryMade.releaseComments");
}

#[test]
fn a_conversation_that_is_not_listed_is_sent_nothing() {
    let one = [comment("a", json!({}))];
    let (mut client, _browser, _) = commented(&one);
    client.click("Send 1 comment");
    let (key, _) = asked(&mut client, "libraryMade.gatherComments");
    let mut other = batch(&one).unwrap();
    other["threadId"] = json!("gone");
    client.answer(&key, Ok(other));
    asked(&mut client, "libraryMade.releaseComments");
    assert_eq!(client.toasts(), ["Comments not sent"]);
}

#[test]
fn a_message_that_was_cut_is_sent_again_and_its_comments_do_not_change() {
    let (mut client, _browser, _) = commented(&[comment("a", json!({"state": "sending"}))]);
    assert!(client.shows("Its message was cut: send it again"));
    assert!(!client.has_named("Change comment 1") && !client.has_named("Remove comment 1"));
    client.click("Send again");
    asked(&mut client, "libraryMade.gatherComments");
    client.lose_connection();
    assert!(
        client.shows("Send again"),
        "nothing waits for an answer that will not come"
    );
}

/// Answers the last lookup with `places`.
fn place(client: &mut Client, browser: &FakeBrowser, tab: u64, places: Option<Value>) {
    client.pass(1.0);
    let (_, looks) = browser.comments();
    let (asked, ..) = looks.last().expect("a lookup").clone();
    browser.change(tab, |tab| tab.located = Some(Located { asked, places }));
    client.steps(3);
}

#[test]
fn a_page_that_stops_answering_says_nothing_and_is_not_asked_at_each_frame() {
    let (mut client, browser, tab) = commented(&[comment("a", json!({}))]);
    place(&mut client, &browser, tab, Some(json!([["a", null]])));
    assert!(client.mentions("Its element is gone"));
    draw(&mut client, &browser, tab, 1);
    place(&mut client, &browser, tab, None);
    assert!(!client.mentions("gone"));
    // An animation: the page has another frame at each of the window's. Each lookup is answered at
    // once, with nothing.
    let now = |client: &Client| client.harness.ctx.input(|input| input.time);
    let (mut looks, start) = (0, now(&client));
    for _ in 0..100 {
        let asked = browser.comments().1.last().map(|(asked, ..)| *asked);
        looks += i32::from(asked.is_some());
        browser.change(tab, |tab| {
            tab.frame_seq += 1;
            if let Some(asked) = asked {
                let places = None;
                tab.located = Some(Located { asked, places });
            }
        });
        client.pass(0.01);
    }
    let most = (now(&client) - start) * 4.0 + 1.0;
    assert!(looks > 2 && f64::from(looks) <= most, "{looks} of {most}");
    // One that does not answer at all, not even that it cannot.
    draw(&mut client, &browser, tab, 1);
    place(&mut client, &browser, tab, Some(json!([["a", null]])));
    draw(&mut client, &browser, tab, 1);
    client.pass(1.0);
    assert!(client.mentions("Its element is gone"));
    client.pass(6.0);
    assert!(!client.mentions("gone"));
}

#[test]
fn a_window_at_rest_wakes_to_drop_what_a_silent_page_said() {
    let (mut client, browser, tab) = commented(&[comment("a", json!({}))]);
    place(&mut client, &browser, tab, Some(json!([["a", null]])));
    client.pass(1.0);
    browser.comments();
    browser.change(tab, |tab| tab.frame_seq += 1);
    // The frame that asks may be the last: nothing else moves.
    let rest = client.frame(0.02);
    assert_eq!(browser.comments().1.len(), 1);
    assert!(rest <= std::time::Duration::from_secs(5), "{rest:?}");
    // Once answered, it wakes for nothing.
    let (asked, places) = (2, Some(json!([["a", null]])));
    browser.change(tab, |tab| tab.located = Some(Located { asked, places }));
    client.steps(3);
    assert!(client.rest() > std::time::Duration::from_secs(10));
}

#[test]
fn an_answer_that_comes_late_is_read_again() {
    let (mut client, browser, tab) = commented(&[]);
    write(&mut client, &browser, tab, "Bigger");
    let (added, _) = add(&mut client);
    client.answer(LIVE, Ok(json!(3)));
    let (read, _) = asked(&mut client, "libraryMade.comments");
    client.answer(&read, list(&[]));
    client.answer(&added, list(&[comment("new", json!({}))]));
    let (again, _) = asked(&mut client, "libraryMade.comments");
    client.answer(&again, list(&[comment("new", json!({}))]));
    assert!(client.has_named("Comment 1"));
    assert_eq!(client.sent(), []);
}

#[test]
fn an_element_that_is_gone_is_said_and_nothing_is_asked_at_rest() {
    let two = [
        comment("a", json!({})),
        comment("b", json!({"text": "Red"})),
    ];
    let (mut client, browser, tab) = commented(&two);
    assert!(client.shows("To send"));
    // A page that does not answer says nothing.
    place(&mut client, &browser, tab, None);
    assert!(!client.mentions("gone") && !client.has_named("Comment 1 on the page"));
    draw(&mut client, &browser, tab, 1);
    let at = json!({"x": 40, "y": 60, "width": 100, "height": 20});
    place(
        &mut client,
        &browser,
        tab,
        Some(json!([["a", at], ["b", null]])),
    );
    client.picture("library-made-comments");
    assert!(client.has_named("Comment 1 on the page"));
    assert!(!client.has_named("Comment 2 on the page"));
    assert!(client.shows("To send \u{b7} Its element is gone"));
    client.pass(20.0);
    assert_eq!(browser.comments().1, [], "nothing changed on the page");
    assert!(client.rest() > std::time::Duration::from_secs(1), "at rest");
    // Another document: until it answers, nothing is said to be gone.
    draw(&mut client, &browser, tab, 2);
    assert!(!client.mentions("gone"));
    let hidden = json!({"x": 0, "y": 0, "width": 0, "height": 0});
    place(
        &mut client,
        &browser,
        tab,
        Some(json!([["a", at], ["b", hidden]])),
    );
    assert!(client.shows("To send \u{b7} Hidden at this width"));
}

#[test]
fn a_comment_leads_to_its_place_in_its_own_file() {
    let other = json!({"file": "about.html"});
    let two = [comment("a", json!({})), comment("b", other)];
    let (mut client, browser, tab) = commented(&two);
    place(&mut client, &browser, tab, Some(json!([["a", null]])));
    assert!(client.shows("To send \u{b7} about.html"));
    client.click_named("Comment 1");
    client.pass(1.0);
    let (_, looks) = browser.comments();
    assert_eq!(looks.last().unwrap().2.as_deref(), Some("a"));
    client.click_named("Remove comment 2");
    client.press(egui::Key::Tab);
    client.press(egui::Key::Enter);
    let (_, input) = asked(&mut client, "libraryMade.removeComment");
    assert_eq!(input, json!({"id": "design:p", "comment": "b"}));
}

#[test]
fn an_older_page_is_not_asked_of_the_elements_of_the_next() {
    let (mut client, browser, tab) = commented(&[comment("a", json!({}))]);
    place(&mut client, &browser, tab, Some(json!([["a", null]])));
    // Written again: another address, whose page has not come yet.
    client.answer(LIVE, Ok(json!(3)));
    let sent = client.sent();
    let mut later = super::super::tests::made("design:p", "Shop front");
    later["at"] = json!("2026-12-02T10:00:00.000Z");
    let (get, _) = key_of(&sent, "libraryMade.get");
    client.answer(&get, Ok(super::super::tests::whole(later)));
    let (open, _) = asked(&mut client, "libraryMade.open");
    client.answer(&open, Ok(given("index.html", 7)));
    browser.comments();
    client.pass(1.0);
    assert_eq!(browser.comments().1, []);
    draw(&mut client, &browser, tab, 2);
    client.pass(1.0);
    assert_eq!(browser.comments().1.len(), 1);
}

#[test]
fn a_server_that_keeps_no_comment_is_asked_none() {
    let (mut client, _browser) = showing();
    let capabilities = json!({"libraryKinds": true, "libraryMade": true});
    client.app().state.config["environment"]["capabilities"] = capabilities;
    client.app().page = Some(Page::Library);
    client.answer(LIVE, Ok(json!(2)));
    let asks = |sent: &Sent| matches!(sent, Sent::Request("libraryMade.comments", ..));
    assert!(!client.sent().iter().any(asks));
    assert!(!client.has_named("Comments"));
}

#[test]
fn the_part_that_is_out_of_the_picture_is_cut() {
    let frame = ColorImage::filled([1_600, 1_200], Color32::BLUE);
    let size = |x: f32, y: f32, width: f32, height: f32| {
        let seen = Area {
            x,
            y,
            width,
            height,
        };
        let file = cut(&frame, (800.0, 600.0), 0.0, seen)?;
        let file = base64::engine::general_purpose::STANDARD
            .decode(file)
            .unwrap();
        let picture = image::load_from_memory(&file).unwrap();
        Some((picture.width(), picture.height()))
    };
    assert_eq!(size(10.0, 10.0, 20.0, 30.0), Some((40, 60)));
    assert_eq!(size(-50.0, 590.0, 100.0, 100.0), Some((100, 20)));
    assert_eq!(size(0.0, 0.0, 800.0, 600.0), Some((1_024, 768)));
    assert_eq!(size(900.0, 0.0, 10.0, 10.0), None);
    assert_eq!(size(0.0, -20.0, 10.0, 10.0), None);
}
