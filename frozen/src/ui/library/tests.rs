//! The Library before a server that answers what a test says: its row, the sheet that a kind opens,
//! and what is asked of the server. The pictures are saved in the folder that
//! `PLUTO_SETTINGS_SNAPSHOT_DIR` names.

use eframe::egui::{Key, Vec2};
use egui_kittest::kittest::NodeT;
use serde_json::{Value, json};

use crate::app::Page;
use crate::protocol::UNKNOWN_REQUEST;
use crate::ui::settings_parts::testing::{Client, Sent};
use crate::ui::toasts;

const WIDE: Vec2 = Vec2::new(1280.0, 800.0);
const NARROW: Vec2 = Vec2::new(480.0, 800.0);
const STREAM: &str = "library-kinds:live";
const NO: &str = "The change could not be written on the server's disk.";

/// Three kinds on the row and one taken off.
fn told() -> Value {
    json!({
        "row": [
            {"id": "website", "name": "Website", "called": "A website", "shape": "wide",
                "hint": "A page for the release", "rule": "", "own": false,
                "sizes": [{"id": "every-screen", "name": "every screen"},
                    {"id": "desktop-alone", "name": "a desktop alone"}]},
            {"id": "icon", "name": "Logo or icon", "called": "A logo or icon", "shape": "square",
                "hint": "A mark", "rule": "It holds at 16 pixels.", "own": false,
                "sizes": [{"id": "every-size", "name": "every size"}]},
            {"id": "later", "name": "Hologram", "called": "A hologram", "shape": "cube",
                "hint": "", "rule": "", "own": true, "sizes": []},
        ],
        "off": [{"id": "poster", "name": "Poster", "called": "A poster", "shape": "page",
            "hint": "", "rule": "", "sizes": [{"id": "a4", "name": "A4 paper"}], "own": false}],
        "phone": ["website", "icon", "later"],
        "shapes": [{"id": "wide", "name": "a screen", "width": 160, "height": 100},
            {"id": "page", "name": "a page", "width": 100, "height": 141},
            {"id": "square", "name": "a square", "width": 110, "height": 110}],
    })
}

/// The client on a server that keeps the Library, which has not told it yet; `prefix` begins the
/// keys that the test looks at.
fn waiting(prefix: &'static str, size: Vec2) -> Client {
    let mut client = Client::new(prefix, size, None);
    let app = client.app();
    app.state.config["environment"]["capabilities"]["libraryKinds"] = json!(true);
    app.state.config["scratchWorkspaceRoot"] = json!("/data/scratch");
    app.state.config["providers"] = json!([{"instanceId": "codex", "driver": "codex",
        "enabled": true, "installed": true, "models": [{"slug": "gpt-6", "name": "GPT-6"}]}]);
    let at = "2026-12-01T10:00:00Z";
    let shell = json!({"kind": "snapshot", "snapshot": {"snapshotSequence": 2, "projects": [
        {"id": "p", "title": "uwui", "workspaceRoot": "/srv/uwui"},
        {"id": "c", "title": "Chats", "workspaceRoot": "/data/chats"},
        {"id": "d", "title": "Designs", "workspaceRoot": "/home/me/Designs"}],
        "threads": [{"id": "t1", "projectId": "p", "title": "Fix the build", "createdAt": at,
            "updatedAt": at, "modelSelection": {"instanceId": "codex", "model": "gpt-6"}}]}});
    app.state.shell(&shell).expect("the shell loads");
    app.allow_turn_starts();
    client.steps(3);
    client
}

/// The same on the Library's page, once it was told.
fn opened(size: Vec2) -> Client {
    let mut client = waiting("library-kinds:", size);
    let stream = Sent::Stream("libraryKinds.subscribe", STREAM.into(), json!({}));
    assert_eq!(client.sent(), [stream]);
    if size == WIDE {
        client.click_named("Library");
    }
    // The list is folded where there is no room for it.
    client.app().open_library();
    client.answer(STREAM, Ok(told()));
    client
}

