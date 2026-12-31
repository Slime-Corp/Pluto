//! The Bot (ADR-0126, docs/bot.md): what it follows, what it said and what it looked at, on a page
//! of its own; a row in the sidebar; and its alerts on the desktop.
//!
//! The server sends the whole state again at each change, for as long as the client is connected,
//! whatever page shows: the row counts what is new, and the alerts come from it. Nothing asks for it
//! in between, and nothing of the Bot is there on a server that has none (`CAPABILITY`).
//!
//! `meeting` is what the page of a Bot that never did anything shows, `face` draws its face.
//! `page` draws the header and what the Bot said, `lists` what it follows and its journal, `form`
//! the dialog that has it follow something, `settings` that of its settings, `notebook` that of its
//! notebook, `mission` the page of a list that it follows for the owner and `mission_form` the dialog that
//! makes or changes one, `asks` what waits for the owner's yes, `conversation` leads to the thread where one
//! writes to it and back, `wrote` says there where a message of its own comes from, and `alerts` says what the desktop is told.
//! `pluto_core::bot` reads the state and holds the rules.
//!
//! When the connection drops, what is known stays, and what would ask the server something waits
//! for the state to come again. A request that was on its way is said to have been cut, since the
//! server may have done it: none is sent twice by itself.
//!
//! When the state alone stops coming, the row says that the Bot is not heard, and the client asks
//! for it again, less and less often (`pluto_core::server_link::retry_delay`), at once on a new
//! connection. A server that does not know the request is asked again only then.
//!
//! What was told of each server's notices is kept on the disk (`App::keep_what_was_told`): the next
//! run does not tell it again.

mod alerts;
mod asks;
mod conversation;
pub(crate) mod face;
mod form;
mod lists;
mod meeting;
mod mission;
mod mission_form;
mod notebook;
mod page;
mod parts;
mod settings;
#[cfg(test)]
mod tests;
mod wrote;

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use eframe::egui::{self, Id};
use pluto_core::bot::mission::{Ask, may_still_have_it};
use pluto_core::bot::mission_form::Judges;
use pluto_core::bot::teller::Teller;
use pluto_core::bot::{
    self, CAPABILITY, Call, ENDED, Follow, Kind as News, LOST, Notice, SUBSCRIBE, State, UNREADABLE,
};
use pluto_core::forge::one_line;
use pluto_core::server_link::{STABLE, retry_delay};
use serde_json::{Map, Value, json};

use crate::app::{App, Page, Screen};
use crate::protocol::{Action, UNKNOWN_REQUEST};
use crate::ui::context_menu::Item;
use crate::ui::toasts::{self, Kind, Toast};
use crate::ui::widgets::draw_again_in;
use form::Form;
use meeting::Meeting;
use mission::OpenMission;
use mission_form::OpenForm;
use notebook::Notebook;
use settings::Settings;

const PREFIX: &str = "bot:";
const LIVE: &str = "bot:live";
/// The answer that lists the models which can read for the Bot, after `PREFIX`: for its settings, and for
/// what says who judges for a mission.
const READERS: &str = "readers";
/// How long a notice offers to follow again what was just left, in seconds.
const UNDO: f64 = 10.0;

/// What a client knows of the Bot of the server that it is on.
#[derive(Default)]
pub(crate) struct Bot {
    stream: Stream,
    /// How many times in a row the stream ended soon after it was asked for.
    failures: u32,
    /// Since when the stream says something, on egui's clock.
    heard_since: Option<f64>,
    /// As the server last said it.
    state: Option<Arc<State>>,
    /// It came on the connection that stands: until then, nothing is asked from it.
    fresh: bool,
    /// Why the state does not come, or could not be read.
    failure: Option<String>,
    /// What the desktop was told of the notices of a server, and the id of that one.
    teller: Teller,
    told_of: Option<String>,
    /// The same for the next run (`Teller::saved`), of every server, by its id.
    kept: Map<String, Value>,
    /// The notices that the server was told are read, by their ids, and does not call read yet.
    marked: HashSet<String>,
    /// The list that shows beside what the Bot said.
    list: List,
    /// Where the last frame drew what the Bot said, to start from its end when the page opens.
    said: Option<Id>,
    /// The menu of what is followed: its id, the menu, and the button that opened it.
    menu: Option<(String, crate::ui::forge::Menu, Id)>,
    form: Option<Form>,
    settings: Option<Settings>,
    notebook: Option<Box<Notebook>>,
    /// The mission whose page shows in the place of the Bot's.
    mission: Option<Box<OpenMission>>,
    mission_form: Option<Box<OpenForm>>,
    judges: Judges,
    meeting: Meeting,
    /// It is to smile for so long, in seconds, then until when, on egui's clock.
    smiles_for: Option<f64>,
    smiles_until: Option<f64>,
    /// The messages that it wrote by itself whose origin is open, by their ids.
    whys: HashSet<String>,
    calls: BTreeMap<u64, Sent>,
    /// How many requests were sent, for each to have a number of its own.
    sent: u64,
}

