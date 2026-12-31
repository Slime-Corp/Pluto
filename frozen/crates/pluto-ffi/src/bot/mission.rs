//! The page of a mission (`pluto_core::bot::mission_page`): what was asked, what stops it, its items by where
//! they stand, its journal, and what is asked of the server about it.
//!
//! A mission is open for as long as its page is in the app, or a form that changes it. It asks for what
//! changed while the app is on screen, and only then: `tend` is called after each thing that happened.
//!
//! What an item says and why it was judged so come from a page that anyone may write: they are texts, and
//! the only thing that they open is a web address, by a button.

use std::hash::{DefaultHasher, Hash, Hasher};

use chrono::{DateTime, Local, Utc};
use pluto_core::bot::mission::{
    Ask, Entry, Item, ListRead, Mission, SENT, Standing, State as Going, may_still_have_it,
};
use pluto_core::bot::mission_form::{Judged, NO_MODEL};
use pluto_core::bot::mission_page::{
    self, KEEP, MODEL, OTHER, Page, READ_AGAIN, Shelf, Shown, TOO_MANY,
};
use pluto_core::bot::wakes::{self, Wakes};
use pluto_core::bot::{self, Call, LOST, State};
use pluto_core::protocol::Action;
use serde_json::{Value, json};

use super::page::{BotBanner, banners, moment};
use super::{READERS, ask, listens, mark, mission_form, says};
use crate::session::{Session, sentence};
use crate::sheets::Labeled;
use crate::{App, Core};

/// The key of the journal among the parts of a page; the others are the words of `Standing`.
const JOURNAL: &str = "journal";

/// A mission that a page or a form needs.
pub(super) struct OpenMission {
    pub(super) page: Page,
    /// Its page is in the app; else a form alone needs it.
    has_page: bool,
}

/// A line of the missions on the Bot's page.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotMissionRow {
    pub id: String,
    pub title: String,
    /// "Last look 14:02, next 15:02".
    pub stands: String,
    pub wrong: bool,
    /// "2 suit, 3 to check".
    pub found: Option<String>,
    pub ended: bool,
}

/// What a page shows of its list.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotListRead {
    pub title: Option<String>,
    /// "24 items on it, and more after them."
    pub found: String,
    /// The first ones: the first line of each (`value`), and the others.
    pub first: Vec<Labeled>,
}

/// Who judges, who pays for it, and what goes to it.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotJudge {
    pub name: Option<String>,
    pub lines: Vec<String>,
    pub problem: Option<String>,
}

/// The question whether what the page of a mission shows now is still its list.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotPageNow {
    pub about: String,
    pub read: Option<BotListRead>,
    /// It is being read, or could not be.
    pub stands: Option<String>,
    pub failed: bool,
    pub keep: String,
    pub can_keep: bool,
    /// It can be read again; none while it is.
    pub again: Option<bool>,
}

/// The question whether the Bot's model of now may judge for a mission.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotModelNow {
    pub about: Option<String>,
    pub judge: BotJudge,
    /// "Have Haiku 5.5, Claude judge"; none while nobody is known.
    pub button: Option<String>,
    pub can_press: bool,
    /// Who can judge can be asked for again.
    pub retry: bool,
}

/// One thing that the list showed.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotMissionItem {
    pub id: u64,
    pub title: String,
    pub about: String,
    /// "780 € of 900 €. It has two rooms.".
    pub why: Option<String>,
    /// "First seen 11:02."
    pub seen: String,
    pub gone: bool,
    pub url: Option<String>,
    /// What the person can say of it.
    pub keeps: bool,
    pub refuses: bool,
    /// Something can be asked of it now.
    pub may: bool,
}

/// A line of the journal of a mission.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotMissionEntry {
    pub id: u64,
    pub when: String,
    pub says: String,
}

