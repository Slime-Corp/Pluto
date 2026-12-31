//! The form that has the Bot follow something, or changes what it follows: what was typed, and what
//! it asks of the server. It says the server's limits first, in words; the server still decides.

use chrono::{DateTime, Days, NaiveDate, NaiveDateTime, NaiveTime, SecondsFormat, TimeZone, Utc};
use serde_json::{Value, json};
use url::Url;

use super::{Call, Follow, Kind};
use crate::forge::{filled, too_long};
use crate::scheduled_tasks::time_of_day;
use crate::timeline::{first_moment, parse_time};

/// The limits of the server on the texts, in characters as it counts them (UTF-16).
pub const LONGEST_TITLE: usize = 120;
pub const LONGEST_SOUGHT: usize = 200;
/// How many things it follows at most.
pub const MOST: usize = 100;

/// Why nothing more can be followed, by the one that `says` names.
pub fn full(says: &str) -> String {
    format!("{says} follows {MOST} things at most: stop following one of them first.")
}

/// How often it may look, in minutes, for the form to choose from. The least and the most that the
/// server takes are the first and the last; only the tests are looked at more than every quarter of
/// an hour.
const TIMES: [u64; 11] = [5, 10, 15, 30, 60, 120, 240, 360, 720, 1440, 10_080];
const LEAST: u64 = 15;

/// When a page is told about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    Changes,
    Shows,
    StopsShowing,
}

impl When {
    pub const ALL: [(Self, &str); 3] = [
        (Self::Changes, "It changes"),
        (Self::Shows, "It shows a text"),
        (Self::StopsShowing, "It stops showing a text"),
    ];

    fn word(self) -> &'static str {
        match self {
            Self::Changes => "changes",
            Self::Shows => "shows",
            Self::StopsShowing => "stopsShowing",
        }
    }
}

/// How often a reminder comes back: the server's word, and the form's.
pub const REPEATS: [(&str, &str); 4] = [
    ("none", "Once"),
    ("daily", "Every day"),
    ("weekdays", "On weekdays"),
    ("weekly", "Every week"),
];

/// "15 minutes", "6 hours", "1 day".
pub fn duration(minutes: u64) -> String {
    let (count, unit) = match minutes {
        m if m > 0 && m.is_multiple_of(1440) => (m / 1440, "day"),
        m if m > 0 && m.is_multiple_of(60) => (m / 60, "hour"),
        m => (m, "minute"),
    };
    format!("{count} {unit}{}", if count == 1 { "" } else { "s" })
}

/// What was typed. What a kind does not ask stays for when it is chosen again.
#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
    pub kind: Kind,
    pub title: String,
    /// The id of the thread that is chosen.
    pub thread: Option<String>,
    pub address: String,
    pub when: When,
    pub sought: String,
    pub below: String,
    pub previews: bool,
    pub repository: String,
    pub branch: String,
    /// How often it looks, once chosen; until then, what suits the kind.
    minutes: Option<u64>,
    pub text: String,
    /// In the time zone of this computer, as `2026-12-31` and `14:30`.
    pub day: String,
    pub hour: String,
    /// A word of `REPEATS`.
    pub repeat: String,
    /// What is edited, as it was, with the day and the hour that the form began with.
    before: Option<(Follow, String, String)>,
}

fn day_and_hour(at: NaiveDateTime) -> (String, String) {
    let (day, hour) = (at.format("%Y-%m-%d"), at.format("%H:%M"));
    (day.to_string(), hour.to_string())
}

