//! The Bot (`pluto_core::bot`, docs/bot.md) on the phone: what the server says of it, what is asked
//! of it, and what came of that. `page` is its page and its journal, `talk` its conversation, `form`
//! has it follow something, a page shared from another app too, `mission` and `mission_form` are what it
//! follows on public lists, and `settings` is what the owner sets of it. Its notebook is on the computer.
//!
//! The server sends the whole state again at each change, for as long as the phone is connected.
//! Nothing of the Bot is there on a server that has none (`CAPABILITY`). When the connection drops,
//! what is known stays to be read, and nothing is asked until the state came again: a request that
//! was on its way is said to have been cut, since the server may have done it, and none is sent twice
//! by itself. When the state alone stops coming, it is asked for again, less and less often.

mod form;
mod mission;
mod mission_form;
mod page;
mod settings;
mod talk;
#[cfg(test)]
mod tests;

pub use form::*;
pub use mission::*;
pub use mission_form::*;
pub use page::*;
pub use settings::*;
pub use talk::*;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

use pluto_core::bot::face::NAME;
use pluto_core::bot::mission_form::Judges;
use pluto_core::bot::{
    self, CAPABILITY, Call, ENDED, Follow, Kind, LOST, Notice, SUBSCRIBE, State, UNREADABLE,
    thread_to_open,
};
use pluto_core::forge::one_line;
use pluto_core::phone_alerts::FromBot;
use pluto_core::protocol::{Action, UNKNOWN_REQUEST};
use pluto_core::server_link::{STABLE, retry_delay};
use pluto_core::spaces::Space;
use serde_json::{Value, json};

use crate::session::{Session, sentence};
use crate::{Core, Hub};

/// What the keys of its requests start with.
pub const PREFIX: &str = "bot:";
pub(crate) const LIVE: &str = "bot:live";
const READERS: &str = "bot:readers";
const CALL: &str = "bot:call:";

/// What the phone knows of the Bot of its server.
#[derive(Default)]
pub struct TheBot {
    stream: Stream,
    /// How many times the stream was waited for: an older wait does nothing any more.
    waits: u64,
    /// How many times in a row it ended soon after it was asked for, and since when it says something.
    failures: u32,
    heard_since: Option<Instant>,
    /// As the server last said it.
    state: Option<Arc<State>>,
    /// It came on the connection that stands: until then, nothing is asked from it.
    fresh: bool,
    /// Why the state does not come, or could not be read.
    failure: Option<String>,
    /// The notices that the server was told are read, by their ids, and does not call read yet.
    marked: HashSet<String>,
    calls: HashMap<u64, Sent>,
    /// How many requests were sent, for each to have a number of its own.
    sent: u64,
    /// Its page is open.
    on_page: bool,
    /// What was left from its page, to be followed again.
    left: Option<Follow>,
    /// The conversation that the server named, to be opened once.
    conversation: Option<String>,
    /// How many forms were opened.
    forms: u64,
    form: Option<form::Form>,
    settings: Option<settings::Settings>,
    /// The missions that a page or the form of one needs.
    missions: Vec<mission::OpenMission>,
    mission_form: Option<mission_form::OpenForm>,
    judges: Judges,
    /// The mission whose page is to open, once.
    opens: Option<String>,
    /// What a notification that was tapped tells of (`Notice::about`), whose mission is to open once the state
    /// names it.
    wanted: Option<String>,
    /// The page that another app shared, until the form opens on it.
    shared: Option<form::Shared>,
}

/// The stream of the state.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Stream {
    /// To be asked for as soon as there is a connection.
    #[default]
    Wanted,
    Open,
    /// To be asked for again after a while.
    Later,
    /// The server does not know the request.
    Refused,
}

/// A request on its way.
struct Sent {
    call: Call,
    /// What it is about, as it was then.
    about: Option<Follow>,
}

impl TheBot {
    fn is_asking(&self, wanted: impl Fn(&Call) -> bool) -> bool {
        self.calls.values().any(|sent| wanted(&sent.call))
    }

