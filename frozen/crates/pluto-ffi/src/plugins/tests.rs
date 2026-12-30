//! The plugins against a server that the test holds.

use pluto_core::protocol::{Event, Route};

use super::*;
use crate::session::fake_server::{Server, core, online, online_with};

fn connect(core: &Core) -> Server {
    let server = online_with(
        core,
        json!({"environment": {"environmentId": "home",
            "capabilities": {"localPlugins": true}}}),
    );
    server.lists(core, json!([]));
    server
}

fn state() -> Value {
    json!({"plugins": [
        {"id": "blender", "name": "Blender", "enabled": true,
            "probe": {"status": "available", "version": "5.3.1",
                "backends": {"eevee": true, "cyclesCpu": true, "cyclesHip": false}},
            "settings": {"backend": "eevee", "gpuEnabled": false},
            "defaults": [
                {"useId": "three:a-game", "label": "3D for a game (.glb)", "selected": "blender",
                    "engines": [{"id": "threejs", "name": "three.js"},
                        {"id": "blender", "name": "Blender"}]},
                {"useId": "three:a-render", "label": "A 3D render", "selected": "blender",
                    "engines": [{"id": "blender", "name": "Blender"}]}]},
        {"id": "onlyoffice", "name": "OnlyOffice", "enabled": true,
            "probe": {"status": "available", "version": "10.4.0.12"},
            "settings": {"binaryPath": ""}, "defaults": []},
        {"id": "typst", "name": "Typst", "enabled": true,
            "probe": {"status": "unavailable", "reason": "Typst is not installed on this computer."},
            "settings": {"binaryPath": ""}, "defaults": [
                {"useId": "document:a4", "label": "A4 document (.pdf)", "selected": "web",
                    "engines": [{"id": "web", "name": "a web page"},
                        {"id": "typst", "name": "Typst"}]}]},
        {"id": "slime", "name": "SlimeEngine", "enabled": false,
            "probe": {"status": "unavailable", "reason": "It is not installed."}}],
        "liveSessions": []})
}

/// Whether the state was asked for since the last look.
fn follows(server: &Server) -> bool {
    let ours = |action| matches!(action, Action::Stream { key, .. } if key == LIVE);
    server.actions.try_iter().any(ours)
}

#[test]
fn what_the_computer_has_is_shown_and_what_really_renders() {
    let core = core();
    let server = connect(&core);
    assert!(core.has_local_plugins());
    assert!(!follows(&server), "nothing is asked before the page opens");
    core.watch_plugins();
    assert!(follows(&server));
    assert_eq!(core.plugins().plugins, None);
    server.replies(&core, LIVE, Ok(state()));
    let rows = core.plugins().plugins.expect("the plugins");
    let [blender, office, typst, slime] = &rows[..] else {
        panic!("{rows:?}")
    };
    assert_eq!(blender.status, "Available · Blender 5.3.1");
    // The graphics card is not allowed: the processor renders, and it is said.
    assert_eq!(blender.renders_with.as_deref(), Some("Cycles (CPU)"));
    assert_eq!(blender.notes.len(), 1);
    let uses = blender
        .defaults
        .iter()
        .map(|of| (&*of.label, &*of.selected));
    let uses: Vec<_> = uses.collect();
    assert_eq!(uses, [("3D for a game (.glb)", "Blender")]);
    assert_eq!(office.status, "Available · OnlyOffice 10.4.0.12");
    assert_eq!(
        (office.renders_with.as_deref(), office.notes.len()),
        (None, 0)
    );
    assert_eq!(typst.status, "Unavailable");
    assert_eq!(typst.notes, ["Typst is not installed on this computer."]);
    assert_eq!(typst.renders_with, None);
    assert_eq!(typst.defaults[0].selected, "a web page");
    // A later server's.
    assert_eq!((&*slime.name, slime.enabled), ("SlimeEngine", false));
    assert_eq!(slime.renders_with, None);
    assert_eq!(slime.notes, ["It is not installed."]);
}

#[test]
fn a_failure_shows_beside_what_was_told_and_can_be_asked_again() {
    let core = core();
    let server = connect(&core);
    core.watch_plugins();
    server.replies(&core, LIVE, Ok(state()));
    let route = Route::Rpc(LIVE.into());
    server.says(&core, Event::Failed(route, "No disk".into()));
    let view = core.plugins();
    assert_eq!(view.failure.as_deref(), Some("No disk"));
    assert!(view.plugins.is_some());
    follows(&server);
    core.watch_plugins();
    assert!(follows(&server));
    server.replies(&core, LIVE, Ok(json!("nonsense")));
    assert_eq!(core.plugins().failure.as_deref(), Some(UNREADABLE));
    core.watch_plugins();
    server.replies(&core, LIVE, Ok(state()));
    assert_eq!(core.plugins().failure, None);
}

#[test]
fn a_new_connection_follows_again_where_there_are_plugins() {
    let core = core();
    let first = connect(&core);
    core.watch_plugins();
    first.replies(&core, LIVE, Ok(state()));
    first.hangs_up(&core);
    assert!(core.plugins().plugins.is_some(), "they stay meanwhile");
    let second = connect(&core);
    assert!(follows(&second));
    second.hangs_up(&core);
    // The server went back to a version without them.
    let old = online(&core);
    assert!(!core.has_local_plugins() && core.plugins().plugins.is_none());
    core.watch_plugins();
    assert!(!follows(&old));
}
