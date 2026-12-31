//! Its page: who it is, what it asks the owner's yes for, what it said, what it follows; its first
//! meeting in place of all that; and its journal.

use std::hash::{DefaultHasher, Hash, Hasher};

use chrono::{DateTime, Local, NaiveDate, Utc};
use pluto_core::bot::asks::Ask;
use pluto_core::bot::draft::Draft;
use pluto_core::bot::face::{Colour, Mood};
use pluto_core::bot::mission::{self, NO_MISSION};
use pluto_core::bot::settings::{Change, Quiet};
use pluto_core::bot::settings_form::{AT_NIGHT, NEVER, NO_MODEL_YET, WHO};
use pluto_core::bot::{Call, Follow, Kind, Notice, Outcome, Standing, State};
use pluto_core::notifications::{Status, status};
use pluto_core::timeline::parse_time;

use super::mission::{BotMissionRow, rows};
use super::{ask, is_talk, is_there, listens, on_this_phone, says};
use crate::session::Session;
use crate::sheets::Labeled;
use crate::tasks::relative_label;
use crate::times::{chat_time, clock_time, relative_time};
use crate::{App, Core};

/// What its eyes say.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Enum)]
pub enum BotMood {
    Watch,
    Tell,
    Sleep,
    Think,
}

/// Its face, in the colours that the owner chose: `0xRRGGBB`.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotFace {
    pub ball: u32,
    pub eyes: u32,
    /// Its ball is dark: an edge tells it from a dark ground.
    pub dark: bool,
    pub mood: BotMood,
}

/// Its row in the drawer.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotRow {
    pub name: String,
    /// "Paused", "2 to answer", "3 new".
    pub badge: Option<String>,
    pub face: BotFace,
}

/// What to know before reading what is known.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotBanner {
    pub icon: String,
    pub text: String,
    pub warning: bool,
    /// The state can be asked for again.
    pub retry: bool,
}

/// A Bot that never did anything: who it is, and the hours when it is to leave the owner alone.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotMeeting {
    pub title: String,
    pub who: String,
    /// The hours to choose from, the first chosen; the last is never.
    pub hours: Vec<String>,
    pub at_night: String,
    pub note: String,
    pub can_start: bool,
}

/// What waits for the owner's yes.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotAsk {
    pub id: String,
    pub title: String,
    pub why: String,
    /// All that the act holds, each part (`label`) under its name (`value`).
    pub parts: Vec<Labeled>,
    /// The thread that it is about.
    pub thread: Option<String>,
    /// Why it can only be refused: this version cannot show all of it.
    pub unknown: Option<String>,
    pub can_yes: bool,
    /// It is a mission, whose yes is said in its form: the button of the yes opens it, filled
    /// (`bot_mission_form_open_proposed`).
    pub opens_form: bool,
    pub can_no: bool,
    /// Why it cannot be answered now, or that it is being done.
    pub stands: Option<String>,
}

/// What it said.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotNews {
    pub id: String,
    pub icon: String,
    /// "Page, example.org".
    pub source: String,
    pub when: String,
    pub bad: bool,
    pub unread: bool,
    pub title: String,
    pub text: Option<String>,
    pub thread: Option<String>,
    pub url: Option<String>,
    /// It wrote of it in the conversation.
    pub talk: bool,
    /// The mission that it tells of, while it is there.
    pub mission: Option<String>,
}

/// How a mark is coloured.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Enum)]
pub enum BotTone {
    Plain,
    News,
    Warning,
}

