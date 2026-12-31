//! The Bot (docs/bot.md, ADR-0126): what the server says it follows, what it said and what it
//! looked at, and what a client asks of it. `draft` is the form that has it follow something,
//! `settings_form` that of its settings, `face` its name and its eyes, `teller` chooses what the desktop is told, `wakes` is the model that reads for it, `asks` what
//! waits for the owner's yes, `notebook` what it noted, and `mission` a question that it follows a list for
//! (`docs/bot-missions.md`), with `mission_page`, `mission_draft` and `mission_form`.
//!
//! The server sends the whole state again at each change. What it says comes from pages that anyone
//! may write: a title is drawn on one line, a character that would not show is named, and only a
//! web address is kept to be opened. A kind, a state or an outcome that this version does not know
//! is kept as it came, and what the Bot follows is put back as the server had written it.

pub mod asks;
pub mod draft;
pub mod face;
pub mod mission;
pub mod mission_draft;
pub mod mission_form;
pub mod mission_page;
pub mod notebook;
pub mod settings;
pub mod settings_form;
pub mod teller;
pub mod wakes;
pub mod wrote;

use std::collections::HashSet;

use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use url::Url;

use crate::forge::{filled, one_line, words};
use crate::timeline::parse_time;
use crate::undrawn::named;
use asks::Ask;
use mission::Mission;
use notebook::Notebook;
use settings::{Change, Settings, Waits};
use wakes::{Reading, Woken};
use wrote::Wrote;

/// The capability of a server that has a Bot.
pub const CAPABILITY: &str = "bot";
/// The stream of the whole state.
pub const SUBSCRIBE: &str = "bot.subscribe";

/// What is said of an answer that cannot be read.
pub const UNREADABLE: &str = "The server's answer is in a form that Pluto cannot read.";
/// Of a request that was on its way when the connection dropped.
pub const LOST: &str =
    "The connection dropped before the server answered, which may have done it all the same.";
/// Of the state that comes no more.
pub const ENDED: &str = "The server stopped telling what its Bot does.";

/// How much of what the Bot said is drawn, in characters. It writes a line or two.
const LONGEST: usize = 4000;

words! {
    /// What the Bot follows, and what a notice is about.
    Kind {
        Thread = "thread",
        Page = "page",
        Price = "price",
        Release = "release",
        Tests = "tests",
        Reminder = "reminder",
        Summary = "summary",
        Asks = "asks",
        Idea = "idea",
    }
}
words! {
    /// Where one thing it follows stands.
    Standing {
        New = "new",
        Same = "same",
        Changed = "changed",
        Unreachable = "unreachable",
        Waiting = "waiting",
        Ended = "ended",
    }
}
words! {
    /// What came of a look, of a Pause, or of what its agent wanted done.
    Outcome {
        Same = "same",
        Changed = "changed",
        Unreachable = "unreachable",
        Reminded = "reminded",
        Paused = "paused",
        Resumed = "resumed",
        Started = "started",
        Asked = "asked",
        Acted = "acted",
        Declined = "declined",
        Failed = "failed",
        Wrote = "wrote",
        Silent = "silent",
    }
}

/// The word of a later server, or what stands for one that is missing.
fn unknown(word: &str) -> &str {
    if word.is_empty() { "Unknown" } else { word }
}

impl Kind {
    /// What it can be asked to follow, in the order of the form.
    pub const FOLLOWED: [Self; 6] = [
        Self::Thread,
        Self::Page,
        Self::Price,
        Self::Release,
        Self::Tests,
        Self::Reminder,
    ];

    pub fn label(&self) -> &str {
        match self {
            Self::Thread => "Thread",
            Self::Page => "Page",
            Self::Price => "Price",
            Self::Release => "Releases",
            Self::Tests => "Tests",
            Self::Reminder => "Reminder",
            Self::Summary => "Summary",
            Self::Asks => "Asks you",
            Self::Idea => "Its own idea",
            Self::Unknown(word) => unknown(word),
        }
    }

    /// What the form says of it.
    pub fn about(&self) -> &'static str {
        match self {
            Self::Thread => "The Bot tells you when the thread ends, fails or waits for you.",
            Self::Page => {
                "The Bot looks at a page from time to time, and tells you when what you chose happens."
            }
            Self::Price => {
                "The Bot looks at a price from time to time, and tells you when it changes, or only \
                 once it is under the one you give."
            }
            Self::Release => {
                "The Bot tells you when a new version of something is out: a repository on GitHub, or \
                 any feed (Atom or RSS)."
            }
            Self::Tests => {
                "The Bot tells you when the tests of a repository on GitHub start failing, and when \
                 they pass again."
            }
            Self::Reminder => {
                "The Bot reminds you at the hour you choose, on this computer's clock."
            }
            Self::Summary | Self::Asks | Self::Idea | Self::Unknown(_) => "",
        }
    }
}

