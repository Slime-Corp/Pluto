//! What was made, before a server that answers what a test says. The pictures are saved in the
//! folder that `PLUTO_SETTINGS_SNAPSHOT_DIR` names.

use eframe::egui::{Key, Vec2};
use serde_json::{Value, json};

use super::{LIST, LIVE};
use crate::app::Page;
use crate::preview::FakeBrowser;
use crate::ui::settings_parts::testing::{Client, Sent};

const WIDE: Vec2 = Vec2::new(1280.0, 800.0);
const NARROW: Vec2 = Vec2::new(480.0, 800.0);

fn made(id: &str, title: &str) -> Value {
    json!({"id": id, "source": if id.starts_with("design") { "design" } else { "published" },
        "title": title, "kind": "Website", "type": "page", "at": "2026-12-01T10:00:00.000Z",
        "space": "code", "projectId": "p", "projectTitle": "Shop", "threadId": "t1",
        "threadTitle": "First ideas"})
}

fn list(made: &[Value]) -> Value {
    json!({"made": made, "total": made.len(), "all": made.len()})
}

fn whole(one: Value) -> Value {
    json!({"made": one, "exports": ["zip"], "files": [
        {"name": "index.html", "type": "page", "sizeBytes": 9, "exports": ["html", "pdf", "image"]},
        {"name": "prices.xlsx", "type": "sheet", "sizeBytes": 9, "exports": ["file"]}]})
}

fn versions(ids: &[&str], can_restore: bool) -> Value {
    let each = ids.iter().map(|id| {
        json!({"id": id, "at": "2026-12-01T10:00:00.000Z", "threadTitle": "First ideas",
            "changed": [format!("{id}.html")], "changedCount": 1})
    });
    json!({"versions": each.collect::<Vec<_>>(), "older": 0, "canRestore": can_restore})
}

/// The client on the Library's page of a server that lists what was made, which has not yet.
fn waiting(size: Vec2) -> Client {
    let mut client = Client::new("library-made:", size, None);
    let app = client.app();
    let capabilities = json!({"libraryKinds": true, "libraryMade": true});
    app.state.config["environment"]["capabilities"] = capabilities;
    let at = "2026-12-01T10:00:00Z";
    let shell = json!({"kind": "snapshot", "snapshot": {"snapshotSequence": 2,
        "projects": [{"id": "p", "title": "Shop", "workspaceRoot": "/srv/shop"}],
        "threads": [{"id": "t1", "projectId": "p", "title": "First ideas", "createdAt": at,
            "updatedAt": at, "modelSelection": {"instanceId": "codex", "model": "gpt-6"}}]}});
    app.state.shell(&shell).expect("the shell loads");
    client.steps(3);
    assert_eq!(
        client.sent(),
        [],
        "nothing is followed while the page is away"
    );
    client.app().open_library();
    let kinds = json!({"row": [], "off": [], "phone": [], "shapes": []});
    client.answer("library-kinds:live", Ok(kinds));
    client
}

/// The same, once `made` was listed.
fn listed(size: Vec2, made: &[Value]) -> Client {
    let mut client = waiting(size);
    let sent = client.sent();
    assert_eq!(
        sent,
        [Sent::Stream("libraryMade.watch", LIVE.into(), json!({}))]
    );
    client.answer(LIVE, Ok(json!(1)));
    assert_eq!(
        asked(&mut client, "libraryMade.list").1,
        json!({"limit": 60})
    );
    client.answer(LIST, Ok(list(made)));
    client
}

/// The design of `made` open, with the versions `ids`.
fn opened(ids: &[&str]) -> Client {
    let shop = made("design:p", "Shop front");
    let mut client = listed(WIDE, std::slice::from_ref(&shop));
    client.click_named("Shop front, Website, First ideas");
    let sent = client.sent();
    let key = |method: &str| key_of(&sent, method).0;
    client.answer(&key("libraryMade.versions"), Ok(versions(ids, true)));
    client.answer(&key("libraryMade.get"), Ok(whole(shop)));
    let (open, input) = key_of(&sent, "libraryMade.open");
    assert_eq!(input, json!({"id": "design:p"}));
    client.answer(&open, Err("It could not be opened."));
    client.sent();
    client
}

