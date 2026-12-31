//! A mission of the Bot's: a question about a public list, whose items a model judges. Its line in the
//! state, what was asked of it, its items and its journal, each with the words that a client shows.
//! `mission_page` holds what an open one shows, and `mission_draft` is the form that makes or changes it.
//!
//! What an item says, a verdict's reason and most of the journal come from a page that anyone may
//! write: they are drawn as texts, on one line each, and only a web address is kept to be opened.
//!
//! A client says a moment by its own clock: `When` is how.

use chrono::{DateTime, Datelike, Months, TimeZone, Utc};
use serde_json::{Value, json};
use url::Url;

use super::draft::duration;
use super::wakes::{Reader, Wakes};
use super::{objects, unknown};
use crate::forge::{filled, one_line, words};
use crate::timeline::parse_time;

/// How a client says a moment, by its clock and its language: "14:02", "Friday, 14:02".
pub type When<'a> = &'a dyn Fn(DateTime<Utc>) -> String;

/// The day of `at` in `zone`, and then `hour`, as the client writes it: "14:02", "Friday, 14:02".
pub fn moment<Z: TimeZone>(at: DateTime<Utc>, now: DateTime<Utc>, zone: &Z, hour: &str) -> String {
    let day_of = |time: DateTime<Utc>| zone.from_utc_datetime(&time.naive_utc()).date_naive();
    let (day, today) = (day_of(at), day_of(now));
    let day = match (day - today).num_days() {
        0 => return hour.to_owned(),
        -1 => "yesterday".into(),
        1 => "tomorrow".into(),
        -6..=6 => day.format("%A").to_string(),
        _ if day.year() == today.year() => day.format("%-d %B").to_string(),
        _ => day.format("%-d %B %Y").to_string(),
    };
    format!("{day}, {hour}")
}

/// "30 March 2027", in `zone`.
fn day_said<Z: TimeZone>(at: DateTime<Utc>, zone: &Z) -> String {
    let at = zone.from_utc_datetime(&at.naive_utc());
    at.date_naive().format("%-d %B %Y").to_string()
}

/// What stands in the place of missions where there are none.
pub const NO_MISSION: &str = "None yet. Give the Bot the address of a list, flats or used things for one, and what you \
                              look for: it tells you what suits.";

/// How many words of an item a verdict shows.
const QUOTES: usize = 3;
/// How many days before its end a mission offers to go on.
const NEAR_ITS_END: i64 = 3;
/// How long what a page showed can be said yes to, in minutes: a list changes, or moves.
const OLD_AFTER: i64 = 10;
/// How much longer that is.
const MORE_MONTHS: u32 = 3;

words! {
    State {
        Active = "active",
        Paused = "paused",
        Ended = "ended",
        Unreadable = "unreadable",
    }
}
words! {
    /// What stops a mission, or a part of what it does.
    Stops {
        File = "file",
        Paused = "paused",
        Full = "full",
        Model = "model",
        Other = "other",
        Unread = "unread",
        Silent = "silent",
        Readings = "readings",
        Pages = "pages",
    }
}
words! {
    /// What has become of an item.
    Standing {
        Suits = "suits",
        Check = "check",
        Unjudged = "unjudged",
        Waiting = "waiting",
        Others = "others",
    }
}

impl Standing {
    /// In the order in which they matter to the person.
    pub const ALL: [Self; 5] = [
        Self::Suits,
        Self::Check,
        Self::Unjudged,
        Self::Waiting,
        Self::Others,
    ];

    pub fn label(&self) -> &str {
        match self {
            Self::Suits => "Suits",
            Self::Check => "To check",
            Self::Unjudged => "Could not be judged",
            Self::Waiting => "Not judged yet",
            Self::Others => "Others",
            Self::Unknown(word) => unknown(word),
        }
    }
}

/// `BotAmount`: a sum, and its currency by its sign or its code.
#[derive(Clone, Debug, PartialEq)]
pub struct Amount {
    pub amount: f64,
    pub currency: String,
}

/// The sign that the currency `name` is written with on a page, which others share: that of an item may be
/// "$" where US dollars were chosen (`SIGNS` in the server's `amounts.ts`).
fn sign(name: &str) -> &str {
    match name {
        "US$" | "CA$" | "A$" | "HK$" | "NZD" | "SGD" | "MXN" => "$",
        "JPY" | "CNY" => "¥",
        "SEK" | "NOK" | "DKK" => "kr",
        _ => name,
    }
}