/// What it follows.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotFollow {
    pub id: String,
    pub icon: String,
    /// "Page, example.org".
    pub source: String,
    pub title: String,
    pub say: String,
    /// "No change · looked 5m ago · next in 10m".
    pub stands: String,
    pub tone: BotTone,
    pub ended: bool,
    /// It can be asked to look now; none where it never looks.
    pub look: Option<bool>,
    pub can_edit: bool,
    pub can_leave: bool,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotView {
    pub name: String,
    pub face: BotFace,
    /// "Follows 5 things".
    pub summary: String,
    pub banners: Vec<BotBanner>,
    /// The server said something of it: else there is `blank` alone.
    pub known: bool,
    /// Why nothing is known of it yet; or that nothing ever happened.
    pub blank: Option<Labeled>,
    pub meeting: Option<BotMeeting>,
    /// Something can be asked of it now.
    pub listens: bool,
    pub paused: bool,
    pub can_pause: bool,
    /// One can write to it: none on a server where nobody can.
    pub talk: Option<bool>,
    pub settings: bool,
    /// Tells what it asks from others: a press counts once this stood still for a moment.
    pub asked: String,
    pub asks: Vec<BotAsk>,
    /// The latest first.
    pub news: Vec<BotNews>,
    /// None on a server that has none to give.
    pub missions: Option<Vec<BotMissionRow>>,
    /// What a mission is, while there is none.
    pub no_mission: Option<String>,
    pub follows: Vec<BotFollow>,
    /// The title of what was just left, which can be followed again.
    pub left: Option<String>,
}

/// A line of its journal.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotLook {
    pub icon: String,
    pub tone: BotTone,
    pub title: String,
    pub hour: String,
    /// "Changed: version 2.1 is out".
    pub said: String,
    /// What a model was asked of it, and what that cost.
    pub read: Option<String>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotDay {
    pub name: String,
    pub looks: Vec<BotLook>,
}

fn hex([r, g, b]: [u8; 3]) -> u32 {
    u32::from_be_bytes([0, r, g, b])
}

impl BotFace {
    pub(super) fn of(colour: &Colour, mood: BotMood) -> Self {
        Self {
            ball: hex(colour.ball()),
            eyes: hex(colour.eyes()),
            dark: *colour == Colour::Black,
            mood,
        }
    }
}

pub(super) fn face(session: &Session) -> BotFace {
    let state = session.bot.state.clone().unwrap_or_default();
    let mut threads = session.state.threads.iter();
    let talk = threads.find(|thread| is_talk(session, thread));
    let mood = match session.bot.fresh {
        true => awake(&state, talk.map_or(Status::Ready, |thread| status(thread))),
        // Nothing says how it is.
        false => BotMood::Sleep,
    };
    BotFace::of(&state.colour(), mood)
}

fn awake(state: &State, talk: Status) -> BotMood {
    match state.mood(talk) {
        Mood::Sleep => BotMood::Sleep,
        Mood::Tell => BotMood::Tell,
        Mood::Think => BotMood::Think,
        Mood::Watch | Mood::Joy => BotMood::Watch,
    }
}

/// None on a server that has no Bot.
pub fn row(session: &Session) -> Option<BotRow> {
    is_there(session).then(|| BotRow {
        name: super::name(session),
        badge: session.bot.badge(),
        face: face(session),
    })
}

pub(super) fn kind_icon(kind: &Kind) -> &'static str {
    match kind {
        Kind::Thread => "square-terminal",
        Kind::Page => "globe",
        Kind::Price => "trending-down",
        Kind::Release => "package",
        Kind::Tests => "flask-conical",
        Kind::Reminder => "clock",
        Kind::Summary => "layers",
        Kind::Asks => "message-circle-question-mark",
        Kind::Idea => "lightbulb",
        Kind::Unknown(_) => "info",
    }
}

fn standing_tone(standing: &Standing) -> BotTone {
    match standing {
        Standing::Changed => BotTone::News,
        Standing::Unreachable => BotTone::Warning,
        _ => BotTone::Plain,
    }
}

fn outcome_mark(outcome: &Outcome) -> (&'static str, BotTone) {
    match outcome {
        Outcome::Changed => ("circle-dot", BotTone::News),
        Outcome::Unreachable | Outcome::Failed => ("triangle-alert", BotTone::Warning),
        Outcome::Same | Outcome::Silent => ("minus", BotTone::Plain),
        Outcome::Reminded => ("clock", BotTone::Plain),
        Outcome::Paused => ("pause", BotTone::Plain),
        Outcome::Resumed => ("play", BotTone::Plain),
        Outcome::Started => ("zap", BotTone::Plain),
        Outcome::Asked => ("message-circle-question-mark", BotTone::Plain),
        Outcome::Acted => ("check", BotTone::Plain),
        Outcome::Declined => ("x", BotTone::Plain),
        Outcome::Wrote => ("message-square", BotTone::Plain),
        Outcome::Unknown(_) => ("info", BotTone::Plain),
    }
}