/// The stream of the state.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Stream {
    /// To be asked for as soon as there is a connection.
    #[default]
    Wanted,
    /// Asked for. A connection that comes back opens it again by itself.
    Open,
    /// The server ended it.
    Ended,
    /// To be asked for again at this time, on egui's clock.
    Later(f64),
    /// The server does not know the request.
    Refused,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum List {
    #[default]
    Follows,
    Journal,
}

/// A request on its way.
struct Sent {
    call: Call,
    /// What it is about, as it was then.
    about: Option<Follow>,
}

impl Bot {
    /// What the last run kept.
    pub(crate) fn read(kept: &Value) -> Self {
        Self {
            kept: kept.as_object().cloned().unwrap_or_default(),
            ..Self::default()
        }
    }

    /// What the next run reads.
    pub(crate) fn kept(&self) -> &Map<String, Value> {
        &self.kept
    }

    /// Another server: nothing of the last one's stays, nor the answers to come from it.
    pub(crate) fn forget_server(&mut self) {
        *self = Self {
            sent: self.sent,
            kept: std::mem::take(&mut self.kept),
            ..Self::default()
        };
    }

    /// What the sidebar's row says beside its name.
    pub(crate) fn badge(&self) -> Option<String> {
        if self.failure.is_some() {
            return Some("Not heard".into());
        }
        self.state.as_ref()?.badge()
    }

    /// The state comes no more: what is known may be old.
    fn cut(&mut self) {
        self.fresh = false;
        self.teller.cut();
    }

    /// The server ended the stream, for the reason `why`.
    fn ended(&mut self, stream: Stream, why: &str) {
        self.cut();
        self.stream = stream;
        self.failure = Some(why.to_owned());
    }

    /// Whether the stream is to be asked for at `now`; if not, `ctx` draws again when it is.
    fn is_due(&mut self, ctx: &egui::Context, now: f64) -> bool {
        if self.fresh {
            self.heard_since.get_or_insert(now);
        }
        if self.stream == Stream::Ended {
            let since = self.heard_since.take();
            let lasted = since.is_some_and(|since| now - since >= STABLE.as_secs_f64());
            self.failures = if lasted { 1 } else { self.failures + 1 };
            self.stream = Stream::Later(now + retry_delay(self.failures).as_secs_f64());
        }
        match self.stream {
            Stream::Wanted => true,
            Stream::Later(at) if at <= now => true,
            Stream::Later(at) => {
                draw_again_in(ctx, (at - now) as f32);
                false
            }
            Stream::Open | Stream::Ended | Stream::Refused => false,
        }
    }

    fn is_asking(&self, wanted: impl Fn(&Call) -> bool) -> bool {
        self.calls.values().any(|sent| wanted(&sent.call))
    }

    /// The dialog of the settings takes what is set now for what was not touched there.
    fn settings_follow(&mut self) {
        let known = self.state.as_ref();
        let known = known.and_then(|state| state.settings.as_ref());
        if let Some((known, dialog)) = known.zip(self.settings.as_mut()) {
            dialog.follow(known);
        }
    }

    fn take_state(&mut self, result: &Result<Value, String>) {
        match result.as_ref().map(State::read).map_err(String::as_str) {
            Ok(Some(state)) => {
                let unread = |id: &String| {
                    let mut notices = state.notices.iter();
                    notices.any(|notice| !notice.read && notice.id == *id)
                };
                self.marked.retain(unread);
                self.state = Some(Arc::new(state));
                self.fresh = true;
                self.failure = None;
                self.settings_follow();
            }
            // What was known before stays, with the reason over it. The stream ends with nothing.
            Ok(None) if matches!(result, Ok(Value::Null)) => self.ended(Stream::Ended, ENDED),
            Ok(None) => self.failure = Some(UNREADABLE.into()),
            Err(UNKNOWN_REQUEST) => {
                let why = "This version of the server cannot say.";
                self.ended(Stream::Refused, why);
            }
            Err(error) => self.ended(Stream::Ended, error),
        }
    }
}

