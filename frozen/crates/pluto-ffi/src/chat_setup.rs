//! The chats' own settings on the phone (`pluto_core::{chat_setup, chat_tools, chat_usage}`): whether
//! an agent can answer, what searches the web for those that cannot, what chats may use, show and
//! ask, and what each answer of the open chat used.
//!
//! Installing an agent and signing in to it are done on the computer that it runs on.

use pluto_core::chat_setup::{self, FIRST_MESSAGE, State};
use pluto_core::chat_templates::TEMPLATES;
use pluto_core::chat_tools::{
    self, ASKS_BEFORE_RESEARCH, CONNECTORS, ChatTools, ENGINE, ENGINES, Engine, MONTHLY_SEARCHES,
    MOST_SEARCHES, SEARCH_USE, SERVERS, SHOWS_USAGE, TRY_SEARCH,
};
use pluto_core::chat_usage;
use pluto_core::model::ModelSelection;
use serde_json::{Value, json};

use crate::compose::Target;
use crate::session::{Session, sentence};
use crate::{App, Core, catalog, chat_spaces};

const REFRESH: &str = "chat-agents-check";
/// What the client shows in the place of a key that the server holds.
const HELD: &str = "\u{2022}\u{2022}\u{2022}";

#[derive(Default)]
pub struct ChatSetup {
    /// What the answers of the open chat used.
    usage: chat_usage::Followed,
    /// The server looks at the agents again.
    checking: bool,
    /// The month's count of each engine, as the server last told it.
    searches: Value,
    /// The engine being tried, which the owner may change before it answers.
    trying: Option<&'static Engine>,
    /// What the last try of the search came to.
    tried: Option<String>,
}

impl ChatSetup {
    pub fn used(&self, thread: &str) -> Option<std::sync::Arc<chat_usage::Usages>> {
        self.usage.of(thread)
    }
}

fn tools(session: &Session) -> Option<ChatTools> {
    chat_tools::read(session.settings())
}

/// Asks what the answers of the open chat used, once another one is over. Called whenever the threads
/// or the open one changed.
pub fn follow(session: &mut Session) {
    if !session.net.online() {
        return;
    }
    let mut open = Vec::new();
    if chat_tools::shows_usage(session.settings()) {
        let thread = session.selected.as_deref();
        open.extend(thread.and_then(|id| session.thread(id)));
        open.retain(|thread| session.space(thread).is_chat());
    }
    for chat in session.setup.usage.watch(&open) {
        let (key, payload) = chat_usage::request(&chat);
        session.request(key, chat_usage::READ, payload);
    }
}

/// Hears the server about all of it; true when `key` was asked here.
pub fn answered(session: &mut Session, key: &str, result: &Result<Value, String>) -> bool {
    if let Some(chat) = key.strip_prefix(chat_usage::PREFIX) {
        if let Some(why) = session.setup.usage.hear(chat, result) {
            let why = sentence(&why);
            session.show_toast(format!("What the answers used cannot be told: {why}"));
        }
        return true;
    }
    match key {
        REFRESH => {
            session.setup.checking = false;
            if let Err(why) = result {
                session.show_toast(sentence(why));
            }
        }
        // The count is left out while it is not known.
        SEARCH_USE => session.setup.searches = result.clone().unwrap_or_default(),
        TRY_SEARCH => {
            let told = session.setup.trying.take();
            let told = told.map(|engine| chat_tools::try_told(engine, result));
            session.setup.tried = told.map(|told| told.unwrap_or_else(|why| sentence(&why)));
            if let Ok(answer) = result {
                session.setup.searches = answer["use"].clone();
            }
        }
        _ => return false,
    }
    true
}

/// The connection is gone, and with it the answers to what was asked.
pub fn lost(session: &mut Session) {
    session.setup.usage.lose();
    session.setup.checking = false;
    session.setup.trying = None;
}

/// What an agent lacks to answer a chat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum AgentState {
    Ready,
    Checking,
    /// It is to be set up on the computer.
    Lacking,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ChatAgent {
    pub instance: String,
    pub name: String,
    pub mark: Option<String>,
    pub state: AgentState,
    /// "Ready · version 2.1.88", or what it lacks.
    pub told: String,
}