/// The sheet of the kind that shows as `name`, whatever is sent being looked at.
fn sheet(name: &str) -> Client {
    let mut client = waiting("", WIDE);
    client.app().open_library();
    client.answer(STREAM, Ok(told()));
    client.click(name);
    client.sent();
    client
}

/// What was asked under `method` since the last look: its key and its input.
#[track_caller]
fn asked(client: &mut Client, method: &str) -> (String, Value) {
    let sent = client.sent();
    let mut found = sent.iter().filter_map(|sent| match sent {
        Sent::Request(sent, key, input) if *sent == method => Some((key.clone(), input.clone())),
        _ => None,
    });
    let first = found.next();
    assert_eq!(found.next(), None, "once is enough");
    first.unwrap_or_else(|| panic!("no {method}: {sent:?}"))
}

fn choose(client: &mut Client, kind: &str, item: &str) {
    client.click_named(&format!("Change {kind}"));
    client.click(item);
}

fn notice(client: &mut Client) -> (String, Option<String>) {
    let toast = client.app().toasts.newest().expect("a notice");
    (toast.title.clone(), toast.description.clone())
}

#[test]
fn without_a_library_nothing_says_a_word_of_it() {
    let mut client = Client::new("library-kinds:", WIDE, None);
    assert_eq!(client.sent(), [], "nothing is followed");
    assert!(!client.has_named("Library"));
    client.app().open_library();
    client.steps(3);
    assert!(client.shows("This server has no Library"));
    // The six kinds that such a server knows are asked as before.
    client.app().open_design_home();
    client.steps(3);
    assert!(client.shows("Let's create a prototype"));
}

#[test]
fn a_server_that_loses_its_library_is_followed_no_more() {
    let mut client = opened(WIDE);
    client.app().state.config["environment"]["capabilities"]["libraryKinds"] = json!(false);
    client.steps(3);
    assert_eq!(client.sent(), [Sent::Stop(STREAM.into())]);
    assert!(client.shows("This server has no Library"));
}

#[test]
fn the_row_shows_every_kind_that_the_server_tells() {
    for size in [WIDE, NARROW] {
        let mut client = opened(size);
        for name in ["Website", "Logo or icon", "Hologram", "Add a kind"] {
            assert!(client.has_named(name), "{name}: {:?}", client.texts());
        }
        assert!(!client.has_named("Poster"), "it was taken off");
        client.picture("library");
        assert!(client.rest() > std::time::Duration::from_secs(1), "at rest");
    }
}

#[test]
fn a_kind_is_moved_and_taken_off_then_put_back_where_it_was() {
    let mut client = opened(WIDE);
    choose(&mut client, "Website", "Move left");
    assert_eq!(client.sent(), [], "it is the first already");
    client.press(Key::Escape);
    choose(&mut client, "Website", "Move right");
    let (key, input) = asked(&mut client, "libraryKinds.move");
    assert_eq!(input, json!({"id": "website", "before": "later"}));
    client.answer(&key, Err(NO));
    let failed = ("Could not move: Website".to_owned(), Some(NO.to_owned()));
    assert_eq!(notice(&mut client), failed);

    choose(&mut client, "Logo or icon", "Take off");
    let (key, input) = asked(&mut client, "libraryKinds.takeOff");
    assert_eq!(input, json!({"id": "icon"}));
    client.answer(&key, Ok(json!(null)));
    assert_eq!(notice(&mut client).0, "Taken off: Logo or icon");
    client.read();
    client.click("Undo");
    let (key, input) = asked(&mut client, "libraryKinds.putBack");
    assert_eq!(input, json!({"id": "icon", "before": "later"}));
    // Refused, it is offered again.
    client.answer(&key, Err(NO));
    client.read();
    client.click("Try again");
    let (_, again) = asked(&mut client, "libraryKinds.putBack");
    assert_eq!(again, input);
}

#[test]
fn a_kind_taken_off_is_put_back_from_the_menu() {
    let mut client = opened(WIDE);
    client.click_named("Add a kind");
    client.picture("library-add");
    client.click("Poster");
    let (_, input) = asked(&mut client, "libraryKinds.putBack");
    assert_eq!(input, json!({"id": "poster", "before": null}));
}

