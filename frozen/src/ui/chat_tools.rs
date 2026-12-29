//! What chats may use besides their own tools, on Settings → Personalization, and the agent of the
//! open chat kept ready by the server (Pluto, not upstream).

use pluto_core::chat_tools::{self, CONNECTORS, SEARCH_KEY, SERVERS};
use serde_json::json;

use crate::app::App;
use crate::ui::secret_field::REDACTED;
use crate::ui::settings::{Control, Row, RowAction, Section};

const KEY_ROW: &str = "chat-search-key";
const CONNECTORS_ROW: &str = "chat-connectors";
/// Before a tool server's name.
const SERVER_ROW: &str = "chat-server:";
pub(crate) const KEEP_READY: &str = "chat-keep-ready";

/// What the server was last told about the chat in use.
pub(crate) struct ChatInUse {
    chat: String,
    instance: String,
    writing: bool,
}

fn row(id: &str, title: &str, description: &str, control: Control) -> Row {
    Row {
        id: id.into(),
        title: title.into(),
        description: description.into(),
        status: None,
        layers: false,
        reset: false,
        control,
    }
}

impl App {
    /// "What chats may use"; none on a server that does not have these settings.
    pub(crate) fn chat_tools_section(&self) -> Option<Section> {
        let tools = chat_tools::read(&self.state.config["settings"])?;
        let search = Control::Secret {
            saved: tools.has_search_key,
            placeholder: "Your key".into(),
            width: 288.0,
        };
        let mut rows = vec![
            Row {
                reset: tools.has_search_key,
                ..row(
                    KEY_ROW,
                    "Brave Search key",
                    "Lets chats search the web with an agent that cannot search by itself. \
                     Claude, Codex and OpenCode use their own search, without a key.",
                    search,
                )
            },
            row(
                CONNECTORS_ROW,
                "Account connectors",
                "Let chats use the connectors of your Claude account and the apps of your \
                 ChatGPT account. Each adds its tools to every message.",
                Control::Switch(tools.account_connectors),
            ),
        ];
        if tools.servers.is_empty() {
            rows.push(row(
                "chat-servers-none",
                "No tool servers",
                "Those you add in Tools can be given to your chats here.",
                Control::None,
            ));
        }
        rows.extend(tools.servers.iter().map(|server| {
            let id = format!("{SERVER_ROW}{}", server.name);
            let on = Control::Switch(server.ticked);
            row(&id, &server.name, &server.summary, on)
        }));
        Some(Section {
            title: "What chats may use".into(),
            project: None,
            unavailable: None,
            rows,
        })
    }

    /// Does `action` on a row of [`Self::chat_tools_section`]; false for another row.
    pub(crate) fn apply_chat_tools(&mut self, id: &str, action: &RowAction) -> bool {
        match (id, action) {
            (KEY_ROW, RowAction::Text(key)) => {
                self.save_server_secret(SEARCH_KEY, json!(REDACTED), json!(key));
            }
            (KEY_ROW, RowAction::Reset) => self.save_server_setting(SEARCH_KEY, json!("")),
            (CONNECTORS_ROW, RowAction::Toggle(on)) => {
                self.save_server_setting(CONNECTORS, json!(on));
            }
            (id, RowAction::Toggle(on)) => {
                let Some(name) = id.strip_prefix(SERVER_ROW) else {
                    return false;
                };
                let settings = &self.state.config["settings"];
                let ticked = chat_tools::ticked_servers(settings, name, *on);
                self.save_server_setting(SERVERS, ticked);
            }
            _ => return false,
        }
        true
    }