impl Draft {
    /// An empty form, opened at `now` on this computer: a reminder is for tomorrow morning.
    pub fn new(now: NaiveDateTime) -> Self {
        let morning = NaiveTime::from_hms_opt(9, 0, 0).unwrap_or_default();
        let tomorrow = now.date().checked_add_days(Days::new(1));
        let (day, hour) = day_and_hour(tomorrow.unwrap_or(now.date()).and_time(morning));
        Self {
            kind: Kind::Thread,
            title: String::new(),
            thread: None,
            address: String::new(),
            when: When::Changes,
            sought: String::new(),
            below: String::new(),
            previews: false,
            repository: String::new(),
            branch: String::new(),
            minutes: None,
            text: String::new(),
            day,
            hour,
            repeat: REPEATS[0].0.into(),
            before: None,
        }
    }

    /// The form for `follow`, its times told in `zone`; `None` for what this version cannot edit.
    pub fn of<Z: TimeZone>(follow: &Follow, now: NaiveDateTime, zone: &Z) -> Option<Self> {
        let watch = &follow.watch;
        let text = |name: &str| watch[name].as_str().unwrap_or_default().to_owned();
        let mut draft = Self {
            kind: follow.kind.clone(),
            title: follow.title.clone(),
            minutes: watch["everyMinutes"].as_u64(),
            ..Self::new(now)
        };
        match follow.kind {
            Kind::Thread => draft.thread = Some(filled(&watch["threadId"])?),
            Kind::Page => {
                draft.address = text("url");
                let when = watch["when"]["type"].as_str()?;
                let mut known = When::ALL.into_iter().map(|(one, _)| one);
                draft.when = known.find(|one| one.word() == when)?;
                let sought = watch["when"]["text"].as_str();
                draft.sought = sought.unwrap_or_default().to_owned();
            }
            Kind::Price => {
                draft.address = text("url");
                draft.below = watch["below"].as_f64().map(written).unwrap_or_default();
            }
            Kind::Release => {
                draft.address = text("url");
                draft.previews = watch["previews"] == true;
            }
            Kind::Tests => {
                draft.repository = text("repository");
                draft.branch = text("branch");
            }
            Kind::Reminder => {
                draft.text = text("text");
                draft.repeat = text("repeat");
                REPEATS.iter().find(|(word, _)| *word == draft.repeat)?;
                let at = watch["at"].as_str().and_then(parse_time)?;
                let at = zone.from_utc_datetime(&at.naive_utc()).naive_local();
                (draft.day, draft.hour) = day_and_hour(at);
            }
            Kind::Summary | Kind::Asks | Kind::Idea | Kind::Unknown(_) => return None,
        }
        draft.before = Some((follow.clone(), draft.day.clone(), draft.hour.clone()));
        Some(draft)
    }

    /// What it changes; `None` for something new.
    pub fn editing(&self) -> Option<&Follow> {
        self.before.as_ref().map(|(follow, ..)| follow)
    }

    /// Whether the kind looks from time to time.
    pub fn looks(&self) -> bool {
        !matches!(self.kind, Kind::Thread | Kind::Reminder)
    }

    /// How often it looks, in minutes.
    pub fn minutes(&self) -> u64 {
        let suits = match self.kind {
            Kind::Price => 360,
            Kind::Release => 240,
            Kind::Tests => 15,
            _ => 60,
        };
        match self.minutes {
            // It was chosen for the tests, which alone go that fast.
            Some(chosen) if chosen < LEAST && self.kind != Kind::Tests => suits,
            Some(chosen) => chosen,
            None => suits,
        }
    }

    pub fn look_every(&mut self, minutes: u64) {
        self.minutes = Some(minutes);
    }

    /// The times to choose from, with the one that is chosen, whoever chose it.
    pub fn times(&self) -> Vec<u64> {
        let least = if self.kind == Kind::Tests { 0 } else { LEAST };
        let mut times: Vec<u64> = TIMES.into_iter().filter(|time| *time >= least).collect();
        let chosen = self.minutes();
        if let Err(place) = times.binary_search(&chosen) {
            times.insert(place, chosen);
        }
        times
    }