/// The phone's way of writing an hour, or the one that the owner chose.
fn hour(app: &App, at: DateTime<Utc>) -> String {
    let format = app.session.prefs.get("timestampFormat");
    let format = format.as_str().unwrap_or("locale");
    clock_time(at.with_timezone(&Local), format, app.clock_24h)
}

/// A moment of a mission: "14:02", "Friday, 14:02".
pub(super) fn moment(app: &App, at: DateTime<Utc>, now: DateTime<Utc>) -> String {
    mission::moment(at, now, &Local, &hour(app, at))
}

/// The day of a list: "Today", "Yesterday", "Thu, Dec 24".
fn day_name(day: Option<NaiveDate>, today: NaiveDate) -> String {
    match day {
        None => "Some day".into(),
        Some(day) => match (today - day).num_days() {
            0 => "Today".into(),
            1 => "Yesterday".into(),
            _ => day.format("%a, %b %-d").to_string(),
        },
    }
}

pub(super) fn banners(app: &App, state: &State) -> Vec<BotBanner> {
    let session = &app.session;
    let within = state.within();
    let banner = |icon: &str, text| BotBanner {
        icon: icon.into(),
        text,
        warning: false,
        retry: false,
    };
    let mut banners = Vec::new();
    if !session.net.online() {
        let text = format!(
            "Not connected. This is what {within} last said; it can be asked again once the \
             connection is back."
        );
        banners.push(banner("info", text));
    } else if let Some(failure) = &session.bot.failure {
        banners.push(BotBanner {
            warning: true,
            retry: true,
            ..banner(
                "triangle-alert",
                format!("What follows may be old. {failure}"),
            )
        });
    }
    if state.paused {
        let text =
            format!("Paused: {within} looks at nothing and tells you nothing until you resume it.");
        banners.push(banner("pause", text));
    } else if let Some(waits) = &state.waits {
        banners.push(banner("clock", waits.said(&hour(app, waits.until))));
    }
    banners
}

/// What stands in place of a Bot of which nothing is known, or that has nothing to show.
fn blank(session: &Session) -> Option<Labeled> {
    let told = |title: &str, text: &str| {
        Some(Labeled {
            value: title.into(),
            label: text.into(),
        })
    };
    match &session.bot.state {
        None if !session.net.online() => {
            told("Not connected", "Its Bot shows again when it reconnects.")
        }
        None if !is_there(session) => told(
            "This server has no Bot",
            "It came with a later version of it.",
        ),
        None => match &session.bot.failure {
            Some(failure) => told("Could not read the Bot", failure),
            None => told("Loading\u{2026}", ""),
        },
        Some(state) if state.is_blank() => told(
            &format!("{} follows nothing yet", says(session)),
            "It can watch a thread, a page, a price, releases or tests, and remind you. When \
             something happens, it says so here, and on this phone if its alerts are on.",
        ),
        Some(_) => None,
    }
}

fn meeting(session: &Session) -> BotMeeting {
    let hours = Quiet::OFFERED
        .iter()
        .map(|(from, to)| format!("{from} to {to}"));
    let listens = listens(session);
    let asking = |call: &Call| matches!(call, Call::ChangeSettings(_));
    BotMeeting {
        title: "Meet your Bot".into(),
        who: WHO.into(),
        hours: hours.chain([NEVER.to_owned()]).collect(),
        at_night: AT_NIGHT.into(),
        note: match () {
            () if listens => NO_MODEL_YET,
            () if session.net.online() => {
                "Pluto does not hear it for now, and tries again by itself."
            }
            () => "Not connected: it can start once the connection is back.",
        }
        .into(),
        can_start: listens && !session.bot.is_asking(asking),
    }
}

fn is_answered(session: &Session, id: &str) -> bool {
    let answers = |call: &Call| matches!(call, Call::Answer { id: asked, .. } if asked == id);
    session.bot.is_asking(answers)
}