/// A tool server of the environment, and whether chats reach it.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ChatServer {
    pub name: String,
    pub summary: String,
    pub ticked: bool,
}

/// What searches the web for the agents that cannot by themselves.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ChatSearch {
    /// "Tavily key".
    pub key_name: String,
    pub has_key: bool,
    /// Where its maker gives one.
    pub keys_page: String,
    /// "312 searches with Brave Search this month", once the server told it.
    pub used: Option<String>,
    pub trying: bool,
    pub tried: Option<String>,
}

/// What came with the choice of the engine.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ChatChoices {
    pub engine: String,
    pub monthly: String,
    pub shows_usage: bool,
    pub asks_before_research: bool,
}

/// The settings of the chats, on a server that has them.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ChatToolsView {
    pub search: ChatSearch,
    /// None on a server that knows Brave alone.
    pub choices: Option<ChatChoices>,
    pub connectors: bool,
    pub servers: Vec<ChatServer>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ChatSetupView {
    pub agents: Vec<ChatAgent>,
    pub checking: bool,
    pub tools: Option<ChatToolsView>,
}

/// A way to begin a chat: words for its composer.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ChatTemplate {
    pub name: String,
    pub icon: String,
    pub text: String,
}

fn tools_view(session: &Session, tools: ChatTools) -> ChatToolsView {
    let setup = &session.setup;
    let engine = tools.engine;
    let servers = tools.servers.into_iter().map(|server| ChatServer {
        name: server.name,
        summary: server.summary,
        ticked: server.ticked,
    });
    ChatToolsView {
        search: ChatSearch {
            key_name: format!("{} key", engine.name),
            has_key: tools.has_search_key,
            keys_page: engine.keys_page.into(),
            used: chat_tools::searches_told(engine, &setup.searches),
            trying: setup.trying.is_some(),
            tried: setup.tried.clone(),
        },
        choices: tools.choices.map(|choices| ChatChoices {
            engine: engine.name.into(),
            monthly: choices.monthly_searches.to_string(),
            shows_usage: choices.shows_usage,
            asks_before_research: choices.asks_before_research,
        }),
        connectors: tools.account_connectors,
        servers: servers.collect(),
    }
}

fn view(session: &Session) -> ChatSetupView {
    let agents = chat_setup::agents(session.providers()).into_iter();
    ChatSetupView {
        agents: agents
            .map(|agent| ChatAgent {
                mark: catalog::mark(&agent.driver).map(str::to_owned),
                instance: agent.instance,
                name: agent.name,
                state: match agent.state {
                    State::Ready => AgentState::Ready,
                    State::Checking => AgentState::Checking,
                    State::Missing | State::SignedOut | State::Failing => AgentState::Lacking,
                },
                told: agent.told,
            })
            .collect(),
        checking: session.setup.checking,
        tools: tools(session).map(|tools| tools_view(session, tools)),
    }
}

/// The engines, for the sheet that chooses one: id, name, and whether it is the one.
pub fn engines(session: &Session) -> Vec<(&'static str, &'static str, bool)> {
    let chosen = tools(session).map(|tools| tools.engine);
    let engines = ENGINES.iter();
    let engines = engines.map(|one| (one.id, one.name, chosen == Some(one)));
    engines.collect()
}

pub fn choose_engine(session: &mut Session, id: &str) {
    session.setup.tried = None;
    session.update_setting(ENGINE, json!(id));
}

/// Opens a new chat with an agent; its first words are the screen's to write.
fn begin_with(app: &mut App, instance: String) {
    let providers = catalog::providers(app.session.providers());
    let provider = providers.iter().find(|one| one.instance_id == instance);
    let Some((model, _)) = provider.and_then(|one| one.models.first()) else {
        return;
    };
    let picked = ModelSelection {
        instance_id: instance,
        model: model.clone(),
        options: None,
    };
    app.drafts.models.insert(Target::Chat.key(), picked);
    app.drafts.chat_project = None;
    app.drafts.temporary = false;
    app.session.chat = true;
    app.session.select(None);
    app.session.keep_place(None);
    chat_spaces::prepare(&mut app.session, &app.drafts);
}

