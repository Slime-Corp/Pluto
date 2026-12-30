use std::time::Duration;

use eframe::egui::{Pos2, Rect, Vec2};
use serde_json::{Value, json};

use super::*;
use crate::ui::settings_parts::testing::{Client, Sent};

const WIDE: Vec2 = Vec2::new(1280.0, 1600.0);
const BLENDER_PROBE: &str = SHOWN[0].probe_key;
const ONLYOFFICE_PROBE: &str = SHOWN[1].probe_key;
const TYPST_PROBE: &str = SHOWN[2].probe_key;

/// What the server says of a Blender that is `status`.
fn told(status: &str) -> Value {
    let engines = |first: &str, name: &str| json!([{"id": first, "name": name}, {"id": "blender", "name": "Blender"}]);
    json!({"plugins": [{"id": "blender", "name": "Blender",
        "summary": "3D objects for a game or a printer, renders, and work in Blender's window",
        "enabled": true,
        "probe": {"status": status, "testedRange": "4.2–5.x", "version": "5.3.1",
            "binaryPath": "/nix/store/00000000000000000000000000000000-blender-5.3.1/bin/blender",
            "backends": {"eevee": true, "cyclesCpu": true, "cyclesHip": false}},
        "settings": {"binaryPath": "", "backend": "eevee", "gpuEnabled": true,
            "memoryLimitMiB": 4096, "maxThreads": 4},
        "defaults": [
            {"useId": "three:a-game", "label": "3D for a game (.glb)",
                "engines": engines("threejs", "three.js"), "selected": "threejs"},
            {"useId": "three:a-printer", "label": "3D for a printer (.3mf)",
                "engines": engines("manifold3d", "manifold3d"), "selected": "manifold3d"}]}],
        "liveSessions": []})
}

/// The same, once `change` was made to what it says of Blender.
fn with(change: impl FnOnce(&mut Value)) -> Value {
    let mut state = told("available");
    change(&mut state["plugins"][0]);
    state
}

/// A server with two plugins, OnlyOffice as its probe says.
fn with_office(probe: Value) -> Value {
    let mut state = told("available");
    let office = json!({"id": "onlyoffice", "name": "OnlyOffice", "enabled": true,
        "summary": "Shows agents the pages of the Word, PowerPoint and Excel files that they make",
        "probe": probe, "settings": {"binaryPath": ""}, "defaults": []});
    state["plugins"]
        .as_array_mut()
        .expect("a list")
        .push(office);
    state
}

/// The three plugins of today's server, Typst as its probe says.
fn with_typst(probe: Value) -> Value {
    let mut state = with_office(json!({"status": "available", "version": "10.4.0.12"}));
    let engines = json!([{"id": "web", "name": "a web page"}, {"id": "typst", "name": "Typst"}]);
    let starts = |id: &str, label: &str| json!({"useId": id, "label": label, "engines": engines, "selected": "web"});
    let typst = json!({"id": "typst", "name": "Typst", "enabled": true,
        "summary": "Sets documents and research reports as PDFs with the typography of a book",
        "probe": probe, "settings": {"binaryPath": ""}, "defaults": [
            starts("document:a4", "A4 document (.pdf)"),
            starts("document:letter", "US Letter document (.pdf)")]});
    state["plugins"].as_array_mut().expect("a list").push(typst);
    state
}

fn opened(size: Vec2, state: Value) -> Client {
    let mut client = Client::new(PREFIX, size, None);
    client.app().state.config["environment"]["capabilities"][CAPABILITY] = json!(true);
    client.steps(3);
    client.answer(LIVE, Ok(state));
    client.open(PLUGINS_PAGE);
    client
}

fn requests(client: &mut Client) -> Vec<(&'static str, Value)> {
    let sent = client.sent().into_iter();
    sent.filter_map(|sent| match sent {
        Sent::Request(method, _, payload) => Some((method, payload)),
        _ => None,
    })
    .collect()
}

fn settings(change: Value) -> (&'static str, Value) {
    (UPDATE, json!({"pluginId": "blender", "settings": change}))
}

#[test]
fn a_computer_is_looked_at_once_when_the_page_opens() {
    let mut client = opened(WIDE, told("unprobed"));
    let check = |force| (PROBE, json!({"pluginId": "blender", "force": force}));
    assert_eq!(requests(&mut client), [check(false)]);
    assert!(client.shows("Checking…"));
    client.answer(BLENDER_PROBE, Ok(told("available")));
    assert!(client.mentions("Available · Blender 5.3.1"));
    client.click("Refresh");
    assert_eq!(requests(&mut client), [check(true)]);
    client.answer(BLENDER_PROBE, Err("bubblewrap is missing"));
    assert_eq!(client.toasts(), ["Could not check Blender"]);
    assert!(client.shows("Refresh"));
}

