use serde_json::{Value, json};

use super::*;
use crate::protocol::Action;
use crate::ui::providers::testing::Client;

fn told(place: Value, says: &str, suggested: &[&str]) -> Value {
    json!({"connectors": [{"id": "notes", "place": place, "says": says, "isInTrouble": false,
        "suggested": suggested}]})
}

fn page(has_connectors: bool) -> Client {
    let mut client = Client::new(json!({}), json!([]), "codex");
    let app = client.harness.state_mut();
    app.state.config["environment"]["capabilities"]["connectors"] = json!(has_connectors);
    app.open_settings_page(MEMORY_PAGE);
    client.harness.run_steps(4);
    client
}

/// What was asked of the connectors since the last look.
fn asked(client: &mut Client) -> Vec<(&'static str, Value)> {
    let sent = client.sent().into_iter().filter_map(|action| match action {
        Action::Request {
            method, payload, ..
        } if method.starts_with("connectors.") => Some((method, payload)),
        _ => None,
    });
    sent.collect()
}

#[test]
fn a_server_without_connectors_is_asked_nothing() {
    let mut client = page(false);
    client.assert_hides("What chats may read");
    assert!(asked(&mut client).is_empty());
}

#[test]
fn a_folder_is_connected_then_disconnected() {
    let mut client = page(true);
    assert_eq!(asked(&mut client), [("connectors.look", json!({}))]);
    client.assert_shows("Looking…");
    let none = told(Value::Null, "", &["/home/me/My vault"]);
    client.answer("connectors", Ok(none));
    client.assert_shows("My vault");
    // It is asked once, however long the page stays open.
    client.harness.run_steps(4);
    assert!(asked(&mut client).is_empty());

    client.click("Connect");
    let payload = json!({"id": "notes", "place": "/home/me/My vault"});
    assert_eq!(asked(&mut client), [("connectors.connect", payload)]);
    client.assert_shows("Waiting…");
    let on = told(json!("/home/me/My vault"), "Obsidian vault, 3 notes", &[]);
    client.answer("connectors-change", Ok(on));
    client.assert_shows("Obsidian vault, 3 notes · /home/me/My vault");
    client.click("Disconnect");
    let payload = json!({"id": "notes"});
    assert_eq!(asked(&mut client), [("connectors.disconnect", payload)]);
}

#[test]
fn a_path_that_is_written_is_connected_and_a_refusal_is_said() {
    let mut client = page(true);
    client.answer("connectors", Ok(told(Value::Null, "", &[])));
    asked(&mut client);
    client.type_in("~/Notes", "~");
    client.click("Notes");
    let payload = json!({"id": "notes", "place": "~"});
    assert_eq!(asked(&mut client), [("connectors.connect", payload)]);
    client.answer(
        "connectors-change",
        Err("Choose the one of your notes.".into()),
    );
    client.assert_shows("Choose the one of your notes.");
}

#[test]
fn a_server_that_cannot_tell_says_why() {
    let mut client = page(true);
    client.answer("connectors", Err("The settings cannot be read.".into()));
    client.assert_shows("The settings cannot be read.");
}

/// Each is connected by its own row, and says what is its own.
#[test]
fn zotero_is_connected_beside_the_notes() {
    let mut client = page(true);
    let notes = told(json!("/home/me/My vault"), "3 notes", &[]);
    let mut both = notes;
    let zotero = json!({"id": "zotero", "place": null, "says": "", "isInTrouble": false,
        "suggested": ["/home/me/Zotero"]});
    both["connectors"].as_array_mut().unwrap().push(zotero);
    client.answer("connectors", Ok(both.clone()));
    asked(&mut client);
    client.assert_shows("Path of Zotero's folder");
    client.click("Connect");
    let payload = json!({"id": "zotero", "place": "/home/me/Zotero"});
    assert_eq!(asked(&mut client), [("connectors.connect", payload)]);
    client.answer("connectors-change", Err("Zotero is writing.".into()));
    client.assert_shows("Zotero is writing.");
    client.assert_shows("3 notes · /home/me/My vault");
    both["connectors"][1]["place"] = json!("/home/me/Zotero");
    both["connectors"][1]["says"] = json!("Zotero library, 12 items");
    client.click("Connect");
    client.answer("connectors-change", Ok(both));
    client.assert_shows("Zotero library, 12 items · /home/me/Zotero");
}

#[test]
fn feeds_are_added_to_a_list_and_leave_it_alone() {
    let feeds = |places: Value| {
        json!({"connectors": [{"id": "feeds", "place": null, "says": "", "isInTrouble": false,
            "suggested": [], "places": places}]})
    };
    let mut client = page(true);
    client.answer("connectors", Ok(feeds(json!([]))));
    asked(&mut client);
    client.assert_shows("Or of a site that has one. Enter connects it.");
    client.type_in("https://example.com", "blog.example");
    client.click("Feeds");
    let payload = json!({"id": "feeds", "place": "blog.example"});
    assert_eq!(asked(&mut client), [("connectors.connect", payload)]);
    client.assert_shows("Waiting…");
    let on = json!([{"place": "https://blog.example/feed", "name": "A blog", "says": "38 entries",
        "isInTrouble": false}]);
    client.answer("connectors-change", Ok(feeds(on)));
    client.assert_shows("38 entries · https://blog.example/feed");
    // Another may be added beside it.
    client.assert_shows("Address of a feed");
    client.click("Disconnect");
    let payload = json!({"id": "feeds", "place": "https://blog.example/feed"});
    assert_eq!(asked(&mut client), [("connectors.disconnect", payload)]);
}

#[test]
fn github_is_connected_by_one_press_with_nothing_to_write() {
    let github = |place: Value, says: &str, suggested: Value| {
        json!({"connectors": [{"id": "github", "place": place, "says": says, "isInTrouble": false,
            "suggested": suggested}]})
    };
    let mut client = page(true);
    let off = github(Value::Null, "", json!(["github.com"]));
    client.answer("connectors", Ok(off));
    asked(&mut client);
    client.assert_shows("GitHub");
    client.assert_hides("Enter connects it.");
    client.click("Connect");
    let payload = json!({"id": "github", "place": "github.com"});
    assert_eq!(asked(&mut client), [("connectors.connect", payload)]);
    client.assert_shows("Waiting…");
    client.answer("connectors-change", Err("The settings are locked.".into()));
    client.assert_shows("The settings are locked.");
    client.click("Connect");
    let on = github(json!("github.com"), "What is public", json!([]));
    client.answer("connectors-change", Ok(on));
    client.assert_shows("What is public · github.com");
    asked(&mut client);
    client.click("Disconnect");
    let payload = json!({"id": "github"});
    assert_eq!(asked(&mut client), [("connectors.disconnect", payload)]);
}