/// The key and the input of the one request of `method` among `sent`.
#[track_caller]
fn key_of(sent: &[Sent], method: &str) -> (String, Value) {
    let mut found = sent.iter().filter_map(|sent| match sent {
        Sent::Request(sent, key, input) if *sent == method => Some((key.clone(), input.clone())),
        _ => None,
    });
    let first = found.next();
    assert_eq!(found.next(), None, "once is enough");
    first.unwrap_or_else(|| panic!("no {method}: {sent:?}"))
}

#[track_caller]
fn asked(client: &mut Client, method: &str) -> (String, Value) {
    key_of(&client.sent(), method)
}

#[test]
fn it_is_followed_only_while_the_page_shows() {
    let mut client = listed(WIDE, &[made("design:p", "Shop front")]);
    assert!(client.rest() > std::time::Duration::from_secs(1), "at rest");
    client.app().page = None;
    client.steps(2);
    assert_eq!(client.sent(), [Sent::Stop(LIVE.into())]);
    client.app().page = Some(Page::Library);
    client.steps(2);
    let sent = client.sent();
    assert_eq!(
        sent,
        [Sent::Stream("libraryMade.watch", LIVE.into(), json!({}))]
    );
    assert!(client.shows("Shop front"), "what was known shows meanwhile");
}

#[test]
fn a_server_that_lists_nothing_is_asked_nothing() {
    let mut client = Client::new("library-made:", WIDE, None);
    client.app().state.config["environment"]["capabilities"] = json!({"libraryKinds": true});
    client.app().open_library();
    let kinds = json!({"row": [], "off": [], "phone": [], "shapes": []});
    client.answer("library-kinds:live", Ok(kinds));
    client.steps(3);
    assert_eq!(client.sent(), []);
    assert!(!client.shows("What was made"));
}

#[test]
fn it_is_searched_and_filtered_by_the_server() {
    let each: Vec<Value> = (0..7)
        .map(|at| made(&format!("published:{at}"), "Sales"))
        .collect();
    for size in [WIDE, NARROW] {
        listed(size, &each).picture("library-made");
    }
    let mut client = listed(WIDE, &each);
    client.click_named("Search what was made");
    client.type_text("shop");
    let (key, input) = asked(&mut client, "libraryMade.list");
    assert_eq!(input, json!({"limit": 60, "query": "shop"}));
    client.answer(&key, Ok(json!({"made": [], "total": 0, "all": 7})));
    assert!(client.shows("Nothing here is named \u{201c}shop\u{201d}."));
    client.click("Designs");
    let (key, input) = asked(&mut client, "libraryMade.list");
    assert_eq!(
        input,
        json!({"limit": 60, "query": "shop", "show": "designs"})
    );
    client.answer(&key, Err("The Library could not be read."));
    assert!(client.shows("The Library could not be read."));
    client.click("Try again");
    asked(&mut client, "libraryMade.list");
}

#[test]
fn a_picture_is_asked_for_once_for_what_shows() {
    let mut one = made("design:p", "Shop front");
    one["picture"] = json!("17");
    let mut client = listed(WIDE, &[one]);
    client.steps(3);
    let (key, input) = asked(&mut client, "libraryMade.picture");
    assert_eq!(input, json!({"id": "design:p"}));
    client.answer(&key, Err("This could not be drawn."));
    client.steps(3);
    assert_eq!(client.sent(), []);
}

#[test]
fn a_picture_that_did_not_come_is_asked_for_on_the_next_connection() {
    for refusal in [Some("It took too long."), None] {
        let mut one = made(&format!("design:{refusal:?}"), "Shop front");
        one["picture"] = json!("17");
        let mut client = listed(WIDE, &[one]);
        client.steps(3);
        let (key, _) = asked(&mut client, "libraryMade.picture");
        // Refused, or still on its way when the connection drops.
        if let Some(refusal) = refusal {
            client.answer(&key, Err(refusal));
        }
        client.lose_connection();
        client.reconnect();
        client.answer(LIVE, Ok(json!(2)));
        client.steps(3);
        asked(&mut client, "libraryMade.picture");
    }
}