#[test]
fn onlyoffice_is_looked_at_and_set_beside_blender() {
    let closed = "Open OnlyOffice once on this computer, then refresh";
    let never = json!({"status": "unavailable", "testedRange": "10.x", "reason": closed});
    let mut client = opened(
        WIDE,
        with_office(json!({"status": "unprobed", "testedRange": "10.x"})),
    );
    let of = |key: &str, value: Value| {
        let mut asked = json!({"pluginId": "onlyoffice"});
        asked[key] = value;
        asked
    };
    // Blender is known already: only the other is looked at.
    let asked = requests(&mut client);
    assert_eq!(asked, [(PROBE, of("force", json!(false)))]);
    client.answer(ONLYOFFICE_PROBE, Ok(with_office(never)));
    assert!(client.shows(closed));
    client.picture("plugins-onlyoffice");
    client.read();
    client.click_named("Use OnlyOffice");
    assert_eq!(
        requests(&mut client),
        [(UPDATE, of("enabled", json!(false)))]
    );
    let found = json!({"status": "available", "version": "10.4.0.12", "testedRange": "10.x"});
    client.answer(UPDATE_KEY, Ok(with_office(found)));
    assert!(client.mentions("Available · OnlyOffice 10.4.0.12"));

    // Its path is its own, and leaves what is typed of Blender's.
    client.app().plugins.programs[0].path = "/opt/blender".into();
    client.app().plugins.programs[0].path_typed = true;
    let line = client.named("Save path").rect().center().y;
    client.click_at(Pos2::new(400.0, line));
    client.type_text("/opt/office");
    client.click("Save path");
    let path = json!({"binaryPath": "/opt/office"});
    assert_eq!(requests(&mut client), [(UPDATE, of("settings", path))]);
    client.answer(UPDATE_KEY, Ok(with_office(json!({"status": "unprobed"}))));
    let [blender, office, _] = &client.app().plugins.programs;
    assert!(blender.path_typed && !office.path_typed);
    assert_eq!(blender.path, "/opt/blender");
}

#[test]
fn typst_is_looked_at_and_a_document_can_start_with_it() {
    let missing = "Typst is not installed on this computer.";
    let mut client = opened(WIDE, with_typst(json!({"status": "unprobed"})));
    let asked = requests(&mut client);
    let first = json!({"pluginId": "typst", "force": false});
    assert_eq!(asked, [(PROBE, first)]);
    let absent = json!({"status": "unavailable", "reason": missing});
    client.answer(TYPST_PROBE, Ok(with_typst(absent)));
    assert!(client.shows(missing));
    client.picture("plugins-typst-missing");

    let found = json!({"status": "available", "version": "0.15.1", "testedRange": "0.15.x",
        "binaryPath": "/usr/bin/typst"});
    client.answer(LIVE, Ok(with_typst(found)));
    assert!(client.mentions("Available · Typst 0.15.1"));
    client.picture("plugins-typst");
    client.read();
    // The later of the two papers: each has its own default.
    client.click("Typst");
    let start = json!({"pluginId": "typst", "defaults": {"document:letter": "typst"}});
    assert_eq!(requests(&mut client), [(UPDATE, start)]);
}

#[test]
fn a_plugin_turned_off_is_not_looked_at() {
    let off = |plugin: &mut Value| {
        plugin["enabled"] = json!(false);
        plugin["probe"] = json!({"status": "unprobed", "testedRange": "4.2–5.x"});
    };
    let mut client = opened(WIDE, with(off));
    assert_eq!(requests(&mut client), []);
    client.click_named("Use Blender");
    let on = json!({"pluginId": "blender", "enabled": true});
    assert_eq!(requests(&mut client), [(UPDATE, on)]);
}

#[test]
fn a_lost_connection_leaves_the_page_usable_and_says_what_may_be_lost() {
    let mut client = opened(WIDE, told("available"));
    client.click("Refresh");
    client.click("8 GiB");
    let asked: Vec<_> = requests(&mut client)
        .into_iter()
        .map(|(of, _)| of)
        .collect();
    assert_eq!(asked, [PROBE, UPDATE]);
    client.lose_connection();
    let said = ["Could not check Blender", "Could not change the plugin"];
    assert!(
        said.iter()
            .all(|said| client.toasts().iter().any(|t| t == said))
    );
    // What was heard stays, and asks nothing.
    client.click("8 GiB");
    assert_eq!(requests(&mut client), []);

    client.reconnect();
    client.answer(LIVE, Ok(told("available")));
    client.sent();
    client.click("8 GiB");
    let limits = json!({"memoryLimitMiB": 8192, "maxThreads": 4});
    assert_eq!(requests(&mut client), [settings(limits)]);
    assert!(client.shows("Refresh"));
}