    /// The limits of the time, for the form to say.
    pub fn limits(&self) -> &'static str {
        match self.kind {
            Kind::Tests => "from 5 minutes to 7 days",
            _ => "from 15 minutes to 7 days",
        }
    }

    /// What the form asks of the server at `now`, `zone` being this computer's time zone and `name`
    /// its name, when it is known; `None` when it changes nothing, and in words what stops it.
    pub fn call<Z: TimeZone>(
        &self,
        now: DateTime<Utc>,
        zone: &Z,
        name: Option<&str>,
    ) -> Result<Option<Call>, String> {
        let title = self.title.trim();
        if too_long(title, LONGEST_TITLE) {
            return Err(format!("A name has {LONGEST_TITLE} characters at most."));
        }
        let watch = self.watch(now, zone, name)?;
        let Some(before) = self.editing() else {
            let title = (!title.is_empty()).then(|| title.to_owned());
            let id = None;
            return Ok(Some(Call::Follow { id, title, watch }));
        };
        // Emptied, it is sent so: what is followed takes its own name again.
        let title = (title != before.title).then(|| title.to_owned());
        let watch = (watch != before.watch).then_some(watch);
        let changes = title.is_some() || watch.is_some();
        let id = before.id.clone();
        Ok(changes.then_some(Call::Edit { id, title, watch }))
    }

    /// `Watch`. What an edited one has that this version does not know stays in it.
    fn watch<Z: TimeZone>(
        &self,
        now: DateTime<Utc>,
        zone: &Z,
        name: Option<&str>,
    ) -> Result<Value, String> {
        let mut watch = match self.editing() {
            Some(before) => before.watch.clone(),
            None => json!({"type": self.kind.word()}),
        };
        match self.kind {
            Kind::Thread => {
                let thread = self.thread.as_ref();
                watch["threadId"] = json!(thread.ok_or("Choose the thread to follow.")?);
            }
            Kind::Page => {
                watch["url"] = json!(address(&self.address, "page")?);
                watch["when"] = self.condition()?;
            }
            Kind::Price => {
                watch["url"] = json!(address(&self.address, "page")?);
                put(&mut watch, "below", price(&self.below)?);
            }
            Kind::Release => {
                watch["url"] = json!(address(&self.address, "repository or the feed")?);
                watch["previews"] = json!(self.previews);
            }
            Kind::Tests => {
                watch["repository"] = json!(repository(&self.repository)?);
                let branch = self.branch.trim();
                let branch = (!branch.is_empty()).then(|| json!(branch));
                put(&mut watch, "branch", branch);
            }
            Kind::Reminder => self.reminder(&mut watch, now, zone, name)?,
            Kind::Summary | Kind::Asks | Kind::Idea | Kind::Unknown(_) => {
                return Err("Pluto does not know this kind.".into());
            }
        }
        if self.looks() {
            watch["everyMinutes"] = json!(self.minutes());
        }
        Ok(watch)
    }

    fn condition(&self) -> Result<Value, String> {
        let sought = self.sought.trim();
        if self.when == When::Changes {
            return Ok(json!({"type": self.when.word()}));
        }
        if sought.is_empty() {
            return Err("Write the text to look for.".into());
        }
        if too_long(sought, LONGEST_SOUGHT) {
            return Err(format!(
                "The text to look for has {LONGEST_SOUGHT} characters at most."
            ));
        }
        Ok(json!({"type": self.when.word(), "text": sought}))
    }

    fn reminder<Z: TimeZone>(
        &self,
        watch: &mut Value,
        now: DateTime<Utc>,
        zone: &Z,
        name: Option<&str>,
    ) -> Result<(), String> {
        let text = self.text.trim();
        if text.is_empty() {
            return Err("Write what to remind you of.".into());
        }
        watch["text"] = json!(text);
        watch["repeat"] = json!(self.repeat);
        let kept = self.before.as_ref();
        if kept.is_some_and(|(_, day, hour)| (day, hour) == (&self.day, &self.hour)) {
            // It keeps the time zone that it was written in.
            return Ok(());
        }
        let day = NaiveDate::parse_from_str(self.day.trim(), "%Y-%m-%d");
        let day = day.map_err(|_| "Write the day as 2026-12-31.")?;
        let hour = time_of_day(&self.hour).ok_or("Write the hour as 14:30.")?;
        let hour = NaiveTime::parse_from_str(&hour, "%H:%M").map_err(|error| error.to_string())?;
        let at = first_moment(zone, &day.and_time(hour));
        let at = at.ok_or("This hour does not exist that day: the clocks change.")?;
        let at = at.to_utc();
        if at <= now && self.repeat == REPEATS[0].0 {
            return Err("This hour has passed already.".into());
        }
        let name = name.ok_or("Pluto cannot read the time zone of this computer.")?;
        watch["at"] = json!(at.to_rfc3339_opts(SecondsFormat::Millis, true));
        watch["timeZone"] = json!(name);
        Ok(())
    }
}

