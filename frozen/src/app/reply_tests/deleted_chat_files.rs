//! The question before a chat is deleted says how many files go with it, however fast it is answered.

use super::*;
use crate::ui::thread_menu::Confirm;

const TOLD: &str = "The 3 files that were made there are deleted too.";

/// The chats `a` and `b`, of a server that deletes their files.
fn desk() -> Desk {
    let mut desk = Desk::new();
    desk.receive(Event::Data(
        Route::Shell,
        json!({"kind": "snapshot", "snapshot": {"snapshotSequence": 1,
            "projects": [{"id": "p", "title": "Chats", "workspaceRoot": "/fixture/chats"}],
            "threads": [row("a"), row("b")]}}),
    ));
    desk.app().state.config["environment"]["capabilities"]["chatsMadeFiles"] = json!(true);
    desk.select("b");
    desk.steps(4);
    desk.sent();
    desk
}

/// Picks "Delete" in the menu of `a`; the key of the count that the server is asked.
fn delete_a(desk: &mut Desk, asks: bool) -> Option<String> {
    desk.app().client_settings["confirmThreadDelete"] = json!(asks);
    desk.app().open_thread_menu("a", egui::pos2(300.0, 200.0));
    desk.steps(3);
    desk.click("Delete");
    asked(desk, json!({"threadIds": ["a"]}))
}

fn asked(desk: &mut Desk, about: Value) -> Option<String> {
    let mut requests = desk.requests();
    requests.retain(|(_, method, _)| *method == "chats.madeFiles");
    assert!(requests.len() <= 1, "{requests:?}");
    let (key, _, payload) = requests.pop()?;
    assert_eq!(payload, about);
    Some(key)
}

fn counted(desk: &mut Desk, key: String, count: u64) {
    let told = json!({"count": count, "isMore": false});
    desk.receive(Event::Data(Route::Rpc(key), told));
    desk.steps(2);
}

#[test]
fn the_question_says_how_many_files_go() {
    let mut desk = desk();
    let key = delete_a(&mut desk, true).expect("they are counted");
    assert!(!desk.shows(TOLD));
    counted(&mut desk, key, 3);
    assert!(desk.shows(TOLD), "{:?}", desk.texts());
    assert!(desk.commands_of("thread.delete").is_empty());
    desk.click("Delete");
    assert_eq!(desk.commands_of("thread.delete").len(), 1);
}

#[test]
fn a_yes_that_comes_before_the_count_waits_for_it() {
    for (count, asks_again) in [(0, false), (3, true)] {
        let mut desk = desk();
        let key = delete_a(&mut desk, true).expect("they are counted");
        desk.click("Delete");
        assert!(desk.commands_of("thread.delete").is_empty(), "{count}");
        counted(&mut desk, key, count);
        assert_eq!(desk.shows(TOLD), asks_again);
        if asks_again {
            assert!(desk.commands_of("thread.delete").is_empty());
            desk.click("Delete");
        }
        assert_eq!(desk.commands_of("thread.delete").len(), 1, "{count}");
    }
}

/// The owner turned the question off for conversations: files alone bring it back.
#[test]
fn without_a_question_the_files_alone_ask_one() {
    let mut empty = desk();
    let key = delete_a(&mut empty, false).expect("they are counted");
    assert!(empty.app().confirm.is_none());
    counted(&mut empty, key, 0);
    assert_eq!(empty.commands_of("thread.delete").len(), 1);

    let mut full = desk();
    let key = delete_a(&mut full, false).expect("they are counted");
    counted(&mut full, key, 3);
    assert!(full.commands_of("thread.delete").is_empty());
    assert!(full.shows(TOLD));
    full.click("Cancel");
    assert!(full.commands_of("thread.delete").is_empty());

    // The count never came: it is said, and nothing is deleted by itself.
    let mut lost = desk();
    delete_a(&mut lost, false).expect("they are counted");
    lost.drop_connection();
    lost.steps(2);
    assert!(lost.commands_of("thread.delete").is_empty());
    assert!(lost.shows("The files that were made there, if any, are deleted too."));
}

#[test]
fn a_count_that_comes_late_changes_no_other_question() {
    let mut desk = desk();
    let key = delete_a(&mut desk, true).expect("they are counted");
    desk.click("Cancel");
    desk.app().confirm = Some(Confirm {
        title: "Another".into(),
        message: "Something else.".into(),
        confirm_label: "Do it",
        command: json!({"type": "project.update", "commandId": "other"}),
        more: Vec::new(),
    });
    counted(&mut desk, key, 3);
    assert_eq!(
        desk.app().confirm.as_ref().unwrap().message,
        "Something else."
    );
}

/// A server that keeps the files is asked nothing, and deletes as it always did.
#[test]
fn an_older_server_is_asked_nothing() {
    let mut desk = desk();
    desk.app().state.config["environment"]["capabilities"]["chatsMadeFiles"] = json!(null);
    desk.app().client_settings["confirmThreadDelete"] = json!(false);
    desk.app().open_thread_menu("a", egui::pos2(300.0, 200.0));
    desk.steps(3);
    desk.click("Delete");
    let sent = desk.sent();
    let counts = |action: &Action| matches!(action, Action::Request { method, .. } if *method == "chats.madeFiles");
    assert!(!sent.iter().any(counts));
    let deletes = |action: &Action| matches!(action, Action::Dispatch(command) if command["type"] == "thread.delete");
    assert_eq!(sent.iter().filter(|action| deletes(action)).count(), 1);
}

/// A whole project is counted by the server, which knows its archived chats too.
#[test]
fn a_chat_project_tells_the_files_of_all_its_chats() {
    let mut desk = desk();
    desk.app().confirm_delete_chat_project("p");
    desk.steps(2);
    let about = json!({"threadIds": [], "projectId": "p"});
    let key = asked(&mut desk, about).expect("they are counted");
    counted(&mut desk, key, 3);
    assert!(desk.shows(TOLD), "{:?}", desk.texts());
}