impl Amount {
    /// Whether the server compared the two: one of them may have only the sign that several share.
    fn compares_with(&self, other: &Self) -> bool {
        let (one, other) = (&*self.currency, &*other.currency);
        // Dollars of a country that is not said are any but Mexico's, whose "$" are pesos (`DOLLARS` there).
        let are_dollars = |one, other| one == "dollars" && sign(other) == "$" && other != "MXN";
        one == other
            || one == sign(other)
            || other == sign(one)
            || are_dollars(one, other)
            || are_dollars(other, one)
    }

    pub(super) fn read(value: &Value) -> Option<Self> {
        let amount = value["amount"].as_f64().filter(|sum| sum.is_finite())?;
        let currency = one_line(&filled(&value["currency"])?);
        Some(Self { amount, currency })
    }

    pub(super) fn written(&self) -> Value {
        // A whole number goes as one.
        let whole = self.amount.fract() == 0.0 && self.amount.abs() < 1e15;
        let amount = match whole {
            true => json!(self.amount as i64),
            false => json!(self.amount),
        };
        json!({"amount": amount, "currency": self.currency})
    }

    /// "1 250 €", "599.90 €": the thousands apart, by a space that breaks no line.
    pub fn said(&self) -> String {
        let cents = if self.amount.fract() == 0.0 { 0 } else { 2 };
        let figures = format!("{:.cents$}", self.amount);
        let whole = figures.split('.').next().unwrap_or_default().len();
        let mut said = String::new();
        for (place, figure) in figures.chars().enumerate() {
            let left = whole.saturating_sub(place);
            if place > 0 && left > 0 && left.is_multiple_of(3) && !said.ends_with('-') {
                said.push('\u{a0}');
            }
            said.push(figure);
        }
        format!("{said}\u{a0}{}", self.currency)
    }
}

/// What stops a mission, with the server's own words where there are some.
#[derive(Clone, Debug, PartialEq)]
pub struct Halt {
    pub kind: Stops,
    pub why: Option<String>,
    pub until: Option<DateTime<Utc>>,
}

/// How many items stand where.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Counts {
    pub suits: u64,
    pub check: u64,
    pub unjudged: u64,
    pub waiting: u64,
    pub others: u64,
}

impl Counts {
    pub fn of(&self, standing: &Standing) -> u64 {
        match standing {
            Standing::Suits => self.suits,
            Standing::Check => self.check,
            Standing::Unjudged => self.unjudged,
            Standing::Waiting => self.waiting,
            Standing::Others => self.others,
            Standing::Unknown(_) => 0,
        }
    }

    pub fn all(&self) -> u64 {
        let all = [
            self.suits,
            self.check,
            self.unjudged,
            self.waiting,
            self.others,
        ];
        all.into_iter().fold(0, u64::saturating_add)
    }
}

/// `BotMission`: the line of a mission in the state.
#[derive(Clone, Debug, PartialEq)]
pub struct Mission {
    pub id: String,
    pub title: String,
    pub state: State,
    /// Another one each time that something of it changed: what is shown of it is then asked for again.
    pub version: u64,
    pub halt: Option<Halt>,
    /// What nears its limit on the disk.
    pub near: Option<String>,
    /// It looks or has something judged now.
    pub works: bool,
    /// `None` when its file cannot be read: nothing can be asked of it then, but to erase it.
    pub counts: Option<Counts>,
    pub looked_at: Option<DateTime<Utc>>,
    pub next_at: Option<DateTime<Utc>>,
    pub ends_at: Option<DateTime<Utc>>,
}

/// What a line of state says, and whether something is wrong or waits for the person.
#[derive(Clone, Debug, PartialEq)]
pub struct Stands {
    pub says: String,
    pub is_wrong: bool,
}

fn time(value: &Value) -> Option<DateTime<Utc>> {
    value.as_str().and_then(parse_time)
}

fn line(value: &Value) -> Option<String> {
    filled(value)
        .map(|text| one_line(&text))
        .filter(|text| !text.is_empty())
}

/// `text` as a sentence: the server's reasons come with or without their full stop.
fn sentence(text: &str) -> String {
    let mut chars = text.chars();
    let first = chars.next().map(|first| first.to_uppercase().to_string());
    let text = first.unwrap_or_default() + chars.as_str();
    match text.ends_with(['.', '!', '?', '\u{2026}']) || text.is_empty() {
        true => text,
        false => text + ".",
    }
}

