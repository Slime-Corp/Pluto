//! What chats may use besides their own tools, what searches the web for them, and what they show and
//! ask, on Settings → Personalization; what each answer used, for who asked to see it; and the agent
//! of the open chat kept ready by the server (Pluto, not upstream).

use pluto_core::chat_tools::{
    self, ASKS_BEFORE_RESEARCH, CONNECTORS, Choices, ENGINE, ENGINES, Engine, MONTHLY_SEARCHES,
    MOST_SEARCHES, SEARCH_USE, SERVERS, SHOWS_USAGE, TRY_SEARCH,
};
use pluto_core::chat_usage;
use serde_json::{Value, json};

use crate::app::App;
use crate::ui::memory_settings::MEMORY_PAGE;
use crate::ui::secret_field::REDACTED;
use crate::ui::settings::{Control, Row, RowAction, Section};
use crate::ui::toasts::Kind;

const ENGINE_ROW: &str = "chat-search-engine";
const KEY_ROW: &str = "chat-search-key";
const MONTHLY_ROW: &str = "chat-monthly-searches";
const TRY_ROW: &str = "chat-try-search";
const USAGE_ROW: &str = "chat-shows-usage";
const ASKS_ROW: &str = "chat-asks-before-research";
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

/// What Settings says of the web search, asked of the server as the page opens.
#[derive(Default)]
pub(crate) struct SearchSettings {
    /// The month's count was asked for since the page opened.
    asked: bool,
    /// The month's count of each engine, as the server last told it.
    used: Value,
    /// The engine being tried, which the owner may change before it answers.
    trying: Option<&'static Engine>,
    /// What the last try came to.
    tried: Option<String>,
}