impl Standing {
    pub fn label(&self) -> &str {
        match self {
            Self::New => "New",
            Self::Same => "No change",
            Self::Changed => "Changed",
            Self::Unreachable => "Could not look",
            Self::Waiting => "Waiting",
            Self::Ended => "Ended",
            Self::Unknown(word) => unknown(word),
        }
    }
}

impl Outcome {
    pub fn label(&self) -> &str {
        match self {
            Self::Same => "No change",
            Self::Changed => "Changed",
            Self::Unreachable => "Could not look",
            Self::Reminded => "Reminded",
            Self::Paused => "Paused",
            Self::Resumed => "Resumed",
            Self::Started => "Started",
            Self::Asked => "Asked",
            Self::Acted => "Done",
            Self::Declined => "Refused",
            Self::Failed => "Failed",
            Self::Wrote => "Wrote to you",
            Self::Silent => "Said nothing",
            Self::Unknown(word) => unknown(word),
        }
    }
}

/// `BotState`: all that the server says of the Bot.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    pub paused: bool,
    /// `None` for a server whose Bot has none.
    pub settings: Option<Settings>,
    /// It never did anything and nobody set anything of it: the owner is yet to meet it.
    pub unmet: bool,
    /// What the quiet hours keep, when they keep something.
    pub waits: Option<Waits>,
    /// What a model read in the last 24 hours, when one did.
    pub woken: Option<Woken>,
    /// What waits for the owner's yes, the oldest first; `None` for a server whose Bot does nothing
    /// by itself, and so has no notebook either.
    pub asks: Option<Vec<Ask>>,
    /// One can write to it (`Call::OpenConversation`).
    pub talks: bool,
    /// What it wrote there when nobody asked, the oldest first.
    pub wrote: Vec<Wrote>,
    /// The first made first; `None` for a server that knows of none.
    pub missions: Option<Vec<Mission>>,
    pub follows: Vec<Follow>,
    /// The newest last.
    pub notices: Vec<Notice>,
    /// The newest first.
    pub journal: Vec<Entry>,
}

/// One thing that the Bot follows.
#[derive(Clone, Debug, PartialEq)]
pub struct Follow {
    /// Empty when the server left it out: nothing can be asked of it then.
    pub id: String,
    pub title: String,
    pub kind: Kind,
    pub standing: Standing,
    /// Where it stands, in one line of the server's.
    pub say: String,
    pub looked_at: Option<String>,
    pub next_at: Option<String>,
    /// The server is looking at it now.
    pub looking: bool,
    /// The title and what is watched as the server wrote them, whatever this version shows or knows
    /// of them: they are put back so.
    written_title: Option<String>,
    pub watch: Value,
}

/// What the Bot said.
#[derive(Clone, Debug, PartialEq)]
pub struct Notice {
    pub id: String,
    /// Its place among all: the higher, the later. 0 when the server left it out.
    pub seq: u64,
    /// On any client, by itself or with all those up to a number.
    pub read: bool,
    pub at: Option<DateTime<Utc>>,
    pub kind: Kind,
    pub follow: Option<String>,
    /// What it asks for, while that waits.
    pub ask: Option<String>,
    pub title: String,
    pub text: String,
    pub bad: bool,
    pub thread: Option<String>,
    /// A web address and nothing else.
    pub url: Option<String>,
    /// What the Bot wrote of it in the conversation, by the message's id.
    pub message: Option<String>,
    /// The missions that a summary tells of, by their ids.
    pub missions: Vec<String>,
}

impl Notice {
    /// What it is about, as the server's alerts name it (`phone_alerts::FromBot::about`).
    pub fn about(&self) -> String {
        match (&self.ask, &self.follow) {
            (Some(ask), _) => format!("ask:{ask}"),
            (None, Some(follow)) => format!("follow:{follow}"),
            (None, None) => format!("notice:{}", self.id),
        }
    }

    /// Whether it tells of the mission `id` alone.
    pub fn is_of_mission(&self, id: &str) -> bool {
        matches!(&self.missions[..], [one] if one == id)
    }
}

/// A line of the journal.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub at: Option<DateTime<Utc>>,
    pub title: String,
    pub outcome: Outcome,
    pub detail: String,
    /// What a model was asked of it, when one was to be.
    pub read: Option<Reading>,
}