fn ask_view(session: &Session, state: &State, ask: &Ask) -> BotAsk {
    let doing = ask.doing || is_answered(session, &ask.id);
    let waits = !doing && listens(session);
    let stands = match () {
        () if doing => Some("Being done\u{2026}"),
        () if !waits => Some("It is not heard now."),
        () if state.paused => Some("It is paused: resume it to say yes."),
        () => None,
    };
    let parts = ask.parts.iter().map(|part| Labeled {
        value: on_this_phone(part.name),
        label: part.text.clone(),
    });
    BotAsk {
        id: ask.id.clone(),
        title: ask.title.clone(),
        why: ask.why.clone(),
        parts: parts.collect(),
        thread: ask.thread.clone(),
        unknown: (!ask.whole).then(|| {
            "This version of Pluto cannot show all of this. Update it to say yes.".to_owned()
        }),
        // A refusal is taken in a pause, and of what cannot be shown whole.
        can_yes: waits && !state.paused && ask.whole,
        opens_form: ask.proposal.is_some(),
        can_no: waits,
        stands: stands.map(str::to_owned),
    }
}

/// What tells the asks on the page from others, and from the same ones elsewhere: they move
/// together, so they wait together to be read. One that comes back after a failure is another to
/// read.
fn asked(session: &Session, state: &State) -> String {
    let mut hasher = DefaultHasher::new();
    let asks = state.asks();
    asks.hash(&mut hasher);
    for ask in asks {
        is_answered(session, &ask.id).hash(&mut hasher);
    }
    state.newest().hash(&mut hasher);
    hasher.finish().to_string()
}

fn news(app: &App, state: &State, notice: &Notice, now: DateTime<Utc>) -> BotNews {
    let format = app.session.prefs.get("timestampFormat");
    let format = format.as_str().unwrap_or("locale");
    let when = |at: DateTime<Utc>| chat_time(&at.to_rfc3339(), now, format, app.clock_24h);
    let text = Some(&notice.text).filter(|text| !text.is_empty() && **text != notice.title);
    BotNews {
        id: notice.id.clone(),
        icon: kind_icon(&notice.kind).into(),
        source: state.source(notice),
        when: notice.at.map(when).unwrap_or_default(),
        bad: notice.bad,
        unread: !notice.read,
        title: notice.title.clone(),
        text: text.cloned(),
        thread: notice.thread.clone(),
        url: notice.url.clone(),
        talk: notice.message.is_some(),
        mission: (state.mission_of(notice)).map(|mission| mission.id.clone()),
    }
}

/// Where a follow stands, and when it was and will be looked at.
fn stands(follow: &Follow, leaving: bool, paused: bool, now: DateTime<Utc>) -> String {
    let mut told = follow.standing.label().to_owned();
    let ago = follow.looked_at.as_deref().map(|at| relative_time(at, now));
    match ago.as_deref() {
        _ if leaving => told += " \u{b7} stopping\u{2026}",
        _ if follow.looking => told += " \u{b7} looking now",
        Some("now") => told += " \u{b7} looked just now",
        Some("") | None => {}
        Some(ago) => told += &format!(" \u{b7} looked {ago} ago"),
    }
    // Nothing is looked at while the Bot is paused, whatever was planned.
    let comes = !leaving && !follow.looking && !paused;
    let next = follow.next_at.as_deref().filter(|_| comes);
    let next = next.filter(|next| parse_time(next).is_some_and(|at| at > now));
    if next.is_some() {
        told += &format!(" \u{b7} next {}", relative_label(next, now));
    }
    told
}

fn follow_view(session: &Session, state: &State, follow: &Follow, now: DateTime<Utc>) -> BotFollow {
    let asking = |wanted: &dyn Fn(&Call) -> bool| session.bot.is_asking(wanted);
    let leaving = asking(&|call| matches!(call, Call::Unfollow { id } if *id == follow.id));
    let looks = asking(&|call| matches!(call, Call::Look { id } if *id == follow.id));
    let may = listens(session) && !leaving && !follow.id.is_empty();
    let local = now.with_timezone(&Local).naive_local();
    BotFollow {
        id: follow.id.clone(),
        icon: kind_icon(&follow.kind).into(),
        source: follow.source(),
        title: follow.title.clone(),
        say: follow.say.clone(),
        stands: stands(follow, leaving, state.paused, now),
        tone: standing_tone(&follow.standing),
        ended: follow.has_ended() || leaving,
        // The server hears of a thread by itself, and a reminder is no look.
        look: (!matches!(follow.kind, Kind::Thread | Kind::Reminder))
            .then_some(may && !state.paused && !follow.looking && !looks),
        can_edit: may && Draft::of(follow, local, &Local).is_some(),
        can_leave: may,
    }
}

