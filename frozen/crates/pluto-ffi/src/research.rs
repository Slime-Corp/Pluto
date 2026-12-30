//! The researches of the open chat (`pluto_core::research`): the card in the conversation that says
//! where the last one is, and the sheet where the owner corrects its plan or lets pages be opened.
//! Its report is under the answer (`answer_traces`), and the server alerts the phone when it is over.
//!
//! What was typed stays in the sheet until the server took it: `written` then rises, which closes it.

use std::collections::BTreeMap;
use std::sync::Arc;

use pluto_core::answer_traces::looked;
use pluto_core::model::Detail;
use pluto_core::protocol::Action;
use pluto_core::research::{self, CAPABILITY, Call, Place, Press, Research, SUBSCRIBE};
use serde_json::{Value, json};

use crate::Core;
use crate::compose::Target;
use crate::session::{Session, sentence};

const LIVE: &str = "research:live:";
const CALL: &str = "research:call:";
const LOST: &str = "The connection dropped before the server answered. Try again once it is back.";

/// What the phone knows of the researches of the chat that is open.
#[derive(Default)]
pub struct Researches {
    /// The chat whose researches the server tells.
    followed: Option<String>,
    /// As it last told them, and of which chat: they stay on screen while it is out of reach.
    known: Option<(String, Arc<Vec<Research>>)>,
    /// What the sheet is about, as it was when it opened: the server refuses a plan that changed
    /// since.
    open: Option<(Research, Press)>,
    /// The request of the sheet, and why its last one was refused.
    writing: Option<String>,
    refusal: Option<String>,
    /// How many times the sheet's text was taken.
    written: u64,
    calls: BTreeMap<String, Call>,
    sent: u64,
}

impl Researches {
    /// Those of the chat `thread`, when they are the ones told.
    pub fn of(&self, thread: &str) -> Option<&Arc<Vec<Research>>> {
        let (of, known) = self.known.as_ref()?;
        (of == thread).then_some(known)
    }
}

pub fn is_kept(session: &Session) -> bool {
    session.state.config["environment"]["capabilities"][CAPABILITY] == true
}

/// Follows the researches of the open chat, and of no other. Called whenever another one may be open:
/// a chat that was just started is known as one only once the server lists it.
pub fn follow(session: &mut Session) {
    let open = session.selected.clone().filter(|id| {
        let thread = session.thread(id);
        is_kept(session) && thread.is_some_and(|thread| session.space(&thread).is_chat())
    });
    if !session.net.online() || session.research.followed == open {
        return;
    }
    if let Some(before) = std::mem::replace(&mut session.research.followed, open.clone()) {
        session.send(Action::StopStream(format!("{LIVE}{before}")));
    }
    let known = &mut session.research.known;
    known.take_if(|(of, _)| Some(&*of) != open.as_ref());
    if let Some(thread) = open {
        session.send(Action::Stream {
            key: format!("{LIVE}{thread}"),
            method: SUBSCRIBE,
            payload: json!({"threadId": thread}),
        });
    }
}

/// Hears what the server tells of them; true when `key` was asked for it.
pub fn answered(session: &mut Session, key: &str, result: &Result<Value, String>) -> bool {
    if let Some(thread) = key.strip_prefix(LIVE) {
        if session.research.followed.as_deref() == Some(thread) {
            told(session, thread, result);
        }
    } else if key.starts_with(CALL) {
        done(session, key, result);
    } else {
        return false;
    }
    true
}

fn told(session: &mut Session, thread: &str, result: &Result<Value, String>) {
    match result {
        Ok(value) => {
            // What cannot be read leaves what was known.
            if let Some(known) = research::read(value) {
                session.research.known = Some((thread.to_owned(), Arc::new(known)));
            }
        }
        // Asked again with the next connection, or when the chat is opened again.
        Err(why) => {
            let why = sentence(why);
            session.show_toast(format!("Where the research is cannot be told: {why}"));
        }
    }
}

/// The connection is gone, and with it the answers to what was asked. Asked again, it is done once.
pub fn lost(session: &mut Session) {
    session.research.followed = None;
    let calls: Vec<String> = session.research.calls.keys().cloned().collect();
    for key in calls {
        done(session, &key, &Err(LOST.into()));
    }
}

fn ask(session: &mut Session, call: Call, by_the_sheet: bool) {
    session.research.sent += 1;
    let key = format!("{CALL}{}", session.research.sent);
    let (method, payload) = (call.method(), call.payload());
    session.research.calls.insert(key.clone(), call);
    if by_the_sheet {
        session.research.writing = Some(key.clone());
        session.research.refusal = None;
    }
    let sent = session.send(Action::Request {
        key: key.clone(),
        method,
        payload,
    });
    if !sent {
        let why = session.not_sent().to_owned();
        done(session, &key, &Err(why));
    }
}

fn done(session: &mut Session, key: &str, result: &Result<Value, String>) {
    let known = &mut session.research;
    let Some(call) = known.calls.remove(key) else {
        return;
    };
    let of_the_sheet = known.writing.take_if(|writing| writing == key).is_some();
    match result {
        Ok(_) if of_the_sheet => known.written += 1,
        Ok(_) => {}
        Err(why) if of_the_sheet => known.refusal = Some(sentence(why)),
        Err(why) => {
            let toast = format!("{}: {}", call.failed(), sentence(why));
            session.show_toast(toast);
        }
    }
}