impl State {
    /// `None` for what is no state at all. In one, what cannot be read is left out or stands empty,
    /// and the rest shows.
    pub fn read(value: &Value) -> Option<Self> {
        value.as_object()?;
        let mut follows = objects(&value["follows"], Follow::read);
        let mut known = HashSet::new();
        follows.retain(|follow| follow.id.is_empty() || known.insert(follow.id.clone()));
        let asks = value["asks"].as_array().map(|asks| {
            let mut known = HashSet::new();
            let asks = asks.iter().filter_map(|ask| Ask::read(ask, &follows));
            asks.filter(|ask| known.insert(ask.id.clone())).collect()
        });
        let read_through = value["readThrough"].as_u64().unwrap_or_default();
        let mut notices = objects(&value["notices"], Notice::read);
        for notice in &mut notices {
            notice.read |= notice.seq <= read_through;
        }
        let mut known = HashSet::new();
        notices.retain(|notice| known.insert(notice.id.clone()));
        notices.sort_by_key(|notice| notice.seq);
        let mut journal = objects(&value["journal"], Entry::read);
        journal.sort_by_key(|entry| std::cmp::Reverse(entry.at));
        Some(Self {
            paused: value["paused"] == true,
            settings: Settings::read(&value["settings"]),
            unmet: value["unmet"] == true,
            waits: Waits::read(&value["waits"]),
            woken: Woken::read(&value["woken"]),
            asks,
            talks: value["talks"] == true,
            wrote: value["wrote"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Wrote::read)
                .collect(),
            missions: Mission::list(&value["missions"]),
            follows,
            notices,
            journal,
        })
    }

    /// It follows and asks nothing, has no mission, and has nothing to show of what it once did.
    pub fn is_blank(&self) -> bool {
        self.asks().is_empty()
            && self.missions().is_empty()
            && self.follows.is_empty()
            && self.notices.is_empty()
            && self.journal.is_empty()
    }

    /// What waits for the owner's yes, or is being done after it.
    pub fn asks(&self) -> &[Ask] {
        self.asks.as_deref().unwrap_or_default()
    }

    pub fn missions(&self) -> &[Mission] {
        self.missions.as_deref().unwrap_or_default()
    }

    pub fn mission(&self, id: &str) -> Option<&Mission> {
        self.missions().iter().find(|mission| mission.id == id)
    }

    /// The mission that `notice` tells of, when it is of one alone that is still there.
    pub fn mission_of(&self, notice: &Notice) -> Option<&Mission> {
        match &notice.missions[..] {
            [id] => self.mission(id),
            _ => None,
        }
    }

    /// The number of the last notice; 0 before the first one.
    pub fn newest(&self) -> u64 {
        self.notices.last().map_or(0, |notice| notice.seq)
    }

    /// How many notices nobody has read.
    pub fn unread(&self) -> usize {
        self.notices.iter().filter(|notice| !notice.read).count()
    }

    /// How many things it follows. What has ended is still listed, and followed no more.
    pub fn followed(&self) -> usize {
        self.follows.iter().filter(|one| !one.has_ended()).count()
    }

    /// "Follows 5 things, 2 missions", "2 missions", "Follows nothing yet".
    pub fn summary(&self) -> String {
        let missions = self.missions().iter().filter(|one| !one.has_ended());
        let missions = match missions.count() {
            0 => return self.follows_said(),
            1 => "1 mission".to_owned(),
            count => format!("{count} missions"),
        };
        match self.followed() {
            0 => missions,
            _ => format!("{}, {missions}", self.follows_said()),
        }
    }

    fn follows_said(&self) -> String {
        match self.followed() {
            0 if self.follows.is_empty() => "Follows nothing yet".into(),
            0 => "Follows nothing now".into(),
            1 => "Follows 1 thing".into(),
            count => format!("Follows {count} things"),
        }
    }

    /// What says "Paused", "Set up", "2 to answer" or "3 new" beside the Bot's name, when there is anything to say.
    pub fn badge(&self) -> Option<String> {
        if self.paused {
            return Some("Paused".into());
        }
        if self.unmet {
            return Some("Set up".into());
        }
        let waits = self.asks().iter().filter(|ask| !ask.doing).count();
        if waits > 0 {
            return Some(format!("{waits} to answer"));
        }
        let unread = self.unread();
        (unread > 0).then(|| format!("{unread} new"))
    }

    /// Where the message `id` of the conversation comes from, when the Bot wrote it by itself.
    pub fn wrote(&self, id: &str) -> Option<&Wrote> {
        self.wrote.iter().find(|wrote| wrote.id == id)
    }

    pub fn follow(&self, id: &str) -> Option<&Follow> {
        let mut follows = self.follows.iter();
        follows.find(|follow| !id.is_empty() && follow.id == id)
    }

    /// What follows the thread `id` now.
    pub fn follow_of_thread(&self, id: &str) -> Option<&Follow> {
        let mut follows = self.follows.iter();
        follows.find(|follow| follow.thread() == Some(id) && !follow.has_ended())
    }

    /// Where `notice` comes from: "Page, example.org".
    pub fn source(&self, notice: &Notice) -> String {
        match notice.missions.len() {
            0 => {}
            1 => return "Mission".into(),
            _ => return "Missions".into(),
        }
        let follow = notice.follow.as_deref().and_then(|id| self.follow(id));
        let place = follow.and_then(Follow::place);
        let place = place.or_else(|| host(notice.url.as_deref()?));
        with_place(&notice.kind, place)
    }
}

/// What `read` makes of the objects of a list.
fn objects<T>(list: &Value, read: impl Fn(usize, &Value) -> T) -> Vec<T> {
    let list = list.as_array().into_iter().flatten();
    let objects = list.filter(|one| one.is_object()).enumerate();
    objects.map(|(place, one)| read(place, one)).collect()
}