pub(super) fn row(id: &str, title: &str, description: &str, control: Control) -> Row {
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

fn section(title: &str, rows: Vec<Row>) -> Section {
    Section {
        title: title.into(),
        project: None,
        unavailable: None,
        rows,
    }
}

fn choice_rows(choices: Choices) -> Vec<Row> {
    vec![
        row(
            USAGE_ROW,
            "Show what each answer used",
            "Under an answer, its tokens and what they would cost at list prices, whatever your \
             plan. Unknown is said where the provider does not tell.",
            Control::Switch(choices.shows_usage),
        ),
        row(
            ASKS_ROW,
            "Ask before a deep research",
            "It is the heaviest thing that a chat does: you read its plan, and start it. \
             Without this, its agent goes straight on.",
            Control::Switch(choices.asks_before_research),
        ),
    ]
}

impl App {
    /// What searches the web for chats, what they may use, what they show and ask; nothing on a
    /// server that does not have these settings.
    pub(crate) fn chat_tools_sections(&self) -> Vec<Section> {
        let Some(tools) = chat_tools::read(&self.state.config["settings"]) else {
            return Vec::new();
        };
        let search = self.search_rows(tools.engine, tools.has_search_key, tools.choices);
        let connectors = row(
            CONNECTORS_ROW,
            "Account connectors",
            "Let chats use the connectors of your Claude account and the apps of your \
             ChatGPT account. Each adds its tools to every message.",
            Control::Switch(tools.account_connectors),
        );
        let mut may_use = vec![connectors];
        if tools.servers.is_empty() {
            may_use.push(row(
                "chat-servers-none",
                "No tool servers",
                "Those you add in Tools can be given to your chats here.",
                Control::None,
            ));
        }
        may_use.extend(tools.servers.iter().map(|server| {
            let id = format!("{SERVER_ROW}{}", server.name);
            let on = Control::Switch(server.ticked);
            row(&id, &server.name, &server.summary, on)
        }));
        let mut sections = vec![
            section("Web search", search),
            section("What chats may use", may_use),
        ];
        if let Some(choices) = tools.choices {
            sections.push(section("What chats show and ask", choice_rows(choices)));
        }
        sections
    }

    fn search_rows(&self, engine: &Engine, has_key: bool, choices: Option<Choices>) -> Vec<Row> {
        const FOR: &str = "Searches the web for an agent that cannot by itself. Claude, Codex and \
                           OpenCode use their own search, without a key.";
        let key = Control::Secret {
            saved: has_key,
            placeholder: "Your key".into(),
            width: 288.0,
        };
        let about_key = match choices {
            Some(_) => format!("Its maker gives one at {}", engine.keys_page),
            None => FOR.to_owned(),
        };
        let key = Row {
            reset: has_key,
            ..row(KEY_ROW, &format!("{} key", engine.name), &about_key, key)
        };
        let Some(choices) = choices else {
            return vec![key];
        };
        let options = ENGINES.map(|one| (one.id.to_owned(), one.name.to_owned()));
        let which = Control::Select {
            value: engine.id.into(),
            options: options.into(),
            width: 160.0,
            icon: None,
        };
        let known = &self.chat_mode.search;
        let used = chat_tools::searches_told(engine, &known.used);
        let used = used.map_or(String::new(), |used| format!("{used}, counted here. "));
        let about = format!(
            "{used}A chat tells you as you near the number that your plan covers. 0 tells nothing."
        );
        let monthly = i64::try_from(choices.monthly_searches).unwrap_or(i64::MAX);
        let mut rows = vec![
            row(ENGINE_ROW, "Search engine", FOR, which),
            key,
            row(
                MONTHLY_ROW,
                "Searches a month",
                &about,
                Control::Number(monthly),
            ),
        ];
        if has_key {
            let about = known.tried.as_deref();
            let about = about.unwrap_or("Makes one search with your key.");
            let label = if known.trying.is_some() {
                "Trying\u{2026}"
            } else {
                "Try it"
            };
            let icon = "search";
            let press = Control::OutlineXs { label, icon };
            rows.push(row(TRY_ROW, "Try the search", about, press));
        }
        rows
    }

    /// Does `action` on a row of [`Self::chat_tools_sections`]; false for another row.
    pub(crate) fn apply_chat_tools(&mut self, id: &str, action: &RowAction) -> bool {
        let engine = || chat_tools::read(&self.state.config["settings"]).map(|tools| tools.engine);
        match (id, action) {
            (ENGINE_ROW, RowAction::Select(engine)) => {
                self.chat_mode.search.tried = None;
                self.save_server_setting(ENGINE, json!(engine));
            }
            (KEY_ROW, RowAction::Text(key)) => {
                if let Some(engine) = engine() {
                    self.chat_mode.search.tried = None;
                    self.save_server_secret(engine.key, json!(REDACTED), json!(key));
                }
            }
            (KEY_ROW, RowAction::Reset) => {
                if let Some(engine) = engine() {
                    self.save_server_setting(engine.key, json!(""));
                }
            }
            (MONTHLY_ROW, RowAction::Number(searches)) => {
                let searches = u64::try_from(*searches).unwrap_or(0).min(MOST_SEARCHES);
                self.save_server_setting(MONTHLY_SEARCHES, json!(searches));
            }
            (TRY_ROW, RowAction::Click) => {
                let engine = engine();
                let search = &mut self.chat_mode.search;
                if search.trying.is_none() && engine.is_some() {
                    search.trying = engine;
                    search.tried = None;
                    self.send_request(TRY_ROW.into(), TRY_SEARCH, json!({}));
                }
            }
            (USAGE_ROW, RowAction::Toggle(on)) => self.save_server_setting(SHOWS_USAGE, json!(on)),
            (ASKS_ROW, RowAction::Toggle(on)) => {
                self.save_server_setting(ASKS_BEFORE_RESEARCH, json!(on));
            }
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

    /// Every frame: asks what the page and the answers in sight show, once each.
    pub(crate) fn watch_chat_tools(&mut self) {
        if !self.connected() {
            return;
        }
        let settings = &self.state.config["settings"];
        let choices = chat_tools::read(settings).and_then(|tools| tools.choices);
        let open = self.settings_page == Some(MEMORY_PAGE) && choices.is_some();
        let asked = std::mem::replace(&mut self.chat_mode.search.asked, open);
        if open && !asked {
            self.send_request(SEARCH_USE.into(), SEARCH_USE, json!({}));
        }
        let mut chats = Vec::new();
        if choices.is_some_and(|choices| choices.shows_usage) {
            chats.extend(self.threads_in_sight().into_iter().flatten());
            chats.retain(|thread| self.is_chat_thread(thread));
        }
        for chat in self.chat_mode.usage.watch(&chats) {
            let (key, payload) = chat_usage::request(&chat);
            self.send_request(key, chat_usage::READ, payload);
        }
    }

    /// The answers to what this module asks.
    pub(crate) fn chat_tools_result(&mut self, key: &str, result: &Result<Value, String>) -> bool {
        if let Some(chat) = key.strip_prefix(chat_usage::PREFIX) {
            if let Some(why) = self.chat_mode.usage.hear(chat, result) {
                self.notify(
                    Kind::Error,
                    format!("What the answers used cannot be told: {why}"),
                );
            }
            return true;
        }
        let search = &mut self.chat_mode.search;
        match key {
            // The count is left out while it is not known.
            SEARCH_USE => search.used = result.clone().unwrap_or_default(),
            TRY_ROW => {
                if let Ok(answer) = result {
                    search.used = answer["use"].clone();
                }
                let told = search.trying.take();
                let told = told.map(|engine| chat_tools::try_told(engine, result));
                search.tried = told.map(|told| told.unwrap_or_else(|why| why));
            }
            _ => return false,
        }
        true
    }

    /// The connection dropped, and with it the answers on their way.
    pub(crate) fn chat_tools_lost(&mut self) {
        self.chat_mode.usage.lose();
        self.chat_mode.search = SearchSettings::default();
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
#[path = "chat_tools/tests.rs"]
mod tests;