/// A part of the page that opens and closes: its items, or its journal.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotMissionPart {
    pub key: String,
    /// "Suits (2)".
    pub label: String,
    pub open: bool,
    pub items: Vec<BotMissionItem>,
    pub entries: Vec<BotMissionEntry>,
    /// That it is empty, or on its way.
    pub says: Option<String>,
    pub failure: Option<String>,
    /// More can be shown; false while they are on their way.
    pub more: Option<bool>,
    /// Why no more can be.
    pub cut: Option<String>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotMissionView {
    pub id: String,
    pub title: String,
    pub banners: Vec<BotBanner>,
    pub stands: String,
    pub wrong: bool,
    /// What nears its limit on the disk.
    pub near: Option<String>,
    /// "Every hour, 24 read, 3 of 20 readings in 24 hours".
    pub pace: Option<String>,
    pub question: Option<String>,
    pub in_mind: Option<String>,
    /// "900 € at most · Ends on 30 March 2027 · Judged by haiku".
    pub terms: Option<String>,
    /// The address of its list.
    pub url: Option<String>,
    /// Why what was asked could not be read.
    pub failure: Option<String>,
    /// It is paused, or not; none for one that can be neither.
    pub paused: Option<bool>,
    pub can_change: bool,
    /// Something can be asked of the server now, and of the mission.
    pub listens: bool,
    pub may: bool,
    /// Tells what it asks from others: a press counts once this stood still for a moment, and is taken for
    /// what was there to be read.
    pub asked: String,
    pub page_now: Option<BotPageNow>,
    pub model_now: Option<BotModelNow>,
    /// "This mission ends on 30 March 2027. It can go on until 30 June 2027."
    pub longer: Option<String>,
    pub parts: Vec<BotMissionPart>,
}

/// What is asked of a mission by one press.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BotMissionAct {
    Pause,
    Resume,
}

/// What cannot be taken back, and is asked about first.
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum BotMissionFinal {
    End,
    Erase,
    EraseItem { item: u64, title: String },
}

/// What a page of a mission asks, to be said yes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BotMissionYes {
    /// Its page is still its list.
    Keep,
    /// The Bot's model may judge for it.
    Judge,
    /// It goes on for three more months.
    Longer,
}

/// What is said before a [`BotMissionFinal`].
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotMissionQuestion {
    pub title: String,
    /// What it does.
    pub about: String,
    pub button: String,
}

impl BotMissionFinal {
    fn told(self) -> mission_page::Final {
        match self {
            Self::End => mission_page::Final::End,
            Self::Erase => mission_page::Final::Erase,
            Self::EraseItem { item, title } => mission_page::Final::EraseItem(item, title),
        }
    }
}

pub(super) fn wakes(session: &Session) -> Option<&Wakes> {
    let settings = session.bot.state.as_ref()?.settings.as_ref()?;
    settings.wakes.as_ref()
}

pub(super) fn judged(session: &Session) -> Judged {
    session.bot.judges.judged(wakes(session))
}

pub(super) fn open_page<'a>(session: &'a Session, id: &str) -> Option<&'a Page> {
    let mut open = session.bot.missions.iter();
    open.find(|open| open.page.id == id).map(|open| &open.page)
}

pub(super) fn page_mut<'a>(session: &'a mut Session, id: &str) -> Option<&'a mut Page> {
    let mut open = session.bot.missions.iter_mut();
    open.find(|open| open.page.id == id)
        .map(|open| &mut open.page)
}

pub(super) fn has_page(session: &Session, id: &str) -> bool {
    let mut open = session.bot.missions.iter();
    open.any(|open| open.has_page && open.page.id == id)
}

/// Opens the mission `id`, for its page or for the form alone.
pub(super) fn open(session: &mut Session, id: &str, has_page: bool) {
    let bot = &mut session.bot;
    match bot.missions.iter_mut().find(|open| open.page.id == id) {
        Some(open) => open.has_page |= has_page,
        None => bot.missions.push(OpenMission {
            page: Page::new(id),
            has_page,
        }),
    }
}

/// Lets go of the missions that neither a page nor the form needs any more.
pub(super) fn let_go(session: &mut Session) {
    let bot = &mut session.bot;
    let of_form = bot
        .mission_form
        .as_ref()
        .map(|open| open.form.draft.id().to_owned());
    let is_needed = |open: &OpenMission| open.has_page || of_form.as_ref() == Some(&open.page.id);
    bot.missions.retain(is_needed);
    let missions = &bot.missions;
    // An answer that comes late would be taken for that of the page opened next.
    bot.calls.retain(|_, sent| match &sent.call {
        Call::Mission(ask) if ask.only_reads() => ask
            .mission()
            .is_none_or(|id| missions.iter().any(|open| open.page.id == *id)),
        _ => true,
    });
}