#[test]
fn a_kind_of_ones_own_is_added_and_changed() {
    let mut client = opened(WIDE);
    client.click_named("Add a kind");
    client.click("One of your own\u{2026}");
    client.steps(3);
    assert_eq!(client.focused().as_deref(), Some("Name"));
    client.picture("library-form");
    client.click("Add");
    assert!(client.shows("Give the kind a name."));
    client.click_named("Name");
    client.type_text("Menu");
    client.click_named("Drawn on");
    client.click("a page");
    client.click_named("What to keep in mind each time");
    client.type_text("Prices on the right.");
    client.click("Add");
    let (key, input) = asked(&mut client, "libraryKinds.add");
    let menu = json!({"name": "Menu", "shape": "page", "rule": "Prices on the right."});
    assert_eq!(input, menu);
    client.answer(&key, Err(NO));
    assert!(client.shows(NO) && client.shows("Menu"), "nothing is lost");
    client.click("Add");
    let (key, _) = asked(&mut client, "libraryKinds.add");
    client.answer(&key, Ok(json!({"id": "own-1"})));
    assert!(!client.shows("A kind of your own"));

    choose(&mut client, "Hologram", "Change\u{2026}");
    client.steps(3);
    client.click_named("What to keep in mind each time");
    client.type_text("It turns.");
    client.click("Save");
    let (_, input) = asked(&mut client, "libraryKinds.change");
    assert_eq!(input, json!({"id": "later", "rule": "It turns."}));
}

/// What was on its way when the connection dropped is said to be cut, and nothing is asked until
/// the state came again.
#[test]
fn a_connection_that_drops_keeps_the_row() {
    let mut client = opened(WIDE);
    choose(&mut client, "Website", "Take off");
    asked(&mut client, "libraryKinds.takeOff");
    client.lose_connection();
    assert_eq!(notice(&mut client).0, "Could not take off: Website");
    assert!(client.has_named("Website"));
    choose(&mut client, "Website", "Take off");
    assert_eq!(client.sent(), []);
    client.press(Key::Escape);
    client.reconnect();
    client.answer(STREAM, Ok(told()));
    choose(&mut client, "Website", "Take off");
    asked(&mut client, "libraryKinds.takeOff");
}

#[test]
fn a_stream_that_ends_is_asked_for_again() {
    let mut client = opened(WIDE);
    client.answer(STREAM, Err("The disk is full"));
    assert!(client.mentions("What follows may be old. The disk is full"));
    assert_eq!(client.sent(), [], "not at once");
    client.pass(60.0);
    let again = Sent::Stream("libraryKinds.subscribe", STREAM.into(), json!({}));
    assert_eq!(client.sent(), std::slice::from_ref(&again));
    client.answer(STREAM, Err(UNKNOWN_REQUEST));
    client.pass(600.0);
    assert_eq!(client.sent(), [], "it will never know");
    client.click("Try again");
    assert_eq!(client.sent(), [again]);
}

#[test]
fn a_problem_of_the_server_is_said_over_the_row() {
    let mut client = opened(WIDE);
    let mut state = told();
    state["problem"] = json!("The kinds could not be read: they are set aside.");
    client.answer(STREAM, Ok(state));
    assert!(client.shows("The kinds could not be read: they are set aside."));
}

