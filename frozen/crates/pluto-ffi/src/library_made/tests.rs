//! What was made against a server that the test holds.

use std::io::{Read, Write};
use std::net::TcpListener;

use super::*;
use crate::session::fake_server::{Server, core, online, online_at};

fn made(id: &str) -> Value {
    json!({"id": id, "source": "design", "title": "Shop", "type": "page", "kind": "Website",
        "at": "2026-12-28T10:00:00.000Z", "threadId": "t", "threadTitle": "First ideas",
        "picture": "17"})
}

fn whole(id: &str) -> Value {
    json!({
        "made": made(id),
        "files": [{"name": "index.html", "type": "page", "exports": ["html", "pdf"],
                "drawnBy": "Drawn by a model", "check": {"ok": true, "notes": ["2 parts."]}},
            {"name": "notes.html", "type": "page", "exports": ["html"]}],
        "exports": ["zip"],
    })
}

fn versions() -> Value {
    let version = |id: &str| {
        json!({"id": id, "at": "2026-12-28T10:00:00.000Z",
        "changed": ["index.html"], "changedCount": 1})
    };
    json!({"versions": [version("b"), version("a")], "older": 3, "canRestore": true})
}

fn list(ids: &[&str]) -> Value {
    let made: Vec<_> = ids.iter().map(|id| made(id)).collect();
    json!({"made": made, "total": ids.len(), "all": ids.len()})
}

fn connect(core: &Core, address: &str) -> Server {
    let config = json!({"settings": {},
        "environment": {"environmentId": "home", "capabilities": {"libraryMade": true}}});
    online_at(core, address, config)
}

/// The list is asked for with the first word of the stream.
fn listed(core: &Core, address: &str) -> Server {
    let server = connect(core, address);
    core.show_made(true);
    assert!(follows(&server));
    server.replies(core, LIVE, Ok(json!(1)));
    let requests = server.requests();
    assert_eq!(requests.len(), 1, "{requests:?}");
    assert_eq!(
        (requests[0].0.as_str(), requests[0].1),
        (LIST, "libraryMade.list")
    );
    server.replies(core, LIST, Ok(list(&["design:p", "design:q"])));
    server
}

fn follows(server: &Server) -> bool {
    let ours = |action| matches!(action, Action::Stream { key, .. } if key == LIVE);
    server.actions.try_iter().any(ours)
}

/// One that is open with its files and its versions.
fn opened(core: &Core, address: &str, folder: &str) -> Server {
    let server = listed(core, address);
    core.open_made("design:p".into(), folder.into());
    answers(core, &server);
    server
}

/// Answers what the open one asks; gives the payloads.
fn answers(core: &Core, server: &Server) -> Vec<Value> {
    let requests = server.requests();
    for (key, method, _) in &requests {
        let answer = match *method {
            "libraryMade.versions" | "libraryMade.restore" => versions(),
            "libraryMade.get" => whole("design:p"),
            _ => continue,
        };
        server.replies(core, key, Ok(answer));
    }
    requests
        .into_iter()
        .map(|(_, _, payload)| payload)
        .collect()
}

/// The only request sent since the last look.
fn asked(server: &Server) -> (String, &'static str, Value) {
    let mut requests = server.requests();
    assert_eq!(requests.len(), 1, "{requests:?}");
    requests.remove(0)
}

fn toast(core: &Core) -> String {
    core.read(|app| app.session.toast.clone())
        .map_or(String::new(), |(text, _)| text)
}

#[test]
fn a_server_without_the_list_says_nothing_of_it() {
    let core = core();
    let server = online(&core);
    core.show_made(true);
    assert_eq!(core.made(), None);
    assert!(!follows(&server));
}

