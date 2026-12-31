//! The form that has the Bot follow a list for the person, or changes what a mission asks: what was
//! typed, and what it asks of the server. The page is read first (`Draft::read`), then the person agrees
//! to what it shows (`Draft::make`). It says the server's limits first, in words; the server still decides.

use chrono::{DateTime, Months, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, TimeZone, Utc};
use serde_json::{Map, Value, json};
use url::Url;
use uuid::Uuid;

use super::asks::Proposal;
use super::draft::{LONGEST_TITLE, address, price, written};
use super::mission::{Amount, Ask, Asked, ListRead, Mission, written as moment};
use crate::forge::too_long;
use crate::timeline::first_moment;

/// The limits of the server on the texts, in characters as it counts them (UTF-16).
pub const LONGEST_QUESTION: usize = 1000;
pub const LONGEST_SENTENCE: usize = 200;
pub const MOST_SENTENCES: usize = 20;
/// How many missions that have not ended it has at most.
pub const MOST_MISSIONS: usize = 20;

/// How often it may look, in minutes; the least and the most are the server's.
const TIMES: [u64; 9] = [15, 30, 60, 120, 240, 360, 720, 1440, 10_080];
/// The most readings in 24 hours, to choose from.
const READINGS: [u64; 5] = [5, 10, 20, 50, 100];
/// What a new mission begins with (owner).
const MONTHS: u32 = 3;
const FIRST_READINGS: u64 = READINGS[2];
const FIRST_TIME: u64 = 60;

/// The currencies that the server can read, with the words of a menu (`CURRENCIES` in its `amounts.ts`).
pub const CURRENCIES: [(&str, &str); 27] = [
    ("€", "€, euro"),
    ("£", "£, pound"),
    ("CHF", "CHF, Swiss franc"),
    ("US$", "US$, US dollar"),
    ("CA$", "CA$, Canadian dollar"),
    ("A$", "A$, Australian dollar"),
    ("NZD", "NZD, New Zealand dollar"),
    ("HK$", "HK$, Hong Kong dollar"),
    ("SGD", "SGD, Singapore dollar"),
    ("MXN", "MXN, Mexican peso"),
    ("R$", "R$, real"),
    ("JPY", "JPY, yen"),
    ("CNY", "CNY, yuan"),
    ("₹", "₹, rupee"),
    ("₩", "₩, won"),
    ("SEK", "SEK, Swedish krona"),
    ("NOK", "NOK, Norwegian krone"),
    ("DKK", "DKK, Danish krone"),
    ("zł", "zł, złoty"),
    ("Kč", "Kč, koruna"),
    ("Ft", "Ft, forint"),
    ("lei", "lei, leu"),
    ("BGN", "BGN, lev"),
    ("₴", "₴, hryvnia"),
    ("₺", "₺, lira"),
    ("DH", "DH, dirham"),
    ("ZAR", "ZAR, rand"),
];

/// What is changed, as the server last said it.
#[derive(Clone, Debug, PartialEq)]
struct Before {
    title: String,
    asked: Asked,
}

/// What was typed.
#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
    /// The mission that it changes, or the one that it makes: the same yes sent twice makes one.
    id: String,
    pub address: String,
    pub question: String,
    pub amount: String,
    /// The first of a pair of `CURRENCIES`.
    pub currency: String,
    pub minutes: u64,
    pub title: String,
    /// The last day, in the time zone of this computer, as `2027-03-30`.
    pub day: String,
    pub readings: u64,
    /// What to keep in mind, a sentence on each line.
    pub sentences: String,
    before: Option<Before>,
}

fn new_id() -> String {
    Uuid::new_v4().simple().to_string()
}

fn day_of(at: NaiveDateTime) -> String {
    at.format("%Y-%m-%d").to_string()
}

/// `chosen` becomes `now`, unless it was made another than `before`. Returns whether it was changed
/// elsewhere into something else than what is here. `means` is what is sent of each: a space typed after
/// a word is no other word.
fn follow<T, M: PartialEq>(chosen: &mut T, before: &T, now: T, means: impl Fn(&T) -> M) -> bool {
    let (is, was, will_be) = (means(chosen), means(before), means(&now));
    if will_be == was {
        return false;
    }
    let differs = will_be != is;
    if is == was {
        *chosen = now;
    }
    differs
}

