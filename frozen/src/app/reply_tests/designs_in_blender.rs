//! A design made with Blender opens in its window, with a page or without.

use egui_kittest::kittest::Queryable as _;

use super::subagents_page::picture;
use super::*;

const FOLDER: &str = "/fixture/demo";
const WINDOW: &str = "local-plugins:window";

fn state(windows: Value) -> Value {
    json!({"plugins": [{"id": "blender", "name": "Blender", "enabled": true,
        "probe": {"status": "available"}, "settings": {}}], "liveSessions": windows})
}

/// The Design surface of a thread whose folder is made with `engine`.
fn design(engine: &str) -> Desk {
    let mut desk = Desk::new();
    desk.app().state.config["environment"]["capabilities"]["localPlugins"] = json!(true);
    desk.steps(2);
    made_with(&mut desk, engine);
    windows_are(&mut desk, json!([]));
    desk.app().open_design(None);
    desk.steps(4);
    desk
}

/// The server answers with what the folder's profile says.
fn made_with(desk: &mut Desk, engine: &str) {
    let profile = json!({"version": 1, "engine": {"id": engine}}).to_string();
    let answered = Route::Rpc(format!("design-profile:{FOLDER}"));
    desk.receive(Event::Data(answered, json!({"contents": profile})));
    desk.steps(3);
}

fn profile_fails(desk: &mut Desk) {
    let asked = Route::Rpc(format!("design-profile:{FOLDER}"));
    desk.receive(Event::Failed(asked, "too slow".into()));
    desk.steps(3);
}

fn profile_reads(desk: &mut Desk) -> usize {
    let requests = desk.requests().into_iter();
    let key = format!("design-profile:{FOLDER}");
    requests.filter(|(asked, _, _)| *asked == key).count()
}

fn windows_are(desk: &mut Desk, windows: Value) {
    let live = Route::Rpc("local-plugins:live".into());
    desk.receive(Event::Data(live, state(windows)));
    desk.steps(3);
}

fn button(desk: &Desk, name: &str) -> Option<egui::Rect> {
    let mut found = desk.harness.query_all_by_label(name);
    found.next().map(|node| node.rect())
}

fn asked(desk: &mut Desk) -> Vec<(&'static str, Value)> {
    let requests = desk.requests().into_iter();
    requests
        .filter(|(_, method, _)| method.starts_with("localPlugins."))
        .map(|(_, method, payload)| (method, payload))
        .collect()
}

fn click(desk: &mut Desk, name: &str) {
    let at = button(desk, name).expect("the button").center();
    desk.click_at(at);
    desk.steps(2);
}

#[test]
fn one_without_a_page_opens_and_closes() {
    let mut desk = design("blender");
    picture(&mut desk, "design-blender", 1440.0);
    let shapes = &desk.harness.output().shapes;
    let words = shapes.iter().find_map(|clipped| match &clipped.shape {
        egui::Shape::Text(text) if text.galley.text().starts_with("Pages the agent") => {
            Some(text.visual_bounding_rect())
        }
        _ => None,
    });
    let (words, open) = (words.expect("the words"), button(&desk, "Open in Blender"));
    let open = open.expect("the button");
    assert!(words.bottom() < open.top(), "{words:?} {open:?}");
    assert!((words.center().x - open.center().x).abs() < 2.0);

    desk.requests();
    click(&mut desk, "Open in Blender");
    // Once, however many clicks.
    click(&mut desk, "Open in Blender");
    let open = ("localPlugins.openLive", json!({"designFolder": FOLDER}));
    assert_eq!(asked(&mut desk), [open]);
    let session = json!({"sessionId": "s", "designFolder": FOLDER, "startedAt": AT});
    desk.receive(Event::Data(Route::Rpc(WINDOW.into()), session.clone()));
    windows_are(&mut desk, json!([session]));
    click(&mut desk, "Close Blender");
    let close = ("localPlugins.closeLive", json!({"sessionId": "s"}));
    assert_eq!(asked(&mut desk), [close]);
}

#[test]
fn one_with_a_page_opens_from_the_bar_over_it() {
    let mut desk = design("blender");
    let page = json!({"id": "page", "threadId": "a", "type": "dynamic_tool", "ordinal": 1,
        "status": "completed", "toolName": "mcp__t3-code__html_render", "input": {},
        "startedAt": AT, "updatedAt": AT, "output": {"htmlRender": {"attachmentId": "page",
            "title": "Report", "height": 400, "heights": [[728, 400]]}}});
    desk.update("turn-item.updated", page);
    desk.steps(4);
    picture(&mut desk, "design-blender-page", 1440.0);
    desk.requests();
    click(&mut desk, "Open in Blender");
    assert_eq!(asked(&mut desk).len(), 1);
}

#[test]
fn another_design_does_not_open() {
    let desk = design("threejs");
    assert_eq!(button(&desk, "Open in Blender"), None);
}

#[test]
fn a_window_whose_opening_was_lost_can_be_asked_again() {
    let mut desk = design("blender");
    click(&mut desk, "Open in Blender");
    desk.drop_connection();
    let toasts = desk.app().toasts.titles().join(" ");
    assert!(toasts.contains("Could not open Blender"), "{toasts}");
    desk.steps(3);
    windows_are(&mut desk, json!([]));
    desk.requests();
    click(&mut desk, "Open in Blender");
    assert_eq!(asked(&mut desk).len(), 1);
}

#[test]
fn a_profile_that_could_not_be_read_is_read_again_once_connected() {
    let mut desk = Desk::new();
    desk.app().state.config["environment"]["capabilities"]["localPlugins"] = json!(true);
    desk.app().open_design(None);
    desk.steps(4);
    desk.requests();
    profile_fails(&mut desk);
    // Not at each frame: the next answer would be the same.
    assert_eq!(profile_reads(&mut desk), 0);

    desk.receive(Event::Disconnected("gone".into()));
    desk.steps(3);
    // Nobody can answer yet.
    assert_eq!(profile_reads(&mut desk), 0);
    desk.connect();
    desk.steps(3);
    assert_eq!(profile_reads(&mut desk), 1);
    made_with(&mut desk, "blender");
    windows_are(&mut desk, json!([]));
    assert!(button(&desk, "Open in Blender").is_some());

    // One that was read is not read again.
    desk.drop_connection();
    assert_eq!(profile_reads(&mut desk), 0);
}

#[test]
fn a_profile_whose_answer_was_lost_is_read_again() {
    let mut desk = Desk::new();
    desk.steps(4);
    desk.requests();
    desk.drop_connection();
    assert_eq!(profile_reads(&mut desk), 1);
}

#[test]
fn one_just_made_stays_a_design_until_its_profile_is_read() {
    let mut desk = Desk::new();
    desk.app().mark_design_project(FOLDER);
    profile_fails(&mut desk);
    assert!(desk.app().studio_active());
    desk.drop_connection();
    assert!(desk.app().studio_active());
    assert_eq!(profile_reads(&mut desk), 1);
    // This time, the answer is lost with the connection.
    desk.drop_connection();
    assert!(desk.app().studio_active());
    assert_eq!(profile_reads(&mut desk), 1);
    made_with(&mut desk, "blender");
    assert!(desk.app().is_blender_design(FOLDER));
}

#[test]
fn one_no_longer_made_with_blender_loses_the_button() {
    let mut desk = design("blender");
    assert!(button(&desk, "Open in Blender").is_some());
    made_with(&mut desk, "threejs");
    assert_eq!(button(&desk, "Open in Blender"), None);
}