#[test]
fn the_list_is_followed_while_a_page_shows_it() {
    let core = core();
    let server = listed(&core, "nowhere");
    let list = core.made().unwrap();
    let titles: Vec<_> = list.rows.iter().map(|row| row.title.as_str()).collect();
    assert_eq!(titles, ["Shop", "Shop"]);
    assert!(
        list.rows[0].about.starts_with("Website \u{b7} "),
        "{list:?}"
    );
    assert!(
        list.rows[0].about.ends_with(" \u{b7} First ideas"),
        "{list:?}"
    );
    // The page of one opens over it, before the list's is put away.
    core.show_made(true);
    core.show_made(false);
    assert!(server.actions.try_iter().next().is_none());
    core.show_made(false);
    let stops = |action| matches!(action, Action::StopStream(key) if key == LIVE);
    assert!(server.actions.try_iter().any(stops));
    // What changes now is read when the page shows again.
    server.replies(&core, LIVE, Ok(json!(2)));
    assert!(server.requests().is_empty());
}

#[test]
fn a_search_and_a_filter_are_the_servers() {
    let core = core();
    let server = listed(&core, "nowhere");
    core.look_for_made("shop".into());
    let (_, _, payload) = asked(&server);
    assert_eq!(payload["query"], "shop");
    server.replies(&core, LIST, Ok(list(&["design:p"])));
    core.filter_made(1);
    assert_eq!(asked(&server).2["show"], "designs");
    server.replies(&core, LIST, Err("The disk is gone."));
    assert_eq!(
        core.made().unwrap().failure.as_deref(),
        Some("The disk is gone.")
    );
    core.retry_made();
    asked(&server);
}

#[test]
fn a_new_connection_reads_it_again() {
    let core = core();
    listed(&core, "nowhere").hangs_up(&core);
    let server = connect(&core, "nowhere");
    assert!(follows(&server));
    server.replies(&core, LIVE, Ok(json!(1)));
    assert_eq!(asked(&server).0, LIST);
}

#[test]
fn one_opens_with_its_files_its_versions_and_what_it_is_saved_as() {
    let core = core();
    let server = opened(&core, "nowhere", "");
    let view = core.made_open().unwrap();
    assert_eq!(view.thread.as_deref(), Some("t"));
    assert_eq!(view.files.len(), 2);
    assert!(view.files[0].chosen && !view.files[1].chosen);
    let names: Vec<_> = view.versions.iter().map(|one| one.name.as_str()).collect();
    assert_eq!(names, ["Now", "index.html", "index.html"]);
    assert_eq!(view.older.as_deref(), Some("3 older ones are not listed."));
    assert!(view.versions[0].chosen && !view.can_restore);
    assert_eq!(view.saves, ["One HTML file", "PDF", "All its files (ZIP)"]);
    let about = [
        "Checked: nothing wrong was found.",
        "2 parts.",
        "Drawn by a model",
    ];
    assert_eq!(view.about, about);
    assert!(!view.is_wrong && view.row.picture.is_some());
    core.choose_made_file(1);
    let second = core.made_open().unwrap();
    assert_eq!(second.saves, ["One HTML file", "All its files (ZIP)"]);
    assert_eq!(second.about, [""; 0]);
    assert_eq!(second.row.picture, None, "it is of the first file");
    core.choose_made_file(0);
    core.choose_made_version(2);
    // Its files are still those of now.
    let view = core.made_open().unwrap();
    assert_eq!((view.about.len(), view.row.picture), (0, None));
    let payloads = answers(&core, &server);
    assert!(
        payloads.contains(&json!({"id": "design:p", "version": "a"})),
        "{payloads:?}"
    );
    let view = core.made_open().unwrap();
    assert!(view.versions[2].chosen && view.can_restore);
    // The check is of what is there now.
    assert_eq!(view.about, ["Drawn by a model"]);
    core.choose_made_version(0);
    let picture = || core.made_open().unwrap().row.picture;
    assert_eq!(picture(), None, "the first file now is not known yet");
    answers(&core, &server);
    assert!(picture().is_some());
}

#[test]
fn a_fault_that_the_check_found_is_marked() {
    let core = core();
    let server = opened(&core, "nowhere", "");
    let mut faulty = whole("design:p");
    faulty["files"][0]["check"] = json!({"ok": false, "notes": ["C4 divides by zero."]});
    core.read_made_again();
    let requests = server.requests();
    let get = (requests.iter()).find(|(_, method, _)| *method == "libraryMade.get");
    server.replies(&core, &get.expect("it is read again").0, Ok(faulty));
    let view = core.made_open().unwrap();
    assert!(view.is_wrong, "{:?}", view.about);
}