impl App {
    pub(crate) fn open_bot(&mut self) {
        self.page = Some(Page::Bot);
        self.open_menu = None;
        // A form that is open stays, over the mission that it changes.
        if self.bot.mission_form.is_none() {
            self.close_mission();
        }
        // It opens at the last thing it said, wherever it was read before.
        if let Some((area, ctx)) = self.bot.said.take().zip(self.egui_ctx.as_ref()) {
            ctx.data_mut(|data| data.remove::<eframe::egui::scroll_area::State>(area));
        }
    }

    /// Whether the server has a Bot: without one, nothing says a word of it.
    pub(crate) fn has_bot(&self) -> bool {
        self.capability(CAPABILITY)
    }

    /// The page is on the screen, whether or not the window has the keyboard.
    fn bot_in_sight(&self) -> bool {
        let shows = self.page == Some(Page::Bot) && self.settings_page.is_none();
        self.screen == Screen::Main && shows
    }

    /// What it said shows, which the page of a mission hides.
    fn news_in_sight(&self) -> bool {
        self.bot_in_sight() && self.bot.mission.is_none()
    }

    /// The mission whose page is on the screen.
    fn open_mission_in_sight(&self) -> Option<String> {
        let open = self.bot.mission.as_ref().filter(|_| self.bot_in_sight());
        open.map(|open| open.page.id.clone())
    }

    /// Whether something can be asked of the Bot now.
    fn bot_listens(&self) -> bool {
        self.connected() && self.bot.fresh
    }

    /// Every frame: follows the state for as long as the server has a Bot, and says what was read.
    pub(crate) fn watch_bot(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        if let Some(long) = self.bot.smiles_for.take() {
            self.bot.smiles_until = Some(now + long);
        }
        if !self.has_bot() {
            if self.bot.stream != Stream::Wanted {
                let typed = self.bot.notebook.take().and_then(Notebook::left);
                self.bot.forget_server();
                self.bot.notebook = typed;
                self.send(Action::StopStream(LIVE.into()));
            }
        } else if self.connected() && self.bot.is_due(ctx, now) {
            self.bot.stream = Stream::Open;
            self.send(Action::Stream {
                key: LIVE.into(),
                method: SUBSCRIBE,
                payload: json!({}),
            });
        }
        if !self.bot_in_sight() {
            self.bot.menu = None;
        }
        if self.focused && self.news_in_sight() {
            self.mark_all_read();
        } else if let Some(id) = self.open_mission_in_sight().filter(|_| self.focused) {
            self.mark_read(|notice| notice.is_of_mission(&id));
        } else if self.focused {
            for thread in self.ids_in_sight() {
                // An idea about a thread is not in that thread.
                self.mark_read(|notice| {
                    notice.thread.as_ref() == Some(&thread) && notice.kind != News::Idea
                });
            }
            if self.bot_conversation_in_sight() {
                self.mark_read(|notice| notice.message.is_some());
            }
        }
    }

    /// Marks as read, once, all that the page shows.
    fn mark_all_read(&mut self) {
        let Some(state) = self.bot.state.clone().filter(|_| self.bot_listens()) else {
            return;
        };
        let unread = state.notices.iter().filter(|notice| !notice.read);
        let marked = self.bot.marked.len();
        let unread = unread.map(|notice| notice.id.clone());
        self.bot.marked.extend(unread);
        if self.bot.marked.len() > marked {
            self.ask_bot(Call::MarkRead(state.newest()));
        }
    }

    /// Marks as read, one by one and once, the notices that are `seen` elsewhere than on the page.
    pub(in crate::ui) fn mark_read(&mut self, seen: impl Fn(&Notice) -> bool) {
        let Some(state) = self.bot.state.clone().filter(|_| self.bot_listens()) else {
            return;
        };
        for notice in state.notices.iter().filter(|one| !one.read && seen(one)) {
            if self.bot.marked.insert(notice.id.clone()) {
                self.ask_bot(Call::MarkOneRead(notice.id.clone()));
            }
        }
    }

    /// Follows the state again, once it failed.
    fn retry_bot(&mut self) {
        self.bot.failure = None;
        if std::mem::take(&mut self.bot.stream) == Stream::Open {
            self.send(Action::StopStream(LIVE.into()));
        }
    }

    /// Asks what a notice still offers: to follow again what was left. While the Bot is not heard,
    /// it says so, and the offer stays.
    pub(crate) fn ask_bot_again(&mut self, call: Call) {
        if self.bot_listens() {
            self.ask_bot(call);
        } else {
            let within = self.bot_within();
            let why = format!("Pluto does not hear {within} for now. Try again once it does.");
            self.offer_again(call, &why);
        }
    }