#[test]
fn one_opens_with_its_files_and_is_saved_as_what_it_can_be() {
    let mut client = opened(&["b", "a"]);
    assert!(client.shows("It could not be opened."));
    client.click("Save as\u{2026}");
    client.picture("library-made-save");
    for shown in ["One HTML file", "PDF", "Image (PNG)", "All its files (ZIP)"] {
        assert!(client.shows(shown), "{shown}");
    }
    client.click("PDF");
    let (key, input) = asked(&mut client, "libraryMade.export");
    assert_eq!(
        input,
        json!({"id": "design:p", "file": "index.html", "to": "pdf"})
    );
    assert!(client.shows("Preparing\u{2026}"));
    client.answer(
        &key,
        Ok(json!({"relativeUrl": "/api/library/x/Shop.pdf",
        "fileName": "Shop.pdf", "sizeBytes": 4, "notes": ["Not in the file: a.png."]})),
    );
    let saved: Vec<_> = client
        .app()
        .library
        .made
        .saved
        .iter()
        .map(|given| given.name.clone())
        .collect();
    assert_eq!(saved, ["Shop.pdf"]);
    assert!(
        client
            .toasts()
            .iter()
            .any(|title| title == "Shop.pdf is not whole")
    );
    client.click_named("Back to the Library");
    assert!(client.shows("What was made"));
}

#[test]
fn another_file_is_chosen_and_one_that_is_no_page_is_only_saved() {
    let mut client = opened(&["b", "a"]);
    client.click_named("File");
    client.click("prices.xlsx");
    let (key, input) = asked(&mut client, "libraryMade.open");
    assert_eq!(input, json!({"id": "design:p", "file": "prices.xlsx"}));
    let given = json!({"relativeUrl": "/api/library/x/prices.xlsx", "name": "prices.xlsx"});
    client.answer(&key, Ok(given));
    assert!(client.shows("This file opens in another program"));
}

/// The design open on a lone object, with what the server says of it.
fn object(more: Value) -> Client {
    let mut client = opened(&["b", "a"]);
    client.answer(LIVE, Ok(json!(2)));
    let sent = client.sent();
    let mut one = made("design:p", "Shop front");
    (one["type"], one["picture"]) = (json!("object"), json!("18"));
    let mut file =
        json!({"name": "lamp.glb", "type": "object", "sizeBytes": 9, "exports": ["file"]});
    let more = more.as_object().unwrap().clone();
    file.as_object_mut().unwrap().extend(more);
    let told = json!({"made": one, "exports": ["zip"], "files": [file]});
    client.answer(&key_of(&sent, "libraryMade.get").0, Ok(told));
    let (open, _) = key_of(&sent, "libraryMade.open");
    client.answer(&open, Ok(given("lamp.glb", 0)));
    client
}

#[test]
fn a_checked_file_says_what_was_found_and_shows_its_picture() {
    let check = json!({"check": {"ok": false, "notes": ["The base is open.", "2 parts."]}});
    let mut client = object(check);
    client.steps(2);
    let picture = asked(&mut client, "libraryMade.picture").1;
    assert_eq!(picture, json!({"id": "design:p"}));
    client.picture("library-made-check");
    for said in [
        "Checked: something is wrong.",
        "The base is open.",
        "2 parts.",
    ] {
        assert!(client.shows(said), "{said}");
    }
    assert!(client.shows("This file opens in another program"));
}

#[test]
fn what_was_found_of_a_file_is_not_said_of_an_earlier_one() {
    let check = json!({"check": {"ok": true, "notes": []}, "drawnBy": "Drawn by a model"});
    let mut client = object(check);
    assert!(client.shows("Checked: nothing wrong was found."));
    client.sent();
    client.click_named("Version");
    client.click("a.html");
    let (key, _) = asked(&mut client, "libraryMade.open");
    client.answer(&key, Ok(given("lamp.glb", 1)));
    assert!(client.shows("Drawn by a model"));
    assert!(!client.shows("Checked: nothing wrong was found."));
}