fn view(app: &App) -> BotView {
    let session = &app.session;
    let now = Utc::now();
    let known = session.bot.state.is_some();
    let state = session.bot.state.clone().unwrap_or_default();
    let listens = listens(session);
    let pausing = |call: &Call| matches!(call, Call::SetPaused(_));
    let opening = |call: &Call| *call == Call::OpenConversation;
    // What still waits is told once: by the ask itself.
    let waits = |notice: &&Notice| {
        let ask = notice.ask.as_ref();
        ask.is_some_and(|id| state.asks().iter().any(|ask| ask.id == *id))
    };
    let notices = state.notices.iter().rev().filter(|notice| !waits(notice));
    let follows = state.follows.iter();
    BotView {
        name: state.name().to_owned(),
        face: match state.unmet && listens {
            // It wakes as the owner comes to meet it.
            true => BotFace::of(&state.colour(), BotMood::Tell),
            false => face(session),
        },
        summary: if known {
            state.summary()
        } else {
            String::new()
        },
        banners: if known {
            banners(app, &state)
        } else {
            Vec::new()
        },
        known,
        blank: blank(session),
        meeting: state.unmet.then(|| meeting(session)),
        listens,
        paused: state.paused,
        can_pause: listens && !session.bot.is_asking(pausing),
        talk: state
            .talks
            .then(|| listens && !session.bot.is_asking(opening)),
        settings: state.settings.is_some(),
        asked: asked(session, &state),
        asks: (state.asks().iter())
            .map(|ask| ask_view(session, &state, ask))
            .collect(),
        news: notices
            .map(|notice| news(app, &state, notice, now))
            .collect(),
        missions: rows(app, &state, now),
        no_mission: (state.missions.as_ref())
            .filter(|missions| missions.is_empty() && listens)
            .map(|_| NO_MISSION.into()),
        follows: follows
            .map(|follow| follow_view(session, &state, follow, now))
            .collect(),
        left: session.bot.left.as_ref().map(|follow| follow.title.clone()),
    }
}

fn journal(app: &App) -> Vec<BotDay> {
    let state = app.session.bot.state.clone().unwrap_or_default();
    let today = Local::now().date_naive();
    let mut days: Vec<(Option<NaiveDate>, BotDay)> = Vec::new();
    for entry in &state.journal {
        let day = entry.at.map(|at| at.with_timezone(&Local).date_naive());
        let (icon, tone) = outcome_mark(&entry.outcome);
        let word = entry.outcome.label();
        let look = BotLook {
            icon: icon.into(),
            tone,
            title: entry.title.clone(),
            hour: entry.at.map(|at| hour(app, at)).unwrap_or_default(),
            said: match entry.detail.as_str() {
                "" => word.to_owned(),
                detail => format!("{word}: {detail}"),
            },
            read: entry.read_said(),
        };
        match days.last_mut().filter(|(last, _)| *last == day) {
            Some((_, last)) => last.looks.push(look),
            None => {
                let name = day_name(day, today);
                days.push((
                    day,
                    BotDay {
                        name,
                        looks: vec![look],
                    },
                ));
            }
        }
    }
    days.into_iter().map(|(_, day)| day).collect()
}

#[uniffi::export]
impl Core {
    pub fn bot_view(&self) -> BotView {
        self.read(view)
    }

    /// What it looked at, the latest first.
    pub fn bot_journal(&self) -> Vec<BotDay> {
        self.read(journal)
    }

    /// The owner met it: it starts with the hours at the place `night` of those offered, on the wall
    /// of the time zone `zone`.
    pub fn bot_start(&self, night: u32, zone: String) {
        self.update(|app, _| {
            // Never is sent too: it says that the owner was there.
            let hours = Quiet::OFFERED.get(night as usize);
            let quiet = Some(hours.map(|hours| Quiet::new(*hours, &zone)));
            let change = Change {
                quiet,
                ..Change::default()
            };
            ask(&mut app.session, Call::ChangeSettings(change));
        });
    }
}
