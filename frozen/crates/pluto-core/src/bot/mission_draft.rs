//! The form that has the Bot follow a list for the person, or changes what a mission asks: what was
//! typed, and what it asks of the server. The page is read first (`Draft::read`), then the person agrees
//! to what it shows (`Draft::make`). It says the server's limits first, in words; the server still decides.

use chrono::{DateTime, Months, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Utc};
use serde_json::{Map, Value, json};
use url::Url;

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

/// What is changed, as it was.
#[derive(Clone, Debug, PartialEq)]
struct Before {
    id: String,
    title: String,
    asked: Asked,
}

/// What was typed.
#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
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
    /// The day that the form began with: the end is then left as it is, or for the server to say.
    first_day: String,
    before: Option<Before>,
}

fn day_of(at: NaiveDateTime) -> String {
    at.format("%Y-%m-%d").to_string()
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
            address: String::new(),
            question: String::new(),
            amount: String::new(),
            currency: CURRENCIES[0].0.into(),
            minutes: FIRST_TIME,
            title: String::new(),
            day: day_of(end),
            readings: FIRST_READINGS,
            sentences: String::new(),
            first_day: day_of(end),
            before: None,
        }
    }

    /// The form that changes `mission`, its end told in `zone`.
    pub fn of<Z: TimeZone>(mission: &Mission, asked: &Asked, zone: &Z) -> Self {
        let ends = zone.from_utc_datetime(&asked.ends_at.naive_utc());
        let day = day_of(ends.naive_local());
        let most = asked.most.as_ref();
        Self {
            address: asked.url.clone(),
            question: asked.question.clone(),
            amount: most.map(|most| written(most.amount)).unwrap_or_default(),
            currency: most
                .map_or(CURRENCIES[0].0, |most| &most.currency)
                .to_owned(),
            minutes: asked.every_minutes,
            title: mission.title.clone(),
            readings: asked.readings,
            sentences: asked.keep_in_mind.join("\n"),
            first_day: day.clone(),
            before: Some(Before {
                id: mission.id.clone(),
                title: mission.title.clone(),
                asked: asked.clone(),
            }),
            day,
        }
    }

    /// The id of the mission that it changes; `None` for a new one.
    pub fn editing(&self) -> Option<&str> {
        self.before.as_ref().map(|before| &*before.id)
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
        let amount = price(&self.amount)?.and_then(|amount| amount.as_f64());
        Ok(amount.map(|amount| Amount {
            amount,
            currency: self.currency.clone(),
        }))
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
        let sentences = self.sentences.lines().map(str::trim);
        let sentences: Vec<String> = sentences
            .filter(|sentence| !sentence.is_empty())
            .map(str::to_owned)
            .collect();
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
        let title = self.title.trim();
        if title.is_empty() {
            return Err("Give the mission a name.".into());
        }
        if too_long(title, LONGEST_TITLE) {
            return Err(format!("A name has {LONGEST_TITLE} characters at most."));
        }
        Ok(title.to_owned())
    }

    /// The end, when another day was typed than the one that was there: that whole day is of it.
    fn end<Z: TimeZone>(&self, now: DateTime<Utc>, zone: &Z) -> Result<Option<Value>, String> {
        let day = self.day.trim();
        if day == self.first_day {
            return Ok(None);
        }
        let day = NaiveDate::parse_from_str(day, "%Y-%m-%d");
        let day = day.map_err(|_| "Write the last day as 2027-03-30.")?;
        let next = day.succ_opt().ok_or("Write the last day as 2027-03-30.")?;
        // The first hour of the next day, or the one after it where the clocks skip that one.
        let hours = (0..3).filter_map(|hour| NaiveTime::from_hms_opt(hour, 0, 0));
        let end = hours
            .filter_map(|hour| first_moment(zone, &next.and_time(hour)))
            .next();
        let end = end.ok_or("Pluto cannot read this day.")?.to_utc();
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
        let Some(Before { id, title, asked }) = &self.before else {
            return Err("There is no mission to change.".into());
        };
        let mut changes = Map::new();
        let mut put = |name: &str, value: Value| changes.insert(name.to_owned(), value);
        let named = self.named()?;
        if named != title.trim() {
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
        Ok((!changes.is_empty()).then(|| Ask::Change {
            id: id.clone(),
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
        ListRead::read(&read).expect("what was read")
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
            json!({"url": "https://flats.example/lyon", "title": "Flats in Lyon",
                "question": "Two rooms in Lyon", "most": {"amount": 900, "currency": "€"},
                "keepInMind": ["No ground floor", "A lift"], "everyMinutes": 60, "readings": 20,
                "model": {"instanceId": "claude", "model": "opus"}})
        );
        // Another end is sent, as the end of that day here.
        draft.day = "2027-01-31".into();
        assert_eq!(sent(make(&draft))["endsAt"], "2027-01-31T23:00:00.000Z");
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
        let asked = json!({"url": "https://flats.example/", "question": "Two rooms",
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
            json!({"id": "m", "readings": 50, "most": null, "endsAt": "2027-04-30T23:00:00.000Z"})
        );
        assert!(draft.asks_anew());
        let mut other = Draft::of(&mission, &asked, &zone());
        other.currency = "€".into();
        assert_eq!(
            changes(&other),
            json!({"id": "m", "most": {"amount": 1250.5, "currency": "€"}})
        );
    }
}
