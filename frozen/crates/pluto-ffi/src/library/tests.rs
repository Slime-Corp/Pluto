//! The Library against a server that the test holds.

use pluto_core::protocol::{Event, Route};

use super::*;
use crate::compose::Target;
use crate::session::fake_server::{Server, core, online, online_with};

const ASKED: &str = "A page for the release";

/// A server that keeps the Library, whose settings and projects have what a design must not take
/// from another project.
fn connect(core: &Core) -> Server {
    let server = online_with(
        core,
        json!({
            "environment": {"environmentId": "home", "capabilities": {"libraryKinds": true}},
            "settings": {
                "defaultModelSelection": {"instanceId": "codex", "model": "m"},
                "defaultRuntimeMode": "auto-accept-edits",
                "projectSettingsOverrides": {"p": {"defaultRuntimeMode": "approval-required",
                    "defaultModelSelection": {"instanceId": "claude", "model": "other"}}},
            },
        }),
    );
    server.lists(core, json!([]));
    server
}

fn kinds() -> Value {
    let kind = |id: &str, name: &str, shape: &str, sizes: Value| {
        json!({"id": id, "name": name, "called": format!("A {}", name.to_lowercase()),
            "shape": shape, "hint": "Say it", "rule": "", "sizes": sizes, "own": false})
    };
    let size = |id: &str, name: &str| json!({"id": id, "name": name});
    let screens = json!([
        size("every-screen", "every screen"),
        size("a-phone", "a phone")
    ]);
    json!({
        "row": [kind("website", "Website", "wide", screens),
            kind("document", "Document", "page", json!([size("a4", "A4 paper")]))],
        "off": [],
        "phone": ["document", "website"],
        "shapes": [{"id": "wide", "name": "a screen", "width": 160, "height": 100},
            {"id": "page", "name": "a page", "width": 100, "height": 141}],
    })
}

/// Whether the state was asked for since the last look.
fn follows(server: &Server) -> bool {
    let ours = |action| matches!(action, Action::Stream { key, .. } if key == LIVE);
    server.actions.try_iter().any(ours)
}

/// A page open on a website, on a server that told its kinds.
fn opened(core: &Core) -> Server {
    let server = connect(core);
    core.watch_library();
    server.replies(core, LIVE, Ok(kinds()));
    core.open_design("website".into());
    server.requests();
    server
}

/// Asks for a design; returns what the server is asked.
fn asks(core: &Core, server: &Server) -> Value {
    let outcome = core.send(Target::Design, ASKED.into());
    assert_eq!((outcome.error, outcome.created), (None, None));
    let mut requests = server.requests();
    assert_eq!(requests.len(), 1, "{requests:?}");
    let (key, method, payload) = requests.remove(0);
    assert_eq!((key.as_str(), method), (PREPARING, PREPARE));
    assert!(is_busy(core));
    payload
}

/// The server made the design ready; returns the launch of its thread.
fn is_ready(core: &Core, server: &Server) -> (String, Value) {
    let ready = json!({"projectId": "designs", "folder": "/home/o/Designs/release",
        "isProjectRoot": false});
    server.replies(core, PREPARING, Ok(ready));
    let mut requests = server.requests();
    assert_eq!(requests.len(), 1, "{requests:?}");
    let (key, method, payload) = requests.remove(0);
    assert_eq!(method, "orchestration.launchThread");
    (key, payload)
}

fn is_busy(core: &Core) -> bool {
    core.design().expect("a kind").busy
}

fn text_back(core: &Core) -> Option<String> {
    core.take_unsent(Target::Design.key())
}

#[test]
fn a_server_without_the_library_says_nothing_of_it() {
    let core = core();
    let server = online(&core);
    core.watch_library();
    assert!(!core.drawer(String::new()).library);
    assert!(!follows(&server));
    server.hangs_up(&core);
    connect(&core);
    assert!(core.drawer(String::new()).library);
}

