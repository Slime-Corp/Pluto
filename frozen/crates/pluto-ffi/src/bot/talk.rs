//! The conversation with the Bot: an ordinary thread that no list shows, which its page leads to. The
//! server makes it, and starts a new session of its agent when one is due: the phone shows one
//! history. Under what the Bot wrote there by itself: what woke it, what it read and what it cost,
//! and what the owner answers to an idea.

use chrono::Utc;
use pluto_core::bot::Call;
use pluto_core::model::Thread;

use super::page::{BotFace, face};
use super::{is_talk, is_there, listens, within};
use crate::App;
use crate::session::Session;
use crate::sheets::Labeled;
use crate::times::chat_time;

/// What the thread's page shows of the Bot, in its conversation.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotTalk {
    pub face: BotFace,
    /// "Follows 5 things", or that it is paused.
    pub about: String,
    /// What the empty composer says.
    pub prompt: String,
    /// What stands before the first message, under its title.
    pub blank: Labeled,
}

/// What it wrote when nobody asked.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotWrote {
    /// The message's own id.
    pub id: String,
    /// "An idea of the Bot's own".
    pub what: String,
    pub when: String,
    /// What woke it, what it read and what it cost, each (`label`) under its word (`value`).
    pub origin: Vec<Labeled>,
    /// The thread that an idea is about.
    pub thread: Option<String>,
    pub idea: bool,
    /// The owner said that they want fewer like it.
    pub fewer: bool,
    pub can_say: bool,
}

/// The item of a thread's menu that has the Bot follow it, or stop.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotThreadItem {
    pub label: String,
    pub enabled: bool,
}

pub fn talk(session: &Session, thread: &Thread) -> Option<BotTalk> {
    if !is_talk(session, thread) {
        return None;
    }
    let state = session.bot.state.clone().unwrap_or_default();
    Some(BotTalk {
        face: face(session),
        about: match (state.paused, &session.bot.state) {
            (true, _) => "Paused".into(),
            (false, Some(_)) => state.summary(),
            (false, None) => String::new(),
        },
        prompt: match state.paused {
            true => format!("{} is paused: resume it to write to it", state.says()),
            false => format!("Write to {}", state.within()),
        },
        blank: Labeled {
            value: "One conversation, that never closes".into(),
            label: "Ask it to watch a page, to follow a thread or to remind you of something. It \
                    knows what Pluto remembers of you, and asks before it acts where you have not \
                    let it."
                .into(),
        },
    })
}

/// What is said under the message `id`, when the Bot wrote it by itself.
pub fn wrote(app: &App, id: &str) -> Option<BotWrote> {
    let session = &app.session;
    let state = session.bot.state.as_ref()?;
    let wrote = state.wrote(id)?;
    let format = session.prefs.get("timestampFormat");
    let format = format.as_str().unwrap_or("locale");
    let when =
        |at: chrono::DateTime<Utc>| chat_time(&at.to_rfc3339(), Utc::now(), format, app.clock_24h);
    let origin = wrote.origin().into_iter().map(|(word, said)| Labeled {
        value: word.into(),
        label: said,
    });
    let asked = |call: &Call| matches!(call, Call::Fewer { id } if *id == wrote.id);
    Some(BotWrote {
        id: wrote.id.clone(),
        what: match wrote.idea {
            true => format!("An idea of {}'s own", state.within()),
            false => format!("{} wrote this by itself", state.says()),
        },
        when: wrote.at.map(when).unwrap_or_default(),
        origin: origin.collect(),
        thread: wrote.thread.clone().filter(|_| wrote.idea),
        idea: wrote.idea,
        fewer: wrote.fewer,
        can_say: listens(session) && !session.bot.is_asking(asked),
    })
}

/// None in its own conversation, and on a server without a Bot.
pub fn thread_item(session: &Session, thread: &Thread) -> Option<BotThreadItem> {
    if !is_there(session) || is_talk(session, thread) {
        return None;
    }
    let state = session.bot.state.as_ref();
    let follow = state.and_then(|state| state.follow_of_thread(&thread.id));
    let asked = session.bot.is_asking(|call| match (call, follow) {
        (Call::Unfollow { id }, Some(follow)) => *id == follow.id,
        (call, None) => call.thread() == Some(&thread.id),
        _ => false,
    });
    Some(BotThreadItem {
        label: match follow {
            Some(_) => "Stop following".into(),
            None => format!("Follow with {}", within(session)),
        },
        enabled: listens(session) && !asked,
    })
}
