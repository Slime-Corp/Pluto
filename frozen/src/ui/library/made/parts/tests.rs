//! What there is beside the page of one thing made, before a server that answers what a test says.
//! The pictures are saved in the folder that `PLUTO_SETTINGS_SNAPSHOT_DIR` names.

use std::time::Duration;

use eframe::egui::Vec2;
use serde_json::{Value, json};

use super::super::tests::{WIDE, asked, given, key_of, list, made, versions, waiting_on, whole};
use super::super::{LIST, LIVE};
use crate::preview::FakeBrowser;
use crate::ui::settings_parts::testing::{Client, Sent};

/// The design `id` open, of which the server says `parts`; its address is asked for and not given.
fn opened(id: &str, parts: Value) -> (Client, FakeBrowser) {
    opened_in(WIDE, id, parts)
}

fn opened_in(size: Vec2, id: &str, parts: Value) -> (Client, FakeBrowser) {
    let capabilities = json!({"libraryKinds": true, "libraryMade": true, "libraryDesign": true});
    let mut client = waiting_on("library-", size, capabilities);
    let server = client.app().connect.server.clone();
    let (preview, browser) = FakeBrowser::serving(&server);
    client.app().preview.engine = Some(preview);
    let shop = made(id, "Shop front");
    client.answer(LIVE, Ok(json!(1)));
    client.answer(LIST, Ok(list(std::slice::from_ref(&shop))));
    client.sent();
    client.click_named("Shop front, Website, First ideas");
    let sent = client.sent();
    let key = |method: &str| key_of(&sent, method).0;
    client.answer(
        &key("libraryMade.versions"),
        Ok(versions(&["b", "a"], true)),
    );
    client.answer(&key("libraryMade.get"), Ok(three_files(shop)));
    client.answer(&key("libraryMade.open"), Ok(given("index.html", 0)));
    assert_eq!(
        live_pages(&mut client),
        0,
        "nothing says what to show first"
    );
    let build = "Build it\u{2026}";
    assert!(!client.shows(build), "nothing says what would be built");
    let (parts_of, input) = key_of(&sent, "libraryDesign.partsOf");
    assert_eq!(input, json!({"id": id}));
    client.answer(&parts_of, Ok(parts));
    (client, browser)
}

fn three_files(one: Value) -> Value {
    let mut told = whole(one);
    let files = told["files"].as_array_mut().unwrap();
    for name in ["quiet.html", "loud.html", "warm.html"] {
        files.push(json!({"name": name, "type": "page", "sizeBytes": 9, "exports": ["html"]}));
    }
    told
}

fn live_pages(client: &mut Client) -> usize {
    client.app().library.tabs().count()
}

fn directions(kept: Option<&str>) -> Value {
    let one = |name: &str, about: &str| {
        let file = format!("{}.html", name.to_lowercase());
        json!({"name": name, "about": about, "file": file, "type": "page", "picture": "1"})
    };
    let mut told = json!({"all": [one("Quiet", "Much air, one colour."),
        one("Loud", "Large letters that run off the page, on a yellow that nobody can miss."),
        one("Warm", "Paper and ink.")]});
    if let Some(kept) = kept {
        told["kept"] = json!(kept);
    }
    json!({"directions": told, "builds": []})
}