/// Sets a member of an object, or takes it out.
fn put(object: &mut Value, name: &str, value: Option<Value>) {
    match (object.as_object_mut(), value) {
        (Some(object), Some(value)) => {
            object.insert(name.to_owned(), value);
        }
        (Some(object), None) => {
            object.remove(name);
        }
        (None, _) => {}
    }
}

/// A web address as it was typed, `https` standing for a scheme that was left out.
pub(super) fn address(typed: &str, what: &str) -> Result<String, String> {
    let typed = typed.trim();
    if typed.is_empty() {
        return Err(format!("Write the address of the {what}."));
    }
    let wrong = || format!("Write a whole address, such as https://example.org, for the {what}.");
    if typed.contains(char::is_whitespace) {
        return Err(wrong());
    }
    let whole = match typed.contains("://") {
        true => typed.to_owned(),
        // A first word without a dot is no host: a name, or a scheme of another kind.
        false => match typed.split(['/', ':']).next() {
            Some(host) if host.contains('.') => format!("https://{typed}"),
            _ => return Err(wrong()),
        },
    };
    let read = Url::parse(&whole).map_err(|_| wrong())?;
    match matches!(read.scheme(), "http" | "https") && read.has_host() {
        true => Ok(whole),
        false => Err(wrong()),
    }
}

/// The two parts of a price such as "1,299": a thousand and more for some, a little over one for
/// others.
fn thousands(price: &str) -> Option<(&str, &str)> {
    let parts = price.split_once([',', '.'])?;
    (parts.0 != "0" && parts.1.len() == 3).then_some(parts)
}

/// `amount` as the form takes it back.
pub(super) fn written(amount: f64) -> String {
    let price = amount.to_string();
    match thousands(&price) {
        Some(_) => price + "0",
        None => price,
    }
}

/// The amount under which a price is told; none for any change.
pub(super) fn price(typed: &str) -> Result<Option<Value>, String> {
    let typed = typed.trim();
    if typed.is_empty() {
        return Ok(None);
    }
    let amount: Option<f64> = typed.replace(',', ".").parse().ok();
    let amount = amount.filter(|amount| amount.is_finite() && *amount > 0.0);
    let amount = amount.ok_or("Write the price as a number, such as 600 or 599.90.")?;
    if let Some((whole, rest)) = thousands(typed) {
        return Err(format!(
            "{typed} could be two prices: write {whole}{rest}, or {whole}.{rest}0."
        ));
    }
    // A whole number goes as one: it is then what the server sent of it before.
    let whole = amount.fract() == 0.0 && amount < 1e15;
    Ok(Some(match whole {
        true => json!(amount as u64),
        false => json!(amount),
    }))
}