/// After each thing that happened: asks for what the open missions lack, has the form follow its own, and
/// leaves those that are there no more. Nothing is asked for while the app is not on screen.
pub(crate) fn tend(session: &mut Session) {
    let Some(state) = session.bot.state.clone() else {
        return;
    };
    mission_form::open_its_mission(session, &state);
    let listens = listens(session) && session.notices.on_screen();
    let mut asks = Vec::new();
    let mut wants_judges = session.bot.mission_form.is_some();
    session.bot.missions.retain_mut(|open| {
        let Some(mission) = state.mission(&open.page.id) else {
            return false;
        };
        wants_judges |= mission.lacks_its_model();
        if listens {
            asks.extend(open.page.asks(mission));
        }
        true
    });
    for one in asks {
        ask(session, Call::Mission(one));
    }
    if wants_judges {
        let wakes = wakes(session).cloned();
        if session.bot.judges.ask(wakes.as_ref(), listens) {
            let sent = session.send(Action::Request {
                key: READERS.into(),
                method: wakes::READERS,
                payload: json!({}),
            });
            if !sent {
                session.bot.judges.forget();
            }
        }
    }
    mission_form::follow(session, &state);
}

/// What came of the request `number` about a mission: for the form that waits for it, for the page that
/// reads it, or for a gesture, whose failure is said wherever the owner is by now.
pub(super) fn came(session: &mut Session, number: u64, ask: &Ask, result: &Result<Value, String>) {
    if mission_form::came(session, number, ask, result) {
        return;
    }
    if ask.only_reads() {
        if let Some(page) = ask.mission().and_then(|id| page_mut(session, id)) {
            page.take(ask, result, Utc::now());
        }
        return;
    }
    let said = match (ask, result) {
        (Ask::EraseItem { .. }, Ok(answer)) => {
            may_still_have_it(answer).map(|still| format!("The item is erased. {still}"))
        }
        (Ask::Erase(_), Ok(_)) => Some("The mission is erased".into()),
        // Its form was left before the answer came.
        (Ask::Make(making), Ok(_)) => {
            let title = making["title"].as_str().unwrap_or_default();
            Some(format!("{} follows: {title}", says(session)))
        }
        (_, Ok(_)) => None,
        (_, Err(error)) => {
            let call = Call::Mission(ask.clone());
            let title = bot::failed(&call, &State::default(), "", error == LOST);
            title.map(|title| format!("{title}. {}", sentence(error)))
        }
    };
    if let Some(said) = said {
        session.show_toast(said);
    }
}

pub(super) fn rows(app: &App, state: &State, now: DateTime<Utc>) -> Option<Vec<BotMissionRow>> {
    let when = |at| moment(app, at, now);
    let missions = state.missions.as_ref()?.iter();
    let rows = missions.map(|mission| {
        let stands = mission.stands(state.paused, &when);
        BotMissionRow {
            id: mission.id.clone(),
            title: mission.title.clone(),
            stands: stands.says,
            wrong: stands.is_wrong,
            found: mission.found(),
            ended: mission.has_ended(),
        }
    });
    Some(rows.collect())
}

pub(super) fn list_read(read: &ListRead) -> BotListRead {
    let first = read.first.iter().map(|(title, about)| Labeled {
        value: title.clone(),
        label: about.clone(),
    });
    BotListRead {
        title: read.title.clone(),
        found: read.found(),
        first: first.collect(),
    }
}

pub(super) fn who_judges(judge: &Judged) -> BotJudge {
    let without = |line: Option<&str>, problem: Option<String>| BotJudge {
        name: None,
        lines: line.map(str::to_owned).into_iter().collect(),
        problem,
    };
    match judge {
        Judged::Nobody => without(None, Some(NO_MODEL.into())),
        Judged::Loading => without(Some("Loading\u{2026}"), None),
        Judged::Failed(why) => {
            let problem = format!("Who pays for it could not be read, so nothing can start. {why}");
            without(None, Some(problem))
        }
        Judged::By(judge) => {
            let lines = [&*judge.pays, &*judge.terms, SENT].into_iter();
            BotJudge {
                name: Some(judge.says.clone()),
                lines: lines
                    .filter(|line| !line.is_empty())
                    .map(str::to_owned)
                    .collect(),
                problem: judge.refusal.clone(),
            }
        }
    }
}