fn things(count: u64, one: &str) -> String {
    format!("{count} {one}{}", if count == 1 { "" } else { "s" })
}

impl Halt {
    fn read(value: &Value) -> Option<Self> {
        Some(Self {
            kind: Stops::of(&filled(&value["kind"])?),
            why: line(&value["why"]),
            until: time(&value["until"]),
        })
    }

    /// Whether something waits for the person, or is wrong: the rest goes on by itself.
    fn is_wrong(&self) -> bool {
        !matches!(self.kind, Stops::Readings | Stops::Pages)
    }

    fn says(&self, waiting: u64, when: When) -> String {
        let why = self.why.as_deref().map(sentence).unwrap_or_default();
        let until = |words: &str| match self.until {
            Some(until) => format!("{words} {}.", when(until)),
            None => String::new(),
        };
        let wait = match waiting {
            1 => "1 item waits".to_owned(),
            _ => format!("{waiting} items wait"),
        };
        let said = match self.kind {
            Stops::File | Stops::Full => why,
            Stops::Paused => format!("Paused by itself. {why}"),
            Stops::Model => {
                "Nothing judges what it finds: the Bot no longer has the model that you agreed to."
                    .into()
            }
            Stops::Other => "Its page no longer shows its list. Is it still the right one?".into(),
            Stops::Unread => format!("Its list could not be read. {why} {}", until("Next try:")),
            Stops::Silent => format!("Its model does not answer. {}", until("Asked again:")),
            Stops::Readings => {
                format!(
                    "{wait}: the readings of the day are used. {}",
                    until("The next one:")
                )
            }
            Stops::Pages => format!("{wait} for a page to be read. {}", until("The next one:")),
            Stops::Unknown(ref word) => format!("{} {why}", sentence(unknown(word))),
        };
        said.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

impl Mission {
    fn read(value: &Value) -> Option<Self> {
        let counts = &value["counts"];
        let count = |name: &str| counts[name].as_u64().unwrap_or_default();
        Some(Self {
            id: filled(&value["id"])?,
            title: line(&value["title"]).unwrap_or_else(|| "A mission".into()),
            state: State::of(value["state"].as_str().unwrap_or_default()),
            version: value["version"].as_u64().unwrap_or_default(),
            halt: Halt::read(&value["halt"]),
            near: line(&value["near"]),
            works: value["working"] == true,
            counts: counts.is_object().then(|| Counts {
                suits: count("suits"),
                check: count("check"),
                unjudged: count("unjudged"),
                waiting: count("waiting"),
                others: count("others"),
            }),
            looked_at: time(&value["lookedAt"]),
            next_at: time(&value["nextAt"]),
            ends_at: time(&value["endsAt"]),
        })
    }

    /// `None` for a server that has none to give. Each is there once.
    pub(super) fn list(value: &Value) -> Option<Vec<Self>> {
        value.as_array()?;
        let mut known = std::collections::HashSet::new();
        let missions = objects(value, |_, one| Self::read(one))
            .into_iter()
            .flatten();
        Some(
            missions
                .filter(|one| known.insert(one.id.clone()))
                .collect(),
        )
    }

    /// Whether something of it can be read and asked, but to erase it.
    pub fn can_be_read(&self) -> bool {
        self.counts.is_some()
    }

    pub fn is_active(&self) -> bool {
        self.state == State::Active
    }

    pub fn has_ended(&self) -> bool {
        self.state == State::Ended
    }

    /// Whether the person is asked if the page is still the list.
    pub fn asks_about_its_page(&self) -> bool {
        self.stopped_by(&Stops::Other)
    }

    /// Whether another model than the Bot's is the one that may judge for it.
    pub fn lacks_its_model(&self) -> bool {
        self.stopped_by(&Stops::Model)
    }

    fn stopped_by(&self, kind: &Stops) -> bool {
        self.halt.as_ref().is_some_and(|halt| halt.kind == *kind)
    }

    /// Its line of state; `is_paused` with the whole Bot, which says so itself.
    pub fn stands(&self, is_paused: bool, when: When) -> Stands {
        let calm = |says: String| Stands {
            says,
            is_wrong: false,
        };
        if let Some(halt) = &self.halt {
            if self.has_ended() && halt.kind == Stops::Paused {
                // Its file was damaged once it had ended: it pauses nothing.
                let why = halt.why.as_deref().map(sentence).unwrap_or_default();
                return Stands {
                    says: format!("Ended. {why}").trim_end().to_owned(),
                    is_wrong: true,
                };
            }
            let waiting = self.counts.unwrap_or_default().waiting;
            return Stands {
                says: halt.says(waiting, when),
                is_wrong: halt.is_wrong(),
            };
        }
        match &self.state {
            State::Active => {}
            State::Paused => return calm("Paused".into()),
            State::Ended => return calm("Ended".into()),
            State::Unreadable => {
                return Stands {
                    says: "Its file cannot be read.".into(),
                    is_wrong: true,
                };
            }
            State::Unknown(word) => return calm(unknown(word).to_owned()),
        }
        if self.works {
            return calm("At work now".into());
        }
        let looked = match self.looked_at {
            Some(at) => format!("Last look {}", when(at)),
            None => "No look yet".into(),
        };
        let next = self.next_at.filter(|_| !is_paused);
        calm(match next {
            Some(at) => format!("{looked}, next {}", when(at)),
            None => looked,
        })
    }

    /// "2 suit, 3 to check", what the person has to look at; `None` when there is nothing.
    pub fn found(&self) -> Option<String> {
        let counts = self.counts?;
        let suits = match counts.suits {
            0 => None,
            1 => Some("1 suits".to_owned()),
            count => Some(format!("{count} suit")),
        };
        let check = counts.check.saturating_add(counts.unjudged);
        let check = (check > 0).then(|| format!("{check} to check"));
        let said: Vec<String> = [suits, check].into_iter().flatten().collect();
        (!said.is_empty()).then(|| said.join(", "))
    }

    /// The end that is three months later, once its own comes near.
    pub fn longer(&self, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
        let ends = self.ends_at.filter(|_| self.state != State::Ended)?;
        let is_near = ends - now < chrono::Duration::days(NEAR_ITS_END);
        ends.max(now)
            .checked_add_months(Months::new(MORE_MONTHS))
            .filter(|_| is_near)
    }

    /// What is said when it may go on until `end`: "This mission ends on 30 March 2027. It can go on until 30 June 2027."
    pub fn ends_soon<Z: TimeZone>(&self, end: DateTime<Utc>, zone: &Z) -> String {
        let ends = self
            .ends_at
            .map(|at| day_said(at, zone))
            .unwrap_or_default();
        format!(
            "This mission ends on {ends}. It can go on until {}.",
            day_said(end, zone)
        )
    }
}

/// `BotMissionAsked`: what was asked of a mission.
#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    /// Another one after each change of the question, the amount or the sentences.
    pub version: u64,
    pub url: String,
    pub question: String,
    pub most: Option<Amount>,
    pub keep_in_mind: Vec<String>,
    pub every_minutes: u64,
    /// The most readings by its model in 24 hours, and how many there were.
    pub readings: u64,
    pub read: u64,
    pub instance: String,
    pub model: String,
    pub ends_at: DateTime<Utc>,
}

impl Asked {
    /// `None` for what is no answer: a form filled from half of one would change the mission.
    pub(super) fn read(value: &Value) -> Option<Self> {
        let sentences = value["keepInMind"].as_array()?.iter();
        Some(Self {
            version: value["version"].as_u64()?,
            url: filled(&value["url"]).filter(|url| web(url).is_some())?,
            question: filled(&value["question"])?,
            most: match &value["most"] {
                Value::Null => None,
                most => Some(Amount::read(most)?),
            },
            keep_in_mind: sentences.map(filled).collect::<Option<_>>()?,
            every_minutes: value["everyMinutes"].as_u64()?,
            readings: value["readings"].as_u64()?,
            read: value["read"].as_u64().unwrap_or_default(),
            instance: filled(&value["model"]["instanceId"])?,
            model: filled(&value["model"]["model"])?,
            ends_at: time(&value["endsAt"])?,
        })
    }