/// `owner/name`, from that or from the repository's address on GitHub.
fn repository(typed: &str) -> Result<String, String> {
    let typed = typed.trim().trim_end_matches('/');
    let own = ["https://github.com/", "http://github.com/", "github.com/"];
    let name = own.iter().find_map(|start| typed.strip_prefix(start));
    let name = name.unwrap_or(typed).trim_end_matches(".git");
    let part = |part: &str| {
        let known = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.');
        !part.is_empty() && part.chars().all(known)
    };
    match name.split_once('/') {
        Some((owner, own)) if part(owner) && part(own) => Ok(name.to_owned()),
        _ => Err("Write the repository as owner/name, as GitHub does.".into()),
    }
}

#[cfg(test)]
mod tests {
    use chrono::{FixedOffset, MappedLocalTime};

    use super::super::State;
    use super::*;

    const ZONE: &str = "Europe/Paris";

    fn paris() -> FixedOffset {
        FixedOffset::east_opt(3600).expect("an offset")
    }

    fn now() -> DateTime<Utc> {
        parse_time("2026-12-26T10:00:00Z").expect("a time")
    }

    fn draft(kind: Kind) -> Draft {
        let here = now().with_timezone(&paris()).naive_local();
        Draft {
            kind,
            ..Draft::new(here)
        }
    }

    fn call(draft: &Draft) -> Result<Option<Call>, String> {
        draft.call(now(), &paris(), Some(ZONE))
    }

    fn watch(draft: &Draft) -> Value {
        let call = call(draft).expect("nothing stops it").expect("a call");
        call.payload()["watch"].clone()
    }

    fn refusal(draft: &Draft) -> String {
        call(draft).expect_err("something stops it")
    }

    fn follow(watch: Value) -> Follow {
        let follow = json!({"id": "f", "title": "Mine", "state": "same", "watch": watch});
        let state = State::read(&json!({ "follows": [follow] })).expect("a state");
        state.follows.into_iter().next().expect("the follow")
    }

    fn edit(watch: Value) -> Draft {
        let here = now().with_timezone(&paris()).naive_local();
        Draft::of(&follow(watch), here, &paris()).expect("a form")
    }

    /// Every kind as the contract writes it, with what the form proposes.
    #[test]
    fn each_kind_asks_what_the_contract_says() {
        let mut thread = draft(Kind::Thread);
        thread.thread = Some("t1".into());
        assert_eq!(watch(&thread), json!({"type": "thread", "threadId": "t1"}));

        let mut page = draft(Kind::Page);
        page.address = " example.org/releases ".into();
        let changes = json!({"type": "page", "url": "https://example.org/releases",
            "when": {"type": "changes"}, "everyMinutes": 60});
        assert_eq!(watch(&page), changes);
        page.when = When::StopsShowing;
        page.sought = " Sold out ".into();
        let gone = json!({"type": "stopsShowing", "text": "Sold out"});
        assert_eq!(watch(&page)["when"], gone);

        let mut price = draft(Kind::Price);
        price.address = "http://shop.example/tv?id=4".into();
        let any = json!({"type": "price", "url": "http://shop.example/tv?id=4",
            "everyMinutes": 360});
        assert_eq!(watch(&price), any);
        price.below = "599,90".into();
        assert_eq!(watch(&price)["below"], json!(599.9));
        price.below = "600.0".into();
        assert_eq!(watch(&price)["below"], json!(600));

        let mut release = draft(Kind::Release);
        release.address = "https://github.com/pingdotgg/t3code".into();
        release.previews = true;
        let expected = json!({"type": "release", "url": "https://github.com/pingdotgg/t3code",
            "previews": true, "everyMinutes": 240});
        assert_eq!(watch(&release), expected);

        let mut tests = draft(Kind::Tests);
        tests.repository = "https://github.com/owner/na.me.git".into();
        let expected = json!({"type": "tests", "repository": "owner/na.me", "everyMinutes": 15});
        assert_eq!(watch(&tests), expected);
        tests.branch = "main".into();
        assert_eq!(watch(&tests)["branch"], "main");

        let mut reminder = draft(Kind::Reminder);
        reminder.text = "Call the garage".into();
        let expected = json!({"type": "reminder", "text": "Call the garage",
            "at": "2026-12-27T08:00:00.000Z", "timeZone": ZONE, "repeat": "none"});
        assert_eq!(watch(&reminder), expected, "tomorrow at nine, here");
        reminder.title = " Garage ".into();
        let call = call(&reminder).expect("nothing stops it").expect("a call");
        assert_eq!(call.payload()["title"], "Garage");
        assert_eq!(call.payload().get("id"), None);
    }