#[test]
fn a_typed_path_stays_until_it_is_saved() {
    let mut client = opened(WIDE, told("available"));
    // At the start of the field: a notice shows over its end.
    let write = |client: &mut Client, text: &str| {
        let line = client.named("Save path").rect().center().y;
        client.click_at(Pos2::new(400.0, line));
        client.type_text(text);
    };
    write(&mut client, "/opt/blender");
    // Another setting, and the server's word on it, leave what was typed.
    client.click_named("GPU access");
    assert_eq!(
        requests(&mut client),
        [settings(json!({"gpuEnabled": false}))]
    );
    let after = with(|plugin| plugin["settings"]["gpuEnabled"] = json!(false));
    client.answer(UPDATE_KEY, Ok(after.clone()));
    client.answer(LIVE, Ok(after));
    assert_eq!(client.app().plugins.programs[0].path, "/opt/blender");
    // Refused, it stays too; a longer one, typed while it was on its way, is not taken for saved.
    let save = |path: &str| settings(json!({"binaryPath": path}));
    client.click("Save path");
    assert_eq!(requests(&mut client), [save("/opt/blender")]);
    client.answer(UPDATE_KEY, Err("It cannot run"));
    client.click("Save path");
    client.sent();
    write(&mut client, "/bin");
    let typed = client.app().plugins.programs[0].path.clone();
    assert_ne!(typed, "/opt/blender");
    let saved = |path: &str| {
        let path = json!(path);
        with(|plugin| plugin["settings"]["binaryPath"] = path)
    };
    client.answer(UPDATE_KEY, Ok(saved("/opt/blender")));
    assert_eq!(client.app().plugins.programs[0].path, typed);
    client.click("Save path");
    client.answer(UPDATE_KEY, Ok(saved("/clean/path")));
    assert_eq!(client.app().plugins.programs[0].path, "/clean/path");
}

#[test]
fn what_renders_is_said_and_what_cannot_is_not_offered() {
    let off = with(|plugin| plugin["settings"]["gpuEnabled"] = json!(false));
    let mut client = opened(WIDE, off);
    assert!(client.shows("Renders use Cycles (CPU) while GPU access is off."));
    client.click("Cycles (HIP GPU)");
    assert_eq!(requests(&mut client), [], "this computer has no HIP");
    client.click("Cycles (CPU)");
    let asked = requests(&mut client);
    assert_eq!(asked, [settings(json!({"backend": "cycles-cpu"}))]);
    client.answer(UPDATE_KEY, Ok(told("available")));
    assert!(!client.mentions("Renders use"));
}

#[test]
fn an_engine_starts_a_kind_of_design() {
    let mut client = opened(WIDE, told("available"));
    // The first line of the card, the 3D of a game.
    let texts = client.texts();
    let line = texts
        .iter()
        .find(|(text, _)| text == "3D for a game (.glb)");
    let top = line.expect("the line").1.top();
    let button = |(text, at): &&(String, Rect)| text == "Blender" && at.top() > top;
    let at = texts.iter().find(button).expect("its button").1.center();
    client.click_at(at);
    let chosen = json!({"pluginId": "blender", "defaults": {"three:a-game": "blender"}});
    assert_eq!(requests(&mut client), [(UPDATE, chosen)]);
}

#[test]
fn a_limit_that_the_computer_cannot_give_is_not_offered() {
    let small = json!({"memoryLimitMiB": 4096, "maxThreads": 2});
    let mut client = opened(WIDE, with(|blender| blender["most"] = small));
    client.sent();
    client.click("8 GiB");
    client.click("8");
    assert_eq!(requests(&mut client), []);
    client.click("2 GiB");
    let within = settings(json!({"memoryLimitMiB": 2048, "maxThreads": 4}));
    assert_eq!(requests(&mut client), [within]);
}

#[test]
fn an_open_window_is_closed_from_the_page() {
    let mut state = told("available");
    state["liveSessions"] = json!([{"sessionId": "s", "designFolder": "/designs/lamp",
        "startedAt": "2026-12-29T10:00:00Z"}]);
    let mut client = opened(WIDE, state);
    assert!(client.shows("/designs/lamp"));
    client.click("Close");
    let close = (lp::CLOSE_LIVE, json!({"sessionId": "s"}));
    assert_eq!(requests(&mut client), [close]);
    client.answer(LIVE, Ok(told("available")));
    client.answer(WINDOW_KEY, Ok(json!({"closed": true})));
    assert!(!client.shows("Open Blender windows"));
}