    /// Tells the server which agent the chat on screen is about to use, so that it is ready before
    /// the first message: when the chat opens, when its agent changes, when the user starts to
    /// write.
    pub(crate) fn poll_chat_in_use(&mut self) {
        let draft = self.selected.is_none();
        let known = chat_tools::read(&self.state.config["settings"]).is_some();
        if !known || !self.connected() || !self.chat_context(draft) {
            self.chat_mode.in_use = None;
            return;
        }
        let now = ChatInUse {
            chat: self.composer_key(draft),
            instance: self.composer_model_selection(draft).instance_id,
            writing: !self.composer.is_empty(),
        };
        if now.instance.is_empty() {
            return;
        }
        let instance = now.instance.clone();
        let told = self.chat_mode.in_use.as_ref();
        let same = told.is_some_and(|told| told.chat == now.chat && told.instance == instance);
        // A composer that is emptied asks for nothing.
        let started_writing = now.writing && told.is_some_and(|told| !told.writing);
        self.chat_mode.in_use = Some(now);
        if same && !started_writing {
            return;
        }
        let payload = json!({"instanceId": instance});
        self.send_request(KEEP_READY.into(), "chats.keepReady", payload);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::Receiver;

    use serde_json::Value;

    use super::*;
    use crate::protocol::Action;
    use crate::ui::chat_mode::fixture::{chat, chats};
    use crate::ui::memory_settings::MEMORY_PAGE;
    use crate::ui::providers::testing::Client;

    fn settings(search_key: &str) -> Value {
        json!({
            "enableProviderUpdateChecks": false,
            "mcpServers": {
                "calendar": {"transport": {"type": "http", "url": "https://calendar.test"}},
                "notes": {"transport": {"type": "stdio", "command": "notes", "args": []}},
            },
            "chatTools": {"mcpServers": ["calendar"], "accountConnectors": false,
                "braveApiKey": search_key},
        })
    }

    fn page(settings: Value) -> Client {
        let mut client = Client::new(settings, json!([]), "codex");
        client.harness.state_mut().open_settings_page(MEMORY_PAGE);
        client.harness.run_steps(4);
        client.sent();
        client
    }

    /// The patches of the settings that left since the last look.
    fn patches(client: &mut Client) -> Vec<Value> {
        let sent = client.sent().into_iter().filter_map(|action| match action {
            Action::Request {
                method: "server.updateSettings",
                payload,
                ..
            } => Some(payload["patch"].clone()),
            _ => None,
        });
        sent.collect()
    }

    #[test]
    fn an_older_server_has_no_such_settings() {
        let mut client = page(json!({"mcpServers": {}}));
        client.assert_hides("What chats may use");
        client.harness.state_mut().state.config["settings"] = settings("");
        client.harness.run_steps(2);
        client.assert_shows("What chats may use");
        client.assert_shows("https://calendar.test");
        client.assert_hides("No tool servers");
    }

    #[test]
    fn a_tick_goes_with_the_other_ticked_servers() {
        let mut client = page(settings(""));
        let app = client.harness.state_mut();
        assert!(app.apply_chat_tools("chat-server:notes", &RowAction::Toggle(true)));
        assert!(app.apply_chat_tools(CONNECTORS_ROW, &RowAction::Toggle(true)));
        assert!(!app.apply_chat_tools("memory-enabled", &RowAction::Toggle(true)));
        let expected = [
            json!({"chatTools": {"mcpServers": ["calendar", "notes"]}}),
            json!({"chatTools": {"accountConnectors": true}}),
        ];
        assert_eq!(patches(&mut client), expected);
        // Refused, the switches show what the server has.
        let refused = "Settings are read-only.";
        for path in [SERVERS, CONNECTORS] {
            client.answer(&format!("server-settings:{path}"), Err(refused.into()));
        }
        let app = client.harness.state();
        let tools = chat_tools::read(&app.state.config["settings"]).unwrap();
        assert!(!tools.servers[1].ticked && !tools.account_connectors);
        client.assert_shows(refused);
    }

    #[test]
    fn the_key_goes_to_the_server_and_does_not_stay_here() {
        let mut client = page(settings(""));
        client.type_in("Your key", "typed-key");
        client.click("Account connectors");
        let expected = [json!({"chatTools": {"braveApiKey": "typed-key"}})];
        assert_eq!(patches(&mut client), expected);
        let app = client.harness.state();
        assert!(!app.state.config.to_string().contains("typed-key"));
        assert!(!app.secret_fields.holds("typed-key"));
        client.assert_shows(REDACTED);

        let app = client.harness.state_mut();
        assert!(app.apply_chat_tools(KEY_ROW, &RowAction::Reset));
        client.harness.run_steps(2);
        assert_eq!(
            patches(&mut client),
            [json!({"chatTools": {"braveApiKey": ""}})]
        );
        client.assert_hides(REDACTED);
    }

    /// The agents that were asked to be ready since the last look.
    fn asked(actions: &Receiver<Action>) -> Vec<String> {
        let sent = actions.try_iter().filter_map(|action| match action {
            Action::Request {
                method: "chats.keepReady",
                payload,
                ..
            } => payload["instanceId"].as_str().map(str::to_owned),
            _ => None,
        });
        sent.collect()
    }

    #[test]
    fn the_agent_of_the_chat_in_use_is_asked_to_be_ready() {
        let on = |instance: &str| json!({"modelSelection": {"instanceId": instance, "model": "m"}});
        let threads = [
            chat("c", "chats", on("codex")),
            chat("d", "chats", on("claudeAgent")),
            chat("t", "code", on("codex")),
        ];
        let (mut harness, actions, _events) = chats(&threads);
        harness.state_mut().state.config["settings"] = settings("");
        harness.run_steps(2);
        asked(&actions);

        harness.state_mut().select_thread(Some("c".into()));
        harness.run_steps(4);
        assert_eq!(asked(&actions), ["codex"], "once, when the chat opens");
        harness.state_mut().composer = "He".into();
        harness.run_steps(2);
        harness.state_mut().composer = "Hello".into();
        harness.run_steps(2);
        assert_eq!(asked(&actions), ["codex"], "again when the user writes");
        harness.state_mut().composer.clear();
        harness.run_steps(2);
        assert_eq!(asked(&actions), [""; 0]);
        harness.state_mut().select_thread(Some("d".into()));
        harness.run_steps(2);
        assert_eq!(asked(&actions), ["claudeAgent"]);

        // A thread of code, and a server that does not know the request.
        harness.state_mut().select_thread(Some("t".into()));
        harness.run_steps(2);
        harness.state_mut().state.config["settings"] = json!({});
        harness.state_mut().select_thread(Some("c".into()));
        harness.run_steps(2);
        assert_eq!(asked(&actions), [""; 0]);
    }
}