    #[test]
    fn what_the_server_would_refuse_is_said_first() {
        assert_eq!(
            refusal(&draft(Kind::Thread)),
            "Choose the thread to follow."
        );
        let mut page = draft(Kind::Page);
        assert_eq!(refusal(&page), "Write the address of the page.");
        for wrong in [
            "releases",
            "owner/name",
            "file:///etc/passwd",
            "mailto:a@b.example",
            "https://",
            "example.org/a page",
            "https://exa mple.org",
            "ftp://example.org",
        ] {
            page.address = wrong.into();
            let said = refusal(&page);
            assert!(said.starts_with("Write a whole address"), "{wrong}: {said}");
        }
        page.address = "https://example.org".into();
        page.when = When::Shows;
        assert_eq!(refusal(&page), "Write the text to look for.");
        page.sought = "é".repeat(200);
        assert_eq!(watch(&page)["when"]["text"], "é".repeat(200));
        page.sought.push('x');
        let said = "The text to look for has 200 characters at most.";
        assert_eq!(refusal(&page), said);
        page.sought = "x".into();
        page.title = "é".repeat(121);
        assert_eq!(refusal(&page), "A name has 120 characters at most.");

        let mut price = draft(Kind::Price);
        price.address = "https://shop.example".into();
        for wrong in ["cheap", "-3", "0", "NaN", "inf", "1 000", "6e400"] {
            price.below = wrong.into();
            let said = "Write the price as a number, such as 600 or 599.90.";
            assert_eq!(refusal(&price), said, "{wrong}");
        }
        price.below = "1,299".into();
        let said = "1,299 could be two prices: write 1299, or 1.2990.";
        assert_eq!(refusal(&price), said);
        for (sure, amount) in [("1.2990", 1.299), ("0.005", 0.005), ("12.5", 12.5)] {
            price.below = sure.into();
            assert_eq!(watch(&price)["below"], json!(amount), "{sure}");
        }
        let mut tests = draft(Kind::Tests);
        for wrong in [
            "",
            "name",
            "a/b/c",
            "a/",
            "/b",
            "a b/c",
            "https://gitlab.com/a/b",
        ] {
            tests.repository = wrong.into();
            let said = "Write the repository as owner/name, as GitHub does.";
            assert_eq!(refusal(&tests), said, "{wrong}");
        }
    }

    #[test]
    fn a_reminder_says_what_is_wrong_with_its_time() {
        let mut reminder = draft(Kind::Reminder);
        assert_eq!(refusal(&reminder), "Write what to remind you of.");
        reminder.text = "x".into();
        for wrong in ["", "tomorrow", "2026-02-30", "31/12/2026"] {
            reminder.day = wrong.into();
            assert_eq!(
                refusal(&reminder),
                "Write the day as 2026-12-31.",
                "{wrong}"
            );
        }
        reminder.day = "2026-12-26".into();
        for wrong in ["", "noon", "24:00", "9h"] {
            reminder.hour = wrong.into();
            assert_eq!(refusal(&reminder), "Write the hour as 14:30.", "{wrong}");
        }
        // It is eleven here.
        reminder.hour = "11:00".into();
        assert_eq!(refusal(&reminder), "This hour has passed already.");
        reminder.repeat = "daily".into();
        assert_eq!(watch(&reminder)["at"], "2026-12-26T10:00:00.000Z");
        reminder.repeat = "none".into();
        reminder.hour = "11:01".into();
        assert_eq!(watch(&reminder)["at"], "2026-12-26T10:01:00.000Z");
        reminder.hour = "9:05".into();
        reminder.day = "2026-12-27".into();
        assert_eq!(watch(&reminder)["at"], "2026-12-27T08:05:00.000Z");
    }