#[test]
fn the_sheet_carries_the_kind_its_size_and_its_look() {
    let mut client = sheet("Website");
    assert_eq!(client.app().page, Some(Page::Design));
    let said = |client: &Client| {
        ["What it is for", "Its look"].map(|name| client.named(name).accesskit_node().value())
    };
    let first = ["every screen", "its own look"].map(|text| Some(text.to_owned()));
    assert_eq!(said(&client), first);
    client.click_named("What it is for");
    client.click("a desktop alone");
    client.click_named("Its look");
    assert!(!client.shows("the look of Chats") && !client.shows("the look of Designs"));
    client.click("the look of uwui");
    let chosen = ["a desktop alone", "the look of uwui"].map(|text| Some(text.to_owned()));
    assert_eq!(said(&client), chosen);
    client.picture("library-sheet");
    client.app().design_home.brief = "A page for the release\nWith its notes".into();
    client.steps(2);
    client.click_named("Create the design");
    let (key, mut input) = asked(&mut client, "libraryKinds.prepare");
    let id = input["requestId"].take();
    assert_eq!(
        input,
        json!({"requestId": null, "kindId": "website", "sizeId": "desktop-alone",
            "lookProjectId": "p", "brief": "A page for the release\nWith its notes"})
    );
    // Refused, then asked again: it is the same design.
    client.answer(&key, Err(NO));
    assert!(client.shows(NO));
    client.click_named("Create the design");
    let (key, again) = asked(&mut client, "libraryKinds.prepare");
    assert_eq!(again["requestId"], id);
    let folder = "/home/me/Designs/a-page-for-the-release";
    client.answer(
        &key,
        Ok(json!({"projectId": "d", "folder": folder, "isProjectRoot": false})),
    );
    let sent = client.sent();
    let input_of = |wanted: &str| {
        let mut found = sent.iter().filter_map(|sent| match sent {
            Sent::Request(method, _, input) if *method == wanted => Some(input.clone()),
            _ => None,
        });
        let first = found.next().expect(wanted);
        assert_eq!(found.next(), None, "{wanted} once");
        first
    };
    let launch = input_of("orchestration.launchThread");
    let profile = json!({"cwd": folder, "relativePath": ".pluto/design.json"});
    assert_eq!(input_of("projects.readFile"), profile);
    // The design is known as Blender's from its first moment, without a restart.
    let blender = json!({"version": 1, "engine": {"id": "blender"}}).to_string();
    let key = format!("design-profile:{folder}");
    client.answer(&key, Ok(json!({"contents": blender})));
    assert!(client.app().is_blender_design(folder));
    // Its thread is told, and a profile that cannot be read later changes nothing.
    let at = "2026-12-01T10:00:00Z";
    let shell = json!({"kind": "snapshot", "snapshot": {"snapshotSequence": 3, "projects": [
        {"id": "d", "title": "Designs", "workspaceRoot": "/home/me/Designs"}],
        "threads": [{"id": launch["threadId"], "projectId": "d", "title": "A page",
            "createdAt": at, "updatedAt": at, "worktreePath": folder,
            "modelSelection": {"instanceId": "codex", "model": "gpt-6"}}]}});
    client.app().state.shell(&shell).expect("the shell loads");
    client.answer(&key, Err(NO));
    assert!(client.app().is_blender_design(folder) && client.app().studio_active());
    assert_eq!(launch["projectId"], "d");
    let place = json!({"type": "existing_worktree", "worktreePath": folder});
    assert_eq!(launch["workspaceStrategy"], place);
    let text = &launch["initialMessage"]["text"];
    assert_eq!(text, "A page for the release\nWith its notes");
    let thread = launch["threadId"].as_str();
    assert_eq!(client.app().selected.as_deref(), thread);
    assert_eq!(client.app().design_home.brief, "");
}

#[test]
fn a_kind_without_a_size_still_reads_as_a_sentence() {
    let mut client = sheet("Hologram");
    assert!(!client.has_named("What it is for"));
    assert!(client.has_named("Its look"));
    // The kind is changed from the sheet too; what it must keep in mind shows under it.
    client.click("Hologram");
    client.click("Logo or icon");
    assert!(client.shows("It holds at 16 pixels."));
}

#[test]
fn a_design_beside_a_thread_or_in_a_chosen_folder_says_so() {
    let mut client = sheet("Website");
    client.app().design_home.brief = "A page".into();
    client.click_named("The design's folder");
    client.type_text("~/pages/release");
    client.click_named("Create the design");
    let (_, input) = asked(&mut client, "libraryKinds.prepare");
    let folder = json!({"type": "folder", "path": "~/pages/release"});
    assert_eq!(input["place"], folder);

    let mut client = sheet("Website");
    let thread = client.app().listed_thread("t1").cloned().expect("a thread");
    client.app().open_linked_design(&thread);
    client.app().design_home.brief = "A page".into();
    client.steps(3);
    assert!(!client.has_named("The design's folder"));
    client.click_named("Create the design");
    let (key, input) = asked(&mut client, "libraryKinds.prepare");
    let beside = json!({"type": "thread", "threadId": "t1"});
    assert_eq!(input["place"], beside);
    let answer = json!({"projectId": "p", "folder": "/srv/uwui/design/a-page"});
    client.answer(&key, Ok(answer));
    let (_, launch) = asked(&mut client, "orchestration.launchThread");
    let text = launch["initialMessage"]["text"].as_str().expect("a text");
    assert!(text.contains("thread id t1") && text.ends_with("\n\nA page"));
}

