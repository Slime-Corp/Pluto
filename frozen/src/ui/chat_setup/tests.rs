use eframe::egui::Event;
use pluto_core::chat_files::FileKind;
use serde_json::{Value, json};

use super::*;
use crate::protocol::Action;
use crate::ui::chat_mode::fixture::show;
use crate::ui::providers::testing::Client;

fn agent(id: &str, status: &str, installed: bool) -> Value {
    json!({"instanceId": id, "driver": id, "enabled": true, "installed": installed,
        "status": status, "auth": {"status": "unknown"},
        "models": [{"slug": "small", "name": "Small"},
            {"slug": "large", "name": "Large", "isDefault": true}]})
}

#[test]
fn each_agent_is_led_to_what_it_lacks() {
    let providers = json!([
        agent("codex", "error", false),
        agent("claudeAgent", "ready", true)
    ]);
    let mut client = Client::new(json!({}), providers, "codex");
    client.harness.state_mut().open_settings_page(MEMORY_PAGE);
    client.harness.run_steps(4);
    client.assert_shows("Your agents");
    client.assert_shows("Its program is not on this computer yet.");
    client.sent();

    client.click("Check again");
    let asked = |action: &Action| {
        matches!(
            action,
            Action::Request {
                method: "server.refreshProviders",
                ..
            }
        )
    };
    assert_eq!(client.sent().iter().filter(|sent| asked(sent)).count(), 1);
    client.click("Set up");
    let app = client.harness.state();
    assert_eq!(app.settings_page, Some(PROVIDERS_PAGE));
    assert_eq!(app.providers_selected.as_deref(), Some("codex"));
}

/// The space of the chats may be written to, but no message leaves.
#[track_caller]
fn assert_sends_nothing(client: &mut Client) {
    let mut turns = client.turns();
    turns.retain(|kind| !kind.starts_with("projects."));
    assert_eq!(turns, [""; 0]);
}

/// A client in its chats, with `agent` as the only one.
fn chats(agent: Value) -> Client {
    let mut client = Client::new(json!({}), json!([agent]), "codex");
    show(client.harness.state_mut(), &[]);
    client.harness.state_mut().state.config["providers"] = json!([agent]);
    client.harness.state_mut().uncover_thread();
    client.harness.state_mut().new_chat();
    client.harness.run_steps(4);
    client.sent();
    client
}

#[test]
fn a_try_opens_a_chat_with_that_agent_and_sends_nothing() {
    let mut client = chats(agent("codex", "ready", true));
    client.harness.state_mut().open_settings_page(MEMORY_PAGE);
    client.harness.run_steps(4);
    client.click("Try it");
    client.harness.run_steps(4);
    let app = client.harness.state();
    assert_eq!(app.settings_page, None);
    assert_eq!(app.composer, FIRST_MESSAGE);
    let picked = app.composer_model_selection(true);
    assert_eq!((&*picked.instance_id, &*picked.model), ("codex", "large"));
    client.harness.event(Event::Text(" Thanks!".into()));
    client.harness.run_steps(4);
    let written = &client.harness.state().composer;
    assert_eq!(*written, format!("{FIRST_MESSAGE} Thanks!"));
    assert_sends_nothing(&mut client);
}

#[test]
fn an_empty_chat_offers_words_to_begin_with() {
    let mut client = chats(agent("codex", "ready", true));
    let template = &TEMPLATES[0];
    client.click(template.name);
    client.harness.run_steps(4);
    assert_eq!(client.harness.state().composer, template.text);
    // Once there is something to send, they are gone.
    client.assert_hides(TEMPLATES[1].name);
    // One goes on writing where they end.
    client.harness.event(Event::Text("tides".into()));
    client.harness.run_steps(4);
    let written = &client.harness.state().composer;
    assert_eq!(*written, format!("{}tides", template.text));
    assert_sends_nothing(&mut client);
}

#[test]
fn a_chat_that_nobody_can_answer_leads_to_the_agents() {
    let mut client = chats(agent("codex", "error", false));
    client.assert_hides(TEMPLATES[0].name);
    client.click("Set up an agent");
    client.harness.run_steps(4);
    assert_eq!(client.harness.state().settings_page, Some(MEMORY_PAGE));
}

#[test]
fn a_page_opened_before_the_chats_are_made_reads_their_instructions_once_they_are() {
    let mut client = Client::new(json!({}), json!([]), "codex");
    client.harness.state_mut().open_settings_page(MEMORY_PAGE);
    client.harness.run_steps(4);
    let read = |client: &mut Client| {
        let sent = client.sent();
        let texts = sent.iter().filter(|action| {
            matches!(action, Action::Request { payload, .. }
                if payload["relativePath"] == FileKind::Instructions.path())
        });
        texts.count()
    };
    assert_eq!(read(&mut client), 0);
    show(client.harness.state_mut(), &[]);
    client.harness.state_mut().settings_page = Some(MEMORY_PAGE);
    client.harness.run_steps(4);
    assert_eq!(read(&mut client), 1);
}