fn with_place(kind: &Kind, place: Option<String>) -> String {
    match place {
        Some(place) => format!("{}, {place}", kind.label()),
        None => kind.label().to_owned(),
    }
}

fn host(address: &str) -> Option<String> {
    Some(one_line(Url::parse(address).ok()?.host_str()?))
}

/// The title of `value`, or else the word of its kind.
fn title(value: &Value, kind: &Kind) -> String {
    let title = filled(&value["title"]).map(|title| one_line(&title));
    title.unwrap_or_else(|| kind.label().to_owned())
}

impl Follow {
    fn read(_: usize, value: &Value) -> Self {
        let watch = value["watch"].clone();
        let kind = Kind::of(watch["type"].as_str().unwrap_or_default());
        Self {
            id: filled(&value["id"]).unwrap_or_default(),
            title: title(value, &kind),
            standing: Standing::of(value["state"].as_str().unwrap_or_default()),
            say: one_line(value["say"].as_str().unwrap_or_default()),
            looked_at: filled(&value["lookedAt"]),
            next_at: filled(&value["nextAt"]),
            looking: value["looking"] == true,
            written_title: value["title"].as_str().map(str::to_owned),
            kind,
            watch,
        }
    }

    pub fn has_ended(&self) -> bool {
        self.standing == Standing::Ended
    }

    /// The thread that is followed, when it is one.
    pub fn thread(&self) -> Option<&str> {
        let is_thread = self.kind == Kind::Thread;
        self.watch["threadId"].as_str().filter(|_| is_thread)
    }

    /// Where it looks: a page's host, a repository and its branch.
    fn place(&self) -> Option<String> {
        if self.kind != Kind::Tests {
            return host(self.watch["url"].as_str()?);
        }
        let repository = one_line(&filled(&self.watch["repository"])?);
        Some(match filled(&self.watch["branch"]) {
            Some(branch) => format!("{repository}, {}", one_line(&branch)),
            None => repository,
        })
    }

    /// "Tests, owner/name, main".
    pub fn source(&self) -> String {
        with_place(&self.kind, self.place())
    }

    /// Puts it back as it was, once it is followed no more.
    pub fn again(&self) -> Call {
        Call::Follow {
            id: Some(self.id.clone()),
            title: self.written_title.clone(),
            watch: self.watch.clone(),
        }
    }
}

impl Notice {
    fn read(place: usize, value: &Value) -> Self {
        let kind = Kind::of(value["kind"].as_str().unwrap_or_default());
        let url = filled(&value["url"]).and_then(|url| Url::parse(&url).ok());
        let url = url.filter(|url| matches!(url.scheme(), "http" | "https"));
        Self {
            id: filled(&value["id"]).unwrap_or_else(|| format!("without an id, {place}")),
            seq: value["seq"].as_u64().unwrap_or_default(),
            read: value["read"] == true,
            at: value["at"].as_str().and_then(parse_time),
            follow: filled(&value["followId"]),
            ask: filled(&value["askId"]),
            title: title(value, &kind),
            text: shown(value["text"].as_str().unwrap_or_default()),
            bad: value["bad"] == true,
            thread: filled(&value["threadId"]),
            url: url.map(String::from),
            message: filled(&value["messageId"]),
            missions: {
                let missions = value["missions"].as_array().into_iter().flatten();
                missions.filter_map(filled).collect()
            },
            kind,
        }
    }
}

/// A text of several lines, cut where nobody reads any more.
fn shown(text: &str) -> String {
    let text = text.trim();
    match text.char_indices().nth(LONGEST) {
        Some((end, _)) => named(&text[..end]) + "\u{2026}",
        None => named(text),
    }
}

impl Entry {
    fn read(_: usize, value: &Value) -> Self {
        let outcome = Outcome::of(value["outcome"].as_str().unwrap_or_default());
        let title = filled(&value["title"]).map(|title| one_line(&title));
        Self {
            at: value["at"].as_str().and_then(parse_time),
            title: title.unwrap_or_else(|| "The Bot".into()),
            outcome,
            detail: one_line(value["detail"].as_str().unwrap_or_default()),
            read: Reading::read(&value["read"]),
        }
    }

    /// What is said of the model: it read something for the Bot, or was its agent, woken alone.
    pub fn read_said(&self) -> Option<String> {
        let read = self.read.as_ref()?;
        match self.outcome {
            // Its line says why already.
            Outcome::Failed => read.was_called().then(|| read.cost_said()),
            Outcome::Wrote | Outcome::Silent => Some(read.cost_said()),
            _ => Some(read.said()),
        }
    }
}