#[test]
fn a_window_whose_work_cannot_be_copied_stays_open_until_told_otherwise() {
    let mut state = told("available");
    state["liveSessions"] = json!([{"sessionId": "s", "designFolder": "/designs/lamp"}]);
    let mut client = opened(WIDE, state);
    client.click("Close");
    client.sent();
    let refused = json!({"closed": false, "notCopied": "No space left"});
    client.answer(WINDOW_KEY, Ok(refused));
    assert_eq!(client.toasts(), ["Blender stays open"]);
    assert!(client.mentions("could not be copied: No space left. Save it in Blender"));
    client.picture("plugins-stays-open");
    client.read();
    client.click("Close and lose it");
    let close = (lp::CLOSE_LIVE, json!({"sessionId": "s", "anyway": true}));
    assert_eq!(requests(&mut client), [close]);
}

#[test]
fn a_window_closed_with_unsaved_work_says_where_its_copy_is() {
    let mut state = told("available");
    state["liveSessions"] = json!([{"sessionId": "s", "designFolder": "/designs/lamp"}]);
    let mut client = opened(WIDE, state);
    client.click("Close");
    let copy = "/server/library/blend-backups/lamp-live-s/before-close-1.blend";
    client.answer(WINDOW_KEY, Ok(json!({"closed": true, "copyKeptAt": copy})));
    assert_eq!(client.toasts(), ["Blender is closed"]);
    assert!(client.mentions(copy));
    assert!(client.shows("Copy the path"));
    client.picture("plugins-copy-kept");
}

#[test]
fn an_answer_that_cannot_be_read_and_a_stream_that_ends_are_said() {
    let mut client = opened(WIDE, told("available"));
    client.click("Refresh");
    client.answer(BLENDER_PROBE, Ok(json!({"later": true})));
    assert_eq!(client.toasts(), ["Could not check Blender"]);
    client.answer(LIVE, Err("The file broke"));
    assert!(client.mentions("may be old. The file broke"));
    assert!(client.mentions("Blender 5.3.1"), "what was heard stays");
    client.sent();
    client.click("8 GiB");
    assert_eq!(requests(&mut client), []);
}

#[test]
fn a_plugin_of_a_later_server_is_named() {
    let mut state = told("available");
    let later = json!({"id": "slime", "name": "SlimeEngine", "summary": "Levels", "probe": {}});
    state["plugins"].as_array_mut().expect("a list").push(later);
    let mut client = opened(WIDE, state);
    client.picture("plugins-later");
    assert!(client.shows("SlimeEngine") && client.mentions("no settings for it"));

    let client = opened(WIDE, json!({"plugins": []}));
    assert!(client.shows("This server has no plugins yet."));
}

#[test]
fn it_fits_narrow_windows_and_rests() {
    for width in [1280.0, 720.0, 480.0] {
        let version = "10.4.0.12";
        let mut state = with_office(json!({"status": "available", "version": version,
            "testedRange": "10.x", "reason": "3 fonts of its list cannot be used: text set in them alone is left blank.",
            "binaryPath": "/nix/store/00000000000000000000000000000000-onlyoffice-desktopeditors/converter/x2t"}));
        state["liveSessions"] = json!([{"sessionId": "s", "startedAt": "",
            "designFolder": "/designs/a-very-long-name-of-a-design-folder-that-the-owner-chose"}]);
        let mut client = opened(Vec2::new(width, 1600.0), state);
        client.picture("plugins");
        // The narrowest scrolls sideways, as every page of the settings: the cards end where the
        // button above them does.
        let end = client.named("Refresh").rect().right();
        for (text, rect) in client.texts() {
            assert!(
                rect.right() <= end,
                "{width}: {text:?} ends at {}",
                rect.right()
            );
        }
        assert!(client.rest() > Duration::from_secs(1), "{width}");
    }
}

#[test]
fn the_search_leads_to_it_where_there_is_one() {
    let mut client = opened(WIDE, told("available"));
    let finds = |app: &App| {
        let found = app.search_settings("blender");
        found.iter().any(|found| found.page == PLUGINS_PAGE)
    };
    assert!(finds(client.app()));
    let finds_office = |app: &App| {
        let found = app.search_settings("powerpoint");
        found.iter().any(|found| found.page == PLUGINS_PAGE)
    };
    assert!(!finds_office(client.app()), "this server has no OnlyOffice");
    client.answer(LIVE, Ok(with_office(json!({"status": "available"}))));
    assert!(finds_office(client.app()));
    let finds_typst = |app: &App| {
        let found = app.search_settings("typst");
        found.iter().any(|found| found.page == PLUGINS_PAGE)
    };
    assert!(!finds_typst(client.app()), "this server has no Typst");
    client.answer(LIVE, Ok(with_typst(json!({"status": "available"}))));
    assert!(finds_typst(client.app()));
    client.app().state.config["environment"]["capabilities"][CAPABILITY] = json!(false);
    client.steps(2);
    assert!(!finds(client.app()));
    assert!(client.shows("This server has no plugins yet."));
}