#[test]
fn three_directions_show_as_pictures_and_no_page_lives() {
    let (mut client, _browser) = opened("design:three", directions(None));
    client.steps(3);
    let sent = client.sent();
    let stills = sent.iter().filter_map(|sent| match sent {
        Sent::Request("libraryDesign.still", key, input) => Some((key.clone(), input.clone())),
        _ => None,
    });
    let stills: Vec<_> = stills.collect();
    assert_eq!(stills.len(), 3, "{sent:?}");
    assert_eq!(
        stills[0].1,
        json!({"id": "design:three", "file": "quiet.html"})
    );
    let server = client.app().connect.server.clone();
    for name in ["quiet", "loud", "warm"] {
        let key = format!("still:{server}:design:three:{name}.html:1");
        crate::ui::attachments::put_image(&key);
    }
    client.steps(3);
    client.picture("library-directions");
    assert_eq!(live_pages(&mut client), 0);
    assert!(client.rest() > Duration::from_secs(1), "at rest");
    assert!(client.shows("Keep the one to go on with. The others stay here."));
    // One lives at a time.
    client.click_named("Open Loud");
    let (key, input) = asked(&mut client, "libraryMade.open");
    assert_eq!(input, json!({"id": "design:three", "file": "loud.html"}));
    client.answer(&key, Ok(given("loud.html", 1)));
    assert_eq!(live_pages(&mut client), 1);
    client.click("3 directions");
    client.steps(2);
    assert_eq!(live_pages(&mut client), 0, "its page is closed");
    assert!(client.rest() > Duration::from_secs(1), "at rest again");
}

#[test]
fn a_direction_is_kept_and_let_go() {
    let (mut client, _browser) = opened("design:keep", directions(None));
    let can_build = |client: &Client| client.shows("Build it\u{2026}");
    assert!(!can_build(&client), "nothing says which one");
    client.click_named("Keep it: Loud");
    let (key, input) = asked(&mut client, "libraryDesign.keepDirection");
    assert_eq!(input, json!({"id": "design:keep", "file": "loud.html"}));
    client.click_named("Keep it: Warm");
    assert!(
        !client
            .sent()
            .iter()
            .any(|sent| matches!(sent, Sent::Request("libraryDesign.keepDirection", ..))),
        "one choice at a time"
    );
    client.answer(&key, Ok(directions(Some("loud.html"))));
    assert!(client.shows("Loud is kept. The others stay here."));
    assert!(can_build(&client));
    client.click_named("Kept: Loud");
    let (key, input) = asked(&mut client, "libraryDesign.keepDirection");
    assert_eq!(input["file"], json!(null));
    client.answer(&key, Err("The disk is full."));
    assert!(
        client
            .toasts()
            .iter()
            .any(|title| title == "Could not keep this direction")
    );
    assert!(client.shows("Loud is kept. The others stay here."));
}

#[test]
fn the_kept_direction_is_built_and_not_the_one_looked_at() {
    let (mut client, _browser) = opened("design:which", directions(None));
    client.click_named("Open Quiet");
    let (key, _) = asked(&mut client, "libraryMade.open");
    client.answer(&key, Ok(given("quiet.html", 1)));
    client.click("3 directions");
    client.click_named("Keep it: Loud");
    let (key, _) = asked(&mut client, "libraryDesign.keepDirection");
    client.answer(&key, Ok(directions(Some("loud.html"))));
    let build = |client: &mut Client| {
        client.click("Build it\u{2026}");
        client.click("Shop");
        let (key, input) = asked(client, "libraryDesign.build");
        client.answer(&key, Err("Not now."));
        input
    };
    let first = json!({"id": "design:which", "projectId": "p"});
    assert_eq!(
        build(&mut client),
        first,
        "the first, which is the kept one"
    );
    client.click_named("Open Warm");
    let shown = json!("warm.html");
    assert_eq!(build(&mut client)["file"], shown, "it is the one on screen");
    client.click("3 directions");
    assert_eq!(build(&mut client), first);
}

#[test]
fn a_title_without_room_is_left_out() {
    let titled = |width: f32| {
        let size = Vec2::new(width, 800.0);
        let (mut client, _browser) = opened_in(size, "design:narrow", json!({"builds": []}));
        client.steps(2);
        client.picture(&format!("library-title-{width}"));
        client.shows("Shop front")
    };
    assert!(titled(WIDE.x));
    assert!(!titled(776.0), "not letter by letter over the page");
}