/// What a client asks of the Bot. Each is answered once; a refusal is said as the server wrote it.
#[derive(Clone, Debug, PartialEq)]
pub enum Call {
    Follow {
        /// That of what was just followed no more, to put it back.
        id: Option<String>,
        title: Option<String>,
        watch: Value,
    },
    /// Changes what is not `None`. An empty title gives back its own.
    Edit {
        id: String,
        title: Option<String>,
        watch: Option<Value>,
    },
    Unfollow {
        id: String,
    },
    /// Looks now, whatever its time.
    Look {
        id: String,
    },
    SetPaused(bool),
    /// Every notice up to this number was read.
    MarkRead(u64),
    /// The notice of this id was read, alone.
    MarkOneRead(String),
    ChangeSettings(Change),
    /// The owner's answer to what the Bot asks.
    Answer {
        id: String,
        yes: bool,
    },
    /// Reads the notebook.
    Notebook,
    /// Replaces the notebook that `version` names (`Notebook::corrected`).
    WriteNotebook {
        text: String,
        version: String,
    },
    /// The owner wants fewer ideas like the one of this message.
    Fewer {
        id: String,
    },
    /// The thread where the owner and the Bot talk, made when there is none (`thread_to_open`).
    OpenConversation,
    /// Of a mission.
    Mission(mission::Ask),
}

/// Why `call` was not done, as the title of what is said of it, `named` being what it is about,
/// after a colon; `None` for what is not worth a word. `lost`: the connection dropped before the
/// answer.
pub fn failed(call: &Call, state: &State, named: &str, lost: bool) -> Option<String> {
    let (says, within) = (state.says(), state.within());
    Some(match call {
        Call::Follow { .. } => format!("Could not follow{named}"),
        Call::Edit { .. } | Call::ChangeSettings(_) => "Could not save the change".into(),
        Call::Unfollow { .. } => format!("Could not stop following{named}"),
        Call::Look { .. } => format!("Could not look now{named}"),
        Call::SetPaused(true) => format!("Could not pause {within}"),
        Call::SetPaused(false) => format!("Could not resume {within}"),
        // The next connection marks them again.
        Call::MarkRead(_) | Call::MarkOneRead(_) => return None,
        Call::Answer { yes: true, .. } if lost => "It may not have been done".into(),
        Call::Answer { yes: true, .. } => format!("{says} could not do it"),
        Call::Answer { yes: false, .. } => "Could not refuse it".into(),
        // Its dialog was closed.
        Call::Notebook => return None,
        Call::WriteNotebook { .. } => format!("Could not save {within}'s notebook"),
        Call::OpenConversation => format!("Could not open the conversation with {within}"),
        Call::Fewer { .. } => format!("Could not tell {within}"),
        Call::Mission(ask) => ask.failed()?.into(),
    })
}

/// The thread that the answer to [`Call::OpenConversation`] names.
pub fn thread_to_open(answer: &Value) -> Option<String> {
    filled(&answer["threadId"])
}

