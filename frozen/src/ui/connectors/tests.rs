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
