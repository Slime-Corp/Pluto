//! An image of the Library in its conversation: the picture that the server kept, who drew it, and
//! what is said when there is none.

use super::opened_at_prompt::{item, showing};
use super::side_by_side::content;
use super::subagents_page::merge;
use super::*;

/// The thread `a`, whose only call drew this.
fn drew(drawn: Value) -> Desk {
    let mut desk = Desk::new();
    desk.sent();
    let call = json!({"title": "Generate image", "toolName": "", "drawn": drawn});
    let items = vec![
        item("a", "p", "user_message", 1, "a cover"),
        merge(item("a", "g", "dynamic_tool", 2, ""), call),
        item("a", "m", "assistant_message", 3, "Here it is."),
    ];
    content(&mut desk, "a", showing("a", items));
    desk.steps(3);
    desk
}

#[test]
fn an_image_is_asked_of_the_server_and_says_who_drew_it() {
    let path = format!("/d/{}/image-1.png", uuid::Uuid::new_v4());
    let by = "Codex, GPT-6.3 Astra, with GPT Image";
    let mut desk = drew(json!({"file": {"name": "image-1.png", "path": path}, "drawnBy": by}));
    assert!(desk.shows(by) && desk.shows("Here it is."));
    assert!(!desk.shows("Generate image"), "the call is its picture");
    let asked = desk.requests();
    let mut asked = asked
        .iter()
        .filter(|(_, method, _)| *method == "assets.createUrl");
    let (_, _, input) = asked.next().expect("the picture is asked for");
    assert_eq!(
        input["resource"],
        json!({"_tag": "media-file", "threadId": "a", "path": path})
    );
    assert_eq!(asked.next(), None, "once");
}

#[test]
fn a_limit_is_said_with_the_ways_left() {
    let mut desk = drew(json!({"drawnBy": "Codex", "problem": {
        "text": "The plan has no image left.", "resetsAt": "2099-01-01T00:00:00.000Z",
        "others": ["Antigravity, with Nano Banana"]}}));
    assert!(desk.shows("The plan has no image left."));
    assert!(desk.shows("This image can still be asked of Antigravity, with Nano Banana."));
    let texts = desk.texts();
    let back = texts
        .iter()
        .any(|(text, _)| text.starts_with("It comes back "));
    assert!(back, "{texts:?}");
    let asked = desk.requests();
    assert!(
        asked
            .iter()
            .all(|(_, method, _)| *method != "assets.createUrl")
    );
}