    /// A zone where the clocks change at every hour, and make this of it.
    #[derive(Clone)]
    struct Changing(MappedLocalTime<FixedOffset>);

    impl TimeZone for Changing {
        type Offset = FixedOffset;

        fn from_offset(offset: &FixedOffset) -> Self {
            Self(MappedLocalTime::Single(*offset))
        }

        fn offset_from_local_date(&self, _: &NaiveDate) -> MappedLocalTime<FixedOffset> {
            self.0
        }

        fn offset_from_local_datetime(&self, _: &NaiveDateTime) -> MappedLocalTime<FixedOffset> {
            self.0
        }

        fn offset_from_utc_date(&self, _: &NaiveDate) -> FixedOffset {
            paris()
        }

        fn offset_from_utc_datetime(&self, _: &NaiveDateTime) -> FixedOffset {
            paris()
        }
    }

    #[test]
    fn an_hour_that_the_clocks_leave_out_is_said() {
        let mut reminder = draft(Kind::Reminder);
        reminder.text = "x".into();
        let said = reminder.call(now(), &Changing(MappedLocalTime::None), Some(ZONE));
        let expected = "This hour does not exist that day: the clocks change.";
        assert_eq!(said, Err(expected.into()));
        let said = reminder.call(now(), &paris(), None);
        let expected = "Pluto cannot read the time zone of this computer.";
        assert_eq!(said, Err(expected.into()));
    }

    /// In autumn, Paris shows 02:30 twice: summer's comes first. chrono gives winter's first.
    #[test]
    fn an_hour_that_comes_twice_is_the_first() {
        let mut reminder = draft(Kind::Reminder);
        reminder.text = "x".into();
        reminder.day = "2027-10-31".into();
        reminder.hour = "02:30".into();
        let hours = |hours: i32| FixedOffset::east_opt(hours * 3600).expect("an offset");
        for (one, other) in [(1, 2), (2, 1)] {
            let zone = Changing(MappedLocalTime::Ambiguous(hours(one), hours(other)));
            let call = reminder.call(now(), &zone, Some(ZONE));
            let call = call.expect("a request").expect("something to ask");
            assert_eq!(call.payload()["watch"]["at"], "2027-10-31T00:30:00.000Z");
        }
    }

    #[test]
    fn the_time_of_each_look_stays_within_the_limits() {
        let mut one = draft(Kind::Tests);
        assert_eq!((one.minutes(), one.times()[0]), (15, 5));
        one.look_every(5);
        assert_eq!(one.minutes(), 5);
        // The other kinds do not go that fast.
        one.kind = Kind::Page;
        assert_eq!((one.minutes(), one.times()[0]), (60, 15));
        one.look_every(720);
        one.kind = Kind::Price;
        assert_eq!(one.minutes(), 720, "it was chosen, and suits both");
        assert_eq!(one.times().last(), Some(&10_080));
        for (minutes, said) in [
            (0, "0 minutes"),
            (1, "1 minute"),
            (45, "45 minutes"),
            (60, "1 hour"),
            (90, "90 minutes"),
            (360, "6 hours"),
            (1440, "1 day"),
            (10_080, "7 days"),
        ] {
            assert_eq!(duration(minutes), said);
        }
    }