    /// "Every hour, 24 read, 3 readings of 20 in 24 hours".
    pub fn pace(&self, counts: Counts) -> String {
        let every = match duration(self.every_minutes) {
            every if every.starts_with("1 ") => every[2..].to_owned(),
            every => every,
        };
        let read = things(counts.all(), "item");
        let readings = match self.readings {
            1 => "reading",
            _ => "readings",
        };
        format!(
            "Every {every}, {read} read, {} of {} {readings} in 24 hours",
            self.read, self.readings
        )
    }

    /// "To keep in mind: a lift · no ground floor"; `None` when there is nothing.
    pub fn in_mind(&self) -> Option<String> {
        let sentences = self.keep_in_mind.join(" \u{b7} ");
        (!sentences.is_empty()).then(|| format!("To keep in mind: {sentences}"))
    }

    /// "900 € at most · Ends on 30 March 2027 · Judged by haiku".
    pub fn terms<Z: TimeZone>(&self, has_ended: bool, zone: &Z) -> String {
        let verb = if has_ended { "Was to end" } else { "Ends" };
        let most = match &self.most {
            Some(most) => format!("{} at most \u{b7} ", most.said()),
            None => String::new(),
        };
        let ends = day_said(self.ends_at, zone);
        format!("{most}{verb} on {ends} \u{b7} Judged by {}", self.model)
    }
}

/// Where a verdict found the words that it rests on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Card,
    Page,
}

