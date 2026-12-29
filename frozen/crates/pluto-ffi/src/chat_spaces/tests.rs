//! The places of the chats, on a server that the test holds.

use pluto_core::protocol::{Action, Event, NO_SUCH_FILE, Route};
use serde_json::{Value, json};

use crate::Core;
use crate::compose::Target;
use crate::session::fake_server::{Server, core, online_with};

use super::*;

const NO_FILE: &str = NO_SUCH_FILE;

fn config() -> Value {
    json!({"settings": {}, "scratchWorkspaceRoot": "/x/scratch",
        "environment": {"environmentId": "home", "capabilities": {"memory": true}},
        "providers": [{"instanceId": "codex", "driver": "codex", "enabled": true,
            "installed": true, "models": [{"slug": "gpt", "name": "GPT"}]}]})
}

fn project(id: &str, root: &str) -> Value {
    json!({"id": id, "title": id, "workspaceRoot": root})
}

fn lists(core: &Core, server: &Server, projects: Value) {
    let list = json!({"kind": "snapshot", "snapshot": {"snapshotSequence": 1,
        "projects": projects, "threads": []}});
    server.says(core, Event::Data(Route::Shell, list));
}

/// The chats, the chat project "trip", and the code project "code".
fn all() -> Value {
    json!([
        project("chats", "/x/chats"),
        project("trip", "/x/chat-projects/trip"),
        project("code", "/x/code")
    ])
}

/// The folders of the places asked for since the last look.
fn asked(server: &Server) -> Vec<(String, String)> {
    let requests = server.requests().into_iter();
    let made = requests.filter(|(_, method, _)| *method == "projects.mutate");
    made.map(|(key, _, command)| {
        assert_eq!(command["type"], "project.create");
        assert_eq!(command["createWorkspaceRootIfMissing"], true);
        (key, command["workspaceRoot"].as_str().unwrap().to_owned())
    })
    .collect()
}

/// The files written since the last look, the reads answered with `held`.
fn written(core: &Core, server: &Server, held: &[(&str, Value)]) -> Vec<(String, Value)> {
    let mut written = Vec::new();
    loop {
        let requests = server.requests();
        if requests.is_empty() {
            return written;
        }
        for (key, method, payload) in requests {
            let word = |field: &str| payload[field].as_str().unwrap_or_default().to_owned();
            let path = format!("{}/{}", word("cwd"), word("relativePath"));
            match method {
                "projects.readFile" => {
                    let file = held.iter().find(|(name, _)| *name == path);
                    let file = file.map(|(_, held)| held.to_string());
                    let read = file.map(|file| {
                        json!({"contents": file, "byteLength": file.len(), "truncated": false})
                    });
                    server.replies(core, &key, read.ok_or(NO_FILE));
                }
                "projects.writeFile" => {
                    let contents = serde_json::from_str(&word("contents")).expect("JSON");
                    written.push((path, contents));
                    server.replies(core, &key, Ok(json!({})));
                }
                _ => {}
            }
        }
    }
}

fn toast(core: &Core) -> String {
    let app = core.hub.lock();
    let toast = app.session.toast.clone();
    toast.map(|(text, _)| text).unwrap_or_default()
}

fn sent_to(server: &Server) -> Option<String> {
    let launched = server.actions.try_iter().find_map(|action| match action {
        Action::Request { payload, .. } if payload["initialMessage"].is_object() => Some(payload),
        _ => None,
    })?;
    launched["projectId"].as_str().map(str::to_owned)
}

#[test]
fn the_first_new_chat_makes_the_space_of_the_chats() {
    let core = core();
    let server = online_with(&core, config());
    core.set_chat(true);
    assert_eq!(asked(&server), [], "the list is not there yet");
    lists(&core, &server, json!([project("code", "/x/code")]));
    let made = asked(&server);
    assert_eq!(made.len(), 1);
    assert_eq!(made[0].1, "/x/chats");
    // A message sent before it is there stays in the composer.
    let early = core.send(Target::Chat, "Hello".into());
    assert_eq!(
        (early.error.as_deref(), early.created),
        (Some(NOT_READY), None)
    );
    assert_eq!(asked(&server), [], "it is on its way");
    server.replies(&core, &made[0].0, Ok(json!({"sequence": 1})));
    assert_eq!(
        written(&core, &server, &[]),
        [(
            "/x/chats/.pluto/chat.json".to_owned(),
            json!({"version": 1})
        )]
    );
    lists(&core, &server, all());
    assert_eq!(asked(&server), []);
    assert!(core.send(Target::Chat, "Hello".into()).created.is_some());
    assert_eq!(sent_to(&server).as_deref(), Some("chats"));
}