#[test]
fn the_kinds_come_in_the_order_of_a_phone_and_again_with_a_new_connection() {
    let core = core();
    let first = connect(&core);
    assert!(!follows(&first), "nothing is asked before the page opens");
    core.watch_library();
    core.watch_library();
    let streams = first.actions.try_iter();
    assert_eq!(streams.count(), 1);
    assert_eq!(core.library().kinds, None);
    first.replies(&core, LIVE, Ok(kinds()));
    let shown = core.library().kinds.expect("the kinds");
    let shown: Vec<_> = shown
        .iter()
        .map(|kind| (&*kind.name, &*kind.icon))
        .collect();
    assert_eq!(shown, [("Document", "file-text"), ("Website", "monitor")]);
    first.hangs_up(&core);
    assert!(core.library().kinds.is_some(), "they stay meanwhile");
    let second = connect(&core);
    assert!(follows(&second));
    second.hangs_up(&core);
    // The server went back to a version without it.
    online(&core);
    assert_eq!(core.library().kinds, None);
}

#[test]
fn a_failure_shows_and_can_be_asked_again() {
    let core = core();
    let server = connect(&core);
    core.watch_library();
    follows(&server);
    let route = Route::Rpc(LIVE.into());
    server.says(&core, Event::Failed(route, "No disk".into()));
    assert_eq!(core.library().failure.as_deref(), Some("No disk"));
    core.watch_library();
    assert!(follows(&server));
    server.replies(&core, LIVE, Ok(json!("nonsense")));
    assert_eq!(core.library().failure.as_deref(), Some(UNREADABLE));
    server.replies(&core, LIVE, Ok(kinds()));
    assert_eq!(core.library().failure, None);
}

#[test]
fn a_state_that_cannot_be_read_can_be_asked_again() {
    let core = core();
    let server = connect(&core);
    core.watch_library();
    server.replies(&core, LIVE, Ok(kinds()));
    server.replies(&core, LIVE, Ok(json!(null)));
    follows(&server);
    assert!(core.library().failure.is_some() && core.library().kinds.is_some());
    core.watch_library();
    assert!(follows(&server));
    server.replies(&core, LIVE, Ok(kinds()));
    assert_eq!(core.library().failure, None);
}

#[test]
fn a_design_carries_its_kind_its_size_and_its_look() {
    let core = core();
    let server = opened(&core);
    let view = core.design().expect("a kind");
    assert_eq!(
        view.sentence,
        "A website for every screen, with its own look"
    );
    let words: Vec<_> = view.words.iter().map(|word| &*word.text).collect();
    assert_eq!(words, ["every screen", "its own look"]);
    core.choose_design(DesignChoice::Size, 1);
    core.choose_design(DesignChoice::Look, 1);
    let options = core.design_options(DesignChoice::Look);
    let options: Vec<_> = options.iter().map(|one| (&*one.name, one.chosen)).collect();
    assert_eq!(
        options,
        [("its own look", false), ("the look of Demo", true)]
    );

    let payload = asks(&core, &server);
    assert_eq!(payload["kindId"], "website");
    assert_eq!(payload["sizeId"], "a-phone");
    assert_eq!(payload["lookProjectId"], "p");
    assert_eq!(payload["brief"], ASKED);
    let again = core.send(Target::Design, "And another".into());
    assert!(again.error.is_some(), "one at a time");

    let (key, launch) = is_ready(&core, &server);
    assert_eq!(launch["projectId"], "designs");
    assert_eq!(launch["initialMessage"]["text"], ASKED);
    assert_eq!(
        launch["workspaceStrategy"],
        json!({"type": "existing_worktree",
        "worktreePath": "/home/o/Designs/release"})
    );
    assert_eq!(launch["runtimeMode"], "auto-accept-edits");
    assert_eq!(launch["modelSelection"]["model"], "m");
    assert!(is_busy(&core) && core.take_design().is_none());
    server.replies(&core, &key, Ok(json!({})));
    assert!(!is_busy(&core));
    let thread = key.strip_prefix("launch:").map(str::to_owned);
    assert_eq!(core.take_design(), thread);
    assert_eq!(core.take_design(), None, "once");

    let another = asks(&core, &server);
    assert_ne!(another["requestId"], payload["requestId"]);
}