/// A connection that drops gives back what was asked, whole.
#[test]
fn a_design_that_was_cut_is_there_to_be_asked_again() {
    let mut client = sheet("Website");
    client.app().design_home.brief = "A page".into();
    client.steps(2);
    client.click_named("Create the design");
    let (key, first) = asked(&mut client, "libraryKinds.prepare");
    client.lose_connection();
    assert!(client.mentions("The connection dropped before the server answered."));
    assert_eq!(client.app().design_home.brief, "A page");
    client.click_named("Create the design");
    assert!(client.sent().is_empty(), "there is no server");
    client.reconnect();
    client.answer(STREAM, Ok(told()));
    client.sent();
    client.answer(&key, Ok(json!({"projectId": "d", "folder": "/x"})));
    assert_eq!(client.app().page, Some(Page::Design), "an answer too late");
    client.click_named("Create the design");
    let (_, again) = asked(&mut client, "libraryKinds.prepare");
    assert_eq!(first, again);
    assert_eq!(client.toasts(), Vec::<String>::new());
    let failed = client.app().toasts.newest();
    assert!(failed.is_none_or(|toast| toast.kind != toasts::Kind::Error));
}

const TYPED: &str = "A page typed at length";

/// The sheet once its design was asked, and the key of what the server is asked first.
fn created() -> (Client, String) {
    let mut client = sheet("Website");
    client.app().design_home.brief = TYPED.into();
    client.steps(2);
    client.click_named("Create the design");
    let (key, _) = asked(&mut client, "libraryKinds.prepare");
    (client, key)
}

fn ready() -> Value {
    json!({"projectId": "d", "folder": "/home/me/Designs/a-page", "isProjectRoot": false})
}

#[test]
fn a_design_whose_thread_is_refused_is_there_to_be_asked_again() {
    let (mut client, key) = created();
    client.answer(&key, Ok(ready()));
    let (key, _) = asked(&mut client, "orchestration.launchThread");
    assert_eq!(client.app().design_home.brief, "", "it is on its way");
    client.answer(&key, Err("No such model"));
    let app = client.app();
    assert_eq!((app.page, app.selected.clone()), (Some(Page::Design), None));
    assert_eq!(app.design_home.brief, TYPED);
    assert_eq!(app.composer, "", "it is not the next thread's");
    assert!(client.mentions("No such model"));
    client.click_named("Create the design");
    let (again, _) = asked(&mut client, "libraryKinds.prepare");
    client.answer(&again, Ok(ready()));
    let (key, launch) = asked(&mut client, "orchestration.launchThread");
    assert_eq!(launch["initialMessage"]["text"], TYPED);
    client.answer(&key, Ok(json!({})));
    client.app().open_design_home();
    client.steps(2);
    assert_eq!(client.app().design_home.brief, "", "its thread has it");
}

#[test]
fn a_design_refused_again_and_again_is_one_design() {
    let mut client = sheet("Website");
    let thread = client.app().listed_thread("t1").cloned().expect("a thread");
    client.app().open_linked_design(&thread);
    client.app().design_home.brief = TYPED.into();
    client.steps(3);
    let mut asked_first = None;
    for _ in 0..2 {
        client.click_named("Create the design");
        let (key, input) = asked(&mut client, "libraryKinds.prepare");
        assert_eq!(input["place"]["threadId"], "t1");
        assert_eq!(asked_first.get_or_insert(input.clone()), &input);
        client.answer(&key, Ok(ready()));
        let (key, _) = asked(&mut client, "orchestration.launchThread");
        client.answer(&key, Err("No such model"));
        assert_eq!(client.app().design_home.brief, TYPED);
    }
}