#[test]
fn a_design_whose_direction_is_kept_opens_on_its_page() {
    let (mut client, _browser) = opened("design:kept", directions(Some("quiet.html")));
    assert_eq!(live_pages(&mut client), 1);
    assert!(client.shows("3 directions"));
}

#[test]
fn what_cannot_be_read_leaves_the_page_and_is_asked_again() {
    let capabilities = json!({"libraryKinds": true, "libraryMade": true, "libraryDesign": true});
    let mut client = waiting_on("library-", WIDE, capabilities);
    let server = client.app().connect.server.clone();
    let (preview, _browser) = FakeBrowser::serving(&server);
    client.app().preview.engine = Some(preview);
    client.answer(LIVE, Ok(json!(1)));
    client.answer(LIST, Ok(list(&[made("design:no", "Shop front")])));
    client.sent();
    client.click_named("Shop front, Website, First ideas");
    let sent = client.sent();
    let key = |method: &str| key_of(&sent, method).0;
    let shop = made("design:no", "Shop front");
    client.answer(&key("libraryMade.get"), Ok(three_files(shop)));
    client.answer(&key("libraryMade.open"), Ok(given("index.html", 0)));
    client.answer(
        &key("libraryDesign.partsOf"),
        Err("The disk does not answer."),
    );
    assert_eq!(live_pages(&mut client), 1);
    assert!(client.mentions("The disk does not answer."));
    client.click("Try again");
    let (key, _) = asked(&mut client, "libraryDesign.partsOf");
    client.answer(&key, Ok(json!({"builds": []})));
    assert!(!client.mentions("The disk does not answer."));
    assert!(!client.shows("Page"), "there is nothing else to turn to");
}

fn look(is_kept: bool) -> Value {
    json!({"look": {"projectId": "p", "projectName": "Shop", "isKept": is_kept}, "builds": []})
}

fn proposed(now: Option<&str>) -> Value {
    let mut told = json!({"projectId": "p", "projectName": "Shop",
        "proposed": {"text": "# Shop\n\n- Red\n- Inter", "revision": "new"}});
    if let Some(now) = now {
        told["now"] = json!({"text": now, "revision": "old"});
    }
    told
}

#[test]
fn a_look_is_written_only_once_both_texts_were_shown() {
    let (mut client, _browser) = opened("design:look", look(false));
    let (key, input) = asked(&mut client, "libraryDesign.proposedLook");
    assert_eq!(input, json!({"id": "design:look"}));
    client.answer(&key, Ok(proposed(Some("# Old\n\n- Blue"))));
    client.steps(2);
    client.picture("library-look-proposed");
    for shown in ["# Old\n\n- Blue", "# Shop\n\n- Red\n- Inter"] {
        assert!(client.shows(shown), "{shown}: {:?}", client.texts());
    }
    assert!(!client.shows("Build it\u{2026}"), "a look is not built");
    client.click("Replace DESIGN.md");
    let (key, input) = asked(&mut client, "libraryDesign.keepLook");
    assert_eq!(
        input,
        json!({"id": "design:look", "revision": "new", "over": "old"})
    );
    // Changed meanwhile: nothing was written, and both are shown again.
    client.answer(&key, Err("DESIGN.md has changed since it was shown."));
    assert!(
        client
            .toasts()
            .iter()
            .any(|title| title == "Could not write DESIGN.md")
    );
    let sent = client.sent();
    let (key, _) = key_of(&sent, "libraryDesign.proposedLook");
    client.answer(&key, Ok(proposed(None)));
    client.click("Write DESIGN.md");
    let (key, input) = asked(&mut client, "libraryDesign.keepLook");
    assert_eq!(input["over"], json!(null));
    client.answer(&key, Ok(json!({"projectId": "p", "projectName": "Shop"})));
    assert!(
        client
            .toasts()
            .iter()
            .any(|title| title == "DESIGN.md is written")
    );
    let sent = client.sent();
    client.answer(&key_of(&sent, "libraryDesign.partsOf").0, Ok(look(true)));
    let mut same = proposed(None);
    same["now"] = same["proposed"].clone();
    client.answer(&key_of(&sent, "libraryDesign.proposedLook").0, Ok(same));
    assert!(client.shows("DESIGN.md of Shop says it already."));
    assert!(!client.shows("Write DESIGN.md"));
}