/// Where the last research of the chat is, for its card.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ResearchCard {
    pub id: String,
    /// "Deep research: step 2 of 5 · 12 searches".
    pub title: String,
    pub about: Option<String>,
    pub press: Option<ResearchPress>,
    /// What the press says.
    pub label: String,
}

/// What the press of a card does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum ResearchPress {
    /// Opens the sheet of its plan.
    Plan,
    /// Opens the sheet of the addresses that wait.
    Pages,
    /// `go_on_with_research`.
    GoOn,
}

/// What the sheet shows, as it opens.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ResearchText {
    pub about: String,
    pub placeholder: String,
    pub text: String,
    pub send: String,
}

/// Where the text of the sheet is.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ResearchWriting {
    pub writing: bool,
    pub refusal: Option<String>,
    /// Rises each time a text is taken.
    pub written: u64,
}

pub fn card(session: &Session, detail: &Detail) -> Option<ResearchCard> {
    let known = session.research.of(detail.id())?;
    let thread = session.thread(detail.id())?;
    let runtime = thread.runtime.as_ref();
    let place = Place {
        thread: detail.id(),
        active_run: runtime.and_then(|runtime| runtime.active_run_id.as_deref()),
        latest_run: thread.latest_run.as_ref().map(|run| run.run_id.as_str()),
    };
    let said = research::notice(known, place, |runs| looked(detail, runs))?;
    Some(ResearchCard {
        id: said.research,
        title: said.title,
        about: said.about,
        press: said.press.map(|press| match press {
            Press::Plan => ResearchPress::Plan,
            Press::Pages => ResearchPress::Pages,
            Press::GoOn => ResearchPress::GoOn,
        }),
        label: said.press.map_or("", Press::label).into(),
    })
}

/// What is left of the plan of the agent that the open chat is with.
fn left(session: &Session) -> String {
    let thread = session
        .selected
        .as_deref()
        .and_then(|id| session.thread(id));
    let agent = thread.map(|thread| thread.model_selection.instance_id.clone());
    let mut providers = session.providers().iter();
    let provider = providers.find(|one| one["instanceId"].as_str() == agent.as_deref());
    research::left_of_the_plan(provider.unwrap_or(&Value::Null))
}

#[uniffi::export]
impl Core {
    /// Opens the sheet of a research: its plan, or else the addresses that wait. None for one that
    /// is known no more.
    pub fn open_research(&self, id: String, pages: bool) -> Option<ResearchText> {
        // The screen that asks draws what comes back: no notification.
        let mut app = self.hub.lock();
        let session = &mut app.session;
        let (_, known) = session.research.known.as_ref()?;
        let research = known.iter().find(|one| one.id == id)?.clone();
        let text = if pages {
            ResearchText {
                about: research::PAGES_ABOUT.into(),
                placeholder: research::PAGES_HINT.into(),
                text: research.pages(),
                send: research::PAGES_SAVE.into(),
            }
        } else {
            ResearchText {
                about: format!("{}.\n{}", research::PLAN_HINT, left(session)),
                placeholder: research::PLAN_HINT.into(),
                text: research.plan(),
                send: research::PLAN_SAVE.into(),
            }
        };
        let press = if pages { Press::Pages } else { Press::Plan };
        session.research.open = Some((research, press));
        session.research.refusal = None;
        Some(text)
    }

    pub fn research_writing(&self) -> ResearchWriting {
        self.read(|app| {
            let known = &app.session.research;
            ResearchWriting {
                writing: known.writing.is_some(),
                refusal: known.refusal.clone(),
                written: known.written,
            }
        })
    }

    /// Sends what the sheet holds.
    pub fn write_research(&self, text: String) {
        self.update(|app, _| {
            let session = &mut app.session;
            if session.research.writing.is_some() {
                return;
            }
            let call = match &session.research.open {
                Some((research, Press::Pages)) => research.open(&text),
                Some((research, _)) => research.start(&text),
                None => return,
            };
            match call {
                Ok(call) => ask(session, call, true),
                Err(why) => session.research.refusal = Some(why),
            }
        });
    }

    /// Looks again for the quotes whose page could not be read.
    pub fn look_for_quotes_again(&self, id: String) {
        self.update(|app, _| {
            let session = &mut app.session;
            let known = session.research.known.as_ref();
            let one = known.and_then(|(_, known)| known.iter().find(|one| one.id == id));
            if let Some(call) = one.map(Research::look_again) {
                ask(session, call, false);
            }
        });
    }

    /// Has the research that stopped in the chat `thread` go on.
    pub fn go_on_with_research(&self, thread: String) {
        self.update(|app, _| {
            let target = Target::Thread { id: thread };
            // What is attached to the message being written stays with it.
            let attached = app.session.attachments.remove(&target.key());
            let sent = crate::compose::send(app, &target, research::GO_ON);
            if let Some(attached) = attached {
                app.session.attachments.insert(target.key(), attached);
            }
            if let Err(why) = sent {
                app.session.show_toast(why);
            }
        });
    }
}

#[cfg(test)]
#[path = "research/tests.rs"]
mod tests;