    /// Says that `call`, which puts back what was left, was not done, and offers to ask it again.
    fn offer_again(&mut self, call: Call, why: &str) {
        let title = format!("Could not follow{}", self.name_to_follow(&call));
        let mut toast = Toast::new(Kind::Error, title).description(why);
        toast.action = Some(("Try again".into(), toasts::Action::AskBot(Box::new(call))));
        toast.timeout = None;
        self.toasts.add(toast);
    }

    /// Says that a thread which something leads to is there no more.
    pub(in crate::ui) fn thread_is_gone(&mut self) {
        self.notify(Kind::Warning, "This thread is no longer in the list.");
    }

    /// Sends a request, whose answer says what came of it.
    pub(crate) fn ask_bot(&mut self, call: Call) {
        self.bot.sent += 1;
        let number = self.bot.sent;
        let (method, payload) = (call.method(), call.payload());
        let about = match &call {
            Call::Unfollow { id } | Call::Look { id } => {
                let state = self.bot.state.as_ref();
                state.and_then(|state| state.follow(id)).cloned()
            }
            _ => None,
        };
        self.bot.calls.insert(number, Sent { call, about });
        self.send_request(format!("{PREFIX}call:{number}"), method, payload);
    }

    /// The answers to all that this module asks.
    pub(crate) fn bot_result(&mut self, key: &str, result: &Result<Value, String>) -> bool {
        let Some(rest) = key.strip_prefix(PREFIX) else {
            return false;
        };
        if rest == READERS {
            if let Some(settings) = self.bot.settings.as_mut() {
                settings.take_readers(result);
            }
            self.bot.judges.take(result);
            return true;
        }
        match rest.strip_prefix("call:").map(str::parse) {
            Some(Ok(number)) => self.bot_answered(number, result),
            Some(Err(_)) => {}
            None => {
                self.bot.take_state(result);
                if matches!(self.bot.stream, Stream::Ended | Stream::Refused) {
                    // A new connection would open it twice.
                    self.streams.retain(|(open, ..)| open != LIVE);
                }
            }
        }
        true
    }

    fn bot_answered(&mut self, number: u64, result: &Result<Value, String>) {
        let Some(Sent { call, about }) = self.bot.calls.remove(&number) else {
            return;
        };
        let failure = result.as_ref().err();
        if let Some(form) = self.bot.form.as_mut().filter(|form| form.waits_for(number)) {
            match failure {
                None => self.bot.form = None,
                Some(error) => form.refused(error),
            }
            return;
        }
        if let Call::Mission(ask) = &call {
            self.mission_answered(number, ask, result);
            return;
        }
        let settings = self.bot.settings.as_mut();
        if let Some(settings) = settings.filter(|settings| settings.waits_for(number)) {
            match failure {
                None => {
                    self.bot.settings = None;
                    if matches!(&call, Call::ChangeSettings(change) if change.face.is_some()) {
                        self.bot.smiles_for = Some(face::A_MOMENT);
                    }
                }
                Some(error) => {
                    settings.refused(error);
                    self.bot.settings_follow();
                }
            }
            return;
        }
        let notebook = self.bot.notebook.as_ref();
        if notebook.is_some_and(|notebook| notebook.waits_for(number)) {
            self.bot_notebook_answered(number, result);
            return;
        }
        let named = match &about {
            Some(follow) => format!(": {}", follow.title),
            None => self.name_to_follow(&call),
        };
        if let (Call::OpenConversation, Ok(answer)) = (&call, result) {
            self.bot_conversation_came(answer);
            return;
        }
        let Some(error) = failure else {
            self.bot_did(&call, about.as_ref(), &named);
            return;
        };
        // What was left a moment ago can still be put back.
        if let Call::Follow { id: Some(_), .. } = call {
            self.offer_again(call, error);
            return;
        }
        let state = self.bot.state.clone().unwrap_or_default();
        let Some(title) = bot::failed(&call, &state, &named, error == LOST) else {
            return;
        };
        self.toasts
            .add(Toast::new(Kind::Error, title).description(error.clone()));
    }