#[test]
fn a_look_that_is_not_written_yet_says_so() {
    let (mut client, _browser) = opened("design:early", look(false));
    let (key, _) = asked(&mut client, "libraryDesign.proposedLook");
    client.answer(&key, Err("Its agent has not written it yet."));
    assert!(client.shows("Its agent has not written it yet."));
    assert!(client.rest() > Duration::from_secs(1), "at rest");
}

#[test]
fn a_design_is_handed_to_a_project_in_a_conversation_to_send() {
    let (mut client, _browser) = opened("design:build", json!({"builds": []}));
    client.click("Build it\u{2026}");
    client.picture("library-build");
    client.click("Shop");
    let (key, input) = asked(&mut client, "libraryDesign.build");
    assert_eq!(input, json!({"id": "design:build", "projectId": "p"}));
    let brief = "Build the design \u{201c}Shop front\u{201d}.";
    client.answer(
        &key,
        Ok(json!({"build": "b1", "projectId": "p", "brief": brief})),
    );
    let app = client.app();
    assert_eq!((app.page, app.selected.clone()), (None, None));
    assert_eq!(app.composer, brief, "the owner reads it, then sends it");
    assert_eq!(
        app.draft_project().map(|project| project.id),
        Some("p".into())
    );
}

#[test]
fn who_left_before_the_answer_stays_where_they_went() {
    let (mut client, _browser) = opened("design:left", json!({"builds": []}));
    client.click("Build it\u{2026}");
    client.click("Shop");
    let (key, _) = asked(&mut client, "libraryDesign.build");
    client.click_named("Back to the Library");
    client.answer(
        &key,
        Ok(json!({"build": "b1", "projectId": "p", "brief": "Build it."})),
    );
    assert!(client.shows("What was made"));
    assert_eq!(client.app().composer, "");
}

fn builds() -> Value {
    json!({"builds": [
        {"id": "b2", "at": "2026-12-01T10:00:00.000Z", "projectId": "p", "projectName": "Shop",
            "threadId": "t1", "threadTitle": "First ideas", "comparisons": [
                {"id": "c2", "at": "2026-12-01T12:00:00.000Z", "name": "Home, narrow"},
                {"id": "c1", "at": "2026-12-01T11:00:00.000Z", "name": "Home, wide",
                    "note": "The font is not the same."}]},
        {"id": "b1", "projectId": "p", "projectName": "Blog", "comparisons": []}]})
}

#[test]
fn what_was_built_shows_beside_the_design() {
    let (mut client, _browser) = opened("design:built", builds());
    client.click("Built (2)");
    let (key, input) = asked(&mut client, "libraryDesign.comparison");
    assert_eq!(
        input,
        json!({"build": "b2", "comparison": "c2"}),
        "the latest"
    );
    assert_eq!(live_pages(&mut client), 0);
    // An answer to the one before comes after another was chosen.
    client.click("Home, wide");
    let late = json!({"pictures": [{"name": "Late", "relativeUrl": "/late.png"}]});
    client.answer(&key, Ok(late));
    assert!(!client.shows("Late"));
    let (key, _) = asked(&mut client, "libraryDesign.comparison");
    let server = client.app().connect.server.clone();
    let server = url::Url::parse(&server).unwrap();
    let mut pictures = Vec::new();
    for name in ["design", "built"] {
        let relative = format!("/api/library/pair/{name}.png");
        crate::ui::attachments::put_image(server.join(&relative).unwrap().as_str());
        pictures.push(json!({"name": format!("The {name}"), "relativeUrl": relative}));
    }
    client.answer(&key, Ok(json!({"pictures": pictures})));
    client.steps(3);
    client.picture("library-comparison");
    for shown in [
        "The design",
        "The built",
        "Home, wide in Shop. The font is not the same.",
    ] {
        assert!(client.shows(shown), "{shown}: {:?}", client.texts());
    }
    assert!(client.shows("Its conversation has not started yet."));
    assert!(client.rest() > Duration::from_secs(1), "at rest");
    client.click_named("First ideas");
    assert_eq!(client.app().selected.as_deref(), Some("t1"));
}