    fn badge(&self) -> Option<String> {
        match &self.failure {
            Some(_) => Some("Not heard".into()),
            None => self.state.as_ref()?.badge(),
        }
    }
}

/// Without it, nothing says a word of the Bot.
fn is_there(session: &Session) -> bool {
    session.state.config["environment"]["capabilities"][CAPABILITY] == true
}

/// Whether something can be asked of the Bot now.
fn listens(session: &Session) -> bool {
    session.net.online() && session.bot.fresh
}

/// "Bot", or the name that the owner gave it.
pub fn name(session: &Session) -> String {
    let state = session.bot.state.as_ref();
    state.map_or(NAME, |state| state.name()).to_owned()
}

/// How it is called: at the head of a sentence, and within one.
fn says(session: &Session) -> String {
    let state = session.bot.state.as_ref();
    state.map_or("The Bot", |state| state.says()).to_owned()
}

fn within(session: &Session) -> String {
    let state = session.bot.state.as_ref();
    state.map_or("the Bot", |state| state.within()).to_owned()
}

/// What a text of the core says of the computer that it runs on.
fn on_this_phone(text: &str) -> String {
    text.replace("this computer", "this phone")
}

/// Asks for the state, when it is to be.
fn follow(session: &mut Session) {
    if session.bot.stream != Stream::Wanted || !is_there(session) || !session.net.online() {
        return;
    }
    let sent = session.send(Action::Stream {
        key: LIVE.into(),
        method: SUBSCRIBE,
        payload: json!({}),
    });
    if sent {
        session.bot.stream = Stream::Open;
    }
}

pub fn connected(session: &mut Session) {
    if !is_there(session) {
        // Another version of the server: what the last one said is of nobody.
        session.bot = TheBot {
            shared: session.bot.shared.take(),
            sent: session.bot.sent,
            forms: session.bot.forms,
            ..TheBot::default()
        };
        form::refuse_shared(session);
    }
    follow(session);
}

/// The connection is gone: nothing tells whether what was on its way arrived, until the state comes
/// again.
pub fn lost(session: &mut Session) {
    let bot = &mut session.bot;
    bot.stream = Stream::Wanted;
    bot.waits += 1;
    bot.failures = 0;
    bot.heard_since = None;
    bot.fresh = false;
    bot.failure = None;
    bot.marked.clear();
    if let Some(settings) = &mut bot.settings {
        settings.form.lose_readers();
    }
    let mut calls: Vec<u64> = bot.calls.keys().copied().collect();
    calls.sort_unstable();
    for number in calls {
        came(session, number, &Err(LOST.into()));
    }
    let bot = &mut session.bot;
    bot.judges.forget();
    for open in &mut bot.missions {
        open.page.cut();
    }
}

/// The stream ended, for the reason `why`: it is asked for again a while later.
fn ended(session: &mut Session, hub: &Arc<Hub>, why: &str) {
    let bot = &mut session.bot;
    let lasted = (bot.heard_since.take()).is_some_and(|since| since.elapsed() >= STABLE);
    bot.failures = if lasted { 1 } else { bot.failures + 1 };
    bot.fresh = false;
    bot.failure = Some(why.to_owned());
    bot.stream = Stream::Later;
    bot.waits += 1;
    let wait = bot.waits;
    Hub::later(hub, retry_delay(bot.failures), move |app, _| {
        let bot = &mut app.session.bot;
        if bot.waits == wait && bot.stream == Stream::Later {
            bot.stream = Stream::Wanted;
            follow(&mut app.session);
        }
    });
}