#[test]
fn a_refused_space_is_said_and_asked_again_by_a_message_alone() {
    let core = core();
    let server = online_with(&core, config());
    core.set_chat(true);
    lists(&core, &server, json!([]));
    let made = asked(&server);
    server.replies(&core, &made[0].0, Err("The disk is full"));
    assert!(
        toast(&core).ends_with("The disk is full"),
        "{}",
        toast(&core)
    );
    lists(&core, &server, json!([]));
    assert_eq!(asked(&server), [], "never again by itself");
    core.send(Target::Chat, "Hello".into());
    assert_eq!(asked(&server).len(), 1);
}

#[test]
fn code_and_an_old_server_make_no_place() {
    let core = core();
    let server = online_with(&core, config());
    core.set_chat(false);
    lists(&core, &server, json!([]));
    assert_eq!(asked(&server), []);

    let core = super::super::session::fake_server::core();
    let server = online_with(&core, json!({"settings": {}}));
    core.set_chat(true);
    lists(&core, &server, json!([]));
    assert_eq!(asked(&server), []);
    assert_eq!(core.new_chat_project("Trip".into()), None);
    let sent = core.send(Target::Chat, "Hello".into());
    assert_eq!(sent.error.as_deref(), Some(NO_ROOM));
}

#[test]
fn a_temporary_chat_makes_its_place_and_leaves_the_project() {
    let core = core();
    let server = online_with(&core, config());
    lists(&core, &server, all());
    core.new_chat_in(Some("trip".into()));
    assert_eq!(core.home().chat_project.as_deref(), Some("trip"));
    assert_eq!(asked(&server), []);
    core.set_temporary(true);
    assert_eq!(core.home().chat_project, None);
    let made = asked(&server);
    assert_eq!(made[0].1, "/x/temporary-chats");
    server.replies(&core, &made[0].0, Ok(json!({"sequence": 1})));
    let instructions = json!({"version": 1, "about": "Lives in Lyon", "style": ""});
    let held = [("/x/chats/.pluto/instructions.json", instructions)];
    let written = written(&core, &server, &held);
    let at = |path: &str| {
        let file = written.iter().find(|(name, _)| name == path);
        file.map(|(_, held)| held.clone()).unwrap_or_default()
    };
    let profile = at("/x/temporary-chats/.pluto/chat.json");
    assert_eq!(profile, json!({"version": 1, "temporary": true}));
    let given = at("/x/temporary-chats/.pluto/instructions.json");
    assert_eq!(given["about"], "Lives in Lyon");
}

#[test]
fn a_project_is_made_with_its_name_and_its_chats_go_there() {
    let core = core();
    let server = online_with(&core, config());
    lists(&core, &server, all());
    let new = core.new_chat_project(" Garden ".into()).expect("a project");
    let made = asked(&server);
    let root = made[0].1.clone();
    assert!(root.starts_with("/x/chat-projects/"));
    assert_eq!(made[0].0, new.key);
    server.replies(&core, &new.key, Ok(json!({"sequence": 1})));
    let written = written(&core, &server, &[]);
    let name = written
        .iter()
        .find(|(path, _)| *path == format!("{root}/.pluto/project.json"));
    assert_eq!(name.expect("its name").1["name"], "Garden");
    assert!(
        written
            .iter()
            .any(|(path, _)| *path == format!("{root}/.pluto/chat.json"))
    );

    let mut projects = all();
    let garden = json!({"id": new.id, "title": "Garden", "workspaceRoot": root});
    projects.as_array_mut().unwrap().push(garden);
    lists(&core, &server, projects);
    let rows = core.chat_projects().into_iter();
    let rows: Vec<_> = rows.map(|row| (row.name, row.chats)).collect();
    let row = |name: &str| (name.to_owned(), "0 chats".to_owned());
    assert_eq!(rows, [row("Garden"), row("trip")]);
    core.new_chat_in(Some(new.id.clone()));
    core.send(Target::Chat, "Tulips".into());
    assert_eq!(sent_to(&server), Some(new.id));
    // The next one is a chat of no project.
    core.open_draft();
    core.send(Target::Chat, "Hello".into());
    assert_eq!(sent_to(&server).as_deref(), Some("chats"));
}

