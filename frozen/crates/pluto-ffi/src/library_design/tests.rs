//! What there is beside a design, against a server that the test holds.

use serde_json::json;

use super::*;
use crate::session::fake_server::{Server, core, online_with};

const ID: &str = "design:p";

/// The design open, on a server that says `parts` of it.
fn opened(core: &Core, parts: Value) -> Server {
    let config = json!({"settings": {"defaultModelSelection": {"instanceId": "codex",
            "model": "m"}, "defaultRuntimeMode": "auto-accept-edits"},
        "environment": {"environmentId": "home", "capabilities": {"libraryMade": true,
            "libraryKinds": true, "libraryDesign": true}}});
    let server = online_with(core, config);
    server.lists(core, json!([]));
    core.show_made(true);
    let made = json!({"id": ID, "source": "design", "title": "Shop", "type": "page"});
    server.replies(core, "library-made:live", Ok(json!(1)));
    let list = json!({"made": [made], "total": 1, "all": 1});
    server.replies(core, "library-made:list", Ok(list));
    server.requests();
    core.open_made(ID.into(), "/tmp/nowhere".into());
    let (key, payload) = asked(&server, "libraryDesign.partsOf");
    assert_eq!(payload, json!({"id": ID}));
    server.replies(core, &key, Ok(parts));
    server
}

/// The one request of `method` sent since the last look.
#[track_caller]
fn asked(server: &Server, method: &str) -> (String, Value) {
    let mut requests = server.requests();
    requests.retain(|(_, one, _)| *one == method);
    assert_eq!(requests.len(), 1, "{method}: {requests:?}");
    let (key, _, payload) = requests.remove(0);
    (key, payload)
}

fn toast(core: &Core) -> String {
    let toast = core.read(|app| app.session.toast.clone());
    toast.map_or(String::new(), |(text, _)| text)
}

fn directions(kept: Option<&str>) -> Value {
    let one = |name: &str, file: &str| {
        json!({"name": name, "file": file, "type": "page",
        "picture": "1"})
    };
    let mut all = json!({"all": [one("Quiet", "quiet.html"), one("Loud", "loud.html")]});
    if let Some(kept) = kept {
        all["kept"] = json!(kept);
    }
    json!({"directions": all, "builds": []})
}

#[test]
fn a_server_without_it_is_asked_nothing_of_it() {
    let core = core();
    let config = json!({"settings": {}, "environment": {"environmentId": "home",
        "capabilities": {"libraryMade": true}}});
    let server = online_with(&core, config);
    core.update(|app, hub| read(&mut app.session, hub, ID));
    assert!(server.requests().is_empty());
    assert_eq!(core.made_parts(), None);
}

#[test]
fn a_direction_is_seen_kept_and_opened() {
    let core = core();
    let server = opened(&core, directions(None));
    let parts = core.made_parts().unwrap();
    let names: Vec<_> = parts.directions.iter().map(|one| &one.name).collect();
    assert_eq!(names, ["Quiet", "Loud"]);
    assert_eq!(core.direction_picture(1), None);
    let (_, payload) = asked(&server, "libraryDesign.still");
    assert_eq!(payload, json!({"id": ID, "file": "loud.html"}));
    core.keep_direction(1);
    core.keep_direction(0);
    let (key, payload) = asked(&server, "libraryDesign.keepDirection");
    assert_eq!(payload, json!({"id": ID, "file": "loud.html"}));
    assert!(core.made_parts().unwrap().busy.is_some());
    server.replies(&core, &key, Ok(directions(Some("loud.html"))));
    core.read_made_again();
    core.update(|app, _| lost(&mut app.session));
    let parts = core.made_parts().unwrap();
    assert!(parts.directions[1].kept && parts.busy.is_none());
    assert_eq!(parts.failure, None);
    assert_eq!(
        parts.directions_about,
        "Loud is kept. The others stay here."
    );
    core.keep_direction(1);
    let (key, payload) = asked(&server, "libraryDesign.keepDirection");
    assert_eq!(payload["file"], json!(null), "it is kept no more");
    server.replies(&core, &key, Err("The disk is full"));
    assert_eq!(
        toast(&core),
        "Could not keep this direction: The disk is full."
    );
    core.show_direction(0);
    let (_, payload) = asked(&server, "libraryMade.open");
    assert_eq!(payload, json!({"id": ID, "file": "quiet.html"}));
}

fn proposed(now: Option<&str>) -> Value {
    let mut told = json!({"projectId": "p", "projectName": "Shop",
        "proposed": {"text": "# Shop", "revision": "new"}});
    if let Some(now) = now {
        told["now"] = json!({"text": now, "revision": "old"});
    }
    told
}