#[test]
fn a_version_is_looked_at_then_restored_once_confirmed() {
    let mut client = opened(&["c", "b", "a"]);
    client.click_named("Version");
    client.picture("library-made-versions");
    client.click("b.html");
    let sent = client.sent();
    let (get, input) = key_of(&sent, "libraryMade.get");
    assert_eq!(input, json!({"id": "design:p", "version": "b"}));
    let (_, input) = key_of(&sent, "libraryMade.open");
    assert_eq!(input, json!({"id": "design:p", "version": "b"}));
    client.answer(&get, Ok(whole(made("design:p", "Shop front"))));
    client.click("Restore");
    client.picture("library-made-restore");
    assert_eq!(client.sent(), [], "it asks first");
    client.press(Key::Escape);
    client.click("Restore");
    client.press(Key::Tab);
    client.press(Key::Enter);
    let (key, input) = asked(&mut client, "libraryMade.restore");
    assert_eq!(input, json!({"id": "design:p", "version": "b"}));
    let busy = "An agent is working on this design. Restore once it has finished.";
    client.answer(&key, Err(busy));
    assert!(
        client
            .toasts()
            .iter()
            .any(|title| title == "Could not restore this version")
    );
    client.click("Restore");
    client.press(Key::Tab);
    client.press(Key::Enter);
    let (key, _) = asked(&mut client, "libraryMade.restore");
    client.answer(&key, Ok(versions(&["d", "c", "b", "a"], true)));
    let sent = client.sent();
    assert_eq!(
        key_of(&sent, "libraryMade.get").1,
        json!({"id": "design:p"})
    );
    assert_eq!(
        key_of(&sent, "libraryMade.open").1,
        json!({"id": "design:p"})
    );
}

#[test]
fn two_versions_show_side_by_side_each_with_its_own_address() {
    let mut client = opened(&["c", "b", "a"]);
    client.click("Compare");
    let sent = client.sent();
    let (open, input) = key_of(&sent, "libraryMade.open");
    assert_eq!(
        input,
        json!({"id": "design:p", "version": "b"}),
        "the one before"
    );
    client.answer(&open, Err("This version is no longer there."));
    assert!(client.shows("This version is no longer there."));
    client.picture("library-made-compare");
    assert!(
        !client.shows("Save as\u{2026}"),
        "of which one, nothing says"
    );
    client.click_named("Version on the left");
    client.click("a.html");
    let (_, input) = asked(&mut client, "libraryMade.open");
    assert_eq!(input, json!({"id": "design:p", "version": "a"}));
    client.click("One version");
    assert!(client.shows("Now"), "the later one stays");
}

/// The answer to `libraryMade.open`: the file `name` at an address of its own.
fn given(name: &str, address: usize) -> Value {
    json!({"relativeUrl": format!("/api/library/{address}/{name}"), "name": name})
}

/// The design open on its page, which the test's browser shows.
fn showing() -> (Client, FakeBrowser) {
    let mut client = opened(&["c", "b", "a"]);
    let (preview, browser) = FakeBrowser::new();
    client.app().preview.engine = Some(preview);
    client.click("Try again");
    let (key, _) = asked(&mut client, "libraryMade.open");
    client.answer(&key, Ok(given("index.html", 0)));
    assert_eq!(client.app().library.tabs().count(), 1);
    (client, browser)
}

#[test]
fn a_file_that_the_earlier_version_had_not_leaves_the_other_shown() {
    let (mut client, _browser) = showing();
    client.click_named("File");
    client.click("prices.xlsx");
    let (key, _) = asked(&mut client, "libraryMade.open");
    client.answer(&key, Ok(given("prices.xlsx", 1)));
    client.click("Compare");
    let sent = client.sent();
    let (open, input) = key_of(&sent, "libraryMade.open");
    assert_eq!(
        input,
        json!({"id": "design:p", "version": "b", "file": "prices.xlsx"})
    );
    let reads = |sent: &Sent| matches!(sent, Sent::Request("libraryMade.get", ..));
    assert!(
        !sent.iter().any(reads),
        "the files stay the later version's"
    );
    client.answer(&open, Err("This version has no such file."));
    assert!(client.shows("This version has no such file."));
    assert!(client.shows("This file opens in another program"));
    assert!(client.has_named("File"));
}