fn take_state(session: &mut Session, hub: &Arc<Hub>, result: &Result<Value, String>) {
    match result {
        Ok(Value::Null) => ended(session, hub, ENDED),
        Ok(value) => {
            let bot = &mut session.bot;
            // What was known before stays, with the reason over it.
            let Some(state) = State::read(value) else {
                bot.failure = Some(UNREADABLE.into());
                return;
            };
            let unread = |id: &String| {
                let mut notices = state.notices.iter();
                notices.any(|notice| !notice.read && notice.id == *id)
            };
            bot.marked.retain(unread);
            bot.state = Some(Arc::new(state));
            bot.heard_since.get_or_insert_with(Instant::now);
            bot.fresh = true;
            bot.failure = None;
            settings_follow(bot);
        }
        Err(error) if error == UNKNOWN_REQUEST => {
            let bot = &mut session.bot;
            bot.stream = Stream::Refused;
            bot.fresh = false;
            bot.failure = Some("This version of the server cannot say.".into());
        }
        Err(error) => ended(session, hub, error),
    }
}

/// The form of the settings, when it is open, takes what is set now for what was not touched there.
fn settings_follow(bot: &mut TheBot) {
    let known = bot.state.as_ref().and_then(|state| state.settings.as_ref());
    if let Some((known, form)) = known.zip(bot.settings.as_mut()) {
        form.follow(known, &mut bot.forms);
    }
}

/// Hears the answer to what this module asked by `key`.
pub fn answered(session: &mut Session, hub: &Arc<Hub>, key: &str, result: &Result<Value, String>) {
    if key == LIVE {
        take_state(session, hub, result);
    } else if key == READERS {
        if let Some(settings) = &mut session.bot.settings {
            settings.form.take_readers(result);
        }
        session.bot.judges.take(result);
    } else if let Some(Ok(number)) = key.strip_prefix(CALL).map(str::parse) {
        came(session, number, result);
    }
    tend(session);
}

/// Sends a request, whose answer says what came of it. Returns its number.
fn ask(session: &mut Session, call: Call) -> u64 {
    session.bot.sent += 1;
    let number = session.bot.sent;
    let action = Action::Request {
        key: format!("{CALL}{number}"),
        method: call.method(),
        payload: call.payload(),
    };
    let about = match &call {
        Call::Unfollow { id } | Call::Look { id } => {
            let state = session.bot.state.as_ref();
            state.and_then(|state| state.follow(id)).cloned()
        }
        _ => None,
    };
    session.bot.calls.insert(number, Sent { call, about });
    if !session.send(action) {
        let why = session.not_sent().to_owned();
        came(session, number, &Err(why));
    }
    number
}

/// What came of the request `number`: a form says it itself, all else is said over the screen.
fn came(session: &mut Session, number: u64, result: &Result<Value, String>) {
    let Some(Sent { call, about }) = session.bot.calls.remove(&number) else {
        return;
    };
    if let Call::Mission(ask) = &call {
        mission::came(session, number, ask, result);
        return;
    }
    let failure = result.as_ref().err();
    let form = session.bot.form.as_mut();
    if let Some(form) = form.filter(|form| form.sending == Some(number)) {
        if let Some(error) = failure {
            form.refused(error);
            return;
        }
        session.bot.form = None;
    }
    let settings = session.bot.settings.as_mut();
    if let Some(settings) = settings.filter(|settings| settings.sending == Some(number)) {
        match failure {
            Some(error) => {
                settings.refused(error);
                settings_follow(&mut session.bot);
            }
            None => session.bot.settings = None,
        }
        return;
    }
    let named = match &about {
        Some(follow) => format!(": {}", follow.title),
        None => name_to_follow(session, &call),
    };
    match result {
        Ok(answer) => did(session, call, about, &named, answer),
        Err(error) => {
            let state = session.bot.state.clone().unwrap_or_default();
            if let Some(title) = bot::failed(&call, &state, &named, error == LOST) {
                session.show_toast(format!("{title}. {}", sentence(error)));
            }
        }
    }
}