#[test]
fn a_look_is_kept_as_it_was_shown() {
    let core = core();
    let look = |kept: bool| json!({"look": {"projectId": "p", "projectName": "Shop", "isKept": kept}, "builds": []});
    let server = opened(&core, look(false));
    assert!(core.made_look().unwrap().busy);
    let (key, _) = asked(&server, "libraryDesign.proposedLook");
    server.replies(&core, &key, Ok(proposed(Some("# Old"))));
    let shown = core.made_look().unwrap();
    assert_eq!(shown.now.as_deref(), Some("# Old"));
    assert_eq!(shown.proposed.as_deref(), Some("# Shop"));
    assert_eq!(shown.verb.as_deref(), Some("Replace DESIGN.md"));
    core.keep_made_look();
    let (key, payload) = asked(&server, "libraryDesign.keepLook");
    assert_eq!(payload, json!({"id": ID, "revision": "new", "over": "old"}));
    let kept = json!({"projectId": "p", "projectName": "Shop", "setAside": "looks/a.md"});
    server.replies(&core, &key, Ok(kept));
    assert_eq!(
        toast(&core),
        "What DESIGN.md said in Shop before is in looks/a.md."
    );
    // Both are read again, whatever came of it.
    let requests = server.requests();
    let methods: Vec<_> = requests.iter().map(|(_, method, _)| *method).collect();
    assert_eq!(
        methods,
        ["libraryDesign.partsOf", "libraryDesign.proposedLook"]
    );
    server.replies(&core, &requests[0].0, Ok(look(true)));
    let mut same = proposed(None);
    same["now"] = same["proposed"].clone();
    server.replies(&core, &requests[1].0, Ok(same));
    let shown = core.made_look().unwrap();
    assert_eq!((shown.now, shown.verb), (None, None));
}

#[test]
fn a_design_is_handed_to_a_project_unless_its_page_was_left() {
    let core = core();
    let server = opened(&core, json!({"builds": []}));
    // Its page, over the list's.
    core.show_made(true);
    assert!(core.made_parts().unwrap().can_build);
    let projects = core.build_projects();
    let first = core.read(|app| super::projects(&app.session)[0].id.clone());
    assert!(!projects.is_empty());
    core.build_made(0);
    let (key, payload) = asked(&server, "libraryDesign.build");
    assert_eq!(payload, json!({"id": ID, "projectId": first}));
    assert_eq!(core.take_build(true), None);
    let ready = json!({"build": "b", "projectId": first, "brief": "Build \u{201c}Shop\u{201d}."});
    server.replies(&core, &key, Ok(ready.clone()));
    assert_eq!(core.take_build(true), Some(first.clone()));
    assert_eq!(core.take_build(true), None, "once");
    assert_eq!(
        core.take_unsent("code".into()).as_deref(),
        Some("Build \u{201c}Shop\u{201d}.")
    );
    core.build_made(0);
    let (key, _) = asked(&server, "libraryDesign.build");
    core.update(|app, hub| read(&mut app.session, hub, "design:q"));
    server.replies(&core, &key, Ok(ready.clone()));
    assert_eq!(core.take_build(true), None, "another is open");
    // Back to the list before the answer, or under another page as it comes.
    core.update(|app, hub| read(&mut app.session, hub, ID));
    for is_left in [true, false] {
        core.build_made(0);
        let requests = server.requests();
        let (key, ..) = requests
            .iter()
            .find(|(_, method, _)| *method == "libraryDesign.build")
            .unwrap();
        if is_left {
            core.show_made(false);
        }
        server.replies(&core, key, Ok(ready.clone()));
        if is_left {
            core.show_made(true);
        } else {
            assert_eq!(core.take_build(false), None, "under another page");
        }
        assert_eq!(core.take_build(true), None, "who left is not brought there");
    }
    assert_eq!(core.take_unsent("code".into()), None);
}

#[test]
fn the_direction_that_is_kept_is_built_whichever_was_looked_at() {
    let core = core();
    let server = opened(&core, directions(None));
    let built = || {
        core.build_made(0);
        let (key, payload) = asked(&server, "libraryDesign.build");
        server.replies(&core, &key, Err("Not now"));
        payload["file"].clone()
    };
    core.show_direction(0);
    core.keep_direction(1);
    let (key, _) = asked(&server, "libraryDesign.keepDirection");
    server.replies(&core, &key, Ok(directions(Some("loud.html"))));
    assert_eq!(built(), json!(null), "the first, which is the kept one");
    core.show_direction(0);
    assert_eq!(built(), json!(null), "Quiet was only looked at");
    core.show_direction(1);
    assert_eq!(built(), json!("loud.html"));
}