#[test]
fn two_designs_on_their_way_keep_each_its_own_request() {
    let (mut client, key) = created();
    client.answer(&key, Ok(ready()));
    let (first, _) = asked(&mut client, "orchestration.launchThread");
    client.app().open_sheet("icon");
    client.app().design_home.brief = "A mark".into();
    client.steps(2);
    client.click_named("Create the design");
    let (key, second) = asked(&mut client, "libraryKinds.prepare");
    // The first one starts while the second is prepared, which is then refused.
    client.answer(&first, Ok(json!({})));
    client.answer(&key, Err(NO));
    client.click_named("Create the design");
    let (_, again) = asked(&mut client, "libraryKinds.prepare");
    assert_eq!(again, second);
}

#[test]
fn a_design_that_comes_back_leaves_the_kind_and_the_place_chosen_since() {
    let mut client = sheet("Website");
    let thread = client.app().listed_thread("t1").cloned().expect("a thread");
    client.app().open_linked_design(&thread);
    client.app().design_home.brief = TYPED.into();
    client.steps(3);
    client.click_named("Create the design");
    let (key, _) = asked(&mut client, "libraryKinds.prepare");
    client.answer(&key, Ok(ready()));
    let (key, _) = asked(&mut client, "orchestration.launchThread");
    client.app().open_library();
    client.answer(&key, Err("No such model"));
    client.app().open_sheet("icon");
    client.steps(2);
    assert_eq!(client.app().design_home.brief, TYPED);
    client.click_named("Create the design");
    let (_, input) = asked(&mut client, "libraryKinds.prepare");
    assert_eq!(
        (&input["kindId"], &input["place"]),
        (&json!("icon"), &Value::Null)
    );
}

#[test]
fn what_is_attached_comes_back_with_a_design_that_did_not_start() {
    let shot = || crate::ui::attachments::ComposerImage {
        id: "i".into(),
        name: "shot.png".into(),
        mime_type: "image/png".into(),
        bytes: std::sync::Arc::new(vec![1]),
        preview: std::sync::Arc::new(image::RgbaImage::new(1, 1)),
    };
    for step in ["prepare", "upload"] {
        let mut client = sheet("Website");
        client.app().design_home.brief = TYPED.into();
        client.app().composer_images.push(shot());
        client.steps(2);
        client.click_named("Create the design");
        let (mut key, _) = asked(&mut client, "libraryKinds.prepare");
        if step == "upload" {
            client.answer(&key, Ok(ready()));
            (key, _) = asked(&mut client, "assets.persistChatAttachments");
        }
        client.answer(&key, Err(NO));
        let app = client.app();
        assert_eq!(app.design_home.brief, TYPED, "{step}");
        assert_eq!(app.composer_images.len(), 1, "{step}");
        assert!(client.mentions(NO), "{step}");
    }
}

#[test]
fn nothing_is_typed_in_a_design_that_is_being_made() {
    let (mut client, key) = created();
    client.click(TYPED);
    client.type_text(" and the next one");
    assert_eq!(client.app().design_home.brief, TYPED);
    client.answer(&key, Err(NO));
    client.click(TYPED);
    client.type_text("!");
    assert!(client.app().design_home.brief.contains('!'));
}

#[test]
fn a_design_beside_a_thread_waits_for_the_one_being_made() {
    let (mut client, key) = created();
    let thread = client.app().listed_thread("t1").cloned().expect("a thread");
    client.app().open_linked_design(&thread);
    client.steps(2);
    assert!(notice(&mut client).0.contains("Another design"));
    client.answer(&key, Ok(ready()));
    let (_, launch) = asked(&mut client, "orchestration.launchThread");
    assert_eq!(launch["initialMessage"]["text"], TYPED);
}

#[test]
fn a_design_refused_while_another_page_shows_is_said_and_kept() {
    let (mut client, key) = created();
    client.app().open_library();
    client.steps(2);
    client.answer(&key, Err(NO));
    assert!(notice(&mut client).0.starts_with(NO));
    let thread = client.app().listed_thread("t1").cloned().expect("a thread");
    client.app().open_linked_design(&thread);
    client.steps(3);
    assert_eq!(client.app().design_home.brief, TYPED);
}