/// The last thing that was judged of an item.
#[derive(Clone, Debug, PartialEq)]
pub struct Verdict {
    /// `None` when the server compared the amount by itself.
    pub model: Option<String>,
    pub amount: Option<Amount>,
    pub why: Option<String>,
    /// The item's own words.
    pub rests: Vec<(Part, String)>,
}

impl Verdict {
    fn read(value: &Value) -> Option<Self> {
        value.as_object()?;
        let rests = value["rests"].as_array().into_iter().flatten();
        let rests = rests.filter_map(|one| {
            let part = match one["part"] == "page" {
                true => Part::Page,
                false => Part::Card,
            };
            Some((part, line(&one["words"])?))
        });
        Some(Self {
            model: line(&value["model"]),
            amount: Amount::read(&value["amount"]),
            why: line(&value["why"]),
            rests: rests.collect(),
        })
    }
}

/// `BotMissionItem`: one thing that the list showed.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub id: u64,
    pub standing: Standing,
    /// Of its own page: a web address and nothing else.
    pub url: Option<String>,
    /// What the list says of it: its first line, then the others.
    pub title: String,
    pub about: String,
    pub first_at: Option<DateTime<Utc>>,
    /// When it was found to be no longer there.
    pub left_at: Option<DateTime<Utc>>,
    /// Another one has the same words at another address.
    pub looks_like_another: bool,
    /// It waits for its page to be opened.
    pub waits_for_page: bool,
    pub verdict: Option<Verdict>,
    /// Whether it suits, as the person said.
    pub corrected: Option<bool>,
}

/// What stands between two lines of an item in the server's text.
const BREAK: &str = " | ";

/// A web address that may be opened.
fn web(text: &str) -> Option<Url> {
    let url = Url::parse(text).ok()?;
    matches!(url.scheme(), "http" | "https").then_some(url)
}

/// The first line of an item's text, and the others on one.
fn parts(text: &str) -> (String, String) {
    let mut lines = text
        .split(BREAK)
        .map(one_line)
        .filter(|line| !line.is_empty());
    let title = lines
        .next()
        .unwrap_or_else(|| "An item without words".into());
    let about: Vec<String> = lines.collect();
    (title, one_line(&about.join(" \u{b7} ")))
}

impl Item {
    fn read(value: &Value) -> Option<Self> {
        let (title, mut about) = parts(value["text"].as_str().unwrap_or_default());
        if value["isCut"] == true && !about.is_empty() {
            about.push('\u{2026}');
        }
        Some(Self {
            id: value["id"].as_u64()?,
            standing: Standing::of(value["standing"].as_str().unwrap_or_default()),
            url: filled(&value["url"])
                .and_then(|url| web(&url))
                .map(Into::into),
            title,
            about,
            first_at: time(&value["firstAt"]),
            left_at: time(&value["leftAt"]),
            looks_like_another: value["looksLike"].is_u64(),
            waits_for_page: value["waitsForPage"] == true,
            verdict: Verdict::read(&value["verdict"]),
            corrected: value["corrected"].as_bool(),
        })
    }

    /// Why it stands where it does: "780 € of 900 €. It has two rooms. \u{201c}780 € with charges\u{201d}".
    pub fn why(&self, most: Option<&Amount>) -> Option<String> {
        match self.corrected {
            Some(true) => return Some("You said that it suits.".into()),
            Some(false) => return Some("You said that it does not suit.".into()),
            None => {}
        }
        if self.standing == Standing::Waiting {
            let waits = "It waits for its own page to be read.";
            return self.waits_for_page.then(|| waits.into());
        }
        let verdict = self.verdict.as_ref()?;
        let mut said = Vec::new();
        if let Some(amount) = &verdict.amount {
            said.push(match most.filter(|most| most.compares_with(amount)) {
                Some(most) => format!("{} of {}.", amount.said(), most.said()),
                None => format!("{}.", amount.said()),
            });
        }
        said.extend(verdict.why.as_deref().map(sentence));
        let quotes = verdict.rests.iter().take(QUOTES);
        let quotes: Vec<String> = quotes
            .map(|(_, words)| format!("\u{201c}{words}\u{201d}"))
            .collect();
        if !quotes.is_empty() {
            said.push(quotes.join(", "));
        }
        (!said.is_empty()).then(|| said.join(" "))
    }