#[test]
fn a_comparison_cut_on_its_way_is_asked_again() {
    let core = core();
    let build = json!({"id": "b", "projectName": "Shop", "comparisons": [{"id": "c",
        "name": "Home"}]});
    let server = opened(&core, json!({"builds": [build]}));
    core.show_made(true);
    core.open_comparison("c".into());
    let (_, first) = asked(&server, "libraryDesign.comparison");
    core.update(|app, _| lost(&mut app.session));
    assert!(core.comparison().unwrap().failure.is_some());
    core.read_made_again();
    core.update(|app, hub| read(&mut app.session, hub, ID));
    let requests = server.requests();
    let again = requests
        .iter()
        .rfind(|(_, method, _)| *method == "libraryDesign.comparison");
    let (key, _, payload) = again.expect("asked again");
    assert_eq!(*payload, first);
    server.replies(&core, key, Ok(json!({"pictures": []})));
    assert_eq!(core.comparison().unwrap().failure, None);
    core.update(|app, hub| read(&mut app.session, hub, ID));
    let requests = server.requests();
    let asks = |(_, method, _): &&(String, _, Value)| *method == "libraryDesign.comparison";
    assert_eq!(requests.iter().filter(asks).count(), 0, "it is whole");
}

#[test]
fn nothing_is_built_before_what_it_is_is_known() {
    let core = core();
    let server = opened(&core, json!({"builds": []}));
    core.update(|app, hub| read(&mut app.session, hub, "design:q"));
    let can_build = || core.made_parts().unwrap().can_build;
    assert!(!can_build(), "not known yet");
    let (key, _) = asked(&server, "libraryDesign.partsOf");
    server.replies(&core, &key, Err("The disk is full"));
    assert!(!can_build(), "it could not be read");
    core.read_made_again();
    core.update(|app, hub| read(&mut app.session, hub, "design:q"));
    let requests = server.requests();
    let (key, ..) = requests
        .iter()
        .rfind(|(_, _, payload)| payload["id"] == "design:q")
        .unwrap();
    server.replies(&core, key, Ok(directions(None)));
    assert!(!can_build(), "no direction is kept");
}

#[test]
fn what_was_built_is_compared() {
    let core = core();
    let builds = json!({"builds": [{"id": "b", "projectId": "p", "projectName": "Shop",
        "threadId": "t", "comparisons": [{"id": "c", "name": "Home", "note": "The font."}]},
        {"id": "a", "projectId": "p", "projectName": "Shop", "comparisons": []}]});
    let server = opened(&core, builds);
    let parts = core.made_parts().unwrap();
    assert_eq!(parts.builds[0].comparisons[0].name, "Home");
    assert!(parts.builds[0].nothing.is_none() && parts.builds[1].nothing.is_some());
    core.open_comparison("c".into());
    let (key, payload) = asked(&server, "libraryDesign.comparison");
    assert_eq!(payload, json!({"build": "b", "comparison": "c"}));
    assert_eq!(core.comparison().unwrap().pictures, None);
    // An address elsewhere is never fetched.
    let pictures = json!({"pictures": [
        {"name": "The design", "relativeUrl": "https://elsewhere.example/a.png"},
        {"name": "What was built"}]});
    server.replies(&core, &key, Ok(pictures));
    let pair = core.comparison().unwrap();
    assert_eq!(pair.title, "Home in Shop");
    let pictures = pair.pictures.unwrap();
    let names: Vec<_> = pictures.iter().map(|one| one.name.as_str()).collect();
    assert_eq!(names, ["The design", "What was built"]);
    assert!(
        pictures.iter().all(|one| one.is_missing),
        "said, not waited for"
    );
    assert_eq!(core.comparison_picture(0), None);
}

#[test]
fn an_older_answer_is_dropped_and_a_cut_keeps_what_is_known() {
    let core = core();
    let server = opened(&core, directions(None));
    core.read_made_again();
    let (first, _) = asked(&server, "libraryDesign.partsOf");
    core.read_made_again();
    let (second, _) = asked(&server, "libraryDesign.partsOf");
    server.replies(&core, &second, Ok(directions(Some("loud.html"))));
    server.replies(&core, &first, Ok(directions(None)));
    assert!(core.made_parts().unwrap().directions[1].kept);
    core.keep_direction(0);
    core.update(|app, _| lost(&mut app.session));
    let parts = core.made_parts().unwrap();
    assert!(parts.directions[1].kept && parts.busy.is_none());
    assert!(toast(&core).starts_with("Could not keep this direction"));
}