#[test]
fn a_version_is_restored_once_and_what_is_there_shows_again() {
    let core = core();
    let server = opened(&core, "nowhere", "");
    core.restore_made();
    assert!(
        server.requests().is_empty(),
        "what is there now is no version"
    );
    core.choose_made_version(1);
    answers(&core, &server);
    core.restore_made();
    core.restore_made();
    let (key, method, payload) = asked(&server);
    assert_eq!(method, "libraryMade.restore");
    assert_eq!(payload, json!({"id": "design:p", "version": "b"}));
    assert_eq!(core.made_open().unwrap().busy.as_deref(), Some(RESTORING));
    server.replies(&core, &key, Ok(versions()));
    let view = core.made_open().unwrap();
    assert!(view.busy.is_none() && view.versions[0].chosen);
    assert_eq!(toast(&core), "Restored as a new version");
}

#[test]
fn a_connection_that_drops_leaves_nothing_waiting() {
    let core = core();
    let server = opened(&core, "nowhere", "");
    core.choose_made_version(1);
    answers(&core, &server);
    core.restore_made();
    server.hangs_up(&core);
    assert_eq!(core.made_open().unwrap().busy, None);
    assert_eq!(
        toast(&core),
        "Could not restore it: The connection dropped before the server answered, which may have \
            done it all the same."
    );
    core.show_made_page();
    assert_eq!(core.made_open().unwrap().busy, None);
}

#[test]
fn what_a_restore_came_to_is_said_though_its_page_was_left() {
    let core = core();
    let server = opened(&core, "nowhere", "");
    core.choose_made_version(1);
    answers(&core, &server);
    core.restore_made();
    let (key, ..) = asked(&server);
    core.open_made("design:p".into(), String::new());
    server.requests();
    assert_eq!(core.made_open().unwrap().busy.as_deref(), Some(RESTORING));
    core.open_made("design:q".into(), String::new());
    server.requests();
    assert_eq!(core.made_open().unwrap().busy, None);
    server.replies(&core, &key, Err("An agent is working on this design."));
    assert_eq!(
        toast(&core),
        "Could not restore it: An agent is working on this design."
    );
}

#[test]
fn one_whose_page_is_closed_is_read_no_more() {
    let core = core();
    let server = opened(&core, "nowhere", "");
    core.show_made(true);
    server.replies(&core, LIVE, Ok(json!(2)));
    assert_eq!(
        answers(&core, &server).len(),
        3,
        "the list, and the open one"
    );
    server.replies(&core, LIST, Ok(list(&["design:p"])));
    core.show_made(false);
    server.replies(&core, LIVE, Ok(json!(3)));
    assert_eq!(asked(&server).0, LIST);
}

#[test]
fn a_picture_is_asked_for_again_after_a_cut_and_kept_while_the_list_shows() {
    let core = core();
    let server = listed(&core, "nowhere");
    let picture = || core.made_picture("design:p".into(), "17".into());
    assert_eq!((picture(), picture()), (None, None));
    assert_eq!(asked(&server).1, "libraryMade.picture");
    server.hangs_up(&core);
    let server = connect(&core, "nowhere");
    server.requests();
    assert_eq!(picture(), None);
    let (key, method, _) = asked(&server);
    assert_eq!(method, "libraryMade.picture");
    // Refused, then the connection drops: the next one is asked too.
    server.replies(&core, &key, Err("It took too long."));
    let elsewhere = "direct:https://pluto.example/a.png";
    core.update(|app, _| assert!(app.session.start_asset(elsewhere)));
    server.hangs_up(&core);
    let server = connect(&core, "nowhere");
    server.requests();
    assert_eq!(picture(), None);
    assert_eq!(asked(&server).1, "libraryMade.picture");
    // One that the phone downloads by itself goes on.
    core.update(|app, _| assert!(!app.session.start_asset(elsewhere)));
    core.update(|app, _| {
        let key = "made:design:p:17".to_owned();
        app.session.finish_asset(key, Ok(vec![7]));
    });
    assert_eq!((picture(), picture()), (Some(vec![7]), Some(vec![7])));
    core.show_made(false);
    let left = core.read(|app| app.session.assets.keys().cloned().collect::<Vec<_>>());
    assert_eq!(left, [elsewhere]);
}