    /// "First seen 11:02. No longer there since Friday, 09:00."
    pub fn seen(&self, when: When) -> String {
        let first = self.first_at.map(|at| format!("First seen {}.", when(at)));
        let left = self
            .left_at
            .map(|at| format!("No longer there since {}.", when(at)));
        let twin = self
            .looks_like_another
            .then(|| "Another one has the same words.".into());
        let said: Vec<String> = [first, left, twin].into_iter().flatten().collect();
        said.join(" ")
    }

    /// Whether the person can say that it suits.
    pub fn can_be_kept(&self) -> bool {
        self.standing != Standing::Suits && self.corrected != Some(true)
    }

    /// Whether the person can say that it does not suit.
    pub fn can_be_refused(&self) -> bool {
        self.standing != Standing::Others && self.corrected != Some(false)
    }
}

words! {
    /// What a line of a mission's journal tells.
    Happened {
        Missed = "missed",
        Unanswered = "unanswered",
        Gone = "gone",
        Looked = "looked",
        Judged = "judged",
        Told = "told",
        Corrected = "corrected",
        Paused = "paused",
        Ended = "ended",
    }
}

/// `BotMissionLine`: a line of a mission's journal.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: u64,
    pub at: Option<DateTime<Utc>>,
    pub what: Happened,
    pub says: String,
}

impl Entry {
    fn read(value: &Value) -> Option<Self> {
        let what = Happened::of(value["what"].as_str().unwrap_or_default());
        let detail = line(&value["detail"]);
        let before = match what {
            Happened::Missed => "Could not look: ",
            Happened::Unanswered => "Without an answer: ",
            Happened::Gone => "No longer there: ",
            _ => "",
        };
        Some(Self {
            id: value["id"].as_u64()?,
            at: time(&value["at"]),
            says: match detail {
                Some(detail) => format!("{before}{detail}"),
                None => unknown(what.word()).to_owned(),
            },
            what,
        })
    }
}

/// Some of the items or of the lines of a mission, the newest first.
#[derive(Clone, Debug, PartialEq)]
pub struct Batch<T> {
    pub rows: Vec<T>,
    /// Others come before the last one.
    pub has_more: bool,
}

impl Batch<Item> {
    pub(super) fn read(value: &Value) -> Option<Self> {
        Self::of(value, "items", Item::read)
    }
}
impl Batch<Entry> {
    pub(super) fn read(value: &Value) -> Option<Self> {
        Self::of(value, "lines", Entry::read)
    }
}
impl<T> Batch<T> {
    fn of(value: &Value, name: &str, read: impl Fn(&Value) -> Option<T>) -> Option<Self> {
        let rows = value[name].as_array()?.iter().filter_map(read);
        Some(Self {
            rows: rows.collect(),
            has_more: value["hasMore"] == true,
        })
    }
}

/// `BotListRead`: what a page shows of its list, before the person's yes.
#[derive(Clone, Debug, PartialEq)]
pub struct ListRead {
    pub url: String,
    pub title: Option<String>,
    pub count: u64,
    pub has_more: bool,
    /// Why not all its pages could be read.
    pub cut: Option<String>,
    /// What the page says when it has no result.
    pub says_none: Option<String>,
    /// The first items: the first line of each, and the others.
    pub first: Vec<(String, String)>,
    pub needs: u64,
    pub left: u64,
    /// When it came.
    at: DateTime<Utc>,
}

impl ListRead {
    /// The answer `value` that came at `now`.
    pub fn read(value: &Value, now: DateTime<Utc>) -> Option<Self> {
        let first = value["first"].as_array().into_iter().flatten();
        let first = first.filter_map(|one| one["text"].as_str().map(parts));
        Some(Self {
            url: filled(&value["url"])?,
            title: line(&value["title"]),
            count: value["count"].as_u64()?,
            has_more: value["hasMore"] == true,
            cut: line(&value["cut"]),
            says_none: line(&value["saysNone"]),
            first: first.collect(),
            needs: value["needs"].as_u64().unwrap_or_default(),
            left: value["left"].as_u64().unwrap_or_default(),
            at: now,
        })
    }