/// An image, which Antigravity and Codex can draw, Codex once its limit is over.
fn an_image() -> Value {
    let mut told = told();
    let named = |id: &str, name: &str| json!({"id": id, "name": name});
    told["row"].as_array_mut().expect("a row").push(json!({
        "id": "image", "name": "Image", "called": "An image", "shape": "wide", "hint": "A cover",
        "rule": "", "own": false, "isDrawn": true,
        "sizes": [{"id": "image-wide", "name": "wide", "shape": "wide"},
            {"id": "image-page", "name": "page", "shape": "page"}],
        "choices": [{"id": "versions", "name": "How many versions",
            "options": [named("one", "one version"), named("three", "three versions")]}],
        "sentence": [{"text": "A "}, {"choice": "size"}, {"text": " image, with "},
            {"choice": "look"}, {"text": ", in "}, {"choice": "versions"}],
    }));
    let effort = json!({"id": "effort", "label": "Reasoning", "type": "select", "options": [
        {"id": "low", "label": "Low"}, {"id": "high", "label": "High", "isDefault": true}]});
    told["drawers"] = json!({"agents": [
        {"instanceId": "antigravity", "name": "Antigravity", "tool": "Nano Banana",
            "models": [{"slug": "neon", "name": "Gemini Neon",
                "capabilities": {"optionDescriptors": [effort]}}]},
        {"instanceId": "codex", "name": "Codex", "tool": "GPT Image", "account": "ChatGPT Pro",
            "models": [{"slug": "gpt-6", "name": "GPT-6"}],
            "limit": {"text": "The plan has no image left.",
                "resetsAt": "2099-01-01T00:00:00.000Z"}}]});
    told
}

#[test]
fn an_image_is_asked_of_who_draws_it() {
    let mut client = waiting("", WIDE);
    let agent = client.app().composer_model_selection(true);
    client.app().open_library();
    client.answer(STREAM, Ok(an_image()));
    client.click("Image");
    client.sent();
    assert!(client.has_named("Its form") && client.has_named("Reasoning"));
    client.click_named("How many versions");
    client.click("three versions");
    client.click_named("Who draws it");
    client.steps(3);
    assert!(client.shows("Codex, with GPT Image · ChatGPT Pro · nothing left for now"));
    client.picture("library-image-who");
    client.click("GPT-6");
    assert!(!client.has_named("Reasoning"), "it changes nothing there");
    let limit = |(text, _): &(String, eframe::egui::Rect)| {
        text.starts_with("The plan has no image left. It comes back ")
    };
    assert!(client.texts().iter().any(limit), "{:?}", client.texts());
    client.click_named("Who draws it");
    client.click("Gemini Neon");
    client.click_named("Reasoning");
    client.click("Low");
    client.app().design_home.brief = "A cover".into();
    client.steps(2);
    client.picture("library-image-sheet");
    client.click_named("Create the design");
    let (key, input) = asked(&mut client, "libraryKinds.prepare");
    let drawer =
        json!({"instanceId": "antigravity", "model": "neon", "options": {"effort": "low"}});
    assert_eq!(input["drawer"], drawer);
    assert_eq!(input["sizeId"], "image-wide");
    assert_eq!(input["choices"], json!({"versions": "three"}));
    client.answer(&key, Ok(ready()));
    let (_, launch) = asked(&mut client, "orchestration.launchThread");
    assert_eq!(launch["modelSelection"], drawer, "the same draws");
    assert_eq!(launch["runtimeMode"], "approval-required");
    // What was chosen for the image is not the agent of the next design.
    assert_eq!(client.app().composer_model_selection(true), agent);
    assert!(!client.app().studio_active(), "it has no page to show");
}