/// Whether a request of the mission `id` that is `wanted` is on its way.
fn is_asking(session: &Session, id: &str, wanted: impl Fn(&Ask) -> bool) -> bool {
    session.bot.is_asking(
        |call| matches!(call, Call::Mission(ask) if ask.mission() == Some(id) && wanted(ask)),
    )
}

/// Whether something can be asked of the mission itself now: one thing at a time.
fn may(session: &Session, id: &str) -> bool {
    let changes = |ask: &Ask| {
        !ask.only_reads() && !matches!(ask, Ask::Correct { .. } | Ask::EraseItem { .. })
    };
    listens(session) && !is_asking(session, id, changes)
}

/// Whether something can be asked now of one of its items.
fn may_item(session: &Session, id: &str, item: u64) -> bool {
    let changes = |ask: &Ask| matches!(ask, Ask::Correct { item: one, .. } | Ask::EraseItem { item: one, .. } if *one == item);
    listens(session) && !is_asking(session, id, changes)
}

/// Tells what the page of `mission` asks for a yes to.
fn asked(page: &Page, mission: &Mission, judge: &Judged, now: DateTime<Utc>) -> String {
    let mut hasher = DefaultHasher::new();
    let page_now = mission.asks_about_its_page().then(|| page.shown());
    let judge = mission.lacks_its_model().then_some(judge);
    let longer = mission.longer(now).map(|_| mission.ends_at);
    format!("{} {page_now:?} {judge:?} {longer:?}", mission.id).hash(&mut hasher);
    hasher.finish().to_string()
}

fn page_now(page: &Page, may: bool, listens: bool) -> BotPageNow {
    let (read, stands, failed) = match page.shown() {
        Shown::Unasked | Shown::Asked => (None, Some("Reading the page\u{2026}".into()), false),
        Shown::Read(read) => (Some(read), None, false),
        Shown::Failed(why) => {
            let why = format!("The page could not be read. {why}");
            (None, Some(why), true)
        }
    };
    BotPageNow {
        about: OTHER.into(),
        can_keep: may && read.is_some_and(ListRead::is_a_list),
        again: (read.is_some() || failed).then_some(listens),
        read: read.map(list_read),
        stands,
        failed,
        keep: KEEP.into(),
    }
}

fn model_now(judge: &Judged, may: bool, listens: bool) -> BotModelNow {
    let by = match judge {
        Judged::By(judge) => Some(judge),
        _ => None,
    };
    BotModelNow {
        about: by.map(|_| MODEL.into()),
        judge: who_judges(judge),
        button: by.map(|judge| format!("Have {} judge", judge.says)),
        can_press: may && by.is_some_and(|judge| judge.refusal.is_none()),
        retry: listens && matches!(judge, Judged::Failed(_)),
    }
}

fn part<T: Clone>(
    key: &str,
    label: String,
    none: &str,
    shelf: &Shelf<T>,
    listens: bool,
) -> BotMissionPart {
    let is_empty = shelf.failure.is_none() && shelf.rows.is_empty();
    let says = match () {
        _ if !is_empty => None,
        _ if shelf.is_unread() => Some("Loading\u{2026}"),
        _ => Some(none),
    };
    let own = |text: &str| text.to_owned();
    BotMissionPart {
        key: key.to_owned(),
        label,
        open: shelf.is_open,
        items: Vec::new(),
        entries: Vec::new(),
        says: says.map(own),
        failure: (shelf.failure.as_ref()).map(|why| format!("Could not read this. {why}")),
        more: shelf.has_more.then(|| listens && !shelf.goes_on()),
        cut: shelf.is_cut.then(|| own(TOO_MANY)),
    }
}