    /// Whether the page may show something else by now: it is then read again before the yes to it.
    pub fn is_old(&self, now: DateTime<Utc>) -> bool {
        (now - self.at).abs() > chrono::Duration::minutes(OLD_AFTER)
    }

    /// Whether it is a list, be it empty: nothing can be followed on another page.
    pub fn is_a_list(&self) -> bool {
        self.count > 0 || self.says_none.is_some()
    }

    /// "60 items on it, and more after them."
    pub fn found(&self) -> String {
        if let (0, Some(none)) = (self.count, &self.says_none) {
            return format!("Nothing is on it for now. The page says: \u{201c}{none}\u{201d}");
        }
        if self.count == 0 {
            return "No list was found on this page.".into();
        }
        let items = things(self.count, "item");
        let more = if self.has_more {
            ", and more after them"
        } else {
            ""
        };
        let cut = self.cut.as_deref().map(sentence);
        let cut = cut.map(|why| format!(" The rest could not be read. {why}"));
        format!("{items} on it{more}.{}", cut.unwrap_or_default())
    }

    /// What judging it takes, `readings` being the most that the mission may have in 24 hours.
    pub fn takes(&self, readings: u64) -> Option<String> {
        if self.needs == 0 {
            return None;
        }
        let takes = format!(
            "To judge them takes {} at most. The Bot has {} left in these 24 hours, and this mission may \
             have {readings} a day.",
            things(self.needs, "reading"),
            self.left
        );
        let waits = self.needs > self.left.min(readings);
        let rest = if waits {
            " The newest go first, and the rest waits."
        } else {
            ""
        };
        Some(takes + rest)
    }
}

/// What goes to the model that judges.
pub const SENT: &str = "It gets your question, the sentences to keep in mind, what the list says of each item and, \
                        where that is not enough, what the item's own page says. It gets nothing else of \
                        yours, and has no tool.";

/// The Bot's model, as the person is told of it before it judges for a mission.
#[derive(Clone, Debug, PartialEq)]
pub struct Judge {
    pub instance: String,
    pub model: String,
    /// "Haiku 5.5, Claude".
    pub says: String,
    /// Who pays for its readings, and what its provider's terms say of it.
    pub pays: String,
    pub terms: String,
    /// Why it cannot be asked now.
    pub refusal: Option<String>,
}

impl Judge {
    /// The one that the Bot wakes, by what the server says of `readers`, those that can be chosen.
    pub fn of(wakes: &Wakes, readers: &[Reader]) -> Self {
        let model = wakes.model.clone();
        let instance = wakes.instance.clone();
        let Some(reader) = readers.iter().find(|one| one.instance == wakes.instance) else {
            return Self {
                says: model.clone(),
                instance,
                model,
                pays: String::new(),
                terms: String::new(),
                refusal: Some(
                    "This model is no longer there. Choose another one for the Bot.".into(),
                ),
            };
        };
        Self {
            says: format!("{}, {}", reader.model_name(&model), reader.name),
            instance,
            model,
            pays: reader.pays.clone(),
            terms: reader.terms.clone(),
            refusal: reader.refusal.clone(),
        }
    }
}

/// What a client asks about missions.
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    /// What the page at an address shows, before anything is asked of the Bot about it.
    ReadList {
        url: String,
        most: Option<Amount>,
    },
    /// `BotMissionMake`, by its form.
    Make(Value),
    /// `BotMissionChange`: what is left out stays.
    Change {
        id: String,
        changes: Value,
    },
    Asked(String),
    Items {
        id: String,
        standing: Standing,
        before: Option<u64>,
    },
    Journal {
        id: String,
        before: Option<u64>,
    },
    /// What its page shows now.
    Page(String),
    Set {
        id: String,
        state: State,
    },
    /// What its page shows now is still its list.
    KeepPage(String),
    Correct {
        id: String,
        item: u64,
        suits: bool,
    },
    EraseItem {
        id: String,
        item: u64,
    },
    Erase(String),
}

impl Ask {
    /// The mission that it is about; `None` for one that is not made yet.
    pub fn mission(&self) -> Option<&str> {
        match self {
            Self::ReadList { .. } | Self::Make(_) => None,
            Self::Asked(id) | Self::Page(id) | Self::KeepPage(id) | Self::Erase(id) => Some(id),
            Self::Change { id, .. }
            | Self::Items { id, .. }
            | Self::Journal { id, .. }
            | Self::Set { id, .. }
            | Self::Correct { id, .. }
            | Self::EraseItem { id, .. } => Some(id),
        }
    }