#[test]
fn a_page_come_back_to_is_given_another_address() {
    let (mut client, _browser) = showing();
    client.app().page = None;
    client.steps(3);
    assert_eq!(client.app().library.tabs().count(), 0);
    client.app().page = Some(Page::Library);
    client.steps(3);
    let (key, _) = asked(&mut client, "libraryMade.open");
    client.answer(&key, Ok(given("index.html", 1)));
    assert_eq!(client.app().library.tabs().count(), 1);
}

/// Chooses the version `b` and restores it; gives the key of the request.
fn restores(client: &mut Client) -> String {
    client.click_named("Version");
    client.click("b.html");
    client.sent();
    client.click("Restore");
    client.press(Key::Tab);
    client.press(Key::Enter);
    asked(client, "libraryMade.restore").0
}

#[test]
fn what_a_restore_came_to_is_said_though_its_page_was_left() {
    let mut client = opened(&["c", "b", "a"]);
    let key = restores(&mut client);
    client.click_named("Back to the Library");
    client.click_named("Shop front, Website, First ideas");
    let sent = client.sent();
    let (get, _) = key_of(&sent, "libraryMade.get");
    client.answer(&get, Ok(whole(made("design:p", "Shop front"))));
    let (told, _) = key_of(&sent, "libraryMade.versions");
    client.answer(&told, Ok(versions(&["c", "b", "a"], true)));
    client.click_named("Version");
    client.click("b.html");
    assert!(client.shows("Restoring\u{2026}"), "it is on its way still");
    client.click_named("Back to the Library");
    client.answer(&key, Err("An agent is working on this design."));
    let toasts = client.toasts();
    assert!(
        toasts
            .iter()
            .any(|title| title == "Could not restore this version"),
        "{toasts:?}"
    );
}

#[test]
fn a_restore_leaves_no_page_open_behind_it() {
    let (mut client, browser) = showing();
    let key = restores(&mut client);
    client.click("Compare");
    let sent = client.sent();
    for (at, sent) in sent.iter().enumerate() {
        if let Sent::Request("libraryMade.open", key, _) = sent {
            client.answer(key, Ok(given("index.html", 10 + at)));
        }
    }
    assert_eq!(client.app().library.tabs().count(), 2);
    client.answer(&key, Ok(versions(&["d", "c", "b", "a"], true)));
    assert_eq!(client.app().library.tabs().count(), 1);
    assert_eq!(browser.closed().len(), 1);
}

#[test]
fn a_browser_that_stopped_is_said_and_offered_again() {
    let mut client = opened(&["b", "a"]);
    let (preview, _browser) = FakeBrowser::new();
    *preview.failure.lock().expect("no other holds it") = Some("The browser closed".into());
    client.app().preview.engine = Some(preview);
    client.click("Try again");
    let (key, _) = asked(&mut client, "libraryMade.open");
    let given = json!({"relativeUrl": "/api/library/x/index.html", "name": "index.html"});
    client.answer(&key, Ok(given));
    assert!(client.shows("Could not show it") && client.shows("The browser closed"));
    assert!(client.shows("Try again"));
}

#[test]
fn a_connection_that_drops_leaves_nothing_waiting() {
    let mut client = opened(&["b", "a"]);
    client.click("Save as\u{2026}");
    client.click("PDF");
    asked(&mut client, "libraryMade.export");
    client.lose_connection();
    assert!(client.shows("Save as\u{2026}"));
    client.reconnect();
    client.answer(LIVE, Ok(json!(2)));
    let sent = client.sent();
    for method in [
        "libraryMade.list",
        "libraryMade.get",
        "libraryMade.versions",
    ] {
        key_of(&sent, method);
    }
}