fn view(app: &App, id: &str) -> Option<BotMissionView> {
    let session = &app.session;
    let now = Utc::now();
    let when = |at| moment(app, at, now);
    let page = open_page(session, id)?;
    let state = session.bot.state.clone()?;
    let mission = state.mission(id)?;
    let listens = listens(session);
    let mut view = BotMissionView {
        id: id.to_owned(),
        title: mission.title.clone(),
        banners: banners(app, &state),
        stands: String::new(),
        wrong: false,
        near: None,
        pace: None,
        question: None,
        in_mind: None,
        terms: None,
        url: None,
        failure: None,
        paused: None,
        can_change: false,
        listens,
        may: false,
        asked: String::new(),
        page_now: None,
        model_now: None,
        longer: None,
        parts: Vec::new(),
    };
    let may = may(session, id);
    let judge = judged(session);
    let stands = mission.stands(state.paused, &when);
    view.stands = stands.says;
    view.wrong = stands.is_wrong;
    view.near = mission.near.clone();
    view.may = may;
    view.asked = asked(page, mission, &judge, now);
    if let Some(asked) = page.asked() {
        view.pace = Some(asked.pace(mission.counts.unwrap_or_default()));
        view.question = Some(asked.question.clone());
        view.in_mind = asked.in_mind();
        view.terms = Some(asked.terms(mission.has_ended(), &Local));
        view.url = Some(asked.url.clone());
    }
    let Some(counts) = mission.counts else {
        return Some(view);
    };
    view.failure = page
        .failure()
        .map(|why| format!("Could not read this. {why}"));
    if !mission.has_ended() {
        view.paused = Some(mission.state == Going::Paused);
        view.can_change = may && page.asked().is_some();
    }
    view.page_now = (mission.asks_about_its_page()).then(|| page_now(page, may, listens));
    view.model_now = (mission.lacks_its_model()).then(|| model_now(&judge, may, listens));
    view.longer = mission
        .longer(now)
        .map(|end| mission.ends_soon(end, &Local));
    let most = page.asked().and_then(|asked| asked.most.as_ref());
    let item = |item: &Item| BotMissionItem {
        id: item.id,
        title: item.title.clone(),
        about: item.about.clone(),
        why: item.why(most),
        seen: item.seen(&when),
        gone: item.left_at.is_some(),
        url: item.url.clone(),
        keeps: item.can_be_kept(),
        refuses: item.can_be_refused(),
        may: may_item(session, id, item.id),
    };
    for (standing, count, none, shelf) in page.parts(counts) {
        let label = format!("{} ({count})", standing.label());
        let mut part = part(standing.word(), label, none, shelf, listens);
        if shelf.is_open {
            part.items = shelf.rows.iter().map(item).collect();
        }
        view.parts.push(part);
    }
    let journal = page.journal();
    let mut last = part(JOURNAL, "Journal".into(), "Nothing yet.", journal, listens);
    if journal.is_open {
        let entry = |entry: &Entry| BotMissionEntry {
            id: entry.id,
            when: entry.at.map(when).unwrap_or_default(),
            says: entry.says.clone(),
        };
        last.entries = journal.rows.iter().map(entry).collect();
    }
    view.parts.push(last);
    Some(view)
}

/// Whether `asked` is what the page of the mission `id` asks now.
fn is_what_was_read(session: &Session, state: &State, id: &str, read: &str) -> bool {
    let page = open_page(session, id).zip(state.mission(id));
    page.is_some_and(|(page, mission)| asked(page, mission, &judged(session), Utc::now()) == read)
}

impl Core {
    /// Changes what is open of the mission `id`, then asks for what that lacks.
    fn change_mission(&self, id: &str, change: impl FnOnce(&mut Page)) {
        self.update(|app, _| {
            if let Some(page) = page_mut(&mut app.session, id) {
                change(page);
            }
            tend(&mut app.session);
        });
    }

    /// Asks `wanted` of the mission `id`, when something can be asked of it.
    fn ask_mission(&self, id: &str, wanted: Ask) {
        self.update(|app, _| {
            let session = &mut app.session;
            let is_free = match &wanted {
                Ask::Correct { item, .. } | Ask::EraseItem { item, .. } => {
                    may_item(session, id, *item)
                }
                _ => may(session, id),
            };
            if is_free {
                ask(session, Call::Mission(wanted));
                return;
            }
            // It was asked from a sheet that stayed open.
            session.show_toast(match listens(session) {
                true => "Nothing was done: another change is on its way. Try again in a moment.",
                false => "Not connected: nothing was done. Try again once the connection is back.",
            });
        });
    }
}

#[uniffi::export]
impl Core {
    /// The page of the mission `id` opens: before it is drawn, or it would seem to be gone.
    pub fn bot_mission_open(&self, id: String) {
        self.update(|app, _| {
            app.session.bot.judges.forget();
            open(&mut app.session, &id, true);
            tend(&mut app.session);
        });
    }