#[test]
fn a_kind_of_one_size_offers_no_other() {
    let core = core();
    opened(&core);
    core.open_design("document".into());
    let view = core.design().expect("a kind");
    assert_eq!(view.sentence, "A document for A4 paper, with its own look");
    let choices: Vec<_> = view.words.into_iter().map(|word| word.choice).collect();
    assert_eq!(choices, [DesignChoice::Look]);
}

#[test]
fn what_the_server_refuses_comes_back_to_be_asked_for_the_same_design() {
    let core = core();
    let server = opened(&core);
    let bytes = vec![1, 2, 3];
    core.attach("design".into(), "a.png".into(), "image/png".into(), bytes);
    let first = asks(&core, &server);
    server.replies(&core, PREPARING, Err("The disk is full"));
    assert_eq!(text_back(&core).as_deref(), Some(ASKED));
    let toast = core.update(|app, _| app.session.toast.clone());
    assert!(toast.is_some_and(|(text, _)| text.contains("The disk is full.")));
    assert_eq!(core.attachments("design".into()).len(), 1);

    let second = asks(&core, &server);
    assert_eq!(second["requestId"], first["requestId"]);
    let ready = json!({"projectId": "designs", "folder": "/d", "isProjectRoot": true});
    server.replies(&core, PREPARING, Ok(ready));
    // Its image is stored first.
    let mut stores = server.requests();
    let (key, method, payload) = stores.remove(0);
    assert_eq!(method, "assets.persistChatAttachments");
    let stored = json!({"attachments": payload["attachments"]});
    server.replies(&core, &key, Ok(stored));
    let (key, _, launch) = server.requests().remove(0);
    assert_eq!(launch["workspaceStrategy"], json!({"type": "root"}));
    server.replies(&core, &key, Err("No such model"));
    assert!(!is_busy(&core));
    assert_eq!(text_back(&core).as_deref(), Some(ASKED), "once");
    assert_eq!(core.attachments("design".into()).len(), 1);
    assert_eq!(core.take_design(), None);
}

#[test]
fn a_connection_that_drops_leaves_nothing_half_asked() {
    let core = core();
    let first = opened(&core);
    let asked = asks(&core, &first);
    first.hangs_up(&core);
    assert!(!is_busy(&core));
    assert_eq!(text_back(&core).as_deref(), Some(ASKED));
    let second = connect(&core);
    second.requests();
    assert_eq!(asks(&core, &second)["requestId"], asked["requestId"]);

    // The thread's launch goes again by itself.
    let launch = is_ready(&core, &second);
    second.hangs_up(&core);
    assert!(is_busy(&core));
    assert_eq!(text_back(&core), None);
    let third = connect(&core);
    let requests = third.requests();
    let again = requests.iter().find(|(key, ..)| *key == launch.0);
    assert_eq!(again.map(|(.., payload)| payload), Some(&launch.1));
    third.replies(&core, &launch.0, Ok(json!({})));
    assert!(core.take_design().is_some());
}

#[test]
fn another_server_takes_nothing_of_the_last_one() {
    let core = core();
    let server = opened(&core);
    asks(&core, &server);
    core.disconnect();
    assert_eq!(core.library().kinds, None);
    assert_eq!(core.design(), None);
    assert_eq!(core.take_design(), None);
}

/// The same with an image, which Codex and Antigravity can draw, Codex until its limit.
fn with_images() -> Value {
    let mut told = kinds();
    let named = |id: &str, name: &str| json!({"id": id, "name": name});
    told["row"].as_array_mut().expect("a row").push(json!({
        "id": "image", "name": "Image", "called": "An image", "shape": "wide", "hint": "",
        "rule": "", "own": false, "isDrawn": true,
        "sizes": [named("image-wide", "wide"), named("image-page", "page")],
        "choices": [{"id": "versions", "name": "How many versions",
            "options": [named("one", "one version"), named("three", "three versions")]}],
        "sentence": [{"text": "A "}, {"choice": "size"}, {"text": " image, in "},
            {"choice": "versions"}],
    }));
    let effort = json!({"id": "effort", "label": "Reasoning", "type": "select", "options": [
        {"id": "low", "label": "Low"}, {"id": "high", "label": "High", "isDefault": true}]});
    told["drawers"] = json!({"agents": [
        {"instanceId": "antigravity", "name": "Antigravity", "tool": "Nano Banana",
            "models": [{"slug": "neon", "name": "Gemini Neon",
                "capabilities": {"optionDescriptors": [effort]}}]},
        {"instanceId": "codex", "name": "Codex", "tool": "GPT Image",
            "models": [{"slug": "astra", "name": "GPT-6.3 Astra"}],
            "limit": {"text": "The plan has no image left.",
                "resetsAt": "2099-01-01T00:00:00.000Z"}}]});
    told
}