/// Says what the server did, where the screen may not show it.
fn did(session: &mut Session, call: Call, about: Option<Follow>, named: &str, answer: &Value) {
    match call {
        Call::Follow { .. } => {
            session.bot.left = None;
            session.show_toast(format!("{} follows{named}", says(session)));
        }
        Call::Unfollow { .. } => {
            if session.bot.on_page {
                session.bot.left = about;
            }
            session.show_toast(format!("No longer follows{named}"));
        }
        Call::OpenConversation => match thread_to_open(answer) {
            // The owner went elsewhere meanwhile.
            Some(_) if !session.bot.on_page => {}
            Some(thread) => session.bot.conversation = Some(thread),
            None => session.show_toast(UNREADABLE),
        },
        _ => {}
    }
}

/// The title of what `call` asks to follow, after a colon; nothing when it has none.
fn name_to_follow(session: &Session, call: &Call) -> String {
    let own = match call {
        Call::Follow { title, .. } => title.clone(),
        _ => None,
    };
    let thread = || Some(session.thread(call.thread()?)?.title.clone());
    let title = own.or_else(thread).map(|title| one_line(&title));
    let title = title.filter(|title| !title.is_empty());
    title.map(|title| format!(": {title}")).unwrap_or_default()
}

/// Marks as read, one by one and once, the notices that are `seen` elsewhere than on its page.
fn mark(session: &mut Session, seen: impl Fn(&Notice) -> bool) {
    let Some(state) = session.bot.state.clone().filter(|_| listens(session)) else {
        return;
    };
    for notice in state.notices.iter().filter(|one| !one.read && seen(one)) {
        if session.bot.marked.insert(notice.id.clone()) {
            ask(session, Call::MarkOneRead(notice.id.clone()));
        }
    }
}

/// The thread `id` is read: what the Bot said of it is too, and in its own conversation what it
/// wrote there.
pub fn thread_shown(session: &mut Session, id: &str) {
    let of_bot = session
        .thread(id)
        .is_some_and(|thread| is_talk(session, &thread));
    mark(session, |notice| match of_bot {
        true => notice.message.is_some(),
        // An idea about a thread is not in that thread.
        false => notice.thread.as_deref() == Some(id) && notice.kind != Kind::Idea,
    });
}

/// Whether what `alert` tells was read, here or elsewhere, or a later word of the same thing. One
/// that is not known yet was not, whatever was said before it.
pub fn has_read(session: &Session, alert: &FromBot) -> bool {
    let bot = &session.bot;
    let mut notices = bot.state.iter().flat_map(|state| &state.notices);
    alert.at.is_some()
        && notices.any(|notice| {
            notice.about() == alert.about
                && notice.at >= alert.at
                && (notice.read || bot.marked.contains(&notice.id))
        })
}

/// Whether `thread` is the conversation with the Bot.
pub fn is_talk(session: &Session, thread: &pluto_core::model::Thread) -> bool {
    session.space(thread) == Space::Bot
}

#[uniffi::export]
impl Core {
    /// Its page is open, or was left.
    pub fn bot_page(&self, open: bool) {
        let bot = &mut self.hub.lock().session.bot;
        bot.on_page = open;
        bot.left = None;
        bot.conversation = None;
        if !open {
            (bot.opens, bot.wanted) = (None, None);
        }
    }

    /// All that its page shows is read. Nothing changes for the screens until the server says so.
    pub fn bot_seen(&self) {
        let session = &mut self.hub.lock().session;
        let Some(state) = session.bot.state.clone().filter(|_| listens(session)) else {
            return;
        };
        let unread = state.notices.iter().filter(|notice| !notice.read);
        let known = session.bot.marked.len();
        let unread = unread.map(|notice| notice.id.clone());
        session.bot.marked.extend(unread);
        if session.bot.marked.len() > known {
            ask(session, Call::MarkRead(state.newest()));
        }
    }

    pub fn bot_pause(&self, paused: bool) {
        self.ask_bot(Call::SetPaused(paused));
    }