    /// Whether it only reads: its answer is for the page or the form that asked, and so is its failure.
    pub fn only_reads(&self) -> bool {
        matches!(
            self,
            Self::ReadList { .. }
                | Self::Asked(_)
                | Self::Items { .. }
                | Self::Journal { .. }
                | Self::Page(_)
        )
    }

    /// Has the Bot's model of now judge for the mission `id`.
    pub fn with_model(id: &str, instance: &str, model: &str) -> Self {
        Self::Change {
            id: id.to_owned(),
            changes: json!({"model": {"instanceId": instance, "model": model}}),
        }
    }

    /// Has the mission `id` go on until `end`.
    pub fn until(id: &str, end: DateTime<Utc>) -> Self {
        Self::Change {
            id: id.to_owned(),
            changes: json!({"endsAt": written(end)}),
        }
    }

    pub(super) fn method(&self) -> &'static str {
        match self {
            Self::ReadList { .. } => "bot.readList",
            Self::Make(_) => "bot.makeMission",
            Self::Change { .. } => "bot.changeMission",
            Self::Asked(_) => "bot.mission",
            Self::Items { .. } => "bot.missionItems",
            Self::Journal { .. } => "bot.missionJournal",
            Self::Page(_) => "bot.missionPage",
            Self::Set { .. } => "bot.setMission",
            Self::KeepPage(_) => "bot.keepMissionPage",
            Self::Correct { .. } => "bot.correctItem",
            Self::EraseItem { .. } => "bot.eraseItem",
            Self::Erase(_) => "bot.eraseMission",
        }
    }

    pub(super) fn payload(&self) -> Value {
        let mut payload = match self {
            Self::ReadList { url, most } => {
                let mut payload = json!({"url": url});
                if let Some(most) = most {
                    payload["most"] = most.written();
                }
                payload
            }
            Self::Make(making) => making.clone(),
            Self::Change { id, changes } => {
                let mut payload = changes.clone();
                payload["id"] = json!(id);
                payload
            }
            Self::Asked(id) | Self::Page(id) | Self::KeepPage(id) | Self::Erase(id) => {
                json!({"id": id})
            }
            Self::Items { id, standing, .. } => json!({"id": id, "standing": standing.word()}),
            Self::Journal { id, .. } => json!({"id": id}),
            Self::Set { id, state } => json!({"id": id, "state": state.word()}),
            Self::Correct { id, item, suits } => json!({"id": id, "item": item, "suits": suits}),
            Self::EraseItem { id, item } => json!({"id": id, "item": item}),
        };
        if let Self::Items { before, .. } | Self::Journal { before, .. } = self
            && let Some(before) = before
        {
            payload["before"] = json!(before);
        }
        payload
    }

    /// The title of what is said when it was not done; `None` where the page that asked says it.
    pub(super) fn failed(&self) -> Option<&'static str> {
        Some(match self {
            _ if self.only_reads() => return None,
            Self::Make(_) => "Could not make the mission",
            Self::Change { .. } => "Could not change the mission",
            Self::Set { state, .. } => match state {
                State::Paused => "Could not pause the mission",
                State::Ended => "Could not end the mission",
                _ => "Could not resume the mission",
            },
            Self::KeepPage(_) => "Could not go on with this page",
            Self::Correct { .. } => "Could not correct this item",
            Self::EraseItem { .. } => "Could not erase this item",
            _ => "Could not erase the mission",
        })
    }
}

/// A moment as the contract writes it.
pub(super) fn written(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

/// The id of the mission that the answer to [`Ask::Make`] names.
pub fn made(answer: &Value) -> Option<String> {
    filled(&answer["id"])
}

/// What to say once an item is erased, when damaged files that were set aside may still have it:
/// `answer` is that of [`Ask::EraseItem`].
pub fn may_still_have_it(answer: &Value) -> Option<String> {
    let files = answer["damaged"].as_array()?.iter().filter_map(line);
    let files: Vec<String> = files.collect();
    (!files.is_empty()).then(|| {
        format!(
            "It may still be in what was set aside when the mission's file was damaged: {}, in the \
             server's folder bot/missions.",
            files.join(", ")
        )
    })
}

#[cfg(test)]
mod tests;