#[test]
fn a_page_opens_at_an_address_of_the_server_alone() {
    let core = core();
    let server = opened(&core, "http://pluto.example:3773", "");
    core.show_made_page();
    let (key, method, _) = asked(&server);
    assert_eq!(method, "libraryMade.open");
    server.replies(
        &core,
        &key,
        Ok(json!({"relativeUrl": "/api/library/a/index.html", "name": "index.html"})),
    );
    let page = core.take_made_page();
    assert_eq!(
        page.as_deref(),
        Some("http://pluto.example:3773/api/library/a/index.html")
    );
    assert_eq!(core.take_made_page(), None);
    core.show_made_page();
    let (key, ..) = asked(&server);
    server.replies(
        &core,
        &key,
        Ok(json!({"relativeUrl": "//elsewhere.example/x", "name": "x"})),
    );
    assert_eq!(core.take_made_page(), None);
    assert!(toast(&core).starts_with("Could not open it"));
}

/// Answers one request with `body`; gives what was asked.
pub(crate) fn serves(listener: TcpListener, body: &'static str) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut head = [0; 4096];
        let read = stream.read(&mut head).unwrap();
        let length = body.len();
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
        )
        .unwrap();
        String::from_utf8_lossy(&head[..read]).into_owned()
    })
}

fn waits(core: &Core) {
    let since = std::time::Instant::now();
    while core.made_open().unwrap().busy.is_some() {
        assert!(since.elapsed() < Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_file_is_brought_whole_without_the_token() {
    let folder = std::env::temp_dir().join(format!("pluto-made-{}", uuid::Uuid::new_v4()));
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let core = core();
    let server = opened(&core, &address, &folder.to_string_lossy());
    let export = |size: u64| {
        json!({"relativeUrl": "/api/library/a/Shop.pdf", "fileName": "../Shop.pdf",
        "sizeBytes": size, "notes": ["Not in the file: a.png."]})
    };
    let asked_for = serves(listener.try_clone().unwrap(), "a file");
    core.save_made(1);
    let (key, method, payload) = asked(&server);
    assert_eq!(
        (method, &payload["to"]),
        ("libraryMade.export", &json!("pdf"))
    );
    server.replies(&core, &key, Ok(export(6)));
    waits(&core);
    assert!(
        !asked_for
            .join()
            .unwrap()
            .to_lowercase()
            .contains("authorization")
    );
    let file = core.take_made_file().unwrap();
    assert_eq!(
        (file.name.as_str(), file.mime.as_str()),
        ("Shop.pdf", "application/pdf")
    );
    assert_eq!(std::path::Path::new(&file.path), folder.join("Shop.pdf"));
    assert_eq!(std::fs::read_to_string(&file.path).unwrap(), "a file");
    let notes = |core: &Core| core.made_open().unwrap().notes;
    assert_eq!(notes(&core), ["Not in the file: a.png."]);
    // One that is cut short is not kept.
    let asked_for = serves(listener, "a fi");
    core.save_made(1);
    assert!(notes(&core).is_empty());
    let (key, ..) = asked(&server);
    server.replies(&core, &key, Ok(export(6)));
    waits(&core);
    asked_for.join().unwrap();
    assert_eq!(core.take_made_file(), None);
    assert!(
        toast(&core).starts_with("Could not save Shop.pdf"),
        "{}",
        toast(&core)
    );
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn another_server_takes_nothing_of_the_last_one() {
    let core = core();
    let _server = opened(&core, "nowhere", "");
    core.disconnect();
    assert_eq!((core.made(), core.made_open()), (None, None));
}