#[test]
fn a_change_told_by_the_server_is_read_and_an_older_answer_dropped() {
    let (mut client, _browser) = opened("design:order", directions(Some("quiet.html")));
    client.answer(LIVE, Ok(json!(2)));
    let (first, _) = asked(&mut client, "libraryDesign.partsOf");
    client.answer(LIVE, Ok(json!(3)));
    let (second, _) = asked(&mut client, "libraryDesign.partsOf");
    client.answer(&second, Ok(builds()));
    client.answer(&first, Ok(directions(None)));
    assert!(client.shows("Built (2)") && !client.shows("3 directions"));
}

#[test]
fn a_lost_connection_leaves_what_is_known() {
    let (mut client, _browser) = opened("design:lost", directions(None));
    client.click_named("Keep it: Loud");
    client.lose_connection();
    assert!(client.shows("Keep the one to go on with. The others stay here."));
    assert!(
        client
            .toasts()
            .iter()
            .any(|title| title == "Could not keep this direction")
    );
}

#[test]
fn a_connection_lost_while_a_look_is_written_leaves_both_texts() {
    let (mut client, _browser) = opened("design:cut", look(false));
    let (key, _) = asked(&mut client, "libraryDesign.proposedLook");
    client.answer(&key, Ok(proposed(Some("# Old"))));
    client.click("Replace DESIGN.md");
    client.lose_connection();
    assert!(client.shows("# Old") && client.shows("# Shop\n\n- Red\n- Inter"));
    assert!(!client.shows("Try again"), "{:?}", client.texts());
    let asks = |sent: &Sent| matches!(sent, Sent::Request(method, ..) if method.starts_with("libraryDesign."));
    assert_eq!(client.sent().iter().filter(|sent| asks(sent)).count(), 1);
}

#[test]
fn a_look_is_not_written_over_a_text_shown_in_part() {
    let (mut client, _browser) = opened("design:long", look(false));
    let (key, _) = asked(&mut client, "libraryDesign.proposedLook");
    let mut told = proposed(Some("# Old"));
    told["now"]["isCut"] = json!(true);
    client.answer(&key, Ok(told));
    assert!(client.mentions("Change it by hand."));
    client.click("Replace DESIGN.md");
    let sent = client.sent();
    let writes = |sent: &Sent| matches!(sent, Sent::Request("libraryDesign.keepLook", ..));
    assert!(!sent.iter().any(writes), "{sent:?}");
}

#[test]
fn a_comparison_cut_on_its_way_is_asked_again() {
    let (mut client, _browser) = opened("design:pair", builds());
    client.click("Built (2)");
    client.click("Home, wide");
    client.sent();
    client.lose_connection();
    client.reconnect();
    let (_, input) = asked(&mut client, "libraryDesign.comparison");
    assert_eq!(input, json!({"build": "b2", "comparison": "c1"}));
}

#[test]
fn an_older_look_never_takes_the_place_of_a_newer_one() {
    let (mut client, _browser) = opened("design:order", look(false));
    let (first, _) = asked(&mut client, "libraryDesign.proposedLook");
    client.answer(LIVE, Ok(json!(2)));
    let (second, _) = asked(&mut client, "libraryDesign.proposedLook");
    client.answer(&second, Ok(proposed(Some("# New"))));
    client.answer(&first, Ok(proposed(Some("# Old"))));
    assert!(client.shows("# New") && !client.shows("# Old"));
}