    /// Editing sends what changed and nothing else.
    #[test]
    fn an_edit_sends_what_changed() {
        let page = json!({"type": "page", "url": "https://a.example/", "when": {"type": "shows",
            "text": "Open"}, "everyMinutes": 47, "later": [1]});
        let same = edit(page.clone());
        assert_eq!(
            (same.address.as_str(), same.sought.as_str()),
            ("https://a.example/", "Open")
        );
        assert!(same.times().contains(&47), "an agent chose it");
        assert_eq!(call(&same), Ok(None));
        let mut renamed = same.clone();
        renamed.title = "Other".into();
        let sent = call(&renamed).expect("nothing stops it").expect("a call");
        assert_eq!(sent.payload(), json!({"id": "f", "title": "Other"}));
        renamed.title = "  ".into();
        let sent = call(&renamed).expect("nothing stops it").expect("a call");
        assert_eq!(sent.payload(), json!({"id": "f", "title": ""}));
        let mut changed = same;
        changed.when = When::Changes;
        let sent = call(&changed).expect("nothing stops it").expect("a call");
        let expected = json!({"type": "page", "url": "https://a.example/",
            "when": {"type": "changes"}, "everyMinutes": 47, "later": [1]});
        assert_eq!(sent.payload(), json!({"id": "f", "watch": expected}));

        for watch in [
            json!({"type": "price", "url": "https://a.example/", "below": 600, "everyMinutes": 60}),
            json!({"type": "price", "url": "https://a.example/", "below": 5.25,
                "everyMinutes": 60}),
            json!({"type": "price", "url": "https://a.example/", "below": 1.799,
                "everyMinutes": 60}),
            json!({"type": "price", "url": "https://a.example/", "everyMinutes": 60}),
            json!({"type": "release", "url": "https://a.example/", "previews": false,
                "everyMinutes": 240}),
            json!({"type": "tests", "repository": "a/b", "branch": "x", "everyMinutes": 5}),
            json!({"type": "tests", "repository": "a/b", "everyMinutes": 5}),
            json!({"type": "thread", "threadId": "t"}),
            json!({"type": "reminder", "text": "x", "at": "2026-12-20T08:00:00.000Z",
                "timeZone": "Asia/Tokyo", "repeat": "weekly"}),
        ] {
            assert_eq!(call(&edit(watch.clone())), Ok(None), "{watch}");
        }
        let mut tests = edit(json!({"type": "tests", "repository": "a/b", "branch": "x",
            "everyMinutes": 5}));
        tests.branch.clear();
        assert_eq!(watch(&tests).get("branch"), None);
    }

    /// A reminder that was written elsewhere keeps its time zone until its time changes.
    #[test]
    fn a_reminder_keeps_its_own_time_zone() {
        let stored = json!({"type": "reminder", "text": "Call", "at": "2026-12-28T08:30:00.000Z",
            "timeZone": "Asia/Tokyo", "repeat": "none"});
        let mut reminder = edit(stored);
        assert_eq!((&*reminder.day, &*reminder.hour), ("2026-12-28", "09:30"));
        reminder.text = "Call back".into();
        let sent = watch(&reminder);
        assert_eq!(
            (&sent["at"], &sent["timeZone"]),
            (&json!("2026-12-28T08:30:00.000Z"), &json!("Asia/Tokyo"))
        );
        reminder.hour = "10:00".into();
        let sent = watch(&reminder);
        assert_eq!(
            (&sent["at"], &sent["timeZone"]),
            (&json!("2026-12-28T09:00:00.000Z"), &json!(ZONE))
        );
    }

    #[test]
    fn what_this_version_does_not_know_has_no_form() {
        let here = now().with_timezone(&paris()).naive_local();
        for watch in [
            json!({"type": "weather", "city": "Lyon"}),
            json!({"type": "page", "url": "https://a.example/", "when": {"type": "moves"}}),
            json!({"type": "reminder", "text": "x", "at": "2026-12-28T08:30:00Z",
                "repeat": "yearly"}),
            json!({"type": "reminder", "text": "x", "at": "soon", "repeat": "none"}),
            json!({"type": "thread"}),
            json!("x"),
            json!(null),
        ] {
            assert_eq!(
                Draft::of(&follow(watch.clone()), here, &paris()),
                None,
                "{watch}"
            );
        }
    }
}