#[uniffi::export]
impl Core {
    pub fn chat_setup(&self) -> ChatSetupView {
        self.read(|app| view(&app.session))
    }

    /// No agent can answer a chat, and the server looked at every one.
    pub fn has_no_agent(&self) -> bool {
        self.read(|app| chat_setup::has_none(app.session.providers()))
    }

    /// Asks for the month's count of searches, for the page of these settings.
    pub fn count_chat_searches(&self) {
        self.update(|app, _| {
            if tools(&app.session).is_some_and(|tools| tools.choices.is_some()) {
                app.session.request(SEARCH_USE, SEARCH_USE, json!({}));
            }
        });
    }

    /// Has the server look again at what is installed and signed in.
    pub fn check_chat_agents(&self) {
        self.update(|app, _| {
            if !std::mem::replace(&mut app.session.setup.checking, true) {
                let session = &mut app.session;
                session.request(REFRESH, "server.refreshProviders", json!({}));
                session.setup.checking = session.net.online();
            }
        });
    }

    /// Makes one search with the engine and its key.
    pub fn try_chat_search(&self) {
        self.update(|app, _| {
            let session = &mut app.session;
            if session.setup.trying.is_none() {
                session.setup.tried = None;
                session.setup.trying = tools(session).map(|tools| tools.engine);
                session.request(TRY_SEARCH, TRY_SEARCH, json!({}));
                if !session.net.online() {
                    session.setup.trying = None;
                }
            }
        });
    }

    /// Keeps the key of the engine on the server; an empty one takes it away.
    pub fn save_search_key(&self, key: String) {
        self.update(|app, _| {
            let session = &mut app.session;
            if let Some(tools) = tools(session) {
                session.setup.tried = None;
                let shown = if key.is_empty() { "" } else { HELD };
                session.update_secret(tools.engine.key, json!(shown), json!(key));
            }
        });
    }

    /// How many searches a month the owner's plan covers; false for words that are not a number.
    pub fn set_monthly_searches(&self, searches: String) -> bool {
        let Ok(searches) = searches.trim().parse::<u64>() else {
            return false;
        };
        let searches = json!(searches.min(MOST_SEARCHES));
        self.update(|app, _| app.session.update_setting(MONTHLY_SEARCHES, searches));
        true
    }

    pub fn set_shows_usage(&self, on: bool) {
        self.update(|app, _| {
            app.session.update_setting(SHOWS_USAGE, json!(on));
            follow(&mut app.session);
        });
    }

    pub fn set_asks_before_research(&self, on: bool) {
        self.update(|app, _| app.session.update_setting(ASKS_BEFORE_RESEARCH, json!(on)));
    }

    pub fn set_chat_connectors(&self, on: bool) {
        self.update(|app, _| app.session.update_setting(CONNECTORS, json!(on)));
    }

    /// Gives a tool server to the chats, or takes it from them.
    pub fn set_chat_server(&self, name: String, on: bool) {
        self.update(|app, _| {
            let ticked = chat_tools::ticked_servers(app.session.settings(), &name, on);
            app.session.update_setting(SERVERS, ticked);
        });
    }

    /// Opens a new chat with this agent, and returns the words to put in its composer. Nothing is
    /// sent.
    pub fn try_chat_agent(&self, instance: String) -> String {
        self.update(|app, _| begin_with(app, instance));
        FIRST_MESSAGE.into()
    }

    pub fn chat_templates(&self) -> Vec<ChatTemplate> {
        let templates = TEMPLATES.iter().map(|template| ChatTemplate {
            name: template.name.into(),
            icon: template.icon.into(),
            text: template.text.into(),
        });
        templates.collect()
    }
}

#[cfg(test)]
#[path = "chat_setup/tests.rs"]
mod tests;