/// `field` of the first of `all` that has another there than `typed`, else its own. `means` is what is sent
/// of it, as in [`follow`].
fn other_than<T, M: PartialEq>(
    typed: &Draft,
    all: &[&Draft],
    field: impl Fn(&Draft) -> T,
    means: impl Fn(&T) -> M,
) -> T {
    let mine = field(typed);
    let mut others = all.iter().map(|one| field(one));
    let other = others.find(|other| means(other) != means(&mine));
    other.unwrap_or(mine)
}

/// Whether `sentences`, one on each line, has `line`.
fn has_line(sentences: &str, line: &str) -> bool {
    let line = on_one_line(line);
    sentences.lines().any(|one| on_one_line(one) == line)
}

/// `typed` on one line, a space between two words, as the server keeps a name or a sentence.
fn on_one_line(typed: &str) -> String {
    typed.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The day that was typed, or what was typed when it is none.
fn typed_day(typed: &str) -> Result<NaiveDate, String> {
    let day = NaiveDate::parse_from_str(typed.trim(), "%Y-%m-%d");
    day.map_err(|_| typed.to_owned())
}

/// The amount at most that was typed, with its currency.
fn typed_most((figures, currency): &(String, String)) -> Result<Option<Amount>, String> {
    let amount = price(figures)?.and_then(|amount| amount.as_f64());
    Ok(amount.map(|amount| Amount {
        amount,
        currency: currency.clone(),
    }))
}

/// The sentences `mine`, one on each line, with what was added and taken away elsewhere since `before`.
fn merged(mine: &str, before: &[String], now: &[String]) -> String {
    let has =
        |all: &[String], line: &str| all.iter().any(|one| on_one_line(one) == on_one_line(line));
    let kept = mine
        .lines()
        .filter(|line| !has(before, line) || has(now, line));
    let added = now.iter().map(String::as_str);
    let added = added.filter(|one| !has(before, one) && !has_line(mine, one));
    kept.chain(added).collect::<Vec<_>>().join("\n")
}

/// What the form shows of the amount at most: its figures and its currency.
fn most_of(asked: &Asked) -> (String, String) {
    match &asked.most {
        Some(most) => (written(most.amount), most.currency.clone()),
        None => (String::new(), CURRENCIES[0].0.to_owned()),
    }
}

/// The last day, in `zone`.
fn last_day<Z: TimeZone>(asked: &Asked, zone: &Z) -> String {
    let ends = zone.from_utc_datetime(&asked.ends_at.naive_utc());
    day_of(ends.naive_local())
}

/// The last second of `day` in `zone`.
fn end_of<Z: TimeZone>(day: NaiveDate, zone: &Z) -> Option<DateTime<Utc>> {
    let next = day.succ_opt()?;
    // The first hour of the next day, or the one after it where the clocks skip that one.
    let mut hours = (0..3).filter_map(|hour| NaiveTime::from_hms_opt(hour, 0, 0));
    let over = hours.find_map(|hour| first_moment(zone, &next.and_time(hour)))?;
    Some(over.to_utc() - TimeDelta::seconds(1))
}

/// `choices`, with the one that is chosen, whoever chose it.
fn with(choices: &[u64], chosen: u64) -> Vec<u64> {
    let mut choices = choices.to_vec();
    if let Err(place) = choices.binary_search(&chosen) {
        choices.insert(place, chosen);
    }
    choices
}

impl Draft {
    /// An empty form, opened at `now` on this computer.
    pub fn new(now: NaiveDateTime) -> Self {
        let end = now.checked_add_months(Months::new(MONTHS)).unwrap_or(now);
        Self {
            id: new_id(),
            address: String::new(),
            question: String::new(),
            amount: String::new(),
            currency: CURRENCIES[0].0.into(),
            minutes: FIRST_TIME,
            title: String::new(),
            day: day_of(end),
            readings: FIRST_READINGS,
            sentences: String::new(),
            before: None,
        }
    }

    /// The form of a new one, opened at `now`, as the Bot proposes it.
    pub fn proposed(proposal: &Proposal, now: NaiveDateTime) -> Self {
        let mut draft = Self {
            id: proposal.id.clone(),
            address: proposal.address.clone(),
            question: proposal.question.clone(),
            minutes: proposal.minutes,
            title: proposal.title.clone(),
            ..Self::new(now)
        };
        if let Some((amount, currency)) = &proposal.most {
            draft.amount.clone_from(amount);
            draft.currency.clone_from(currency);
        }
        draft
    }

    /// The form that changes `mission`, its end told in `zone`.
    pub fn of<Z: TimeZone>(mission: &Mission, asked: &Asked, zone: &Z) -> Self {
        let day = last_day(asked, zone);
        let (amount, currency) = most_of(asked);
        Self {
            id: mission.id.clone(),
            address: asked.url.clone(),
            question: asked.question.clone(),
            amount,
            currency,
            minutes: asked.every_minutes,
            title: mission.title.clone(),
            readings: asked.readings,
            sentences: asked.keep_in_mind.join("\n"),
            before: Some(Before {
                title: mission.title.clone(),
                asked: asked.clone(),
            }),
            day,
        }
    }

    /// Takes what `mission` and what was asked of it are now, perhaps from another client since the form
    /// opened, for all that was not touched here: to save must not undo it. Returns whether something was
    /// changed elsewhere into something else than what is here.
    pub fn follow<Z: TimeZone>(&mut self, mission: &Mission, asked: &Asked, zone: &Z) -> bool {
        let Some(before) = &mut self.before else {
            return false;
        };
        if before.title == mission.title && before.asked == *asked {
            return false;
        }
        let now = Before {
            title: mission.title.clone(),
            asked: asked.clone(),
        };
        let was = std::mem::replace(before, now);
        let mut differs = follow(
            &mut self.title,
            &was.title,
            mission.title.clone(),
            |title| on_one_line(title),
        );
        let was = was.asked;
        differs |= follow(
            &mut self.question,
            &was.question,
            asked.question.clone(),
            |question| question.trim().to_owned(),
        );
        // The figures say nothing without their currency.
        let mut most = (self.amount.clone(), self.currency.clone());
        differs |= follow(&mut most, &most_of(&was), most_of(asked), typed_most);
        (self.amount, self.currency) = most;
        differs |= follow(
            &mut self.minutes,
            &was.every_minutes,
            asked.every_minutes,
            |minutes| *minutes,
        );
        differs |= follow(
            &mut self.readings,
            &was.readings,
            asked.readings,
            |readings| *readings,
        );
        let (was_day, day) = (last_day(&was, zone), last_day(asked, zone));
        differs |= follow(&mut self.day, &was_day, day, |day| typed_day(day));
        if was.keep_in_mind != asked.keep_in_mind {
            differs |= self.in_mind().ok().as_ref() != Some(&asked.keep_in_mind);
            self.sentences = match self.sentences == was.keep_in_mind.join("\n") {
                true => asked.keep_in_mind.join("\n"),
                false => merged(&self.sentences, &was.keep_in_mind, &asked.keep_in_mind),
            };
        }
        differs
    }

    /// Whether this new form is of the list that `asked` follows, by the address that is typed now.
    pub fn is_of(&self, asked: &Asked) -> bool {
        let whole = |typed: &str| {
            let mut url = Url::parse(&address(typed, "page").ok()?).ok()?;
            url.set_fragment(None);
            Some(url)
        };
        whole(&self.address) == whole(&asked.url)
    }

    /// Whether the address that is typed now is `url`, as it was sent.
    pub(super) fn is_at(&self, url: &str) -> bool {
        address(&self.address, "page with the list").is_ok_and(|address| address == url)
    }

    /// Whether the address that is typed now is that of `other`, both new forms.
    pub(super) fn has_address_of(&self, other: &Self) -> bool {
        let sent =
            |draft: &Self| address(&draft.address, "page").map_err(|_| draft.address.clone());
        sent(self) == sent(other)
    }

    /// This new form as it would be with nothing typed in it, when its mission may have been made of any of
    /// `all`: what the Bot proposed, and what was sent without an answer. What differs from one of them was
    /// typed here, and is not to be lost.
    pub(super) fn untouched(&self, all: &[&Self]) -> Self {
        let most = |draft: &Self| (draft.amount.clone(), draft.currency.clone());
        let (amount, currency) = other_than(self, all, most, typed_most);
        let mut sentences: Vec<&str> = Vec::new();
        for line in all.iter().flat_map(|one| one.sentences.lines()) {
            let is_untouched = match has_line(&self.sentences, line) {
                true => all.iter().all(|one| has_line(&one.sentences, line)),
                false => true,
            };
            if is_untouched && !sentences.contains(&line) {
                sentences.push(line);
            }
        }
        Self {
            amount,
            currency,
            question: other_than(
                self,
                all,
                |one| one.question.clone(),
                |question| question.trim().to_owned(),
            ),
            minutes: other_than(self, all, |one| one.minutes, |minutes| *minutes),
            title: other_than(
                self,
                all,
                |one| one.title.clone(),
                |title| on_one_line(title),
            ),
            day: other_than(self, all, |one| one.day.clone(), |day| typed_day(day)),
            readings: other_than(self, all, |one| one.readings, |readings| *readings),
            sentences: sentences.join("\n"),
            ..self.clone()
        }
    }

    /// The mission of this new form was made by a yes whose answer was lost, when the form was as `said`: it
    /// becomes the form that changes that mission, with what was typed since. Returns whether something was
    /// also changed elsewhere since, into something else than what is here.
    pub fn was_made<Z: TimeZone>(
        &mut self,
        said: &Self,
        mission: &Mission,
        asked: &Asked,
        zone: &Z,
    ) -> bool {
        // What was sent was within the limits; else it is as the server has it.
        let ends_at = typed_day(&said.day).ok().and_then(|day| end_of(day, zone));
        self.before = Some(Before {
            title: said.named().unwrap_or_else(|_| mission.title.clone()),
            asked: Asked {
                question: said.asked().unwrap_or_else(|_| asked.question.clone()),
                most: said.most().unwrap_or_else(|_| asked.most.clone()),
                keep_in_mind: said
                    .in_mind()
                    .unwrap_or_else(|_| asked.keep_in_mind.clone()),
                every_minutes: said.minutes,
                readings: said.readings,
                ends_at: ends_at.unwrap_or(asked.ends_at),
                ..asked.clone()
            },
        });
        self.follow(mission, asked, zone)
    }

    /// Another mission than the one that this new form made already.
    pub fn is_for_another(&mut self) {
        self.id = new_id();
    }

    /// The id of the mission that it makes or changes.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The id of the mission that it changes; `None` for a new one.
    pub fn editing(&self) -> Option<&str> {
        self.before.is_some().then_some(&*self.id)
    }

    pub fn times(&self) -> Vec<u64> {
        with(&TIMES, self.minutes)
    }

    pub fn limits(&self) -> Vec<u64> {
        with(&READINGS, self.readings)
    }

    /// The currencies to choose from, in the words of a menu, with the one that is chosen.
    pub fn currencies(&self) -> Vec<(&str, &str)> {
        let mut known = CURRENCIES.to_vec();
        if !known.iter().any(|(currency, _)| *currency == self.currency) {
            known.insert(0, (&self.currency, &self.currency));
        }
        known
    }

    fn most(&self) -> Result<Option<Amount>, String> {
        typed_most(&(self.amount.clone(), self.currency.clone()))
    }

    fn asked(&self) -> Result<String, String> {
        let question = self.question.trim();
        if question.is_empty() {
            return Err("Write what you look for.".into());
        }
        if too_long(question, LONGEST_QUESTION) {
            return Err(format!(
                "What you look for has {LONGEST_QUESTION} characters at most."
            ));
        }
        Ok(question.to_owned())
    }

    fn in_mind(&self) -> Result<Vec<String>, String> {
        let sentences = self.sentences.lines().map(on_one_line);
        let sentences: Vec<String> = sentences.filter(|sentence| !sentence.is_empty()).collect();
        if sentences.len() > MOST_SENTENCES {
            return Err(format!("Keep {MOST_SENTENCES} sentences in mind at most."));
        }
        if sentences.iter().any(|one| too_long(one, LONGEST_SENTENCE)) {
            return Err(format!(
                "A sentence to keep in mind has {LONGEST_SENTENCE} characters at most."
            ));
        }
        Ok(sentences)
    }

    fn named(&self) -> Result<String, String> {
        let title = on_one_line(&self.title);
        if title.is_empty() {
            return Err("Give the mission a name.".into());
        }
        if too_long(&title, LONGEST_TITLE) {
            return Err(format!("A name has {LONGEST_TITLE} characters at most."));
        }
        Ok(title)
    }

    /// The end, that of a mission which is there only when another day was typed: the last second of that
    /// day, which is then the day that a client says of it.
    fn end<Z: TimeZone>(&self, now: DateTime<Utc>, zone: &Z) -> Result<Option<Value>, String> {
        let typed = typed_day(&self.day);
        let before = self.before.as_ref();
        if before.is_some_and(|before| typed == typed_day(&last_day(&before.asked, zone))) {
            return Ok(None);
        }
        let day = typed.map_err(|_| "Write the last day as 2027-03-30.")?;
        let end = end_of(day, zone).ok_or("Pluto cannot read this day.")?;
        if end <= now {
            return Err("This last day has passed already.".into());
        }
        Ok(Some(json!(moment(end))))
    }

    /// Has the page read, once all that is asked can be sent.
    pub fn read<Z: TimeZone>(&self, now: DateTime<Utc>, zone: &Z) -> Result<Ask, String> {
        let url = address(&self.address, "page with the list")?;
        self.asked()?;
        self.in_mind()?;
        self.end(now, zone)?;
        Ok(Ask::ReadList {
            url,
            most: self.most()?,
        })
    }

    /// The page was read: the mission takes its name, when it was given none.
    pub fn take(&mut self, read: &ListRead) {
        if !self.title.trim().is_empty() {
            return;
        }
        let host = || Some(Url::parse(&read.url).ok()?.host_str()?.to_owned());
        let title = read.title.clone().or_else(host).unwrap_or_default();
        let mut length = 0;
        let kept = title.chars().take_while(|c| {
            length += c.len_utf16();
            length <= LONGEST_TITLE
        });
        self.title = kept.collect::<String>().trim_end().to_owned();
    }

    /// The person agrees: `instance` and `model` are those that they were shown.
    pub fn make<Z: TimeZone>(
        &self,
        (instance, model): (&str, &str),
        now: DateTime<Utc>,
        zone: &Z,
    ) -> Result<Ask, String> {
        let mut making = json!({
            "id": self.id,
            "url": address(&self.address, "page with the list")?,
            "title": self.named()?,
            "question": self.asked()?,
            "keepInMind": self.in_mind()?,
            "everyMinutes": self.minutes,
            "readings": self.readings,
            "model": {"instanceId": instance, "model": model},
        });
        if let Some(most) = self.most()? {
            making["most"] = most.written();
        }
        if let Some(end) = self.end(now, zone)? {
            making["endsAt"] = end;
        }
        Ok(Ask::Make(making))
    }

    /// What changes in the mission; `None` when nothing does.
    pub fn change<Z: TimeZone>(&self, now: DateTime<Utc>, zone: &Z) -> Result<Option<Ask>, String> {
        let Some(Before { title, asked }) = &self.before else {
            return Err("There is no mission to change.".into());
        };
        let mut changes = Map::new();
        let mut put = |name: &str, value: Value| changes.insert(name.to_owned(), value);
        let named = self.named()?;
        if named != on_one_line(title) {
            put("title", json!(named));
        }
        let question = self.asked()?;
        if question != asked.question.trim() {
            put("question", json!(question));
        }
        let most = self.most()?;
        if most != asked.most {
            put("most", most.map_or(Value::Null, |most| most.written()));
        }
        let in_mind = self.in_mind()?;
        if in_mind != asked.keep_in_mind {
            put("keepInMind", json!(in_mind));
        }
        if self.minutes != asked.every_minutes {
            put("everyMinutes", json!(self.minutes));
        }
        if self.readings != asked.readings {
            put("readings", json!(self.readings));
        }
        if let Some(end) = self.end(now, zone)? {
            put("endsAt", end);
        }
        if self.asks_anew() {
            changes.insert("from".into(), json!(asked.version));
        }
        Ok((!changes.is_empty()).then(|| Ask::Change {
            id: self.id.clone(),
            changes: changes.into(),
        }))
    }

    /// Whether what it changes has all that is still there judged again, which takes readings.
    pub fn asks_anew(&self) -> bool {
        self.before.as_ref().is_some_and(|before| {
            let asked = &before.asked;
            self.question.trim() != asked.question.trim()
                || self.most().is_ok_and(|most| most != asked.most)
                || self
                    .in_mind()
                    .is_ok_and(|sentences| sentences != asked.keep_in_mind)
        })
    }
}

#[cfg(test)]
mod tests {
    use chrono::FixedOffset;

    use super::super::State;
    use super::*;

    fn zone() -> FixedOffset {
        FixedOffset::east_opt(3600).unwrap()
    }

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 30, 10, 0, 0).unwrap()
    }

    fn filled() -> Draft {
        let mut draft = Draft::new(now().with_timezone(&zone()).naive_local());
        draft.address = "flats.example/lyon".into();
        draft.question = " Two rooms in Lyon ".into();
        draft.amount = "900".into();
        draft
    }

    fn sent(ask: Result<Ask, String>) -> Value {
        ask.expect("it can be sent").payload()
    }

    fn make(draft: &Draft) -> Result<Ask, String> {
        draft.make(("claude", "opus"), now(), &zone())
    }

    fn read(title: Option<&str>) -> ListRead {
        let read = json!({"url": "https://flats.example/lyon", "title": title, "count": 3});
        ListRead::read(&read, now()).expect("what was read")
    }

    #[test]
    fn a_new_mission_is_read_then_made() {
        let mut draft = filled();
        assert_eq!(draft.day, "2027-03-30");
        assert_eq!(
            sent(draft.read(now(), &zone())),
            json!({"url": "https://flats.example/lyon", "most": {"amount": 900, "currency": "€"}})
        );
        draft.take(&read(Some("Flats in Lyon")));
        draft.sentences = "No ground floor\n\n  A lift  \n".into();
        assert_eq!(
            sent(make(&draft)),
            json!({"id": draft.id(), "url": "https://flats.example/lyon", "title": "Flats in Lyon",
                "question": "Two rooms in Lyon", "most": {"amount": 900, "currency": "€"},
                "keepInMind": ["No ground floor", "A lift"], "everyMinutes": 60, "readings": 20,
                "model": {"instanceId": "claude", "model": "opus"}, "endsAt": "2027-03-30T22:59:59.000Z"})
        );
        // The end is that of the day here.
        draft.day = "2027-01-31".into();
        assert_eq!(sent(make(&draft))["endsAt"], "2027-01-31T22:59:59.000Z");
        draft.amount = String::new();
        assert_eq!(sent(make(&draft)).get("most"), None);
    }

    #[test]
    fn the_name_comes_from_the_page_unless_one_was_typed() {
        let named = |typed: &str, title: Option<&str>| {
            let mut draft = filled();
            draft.title = typed.into();
            draft.take(&read(title));
            draft.title
        };
        assert_eq!(named("Mine", Some("Theirs")), "Mine");
        assert_eq!(named("", None), "flats.example");
        let long = "\u{1f3e0}".repeat(90);
        assert_eq!(named("", Some(&long)).encode_utf16().count(), LONGEST_TITLE);
    }

    #[test]
    fn the_limits_are_said_first() {
        let refused = |change: fn(&mut Draft)| {
            let mut draft = filled();
            draft.title = "Flats".into();
            change(&mut draft);
            make(&draft).expect_err("it is refused")
        };
        assert!(
            refused(|draft| draft.address = "not an address".into()).contains("page with the list")
        );
        assert_eq!(
            refused(|draft| draft.question = "  ".into()),
            "Write what you look for."
        );
        assert!(refused(|draft| draft.question = "a".repeat(1001)).contains("1000"));
        assert!(refused(|draft| draft.sentences = "a".repeat(201)).contains("200"));
        assert!(refused(|draft| draft.sentences = "a\n".repeat(21)).contains("20"));
        assert!(refused(|draft| draft.title = "a".repeat(121)).contains("120"));
        assert!(refused(|draft| draft.title = String::new()).contains("name"));
        assert!(refused(|draft| draft.day = "31/12/2026".into()).contains("2027-03-30"));
        assert!(refused(|draft| draft.day = "2026-12-29".into()).contains("passed"));
        let mut today = filled();
        today.day = "2026-12-30".into();
        assert!(today.read(now(), &zone()).is_ok(), "the whole day is of it");
        refused(|draft| draft.amount = "cheap".into());
    }

    fn known() -> (Mission, Asked) {
        let state = json!({"missions": [{"id": "m", "title": "Flats", "state": "active", "version": 1,
            "counts": {}}]});
        let state = State::read(&state).expect("a state");
        let asked = json!({"version": 4, "url": "https://flats.example/", "question": "Two rooms",
            "most": {"amount": 1250.5, "currency": "XYZ"}, "keepInMind": ["A lift"],
            "everyMinutes": 45, "readings": 33, "model": {"instanceId": "i", "model": "m"},
            "endsAt": "2027-03-30T10:00:00.000Z"});
        let mission = state.missions.expect("missions").remove(0);
        (mission, Asked::read(&asked).expect("what was asked"))
    }

    #[test]
    fn only_what_changed_is_sent() {
        let (mission, asked) = known();
        let mut draft = Draft::of(&mission, &asked, &zone());
        assert_eq!(draft.editing(), Some("m"));
        assert_eq!(draft.change(now(), &zone()), Ok(None));
        assert!(!draft.asks_anew());
        // What is there can be chosen again, even when no menu has it.
        assert!(draft.times().contains(&45) && draft.limits().contains(&33));
        assert_eq!(draft.currencies()[0].0, "XYZ");
        let changes = |draft: &Draft| {
            let change = draft.change(now(), &zone()).expect("it can be sent");
            change.expect("a change").payload()
        };
        draft.readings = 50;
        assert_eq!(changes(&draft), json!({"id": "m", "readings": 50}));
        assert!(!draft.asks_anew());
        draft.amount = String::new();
        draft.day = "2027-04-30".into();
        assert_eq!(
            changes(&draft),
            json!({"id": "m", "readings": 50, "from": 4, "most": null, "endsAt": "2027-04-30T22:59:59.000Z"})
        );
        assert!(draft.asks_anew());
        let mut other = Draft::of(&mission, &asked, &zone());
        other.currency = "€".into();
        assert_eq!(
            changes(&other),
            json!({"id": "m", "from": 4, "most": {"amount": 1250.5, "currency": "€"}})
        );
    }

    #[test]
    fn each_new_mission_has_an_id_of_its_own() {
        let (one, other) = (filled(), filled());
        assert_ne!(one.id(), other.id());
        // What the server takes for one.
        let is_figure = |c: char| c.is_ascii_digit() || ('a'..='f').contains(&c);
        assert!(one.id().len() == 32 && one.id().chars().all(is_figure));
        // The same yes sent again is the same mission's.
        assert_eq!(sent(make(&titled(&one)))["id"], one.id());
        assert_eq!(sent(make(&titled(&one)))["id"], one.id());
    }

    fn titled(draft: &Draft) -> Draft {
        let mut draft = draft.clone();
        draft.title = "Flats".into();
        draft
    }

    /// The day that was typed is the one that is read back.
    #[test]
    fn the_last_day_stays_the_one_that_was_typed() {
        for hours in [-11, 0, 1, 14] {
            let zone = FixedOffset::east_opt(hours * 3600).unwrap();
            let mut draft = titled(&filled());
            draft.day = "2027-01-31".into();
            let made = draft.make(("claude", "opus"), now(), &zone);
            let (mission, mut asked) = known();
            let end = sent(made)["endsAt"].clone();
            asked.ends_at = crate::timeline::parse_time(end.as_str().unwrap()).unwrap();
            assert_eq!(Draft::of(&mission, &asked, &zone).day, "2027-01-31");
        }
    }

    #[test]
    fn what_was_not_touched_follows_what_changed_elsewhere() {
        let (mut mission, asked) = known();
        let mut draft = Draft::of(&mission, &asked, &zone());
        assert!(!draft.follow(&mission, &asked, &zone()));
        draft.question = "Three rooms".into();
        draft.amount = "1300".into();
        draft.sentences = "A lift\nNo ground floor".into();
        let mut now_asked = asked.clone();
        now_asked.version = 5;
        now_asked.read += 1;
        now_asked.readings = 50;
        now_asked.keep_in_mind = vec!["Near a school".into()];
        now_asked.ends_at += TimeDelta::days(30);
        now_asked.most = None;
        mission.title = "My flat".into();
        assert!(draft.follow(&mission, &now_asked, &zone()));
        assert_eq!((&*draft.title, draft.readings), ("My flat", 50));
        assert_eq!(draft.day, "2027-04-29");
        // What was typed here stays, the amount with its currency, and no sentence is lost.
        assert_eq!(draft.question, "Three rooms");
        assert_eq!((&*draft.amount, &*draft.currency), ("1300", "XYZ"));
        assert_eq!(draft.sentences, "No ground floor\nNear a school");
        let change = draft.change(now(), &zone()).unwrap().expect("a change");
        assert_eq!(
            change.payload(),
            json!({"id": "m", "from": 5, "question": "Three rooms",
                "most": {"amount": 1300, "currency": "XYZ"},
                "keepInMind": ["No ground floor", "Near a school"]})
        );
        assert!(!draft.follow(&mission, &now_asked, &zone()), "it is known");
    }

    /// A change whose answer was lost comes back as what is asked now.
    #[test]
    fn ones_own_change_is_not_another_devices() {
        let (mission, asked) = known();
        let mut draft = Draft::of(&mission, &asked, &zone());
        draft.sentences = "A lift\nNo ground floor\n".into();
        draft.minutes = 60;
        let mut now_asked = asked.clone();
        now_asked.version = 5;
        now_asked.keep_in_mind.push("No ground floor".into());
        now_asked.every_minutes = 60;
        assert!(!draft.follow(&mission, &now_asked, &zone()));
        assert_eq!(draft.change(now(), &zone()), Ok(None));
    }

    /// The server keeps a text without the spaces around it, and a figure as a figure.
    #[test]
    fn ones_own_change_is_known_however_it_was_typed() {
        let (mut mission, asked) = known();
        let mut draft = Draft::of(&mission, &asked, &zone());
        draft.title = "My  flat ".into();
        draft.question = " Three rooms ".into();
        draft.amount = "1300.0".into();
        draft.day = "2027-4-30".into();
        let mut now_asked = asked.clone();
        now_asked.version = 5;
        mission.title = "My flat".into();
        now_asked.question = "Three rooms".into();
        now_asked.most.as_mut().unwrap().amount = 1300.0;
        now_asked.ends_at = Utc.with_ymd_and_hms(2027, 4, 30, 22, 59, 59).unwrap();
        assert!(!draft.follow(&mission, &now_asked, &zone()));
        assert_eq!(draft.change(now(), &zone()), Ok(None));
        // A space that is being typed stays when something else changes.
        let mut later = now_asked.clone();
        later.read += 1;
        assert!(!draft.follow(&mission, &later, &zone()));
        assert_eq!(draft.title, "My  flat ");
    }

    /// What the server made of the yes of `draft`.
    fn made_of(draft: &Draft) -> (Mission, Asked) {
        let mut made = sent(make(draft));
        let (mut mission, _) = known();
        mission.title = made["title"].as_str().unwrap().into();
        made["version"] = json!(1);
        (mission, Asked::read(&made).expect("what was asked"))
    }

    #[test]
    fn a_yes_whose_answer_was_lost_leaves_a_form_that_changes_the_mission() {
        let mut said = titled(&filled());
        said.address = "HTTPS://Flats.Example/lyon#top".into();
        said.day = "2027-01-31".into();
        said.sentences = "A  lift\n".into();
        let (mission, asked) = made_of(&said);
        let after = |typed: fn(&mut Draft)| {
            let mut draft = said.clone();
            typed(&mut draft);
            assert!(draft.is_of(&asked));
            assert!(!draft.was_made(&said, &mission, &asked, &zone()));
            assert_eq!(draft.editing(), Some(said.id()));
            let change = draft.change(now(), &zone()).expect("it can be sent");
            change.map(|change| change.payload())
        };
        assert_eq!(after(|_| {}), None, "nothing was typed since");
        assert_eq!(
            after(|draft| draft.question = "Three rooms".into()),
            Some(json!({"id": said.id(), "from": 1, "question": "Three rooms"}))
        );
        // The first day of all is another than the one of the yes.
        assert_eq!(
            after(|draft| draft.day = "2027-03-30".into()),
            Some(json!({"id": said.id(), "endsAt": "2027-03-30T22:59:59.000Z"}))
        );
    }

    /// Another device changed the mission before this one knew that it was made: that is not undone.
    #[test]
    fn what_was_changed_elsewhere_after_a_lost_yes_stays() {
        let said = titled(&filled());
        let (mission, mut asked) = made_of(&said);
        asked.version = 2;
        asked.question = "Three rooms".into();
        asked.keep_in_mind = vec!["A lift".into()];
        let mut draft = said.clone();
        draft.was_made(&said, &mission, &asked, &zone());
        assert_eq!(draft.change(now(), &zone()), Ok(None));
        let mut draft = said.clone();
        draft.readings = 50;
        assert!(draft.was_made(&said, &mission, &asked, &zone()));
        assert_eq!(draft.question, "Three rooms");
        let change = draft.change(now(), &zone()).unwrap().expect("a change");
        assert_eq!(change.payload(), json!({"id": said.id(), "readings": 50}));
        let mut draft = said.clone();
        draft.question = "Four rooms".into();
        assert!(draft.was_made(&said, &mission, &asked, &zone()));
        let change = draft.change(now(), &zone()).unwrap().expect("a change");
        assert_eq!(
            change.payload(),
            json!({"id": said.id(), "from": 2, "question": "Four rooms"})
        );
    }

    #[test]
    fn another_address_after_a_lost_answer_is_of_another_mission() {
        let mut draft = titled(&filled());
        let (_, asked) = made_of(&draft);
        let id = draft.id().to_owned();
        for (address, is_of) in [
            ("flats.example/paris", false),
            ("flats.exam", false),
            ("", false),
            ("https://flats.example/lyon", true),
        ] {
            draft.address = address.into();
            assert_eq!(draft.is_of(&asked), is_of, "{address}");
        }
        draft.is_for_another();
        assert!(draft.id() != id && draft.editing().is_none());
    }
}