    /// Its page was left.
    pub fn bot_mission_close(&self, id: String) {
        let session = &mut self.hub.lock().session;
        let mut missions = session.bot.missions.iter_mut();
        if let Some(open) = missions.find(|open| open.page.id == id) {
            open.has_page = false;
        }
        let_go(session);
    }

    /// None once it is there no more, or was never opened: its page closes.
    pub fn bot_mission(&self, id: String) -> Option<BotMissionView> {
        self.read(|app| view(app, &id))
    }

    /// Its page is what the owner sees: what the Bot told of it alone is read.
    pub fn bot_mission_seen(&self, id: String) {
        let session = &mut self.hub.lock().session;
        mark(session, |notice| {
            notice.missions.len() == 1 && notice.missions[0] == id
        });
    }

    /// Opens or closes one of its parts, by its key.
    pub fn bot_mission_toggle(&self, id: String, part: String) {
        self.change_mission(&id, |page| match &*part {
            JOURNAL => page.toggle_journal(),
            standing => page.toggle(&Standing::of(standing)),
        });
    }

    /// Fifty more of a part.
    pub fn bot_mission_further(&self, id: String, part: String) {
        self.change_mission(&id, |page| match &*part {
            JOURNAL => page.go_further_in_the_journal(),
            standing => page.go_further(&Standing::of(standing)),
        });
    }

    /// What could not be read is read again.
    pub fn bot_mission_retry(&self, id: String) {
        self.change_mission(&id, Page::retry);
    }

    /// What its page shows now is read again.
    pub fn bot_mission_look_again(&self, id: String) {
        self.change_mission(&id, Page::look_again);
    }

    /// Who can judge is asked for again.
    pub fn bot_judges_again(&self) {
        self.update(|app, _| {
            app.session.bot.judges.forget();
            tend(&mut app.session);
        });
    }

    pub fn bot_mission_act(&self, id: String, act: BotMissionAct) {
        let set = |state| Ask::Set {
            id: id.clone(),
            state,
        };
        let wanted = match act {
            BotMissionAct::Pause => set(Going::Paused),
            BotMissionAct::Resume => set(Going::Active),
        };
        self.ask_mission(&id, wanted);
    }

    /// The owner's yes to what the page asked when they read it, which `read` tells (`BotMissionView::asked`).
    /// Another thing may be asked by now, and is not agreed to.
    pub fn bot_mission_yes(&self, id: String, yes: BotMissionYes, read: String) {
        self.update(|app, _| {
            let session = &mut app.session;
            let Some(state) = session.bot.state.clone() else {
                return;
            };
            if !may(session, &id) || !is_what_was_read(session, &state, &id, &read) {
                return;
            }
            let now = Utc::now();
            let wanted = match yes {
                BotMissionYes::Keep => {
                    let kept = page_mut(session, &id).and_then(|page| page.keep(now));
                    if kept.is_none() {
                        session.show_toast(READ_AGAIN);
                    }
                    kept
                }
                BotMissionYes::Judge => match judged(session) {
                    Judged::By(judge) => Some(Ask::with_model(&id, &judge.instance, &judge.model)),
                    _ => None,
                },
                BotMissionYes::Longer => {
                    let end = state.mission(&id).and_then(|mission| mission.longer(now));
                    end.map(|end| Ask::until(&id, end))
                }
            };
            if let Some(wanted) = wanted {
                ask(session, Call::Mission(wanted));
            }
            tend(session);
        });
    }

    /// Whether the item suits, as the owner says.
    pub fn bot_mission_correct(&self, id: String, item: u64, suits: bool) {
        let id = &id;
        self.ask_mission(
            id,
            Ask::Correct {
                id: id.clone(),
                item,
                suits,
            },
        );
    }

    /// What is said before `what` is done; none once the mission is there no more.
    pub fn bot_mission_final(
        &self,
        id: String,
        what: BotMissionFinal,
    ) -> Option<BotMissionQuestion> {
        self.read(|app| {
            let state = app.session.bot.state.as_ref()?;
            let mission = state.mission(&id)?;
            let what = what.told();
            Some(BotMissionQuestion {
                title: what.title(&mission.title),
                about: what.about(),
                button: what.button().into(),
            })
        })
    }

    /// The owner said yes to `what`.
    pub fn bot_mission_do(&self, id: String, what: BotMissionFinal) {
        self.ask_mission(&id, what.told().ask(&id));
    }
}