#[test]
fn an_image_that_nobody_draws_is_not_asked() {
    let mut client = waiting("", WIDE);
    client.app().open_library();
    let mut told = an_image();
    told["drawers"] = json!({"agents": [], "none": "Sign in to Codex to draw."});
    client.answer(STREAM, Ok(told));
    client.click("Image");
    client.app().design_home.brief = "A cover".into();
    client.steps(2);
    client.sent();
    assert!(client.shows("Sign in to Codex to draw."));
    assert!(!client.has_named("Who draws it"));
    client.click_named("Create the design");
    // Another test's project of the same name has the icons of this one's asked for again.
    let is_icon =
        |sent: &Sent| matches!(sent, Sent::Request(_, key, _) if key.starts_with("favicon:"));
    let mut sent = client.sent();
    sent.retain(|sent| !is_icon(sent));
    assert_eq!(sent, []);
}

const LOOKS: &str = "library-design:";

/// The sheet of a website that takes the look of uwui, of which the server says `told`.
fn sheet_with_a_look(told: Result<Value, &str>) -> Client {
    let mut client = waiting("", WIDE);
    client.app().state.config["environment"]["capabilities"]["libraryDesign"] = json!(true);
    client.app().open_library();
    client.answer(STREAM, Ok(self::told()));
    client.click("Website");
    client.sent();
    client.click_named("Its look");
    client.click("the look of uwui");
    let (key, input) = asked(&mut client, "libraryDesign.look");
    assert!(key.starts_with(LOOKS));
    assert_eq!(input, json!({"projectId": "p"}));
    client.answer(&key, told);
    client
}

#[test]
fn a_look_that_is_not_written_can_be_read_by_an_agent() {
    let bare = json!({"projectId": "p", "projectName": "uwui"});
    let mut client = sheet_with_a_look(Ok(bare));
    client.type_text("A page for the release");
    client.picture("sheet-look");
    assert!(
        client.mentions("uwui has no DESIGN.md"),
        "{:?}",
        client.texts()
    );
    client.click("Read its look");
    let (key, first) = asked(&mut client, "libraryDesign.readLook");
    client.steps(2);
    assert!(client.mentions("Making a design ready"));
    client.answer(&key, Err("The disk is full."));
    assert_eq!(notice(&mut client).0, "Could not have the look read");
    client.click("Read its look");
    let (key, again) = asked(&mut client, "libraryDesign.readLook");
    assert_eq!(first, again, "the same design");
    let ready = json!({"projectId": "d", "folder": "/home/me/Designs/look", "isProjectRoot": false,
        "title": "The look of uwui", "brief": "Read the look of uwui."});
    client.answer(&key, Ok(ready));
    let (key, launch) = asked(&mut client, "orchestration.launchThread");
    assert_eq!(launch["projectId"], "d");
    assert_eq!(launch["initialMessage"]["text"], "Read the look of uwui.");
    assert_eq!(
        launch["workspaceStrategy"]["worktreePath"],
        "/home/me/Designs/look"
    );
    client.answer(&key, Ok(json!({})));
    assert!(client.app().selected.is_some());
    client.app().open_design_home();
    client.steps(2);
    assert_eq!(client.app().design_home.brief, "A page for the release");
}

#[test]
fn a_look_that_is_written_is_shown_and_can_be_read_again() {
    let written = json!({"projectId": "p", "projectName": "uwui",
        "now": {"text": "# uwui\n\n- Violet", "revision": "1"}});
    let mut client = sheet_with_a_look(Ok(written));
    assert!(client.mentions("The agent follows DESIGN.md"));
    client.click("See it");
    client.steps(2);
    client.picture("sheet-look-written");
    assert!(client.shows("# uwui\n\n- Violet"), "{:?}", client.texts());
    client.click("Read it again");
    asked(&mut client, "libraryDesign.readLook");
    assert!(!client.shows("# uwui\n\n- Violet"));
}

#[test]
fn a_project_whose_look_cannot_be_written_says_why() {
    let lost = json!({"projectId": "p", "projectName": "uwui", "problem": "Its folder is gone."});
    let mut client = sheet_with_a_look(Ok(lost));
    assert!(client.shows("Its folder is gone.") && !client.shows("Read its look"));
    // The sheet's own look asks nothing.
    client.click_named("Its look");
    client.click("its own look");
    client.steps(2);
    assert!(!client.shows("Its folder is gone."));
}