#[test]
fn a_place_whose_answer_was_lost_is_set_up_once_it_shows() {
    let core = core();
    let server = online_with(&core, config());
    lists(&core, &server, all());
    core.new_chat_project("Garden".into()).expect("a project");
    let root = asked(&server)[0].1.clone();
    server.hangs_up(&core);
    let server = online_with(&core, config());
    let garden = json!([project("chats", "/x/chats"), project("garden", &root)]);
    lists(&core, &server, garden);
    let written = written(&core, &server, &[]);
    assert!(
        written
            .iter()
            .any(|(path, _)| *path == format!("{root}/.pluto/project.json"))
    );
}

#[test]
fn a_project_asked_for_again_is_the_same_one() {
    let core = core();
    let server = online_with(&core, config());
    lists(&core, &server, all());
    let new = core.new_chat_project("Garden".into()).expect("a project");
    let root = asked(&server)[0].1.clone();
    server.hangs_up(&core);
    let server = online_with(&core, config());
    let again = core.new_chat_project("Garden ".into()).expect("a project");
    assert_eq!(again.id, new.id);
    assert_eq!(asked(&server), [(again.key.clone(), root.clone())]);
    // The first try had made it.
    server.replies(&core, &again.key, Err("The folder belongs to a project"));
    let garden = json!([project("chats", "/x/chats"), project(&new.id, &root)]);
    lists(&core, &server, garden);
    let written = written(&core, &server, &[]);
    let name = format!("{root}/.pluto/project.json");
    assert!(written.iter().any(|(path, _)| *path == name));
    // Another of the same name is another project.
    let other = core.new_chat_project("Garden".into()).expect("a project");
    assert_ne!(other.id, new.id);
}

#[test]
fn a_new_connection_makes_no_place_before_its_list() {
    let core = core();
    let server = online_with(&core, config());
    core.set_chat(true);
    lists(&core, &server, json!([]));
    assert_eq!(asked(&server).len(), 1);
    server.hangs_up(&core);
    let server = online_with(&core, config());
    core.send(Target::Chat, "Hello".into());
    assert_eq!(asked(&server), [], "the server may have made it");
    lists(&core, &server, all());
    assert_eq!(asked(&server), []);
}

#[test]
fn a_project_counts_a_chat_with_its_versions_as_one() {
    let core = core();
    let server = online_with(&core, config());
    let chat = |id: &str, from: Value| {
        json!({"id": id, "projectId": "trip", "title": "Tea", "status": "idle",
            "createdAt": "2026-12-29T10:00:00.000Z", "updatedAt": "2026-12-29T10:00:00.000Z",
            "forkedFrom": from})
    };
    let fork = json!({"type": "run", "threadId": "a", "runId": "a-1"});
    let list = json!({"kind": "snapshot", "snapshot": {"snapshotSequence": 1, "projects": all(),
        "threads": [chat("a", Value::Null), chat("b", fork)]}});
    server.says(&core, Event::Data(Route::Shell, list));
    assert_eq!(core.chat_projects()[0].chats, "1 chat");
    assert_eq!(core.chat_project("trip".into()).unwrap().chats.len(), 1);
}

#[test]
fn a_project_shows_what_its_chats_alone_remember() {
    let core = core();
    let server = online_with(&core, config());
    lists(&core, &server, all());
    assert_eq!(core.chat_project("trip".into()).unwrap().memories, None);
    core.watch_memory();
    let entry = |id: &str, project: Option<&str>| {
        json!({"id": id, "version": 1, "text": id, "projectId": project,
            "origin": {"type": "owner"}, "createdAt": "2026-12-01T10:00:00.000Z",
            "updatedAt": "2026-12-01T10:00:00.000Z"})
    };
    let told = json!({"enabled": true, "learn": true, "sensitive": false, "changes": [],
        "entries": [entry("a", None), entry("b", Some("trip"))],
        "withheldFrom": [], "privateProjects": [], "readings": {"chats": 0, "tokens": 0}});
    server.replies(&core, crate::remembered::LIVE, Ok(told));
    let memories = core.chat_project("trip".into()).unwrap().memories.unwrap();
    let ids: Vec<_> = memories.iter().map(|memory| memory.id.as_str()).collect();
    assert_eq!(ids, ["b"]);
    assert_eq!(core.remembered_entry("b".into()).unwrap().text, "b");
    assert_eq!(core.chat_project("code".into()), None);
}