    /// The owner's answer to what it asks.
    pub fn bot_answer(&self, id: String, yes: bool) {
        self.update(|app, _| {
            let session = &mut app.session;
            let answered =
                |call: &Call| matches!(call, Call::Answer { id: asked, .. } if *asked == id);
            if !session.bot.is_asking(answered) {
                ask(
                    session,
                    Call::Answer {
                        id: id.clone(),
                        yes,
                    },
                );
            }
        });
    }

    pub fn bot_look(&self, follow: String) {
        self.ask_bot(Call::Look { id: follow });
    }

    pub fn bot_unfollow(&self, follow: String) {
        self.ask_bot(Call::Unfollow { id: follow });
    }

    /// Follows again what was just left.
    pub fn bot_undo(&self) {
        self.update(|app, _| {
            if let Some(follow) = &app.session.bot.left {
                let again = follow.again();
                ask(&mut app.session, again);
            }
        });
    }

    /// Has it follow the thread `id`, or no longer.
    pub fn bot_thread(&self, id: String) {
        self.update(|app, _| {
            let session = &mut app.session;
            let state = session.bot.state.as_ref();
            let follow = state.and_then(|state| state.follow_of_thread(&id));
            let call = match follow {
                Some(follow) => Call::Unfollow {
                    id: follow.id.clone(),
                },
                None => Call::follow_thread(&id),
            };
            ask(session, call);
        });
    }

    /// The owner wants fewer ideas like the one of this message.
    pub fn bot_fewer(&self, message: String) {
        self.ask_bot(Call::Fewer { id: message });
    }

    /// Asks for the thread where one writes to it; `take_bot_conversation` gives it.
    pub fn bot_talk(&self) {
        self.ask_bot(Call::OpenConversation);
    }

    /// The conversation to open, once, when the phone knows its thread.
    pub fn take_bot_conversation(&self) -> Option<String> {
        let session = &mut self.hub.lock().session;
        let thread = session.bot.conversation.as_ref()?;
        let is_known = session.thread(thread).is_some() || session.may_be_older(thread);
        is_known.then(|| session.bot.conversation.take())?
    }

    /// The notification of `place` (`AlertNotice::place`) was tapped: once the state says which mission it tells
    /// of, `take_bot_mission` gives it.
    pub fn bot_open_notice(&self, place: String) {
        self.update(|app, _| {
            let about = place.strip_prefix(PREFIX);
            app.session.bot.wanted = about.map(str::to_owned);
        });
    }

    /// The mission to open, once the state has it, and once only: the one that a notification tells of, or one that
    /// was just made. While the Bot's page is not what the owner sees (`is_seen`), there is none; and that of a
    /// notification does not come later, over what they went on to.
    pub fn take_bot_mission(&self, is_seen: bool) -> Option<String> {
        let bot = &mut self.hub.lock().session.bot;
        if !is_seen {
            bot.wanted = None;
            return None;
        }
        let state = bot.state.clone().filter(|_| bot.fresh);
        let notice = state.as_ref().zip(bot.wanted.as_ref());
        let notice = notice.and_then(|(state, wanted)| {
            let mut notices = state.notices.iter().rev();
            let notice = notices.find(|notice| notice.about() == *wanted)?;
            Some((state, notice))
        });
        // One that the state does not have yet comes with the next one.
        if let Some((state, notice)) = notice {
            bot.opens = state.mission_of(notice).map(|mission| mission.id.clone());
            bot.wanted = None;
        }
        let is_there = |id: &String| {
            state
                .as_ref()
                .is_some_and(|state| state.mission(id).is_some())
        };
        bot.opens.take_if(|id| is_there(id))
    }

    /// Asks for the state again at once.
    pub fn bot_retry(&self) {
        self.update(|app, _| {
            let session = &mut app.session;
            if session.bot.stream == Stream::Open {
                session.send(Action::StopStream(LIVE.into()));
            }
            session.bot.failure = None;
            session.bot.stream = Stream::Wanted;
            follow(session);
        });
    }
}

impl Core {
    fn ask_bot(&self, call: Call) {
        self.update(|app, _| {
            ask(&mut app.session, call);
        });
    }
}