    /// The answer to what was asked of a mission: for the form that waits for it, for the page that reads
    /// it, or for a gesture, whose failure is said wherever the owner is by now.
    fn mission_answered(&mut self, number: u64, ask: &Ask, result: &Result<Value, String>) {
        let form = self.bot.mission_form.as_ref();
        if form.is_some_and(|open| open.form.sending == Some(number)) {
            self.mission_form_answered(ask, result);
            return;
        }
        if ask.only_reads() {
            if let Some(open) = &mut self.bot.mission {
                open.page.take(ask, result, self.now);
            }
            return;
        }
        let toast = match (ask, result) {
            (Ask::EraseItem { .. }, Ok(answer)) => may_still_have_it(answer)
                .map(|still| Toast::new(Kind::Warning, "The item is erased").description(still)),
            (Ask::Erase(_), Ok(_)) => Some(Toast::new(Kind::Success, "The mission is erased")),
            (_, Ok(_)) => None,
            (_, Err(error)) => {
                let call = Call::Mission(ask.clone());
                let title = bot::failed(&call, &State::default(), "", error == LOST);
                title.map(|title| Toast::new(Kind::Error, title).description(error.clone()))
            }
        };
        if let Some(toast) = toast {
            self.toasts.add(toast);
        }
    }

    /// Says what the server did, when the page may not be there to show it.
    fn bot_did(&mut self, call: &Call, about: Option<&Follow>, named: &str) {
        let title = match call {
            // The first meeting, or a yes that was done.
            Call::ChangeSettings(_) | Call::Answer { yes: true, .. } => {
                self.bot.smiles_for = Some(face::HAPPY);
                return;
            }
            Call::Follow { .. } => format!("{} follows{named}", self.bot_says()),
            Call::Unfollow { .. } => format!("No longer follows{named}"),
            _ => return,
        };
        let mut toast = Toast::new(Kind::Success, title);
        if let (Call::Unfollow { .. }, Some(follow)) = (call, about) {
            let again = toasts::Action::AskBot(Box::new(follow.again()));
            toast.action = Some(("Undo".into(), again));
            toast.timeout = Some(UNDO);
        }
        self.toasts.add(toast);
    }

    /// The title of what `call` asks to follow, after a colon; nothing when it has none.
    fn name_to_follow(&self, call: &Call) -> String {
        let own = match call {
            Call::Follow { title, .. } => title.as_deref(),
            _ => None,
        };
        let thread = || self.listed_thread(call.thread()?);
        let title = own.or_else(|| Some(thread()?.title.as_str()));
        let title = title.map(one_line).filter(|title| !title.is_empty());
        title.map(|title| format!(": {title}")).unwrap_or_default()
    }

    /// The connection dropped: nothing tells whether what was on its way arrived, until the state
    /// comes again.
    pub(crate) fn bot_lost(&mut self) {
        self.bot.cut();
        // One that had failed is asked for again with the next connection.
        if self.bot.stream != Stream::Open {
            self.bot.stream = Stream::Wanted;
        }
        self.bot.failures = 0;
        self.bot.heard_since = None;
        self.bot.failure = None;
        self.bot.marked.clear();
        if let Some(settings) = self.bot.settings.as_mut() {
            settings.lose_readers();
        }
        let calls: Vec<u64> = self.bot.calls.keys().copied().collect();
        for number in calls {
            self.bot_answered(number, &Err(LOST.into()));
        }
        self.bot.judges.forget();
        if let Some(open) = &mut self.bot.mission {
            open.page.cut();
        }
    }

    /// The item of a thread's menu that has the Bot follow it, or stop.
    pub(crate) fn bot_thread_item(&self, thread: &str) -> Option<Item> {
        if !self.has_bot() {
            return None;
        }
        let state = self.bot.state.as_ref();
        let follow = state.and_then(|state| state.follow_of_thread(thread));
        let item = match follow {
            Some(_) => Item::new("bot-unfollow", "Stop following"),
            None => Item::new("bot-follow", format!("Follow with {}", self.bot_within())),
        };
        let asked = self.bot.is_asking(|call| match (call, follow) {
            (Call::Unfollow { id }, Some(follow)) => *id == follow.id,
            (call, None) => call.thread() == Some(thread),
            _ => false,
        });
        Some(Item {
            disabled: asked || !self.bot_listens(),
            ..item.icon("bot")
        })
    }

    /// Runs the item of [`Self::bot_thread_item`] for `thread`; false for another one.
    pub(crate) fn bot_thread_clicked(&mut self, clicked: &str, thread: &str) -> bool {
        match clicked {
            "bot-follow" => self.ask_bot(Call::follow_thread(thread)),
            "bot-unfollow" => {
                let state = self.bot.state.as_ref();
                let follow = state.and_then(|state| state.follow_of_thread(thread));
                if let Some(id) = follow.map(|follow| follow.id.clone()) {
                    self.ask_bot(Call::Unfollow { id });
                }
            }
            _ => return false,
        }
        true
    }
}