#[test]
fn an_image_is_asked_of_who_draws_it_and_of_nobody_else() {
    let core = core();
    let server = connect(&core);
    core.watch_library();
    server.replies(&core, LIVE, Ok(with_images()));
    core.open_design("website".into());
    assert!(core.composer(Target::Design).has_model);
    assert_eq!(core.design().expect("a kind").drawing, []);
    core.open_design("image".into());
    server.requests();
    let composer = core.composer(Target::Design);
    assert!(!composer.has_model && !composer.code);

    let versions = DesignChoice::Own {
        id: "versions".into(),
    };
    core.choose_design(versions.clone(), 1);
    let view = core.design().expect("a kind");
    assert_eq!(view.icon, "image");
    assert_eq!(view.sentence, "A wide image, in three versions");
    let words = view.words.iter();
    let words: Vec<_> = words.map(|word| (&*word.title, &*word.text)).collect();
    let said = [
        ("What it is for", "wide"),
        ("How many versions", "three versions"),
    ];
    assert_eq!(words, said);
    let drawing = view.drawing.iter();
    let drawing: Vec<_> = drawing.map(|word| (&*word.title, &*word.text)).collect();
    let said = [
        ("Who draws it", "Gemini Neon, with Nano Banana"),
        ("Reasoning", "High"),
    ];
    assert_eq!(drawing, said);
    assert_eq!(view.notice, None);
    core.choose_design(view.drawing[1].choice.clone(), 0);

    let payload = asks(&core, &server);
    assert_eq!(payload["choices"], json!({"versions": "three"}));
    let drawer = json!({"instanceId": "antigravity", "model": "neon",
        "options": {"effort": "low"}});
    assert_eq!(payload["drawer"], drawer);
    let (_, launch) = is_ready(&core, &server);
    assert_eq!(launch["modelSelection"], drawer, "the same draws");
    assert_eq!(launch["runtimeMode"], "approval-required");
}

#[test]
fn a_limit_and_the_lack_of_who_draws_are_said() {
    let core = core();
    let server = connect(&core);
    core.watch_library();
    server.replies(&core, LIVE, Ok(with_images()));
    core.open_design("image".into());
    let agents = core.design_options(DesignChoice::Drawer);
    let agents: Vec<_> = agents
        .into_iter()
        .map(|one| (one.name, one.group.unwrap_or_default(), one.chosen))
        .collect();
    let said = [
        ("Gemini Neon", "Antigravity, with Nano Banana", true),
        (
            "GPT-6.3 Astra",
            "Codex, with GPT Image · nothing left for now",
            false,
        ),
    ];
    let said = said.map(|(name, group, chosen)| (name.to_owned(), group.to_owned(), chosen));
    assert_eq!(agents, said);
    core.choose_design(DesignChoice::Drawer, 1);
    let notice = core.design().expect("a kind").notice.expect("a limit");
    assert!(notice.starts_with("The plan has no image left. It comes back "));

    let mut nobody = with_images();
    nobody["drawers"] = json!({"agents": [], "none": "Sign in to Codex to draw."});
    server.replies(&core, LIVE, Ok(nobody));
    let view = core.design().expect("a kind");
    assert_eq!(view.drawing, []);
    assert_eq!(view.notice.as_deref(), Some("Sign in to Codex to draw."));
    server.requests();
    let refused = core.send(Target::Design, ASKED.into());
    assert_eq!(refused.error.as_deref(), Some("Sign in to Codex to draw."));
    assert_eq!(server.requests().len(), 0);
}