impl Call {
    pub fn method(&self) -> &'static str {
        match self {
            Self::Follow { .. } => "bot.follow",
            Self::Edit { .. } => "bot.edit",
            Self::Unfollow { .. } => "bot.unfollow",
            Self::Look { .. } => "bot.look",
            Self::SetPaused(_) => "bot.setPaused",
            Self::MarkRead(_) | Self::MarkOneRead(_) => "bot.markRead",
            Self::ChangeSettings(_) => "bot.changeSettings",
            Self::Answer { .. } => "bot.answer",
            Self::Notebook => "bot.notebook",
            Self::WriteNotebook { .. } => "bot.writeNotebook",
            Self::OpenConversation => "bot.openConversation",
            Self::Fewer { .. } => "bot.fewer",
            Self::Mission(ask) => ask.method(),
        }
    }

    pub fn payload(&self) -> Value {
        let mut payload = json!({});
        let mut add = |name: &str, value: Option<Value>| {
            if let Some(value) = value {
                payload[name] = value;
            }
        };
        let text = |text: &Option<String>| text.as_deref().map(Value::from);
        match self {
            Self::Follow { id, title, watch } => {
                add("id", text(id));
                add("title", text(title));
                add("watch", Some(watch.clone()));
            }
            Self::Edit { id, title, watch } => {
                add("id", Some(json!(id)));
                add("title", text(title));
                add("watch", watch.clone());
            }
            Self::Unfollow { id }
            | Self::Look { id }
            | Self::MarkOneRead(id)
            | Self::Fewer { id } => {
                add("id", Some(json!(id)));
            }
            Self::SetPaused(paused) => add("paused", Some(json!(paused))),
            Self::MarkRead(seq) => add("seq", Some(json!(seq))),
            Self::ChangeSettings(change) => payload = change.written(),
            Self::Answer { id, yes } => {
                add("id", Some(json!(id)));
                add("yes", Some(json!(yes)));
            }
            Self::Notebook | Self::OpenConversation => {}
            Self::WriteNotebook { text, version } => payload = Notebook::written(text, version),
            Self::Mission(ask) => payload = ask.payload(),
        }
        payload
    }

    /// The thread to follow, when it asks for one.
    pub fn thread(&self) -> Option<&str> {
        match self {
            Self::Follow { watch, .. } if watch["type"] == "thread" => watch["threadId"].as_str(),
            _ => None,
        }
    }

    /// Follows the thread `id`, under its own title.
    pub fn follow_thread(id: &str) -> Self {
        Self::Follow {
            id: None,
            title: None,
            watch: json!({"type": "thread", "threadId": id}),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One follow of each kind and state, as the contract writes them.
    fn told() -> Value {
        json!({
            "paused": false,
            "readThrough": 2,
            "follows": [
                {"id": "f1", "title": "Tests of uwui", "createdAt": "2026-12-20T08:00:00.000Z",
                    "state": "changed", "say": "Failing on Windows",
                    "lookedAt": "2026-12-26T10:00:00.000Z", "changedAt": "2026-12-26T10:00:00.000Z",
                    "nextAt": "2026-12-26T10:15:00.000Z",
                    "watch": {"type": "tests", "repository": "owner/uwui", "branch": "main",
                        "everyMinutes": 15}},
                {"id": "f2", "title": "Ticket office", "createdAt": "2026-12-20T08:00:00.000Z",
                    "state": "unreachable", "say": "Could not look: the page asks to sign in",
                    "looking": true,
                    "watch": {"type": "page", "url": "https://tickets.example.org/a?b=c",
                        "when": {"type": "shows", "text": "Open"}, "everyMinutes": 60}},
                {"id": "f3", "title": "Glass", "createdAt": "2026-12-20T08:00:00.000Z",
                    "state": "waiting", "say": "At work",
                    "watch": {"type": "thread", "threadId": "t6"}},
                {"id": "f4", "title": "Call", "createdAt": "2026-12-20T08:00:00.000Z",
                    "state": "ended", "say": "Said on Friday",
                    "watch": {"type": "reminder", "text": "Call", "at": "2026-12-25T13:00:00.000Z",
                        "timeZone": "Europe/Paris", "repeat": "none"}},
            ],
            "notices": [
                {"id": "n1", "seq": 1, "at": "2026-12-25T13:00:00.000Z", "kind": "reminder",
                    "followId": "f4", "title": "Call", "text": "Call the garage", "bad": false},
                {"id": "n2", "seq": 2, "at": "2026-12-26T09:00:00.000Z", "kind": "thread",
                    "title": "Glass", "text": "It ended.", "bad": false, "threadId": "t6"},
                {"id": "n3", "seq": 3, "at": "2026-12-26T10:00:00.000Z", "kind": "tests",
                    "followId": "f1", "title": "Tests of uwui", "text": "Failing on Windows",
                    "bad": true, "url": "https://github.com/owner/uwui/actions/runs/1"},
                {"id": "n4", "seq": 4, "at": "2026-12-26T10:01:00.000Z", "kind": "release",
                    "title": "T3 Code", "text": "0.1.18 is out", "bad": false,
                    "url": "https://github.com/x/y/releases"},
            ],
            "journal": [
                {"at": "2026-12-26T09:00:00.000Z", "followId": "f2", "title": "Ticket office",
                    "outcome": "unreachable", "detail": "It asks to sign in"},
                {"at": "2026-12-26T10:00:00.000Z", "followId": "f1", "title": "Tests of uwui",
                    "outcome": "changed", "detail": "Failing on Windows"},
            ],
        })
    }

    /// An earlier server says nothing of missions, and nothing of them shows.
    #[test]
    fn missions_come_with_the_state() {
        let mut told = told();
        let state = State::read(&told).expect("a state");
        assert_eq!(state.missions, None);
        assert!(!state.summary().contains("mission"));
        let counts = json!({"suits": 1});
        told["missions"] = json!([
            {"id": "m1", "title": "Flat", "state": "active", "version": 1, "counts": counts},
            {"id": "m2", "title": "Bike", "state": "ended", "version": 1, "counts": counts}]);
        told["notices"] = json!([
            {"id": "a", "seq": 1, "title": "Flat", "kind": "page", "missions": ["m1"]},
            {"id": "b", "seq": 2, "title": "Two", "kind": "page", "missions": ["m1", "m2", 3]},
            {"id": "c", "seq": 3, "title": "Gone", "kind": "page", "missions": ["m9"]}]);
        let state = State::read(&told).expect("a state");
        assert_eq!(state.summary(), "Follows 3 things, 1 mission");
        told["follows"] = json!([]);
        let alone = State::read(&told).expect("a state");
        assert_eq!(alone.summary(), "1 mission");
        let of = |place: usize| state.mission_of(&state.notices[place]);
        assert_eq!(of(0).map(|mission| &*mission.id), Some("m1"));
        assert_eq!((of(1), of(2)), (None, None));
        let sources: Vec<_> = state.notices.iter().map(|one| state.source(one)).collect();
        assert_eq!(sources, ["Mission", "Missions", "Mission"]);
        let alone = State::read(&json!({"missions": told["missions"]})).expect("a state");
        assert!(!alone.is_blank());
        assert!(
            State::read(&json!({"missions": []}))
                .expect("a state")
                .is_blank()
        );
    }

    #[test]
    fn the_state_is_read_as_the_contract_writes_it() {
        let state = State::read(&told()).expect("a state");
        let kinds: Vec<_> = state.follows.iter().map(|one| one.kind.word()).collect();
        assert_eq!(kinds, ["tests", "page", "thread", "reminder"]);
        let standings: Vec<_> = state
            .follows
            .iter()
            .map(|one| one.standing.label())
            .collect();
        assert_eq!(standings, ["Changed", "Could not look", "Waiting", "Ended"]);
        let sources: Vec<_> = state.follows.iter().map(Follow::source).collect();
        let expected = [
            "Tests, owner/uwui, main",
            "Page, tickets.example.org",
            "Thread",
            "Reminder",
        ];
        assert_eq!(sources, expected);
        assert!(state.follows[1].looking && !state.follows[0].looking);
        assert_eq!(state.summary(), "Follows 3 things", "one has ended");
        assert_eq!((state.unread(), state.newest()), (2, 4));
        assert_eq!(state.badge().as_deref(), Some("2 new"));
        let from: Vec<_> = state.notices.iter().map(|one| state.source(one)).collect();
        let expected = [
            "Reminder",
            "Thread",
            "Tests, owner/uwui, main",
            "Releases, github.com",
        ];
        assert_eq!(from, expected);
        assert_eq!(state.follow_of_thread("t6").map(|one| &*one.id), Some("f3"));
        assert_eq!(state.follow_of_thread("f3"), None);
        // The journal is read from its last look.
        let outcomes = state.journal.iter().map(|one| one.outcome.label());
        assert_eq!(outcomes.collect::<Vec<_>>(), ["Changed", "Could not look"]);
    }

    #[test]
    fn a_paused_bot_says_so_whatever_is_new() {
        let mut told = told();
        told["paused"] = json!(true);
        let state = State::read(&told).expect("a state");
        assert_eq!(state.badge().as_deref(), Some("Paused"));
        assert_eq!(state.unread(), 2);
        told["paused"] = json!(false);
        told["readThrough"] = json!(4);
        assert_eq!(State::read(&told).expect("a state").badge(), None);
    }

    #[test]
    fn how_much_it_follows_is_said_in_words() {
        for (count, said) in [
            (0, "Follows nothing yet"),
            (1, "Follows 1 thing"),
            (2, "Follows 2 things"),
        ] {
            let follows: Vec<_> = (0..count).map(|id| json!({"id": id.to_string()})).collect();
            let state = State::read(&json!({ "follows": follows })).expect("a state");
            assert_eq!(state.summary(), said);
        }
        let ended = json!({"follows": [{"id": "f", "state": "ended"}]});
        let state = State::read(&ended).expect("a state");
        assert_eq!(state.summary(), "Follows nothing now");
        assert!(State::read(&json!({})).expect("a state").is_blank());
    }

    /// What a later server may send is shown by its own word, and put back as it came.
    #[test]
    fn an_unknown_kind_or_state_is_kept_as_it_came() {
        let watch = json!({"type": "weather", "city": "Lyon", "deep": [1, {"a": null}]});
        let state = State::read(&json!({
            "follows": [{"id": "f", "title": "Rain", "watch": watch, "state": "dozing",
                "say": "Dry", "mood": "calm"}],
            "notices": [{"id": "n", "seq": 1, "at": "2026-12-26T10:00:00Z", "kind": "weather",
                "title": "Rain", "text": "It rains"}],
            "journal": [{"at": "2026-12-26T10:00:00Z", "title": "Rain", "outcome": "guessed"}],
        }));
        let state = state.expect("a state");
        let follow = &state.follows[0];
        assert_eq!(follow.kind.label(), "weather");
        assert_eq!(follow.standing.label(), "dozing");
        assert_eq!(state.notices[0].kind.label(), "weather");
        assert_eq!(state.journal[0].outcome.label(), "guessed");
        let again = follow.again();
        assert_eq!(again.method(), "bot.follow");
        let payload = json!({"id": "f", "title": "Rain", "watch": watch});
        assert_eq!(again.payload(), payload);
    }

    /// What a page's title holds goes back as the server had written it.
    #[test]
    fn undo_sends_the_title_as_the_server_wrote_it() {
        let watch = json!({"type": "page", "url": "https://private.example/",
            "when": {"type": "shows", "text": " In\u{ad} stock "}, "everyMinutes": 60});
        for title in [
            "Donau\u{ad}dampf\u{ad}schiff",
            " Two\nlines\t",
            "\u{202e}abc",
            "",
        ] {
            let follow = json!({"id": "f1", "title": title, "state": "same", "say": "",
                "watch": watch});
            let state = State::read(&json!({"follows": [follow]})).expect("a state");
            assert_ne!(state.follows[0].title, title, "it is shown on one line");
            let again = state.follows[0].again().payload();
            assert_eq!(again, json!({"id": "f1", "title": title, "watch": watch}));
        }
        // Without one, the word that stands for it is this client's.
        let state = State::read(&json!({"follows": [{"id": "f1", "watch": watch}]}));
        let again = state.expect("a state").follows[0].again().payload();
        assert_eq!(again, json!({"id": "f1", "watch": watch}));
    }

    /// Whatever comes, nothing breaks and what can be read shows.
    #[test]
    fn a_malformed_state_shows_what_can_be_read() {
        for value in [json!(null), json!("x"), json!(3), json!([1])] {
            assert_eq!(State::read(&value), None, "{value}");
        }
        for list in [
            json!(null),
            json!("x"),
            json!({"a": 1}),
            json!([1, "x", null]),
        ] {
            let value = json!({"follows": list, "notices": list, "journal": list,
                "paused": "yes", "readThrough": -1});
            assert_eq!(State::read(&value), Some(State::default()), "{list}");
        }
        let wrong = json!({"id": 7, "title": ["x"], "watch": "x", "state": {}, "say": 1,
            "seq": "x", "at": "soon", "kind": null, "text": 5, "url": 3, "outcome": false});
        let state = State::read(
            &json!({"follows": [wrong, wrong], "notices": [wrong, wrong],
            "journal": [wrong], "readThrough": 0.5}),
        );
        let state = state.expect("a state");
        assert_eq!(state.follows.len(), 2);
        assert_eq!(state.follows[0].title, "Unknown");
        assert_eq!(state.follow(""), None, "nothing is asked of what has no id");
        assert_eq!(state.notices.len(), 2);
        assert_eq!(
            state.unread(),
            0,
            "without a number, nothing says that it is new"
        );
        assert_eq!(state.journal[0].title, "The Bot");
        // The same twice would take one another's place on the screen.
        let state = State::read(&json!({"follows": [{"id": "f"}, {"id": "f"}],
            "notices": [{"id": "n", "seq": 1}, {"id": "n", "seq": 2}]}));
        let state = state.expect("a state");
        assert_eq!((state.follows.len(), state.notices.len()), (1, 1));
    }

    /// A page chooses its title: it opens nothing but the web, and hides nothing.
    #[test]
    fn what_a_page_wrote_is_shown_and_not_obeyed() {
        let read = |title: &str, url: &str| {
            let notice = json!({"id": "n", "seq": 1, "kind": "page", "title": title,
                "text": format!("a\u{202e}b\n{title}"), "url": url});
            let state = State::read(&json!({ "notices": [notice] })).expect("a state");
            state.notices.into_iter().next().expect("the notice")
        };
        for (url, kept) in [
            ("https://a.example/x", Some("https://a.example/x")),
            ("http://a.example", Some("http://a.example/")),
            ("file:///etc/passwd", None),
            ("javascript:alert(1)", None),
            ("mailto:a@b.example", None),
            ("a.example", None),
            ("", None),
        ] {
            assert_eq!(read("x", url).url.as_deref(), kept, "{url}");
        }
        let notice = read(&"a\nb \u{200f}".repeat(100_000), "");
        assert!(!notice.title.contains(['\n', '\u{200f}']) && notice.title.len() < 6000);
        assert!(!notice.text.contains('\u{202e}') && notice.text.starts_with("a"));
        assert!(notice.text.contains('\n') && notice.text.chars().count() < 40_000);
        // Arabic and Hebrew stay as they are written.
        let title = "مرحبا بالعالم שלום";
        assert_eq!(read(title, "").title, title);
    }

    #[test]
    fn each_request_is_the_contracts() {
        let watch = json!({"type": "thread", "threadId": "t"});
        let (id, title) = ("f".to_owned(), "T".to_owned());
        for (call, method, payload) in [
            (
                Call::follow_thread("t"),
                "bot.follow",
                json!({ "watch": watch }),
            ),
            (
                Call::Edit {
                    id: id.clone(),
                    title: Some(title),
                    watch: None,
                },
                "bot.edit",
                json!({"id": "f", "title": "T"}),
            ),
            (
                Call::Edit {
                    id: id.clone(),
                    title: None,
                    watch: Some(watch.clone()),
                },
                "bot.edit",
                json!({"id": "f", "watch": watch}),
            ),
            (
                Call::Unfollow { id: id.clone() },
                "bot.unfollow",
                json!({"id": "f"}),
            ),
            (Call::Look { id }, "bot.look", json!({"id": "f"})),
            (
                Call::SetPaused(true),
                "bot.setPaused",
                json!({"paused": true}),
            ),
            (Call::MarkRead(9), "bot.markRead", json!({"seq": 9})),
            (
                Call::MarkOneRead("n".into()),
                "bot.markRead",
                json!({"id": "n"}),
            ),
        ] {
            assert_eq!((call.method(), call.payload()), (method, payload));
        }
        assert_eq!(Call::follow_thread("t").thread(), Some("t"));
    }
}