/// The page of a website that takes the look of a project of code.
fn with_a_look(core: &Core) -> Server {
    let config = json!({"environment": {"environmentId": "home", "capabilities":
            {"libraryKinds": true, "libraryDesign": true}},
        "settings": {"defaultModelSelection": {"instanceId": "codex", "model": "m"},
            "defaultRuntimeMode": "auto-accept-edits"}});
    let server = online_with(core, config);
    server.lists(core, json!([]));
    core.watch_library();
    server.replies(core, LIVE, Ok(kinds()));
    core.open_design("website".into());
    assert_eq!(server.requests().len(), 0, "its own look asks nothing");
    core.choose_design(DesignChoice::Look, 1);
    server
}

#[test]
fn a_look_that_is_not_written_is_read_by_an_agent() {
    let core = core();
    let server = with_a_look(&core);
    let requests = server.requests();
    assert_eq!(requests.len(), 1, "{requests:?}");
    assert_eq!(requests[0].1, "libraryDesign.look");
    let project = requests[0].2["projectId"].clone();
    let look = || core.design().unwrap().look;
    assert_eq!(look(), None);
    let bare = json!({"projectId": project, "projectName": "Shop"});
    server.replies(&core, &requests[0].0, Ok(bare));
    let shown = look().unwrap();
    assert!(shown.can_read && shown.text.is_none() && !shown.busy);
    core.read_look();
    core.read_look();
    let requests = server.requests();
    assert_eq!(requests.len(), 1, "{requests:?}");
    assert_eq!(requests[0].2["projectId"], project);
    assert!(look().unwrap().busy);
    let ready = json!({"projectId": "designs", "folder": "/srv/Designs/look",
        "isProjectRoot": false, "title": "The look of Shop", "brief": "Read it."});
    server.replies(&core, &requests[0].0, Ok(ready));
    let requests = server.requests();
    let (key, method, launch) = &requests[0];
    assert_eq!(*method, "orchestration.launchThread");
    assert_eq!(launch["initialMessage"]["text"], "Read it.");
    assert_eq!(launch["runtimeMode"], "auto-accept-edits");
    assert_eq!(core.take_design(), None);
    assert!(look().unwrap().busy, "until its thread started");
    core.read_look();
    assert_eq!(server.requests().len(), 0, "one agent");
    server.replies(&core, key, Ok(json!({})));
    let thread = key.strip_prefix("launch:").unwrap();
    assert_eq!(core.take_design().as_deref(), Some(thread));
}

#[test]
fn a_look_is_read_again_each_time_the_page_opens() {
    let core = core();
    let server = with_a_look(&core);
    let (key, _, payload) = server.requests().remove(0);
    let mut told = json!({"projectId": payload["projectId"], "projectName": "Shop"});
    server.replies(&core, &key, Ok(told.clone()));
    core.choose_design(DesignChoice::Size, 1);
    assert_eq!(server.requests().len(), 0, "known on this page");
    core.open_design("website".into());
    let look = || core.design().unwrap().look.unwrap();
    assert_eq!(look().text, None, "what is known shows meanwhile");
    let (key, method, _) = server.requests().remove(0);
    assert_eq!(method, "libraryDesign.look");
    told["now"] = json!({"text": "Ink is black.", "revision": "1"});
    server.replies(&core, &key, Ok(told));
    assert_eq!(look().text.as_deref(), Some("Ink is black."));
}

#[test]
fn a_look_whose_thread_is_refused_gives_no_text_back() {
    let core = core();
    let server = with_a_look(&core);
    let (key, _, payload) = server.requests().remove(0);
    let bare = json!({"projectId": payload["projectId"], "projectName": "Shop"});
    server.replies(&core, &key, Ok(bare));
    core.read_look();
    let (key, _, first) = server.requests().remove(0);
    let ready = json!({"projectId": "designs", "folder": "/srv/Designs/look",
        "isProjectRoot": false, "title": "The look of Shop", "brief": "Read it."});
    server.replies(&core, &key, Ok(ready));
    let (key, ..) = server.requests().remove(0);
    server.replies(&core, &key, Err("The agent is signed out"));
    let toast = core.read(|app| app.session.toast.clone()).unwrap().0;
    assert_eq!(
        toast,
        "Could not start the thread: The agent is signed out."
    );
    core.read_look();
    let (_, _, again) = server.requests().remove(0);
    assert_eq!(first, again, "the same design");
}
