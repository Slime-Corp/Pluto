//! What an open mission shows beside its line: what was asked of it, its items by where they stand, its
//! journal, and what its page shows now when that is no longer the list.
//!
//! The server gives fifty rows at a time, and a version that is another one after each change. An open
//! section is asked for again when the version is another than the one that it was read at, as far as
//! it had been read, and what is known stays in view until all of that came. One request at a time for
//! each section: a mission at work changes often.

use std::collections::HashSet;

use chrono::{DateTime, Utc};
use serde_json::Value;

use super::mission::{Ask, Asked, Batch, Counts, Entry, Item, ListRead, Mission, Standing, State};
use super::{LOST, UNREADABLE};

/// The most rows that a section goes on to: a longer one would only be slow.
const MOST_BATCHES: usize = 20;

pub const KEEP: &str = "Yes, this is my list";
pub const OTHER: &str = "The page may have moved its list, or shows another one. Until you say so, nothing on it is \
                         read. This is what it shows now:";
pub const MODEL: &str =
    "The Bot has another model than the one that you agreed to. This one can take its place:";
pub const TOO_MANY: &str = "Only the newest 1,000 are shown.";
/// What is said once [`Page::keep`] has the page read again.
pub const READ_AGAIN: &str = "What its page showed was read more than ten minutes ago. It is read again: say yes to what it shows now.";

/// What cannot be taken back, and is asked about first.
#[derive(Clone, Debug, PartialEq)]
pub enum Final {
    End,
    Erase,
    /// An item, by its number and its title.
    EraseItem(u64, String),
}

impl Final {
    /// The question, for the mission `title`.
    pub fn title(&self, title: &str) -> String {
        match self {
            Self::End => "End this mission?".into(),
            Self::Erase => format!("Erase \u{201c}{title}\u{201d}?"),
            Self::EraseItem(..) => "Erase this item?".into(),
        }
    }

    /// What it does.
    pub fn about(&self) -> String {
        match self {
            Self::End => {
                "It looks no more, for good. What it found stays here until you erase it.".into()
            }
            Self::Erase => {
                "What was asked, what it found and what it told you are erased from the server. This cannot \
                 be undone."
                    .into()
            }
            Self::EraseItem(_, title) => format!(
                "\u{201c}{title}\u{201d} is erased, with what was read and said of it. It is not shown again, \
                 even while the list has it."
            ),
        }
    }

    /// The word of the yes to it.
    pub fn button(&self) -> &'static str {
        match self {
            Self::End => "End it",
            Self::Erase | Self::EraseItem(..) => "Erase it",
        }
    }

    /// What the yes asks of the server, for the mission `id`.
    pub fn ask(self, id: &str) -> Ask {
        let id = id.to_owned();
        match self {
            Self::End => Ask::Set {
                id,
                state: State::Ended,
            },
            Self::Erase => Ask::Erase(id),
            Self::EraseItem(item, _) => Ask::EraseItem { id, item },
        }
    }
}

/// Rows on their way: those that came so far, and the version that they were asked at.
#[derive(Clone, Debug, PartialEq)]
struct Coming<T> {
    version: u64,
    rows: Vec<T>,
    batches: usize,
}

/// A section: its rows as they were last read whole.
#[derive(Clone, Debug, PartialEq)]
pub struct Shelf<T> {
    pub is_open: bool,
    pub rows: Vec<T>,
    /// Others can be shown.
    pub has_more: bool,
    /// Others are there, and are too many to be shown.
    pub is_cut: bool,
    /// Why it could not be read again.
    pub failure: Option<String>,
    /// The version that `rows` or `failure` came at.
    read_at: Option<u64>,
    /// How many batches of fifty the person asked for.
    wanted: usize,
    coming: Option<Coming<T>>,
    asking: bool,
}

impl<T: Clone> Shelf<T> {
    fn new(is_open: bool) -> Self {
        Self {
            is_open,
            rows: Vec::new(),
            has_more: false,
            is_cut: false,
            failure: None,
            read_at: None,
            wanted: 1,
            coming: None,
            asking: false,
        }
    }

    /// Nothing of it came yet.
    pub fn is_unread(&self) -> bool {
        self.read_at.is_none() && self.rows.is_empty()
    }

    /// Whether the person waits for the rows that they asked for.
    pub fn goes_on(&self) -> bool {
        self.coming
            .as_ref()
            .is_some_and(|coming| coming.batches > 0)
    }

    /// The row before which to ask, `id` being that of one; `None` when nothing is to be asked now.
    fn next(&mut self, version: u64, id: impl Fn(&T) -> u64) -> Option<Option<u64>> {
        if !self.is_open || self.asking {
            return None;
        }
        if self.coming.is_none() && self.read_at != Some(version) {
            self.coming = Some(Coming {
                version,
                rows: Vec::new(),
                batches: 0,
            });
        }
        let coming = self.coming.as_ref()?;
        self.asking = true;
        Some(coming.rows.last().map(id))
    }

    fn take(&mut self, batch: Result<Batch<T>, &str>, id: impl Fn(&T) -> u64) {
        self.asking = false;
        let Some(mut coming) = self.coming.take() else {
            return;
        };
        let batch = match batch {
            Ok(batch) => batch,
            // It is asked for again with the next connection.
            Err(LOST) => return,
            Err(why) => {
                self.failure = Some(why.to_owned());
                self.read_at = Some(coming.version);
                return;
            }
        };
        coming.batches += 1;
        // An empty one would have the same asked for over and over.
        let goes_on = batch.has_more && !batch.rows.is_empty();
        // Each is there once, whatever the server says: a screen tells them apart by their numbers.
        let mut there: HashSet<u64> = coming.rows.iter().map(&id).collect();
        let news = batch.rows.into_iter().filter(|row| there.insert(id(row)));
        coming.rows.extend(news);
        if goes_on && coming.batches < self.wanted {
            self.coming = Some(coming);
            return;
        }
        self.read_at = Some(coming.version);
        self.has_more = goes_on && coming.batches < MOST_BATCHES;
        self.is_cut = goes_on && !self.has_more;
        self.rows = coming.rows;
        self.failure = None;
    }

    fn go_further(&mut self) {
        let Some(version) = self.read_at else {
            return;
        };
        if !self.has_more || self.coming.is_some() {
            return;
        }
        if self.failure.is_some() {
            // The rows in view are of an earlier version than the one that could not be read: more of
            // them would mix the two.
            self.read_at = None;
        } else {
            self.coming = Some(Coming {
                version,
                rows: self.rows.clone(),
                batches: self.wanted,
            });
        }
        self.wanted += 1;
    }

    /// What was read may be old, and the versions of another run of the server say nothing of it.
    fn cut(&mut self) {
        (self.read_at, self.coming, self.failure) = (None, None, None);
    }
}

/// What the page of a mission shows now, once it is no longer its list.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Shown {
    /// Nothing asks for it.
    #[default]
    Unasked,
    Asked,
    Read(ListRead),
    Failed(String),
}

/// An open mission.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub id: String,
    asked: Shelf<Asked>,
    sections: Vec<(Standing, Shelf<Item>)>,
    journal: Shelf<Entry>,
    shown: Shown,
}

impl Page {
    /// What the person has to look at is open.
    pub fn new(id: &str) -> Self {
        let is_open = |standing: &Standing| {
            matches!(
                standing,
                Standing::Suits | Standing::Check | Standing::Unjudged
            )
        };
        let sections = Standing::ALL.map(|standing| {
            let shelf = Shelf::new(is_open(&standing));
            (standing, shelf)
        });
        Self {
            id: id.to_owned(),
            asked: Shelf::new(true),
            sections: sections.into(),
            journal: Shelf::new(false),
            shown: Shown::Unasked,
        }
    }

    pub fn asked(&self) -> Option<&Asked> {
        self.asked.rows.first()
    }

    /// Why what was asked could not be read, when it is not known.
    pub fn failure(&self) -> Option<&str> {
        self.asked.failure.as_deref()
    }

    /// The items by where they stand, how many there are, by `counts`, and what a part says when it is empty.
    /// The parts that are empty most of the time are left out until they hold something.
    pub fn parts(
        &self,
        counts: Counts,
    ) -> impl Iterator<Item = (&Standing, u64, &'static str, &Shelf<Item>)> {
        self.sections.iter().filter_map(move |(standing, shelf)| {
            let count = counts.of(standing);
            let is_seldom = matches!(standing, Standing::Unjudged | Standing::Waiting);
            if is_seldom && count == 0 && shelf.rows.is_empty() {
                return None;
            }
            let none = match standing {
                Standing::Suits => "Nothing yet.",
                _ => "Nothing.",
            };
            Some((standing, count, none, shelf))
        })
    }

    pub fn journal(&self) -> &Shelf<Entry> {
        &self.journal
    }

    pub fn shown(&self) -> &Shown {
        &self.shown
    }

    fn section(&mut self, standing: &Standing) -> Option<&mut Shelf<Item>> {
        let mut sections = self.sections.iter_mut();
        sections.find_map(|(one, shelf)| (one == standing).then_some(shelf))
    }

    pub fn toggle(&mut self, standing: &Standing) {
        if let Some(shelf) = self.section(standing) {
            shelf.is_open = !shelf.is_open;
        }
    }

    pub fn toggle_journal(&mut self) {
        self.journal.is_open = !self.journal.is_open;
    }

    /// Fifty more of a section.
    pub fn go_further(&mut self, standing: &Standing) {
        if let Some(shelf) = self.section(standing) {
            shelf.go_further();
        }
    }

    pub fn go_further_in_the_journal(&mut self) {
        self.journal.go_further();
    }

    /// Has what could not be read asked for again.
    pub fn retry(&mut self) {
        let again = |failure: &Option<String>, read_at: &mut Option<u64>| {
            if failure.is_some() {
                *read_at = None;
            }
        };
        again(&self.asked.failure, &mut self.asked.read_at);
        again(&self.journal.failure, &mut self.journal.read_at);
        for (_, shelf) in &mut self.sections {
            again(&shelf.failure, &mut shelf.read_at);
        }
    }

    /// The person says that what its page shows now is still its list. Too old to be said yes to, it is read
    /// again instead, and nothing is to be sent.
    pub fn keep(&mut self, now: DateTime<Utc>) -> Option<Ask> {
        match &self.shown {
            Shown::Read(read) if !read.is_old(now) => Some(Ask::KeepPage(self.id.clone())),
            _ => {
                self.look_again();
                None
            }
        }
    }

    /// Has what the page of the mission shows now read again.
    pub fn look_again(&mut self) {
        if self.shown != Shown::Asked {
            self.shown = Shown::Unasked;
        }
    }

    /// The connection dropped, after its requests were said to be lost.
    pub fn cut(&mut self) {
        self.asked.cut();
        self.journal.cut();
        for (_, shelf) in &mut self.sections {
            shelf.cut();
        }
        if self.shown == Shown::Asked {
            self.shown = Shown::Unasked;
        }
    }

    /// What is to be asked now, `mission` being its line in the state: each is to be sent, once.
    pub fn asks(&mut self, mission: &Mission) -> Vec<Ask> {
        let mut asks = Vec::new();
        if !mission.can_be_read() {
            return asks;
        }
        let (id, version) = (&self.id, mission.version);
        if self.asked.next(version, |_| 0).is_some() {
            asks.push(Ask::Asked(id.clone()));
        }
        for (standing, shelf) in &mut self.sections {
            if let Some(before) = shelf.next(version, |item| item.id) {
                asks.push(Ask::Items {
                    id: id.clone(),
                    standing: standing.clone(),
                    before,
                });
            }
        }
        if let Some(before) = self.journal.next(version, |entry| entry.id) {
            asks.push(Ask::Journal {
                id: id.clone(),
                before,
            });
        }
        match (mission.asks_about_its_page(), &self.shown) {
            (true, Shown::Unasked) => {
                self.shown = Shown::Asked;
                asks.push(Ask::Page(id.clone()));
            }
            (false, Shown::Read(_) | Shown::Failed(_)) => self.shown = Shown::Unasked,
            _ => {}
        }
        asks
    }

    /// Takes the answer to one of [`Self::asks`], which came at `now`; that of another mission's is dropped.
    pub fn take(&mut self, ask: &Ask, result: &Result<Value, String>, now: DateTime<Utc>) {
        if ask.mission() != Some(&self.id) {
            return;
        }
        let result = result.as_ref().map_err(String::as_str);
        match ask {
            Ask::Asked(_) => {
                let read = result.and_then(|answer| Asked::read(answer).ok_or(UNREADABLE));
                let read = read.map(|asked| Batch {
                    rows: vec![asked],
                    has_more: false,
                });
                self.asked.take(read, |_| 0);
            }
            Ask::Items { standing, .. } => {
                let read = result.and_then(|answer| Batch::<Item>::read(answer).ok_or(UNREADABLE));
                if let Some(shelf) = self.section(standing) {
                    shelf.take(read, |item| item.id);
                }
            }
            Ask::Journal { .. } => {
                let read = result.and_then(|answer| Batch::<Entry>::read(answer).ok_or(UNREADABLE));
                self.journal.take(read, |entry| entry.id);
            }
            Ask::Page(_) => {
                self.shown = match result.map(|answer| ListRead::read(answer, now)) {
                    Ok(Some(read)) => Shown::Read(read),
                    Ok(None) => Shown::Failed(UNREADABLE.into()),
                    Err(LOST) => Shown::Unasked,
                    Err(why) => Shown::Failed(why.to_owned()),
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::{Duration, TimeZone};
    use serde_json::json;

    use super::super::State;
    use super::*;

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 30, 10, 0, 0).unwrap()
    }

    fn mission(version: u64, halt: &str) -> Mission {
        let line = json!({"id": "m", "title": "Flat", "state": "active", "version": version,
            "halt": {"kind": halt}, "counts": {"suits": 120}});
        let line = if halt.is_empty() {
            json!({"id": "m", "title": "Flat", "state": "active", "version": version,
                "counts": {"suits": 120}})
        } else {
            line
        };
        let state = State::read(&json!({ "missions": [line] })).expect("a state");
        state.missions.expect("missions").remove(0)
    }

    /// The batch before `before` of a list whose newest item is `newest`.
    fn items(newest: u64, before: Option<u64>) -> Result<Value, String> {
        let from = before.map_or(newest, |before| before - 1);
        let ids: Vec<u64> = (1..=from).rev().take(50).collect();
        let has_more = ids.last().is_some_and(|last| *last > 1);
        let items: Vec<Value> = ids
            .iter()
            .map(|id| json!({"id": id, "standing": "suits", "text": format!("Flat {id}")}))
            .collect();
        Ok(match has_more {
            true => json!({"items": items, "hasMore": true}),
            false => json!({ "items": items }),
        })
    }

    fn answer(page: &mut Page, asks: &[Ask], newest: u64) {
        for ask in asks {
            let answer = match ask {
                Ask::Items {
                    standing: Standing::Suits,
                    before,
                    ..
                } => items(newest, *before),
                Ask::Items { .. } => Ok(json!({"items": []})),
                Ask::Journal { .. } => Ok(json!({"lines": [{"id": 1, "what": "looked",
                    "at": "2026-12-30T10:00:00Z", "detail": "3 read, 3 new"}]})),
                Ask::Page(_) => Ok(json!({"url": "https://a.example/", "count": 2, "first": []})),
                _ => Ok(
                    json!({"version": 1, "url": "https://a.example/", "question": "Two rooms",
                    "keepInMind": [], "everyMinutes": 60, "readings": 20, "read": 3,
                    "model": {"instanceId": "i", "model": "m"},
                    "endsAt": "2027-03-30T10:00:00Z"}),
                ),
            };
            page.take(ask, &answer, now());
        }
    }

    /// Answers all that is asked until nothing is.
    fn settle(page: &mut Page, mission: &Mission, newest: u64) -> usize {
        for asked in 0..100 {
            let asks = page.asks(mission);
            if asks.is_empty() {
                return asked;
            }
            answer(page, &asks, newest);
        }
        panic!("it never stops asking");
    }

    fn suits(page: &Page) -> &Shelf<Item> {
        &page.sections[0].1
    }

    #[test]
    fn what_is_open_is_asked_for_once_and_again_when_it_changed() {
        let mut page = Page::new("m");
        let first = mission(1, "");
        let asks = page.asks(&first);
        let methods: Vec<_> = asks.iter().map(Ask::method).collect();
        let items = "bot.missionItems";
        assert_eq!(methods, ["bot.mission", items, items, items]);
        assert_eq!(page.asks(&first), [], "each is on its way");
        assert!(suits(&page).is_unread());
        answer(&mut page, &asks, 3);
        assert_eq!(settle(&mut page, &first, 3), 0);
        assert_eq!(suits(&page).rows.len(), 3);
        assert_eq!(page.asked().map(|asked| asked.readings), Some(20));
        assert_eq!(settle(&mut page, &mission(2, ""), 4), 1);
        assert_eq!(suits(&page).rows.len(), 4);
        page.toggle_journal();
        let asks = page.asks(&mission(2, ""));
        assert_eq!(asks.len(), 1, "what is known is not asked for again");
        answer(&mut page, &asks, 4);
        assert_eq!(page.journal().rows[0].says, "3 read, 3 new");
        // Closed, it is not kept up to date.
        page.toggle_journal();
        let asks = page.asks(&mission(3, ""));
        assert!(!asks.iter().any(|ask| matches!(ask, Ask::Journal { .. })));
    }

    #[test]
    fn fifty_more_come_under_the_others_and_stay_when_it_changes() {
        let mut page = Page::new("m");
        let first = mission(1, "");
        settle(&mut page, &first, 120);
        assert_eq!(suits(&page).rows.len(), 50);
        assert!(suits(&page).has_more);
        page.go_further(&Standing::Suits);
        page.go_further(&Standing::Suits);
        assert!(suits(&page).goes_on());
        assert_eq!(
            settle(&mut page, &first, 120),
            1,
            "the second press is the first"
        );
        assert_eq!(suits(&page).rows.len(), 100);
        page.go_further(&Standing::Suits);
        settle(&mut page, &first, 120);
        let ids: Vec<u64> = suits(&page).rows.iter().map(|item| item.id).collect();
        assert_eq!(ids, (1..=120).rev().collect::<Vec<_>>());
        assert!(!suits(&page).has_more);
        // A new one comes: what is in view stays until all of it was read again.
        let changed = mission(2, "");
        let asks = page.asks(&changed);
        answer(&mut page, &asks, 121);
        assert_eq!(suits(&page).rows.len(), 120);
        settle(&mut page, &changed, 121);
        assert_eq!(suits(&page).rows.len(), 121);
    }

    /// The rows in view are of the version before: more of the one that failed would be mixed with them.
    #[test]
    fn fifty_more_after_a_failure_reads_all_of_it_again() {
        let mut page = Page::new("m");
        settle(&mut page, &mission(1, ""), 120);
        let second = mission(2, "");
        for ask in page.asks(&second) {
            page.take(&ask, &Err("The disk is full".into()), now());
        }
        assert_eq!(suits(&page).rows.len(), 50);
        page.go_further(&Standing::Suits);
        page.go_further(&Standing::Suits);
        assert!(suits(&page).failure.is_some(), "nothing was read yet");
        settle(&mut page, &second, 125);
        let ids: Vec<u64> = suits(&page).rows.iter().map(|item| item.id).collect();
        assert_eq!(ids, (26..=125).rev().collect::<Vec<_>>());
        assert_eq!(suits(&page).failure, None);
    }

    /// A screen tells the rows apart by their numbers: twice the same would stop the phone's.
    #[test]
    fn an_item_that_is_sent_twice_is_there_once() {
        let mut page = Page::new("m");
        let ask = page
            .asks(&mission(1, ""))
            .into_iter()
            .find(|ask| matches!(ask, Ask::Items { standing, .. } if *standing == Standing::Suits));
        let one = json!({"id": 9, "standing": "suits", "text": "Two rooms"});
        let answer = Ok(json!({"items": [one, one]}));
        page.take(&ask.expect("what suits is asked for"), &answer, now());
        assert_eq!(suits(&page).rows.len(), 1);
    }

    #[test]
    fn a_part_that_is_too_long_says_so() {
        let mut page = Page::new("m");
        let first = mission(1, "");
        settle(&mut page, &first, 1200);
        for _ in 0..30 {
            page.go_further(&Standing::Suits);
            settle(&mut page, &first, 1200);
        }
        let shelf = suits(&page);
        assert_eq!((shelf.rows.len(), shelf.has_more), (1000, false));
        assert!(shelf.is_cut);
        settle(&mut page, &mission(2, ""), 1000);
        assert!(!suits(&page).is_cut);
    }

    #[test]
    fn a_change_while_it_is_read_has_it_read_again() {
        let mut page = Page::new("m");
        let asks = page.asks(&mission(1, ""));
        assert_eq!(page.asks(&mission(2, "")), []);
        answer(&mut page, &asks, 3);
        assert_eq!(settle(&mut page, &mission(2, ""), 5), 1);
        assert_eq!(suits(&page).rows.len(), 5);
    }

    #[test]
    fn a_failure_is_said_and_not_insisted_on() {
        let mut page = Page::new("m");
        let first = mission(1, "");
        for ask in page.asks(&first) {
            page.take(&ask, &Err("The disk is full".into()), now());
        }
        assert_eq!(page.asks(&first), []);
        assert_eq!(page.failure(), Some("The disk is full"));
        assert_eq!(suits(&page).failure.as_deref(), Some("The disk is full"));
        page.retry();
        settle(&mut page, &first, 3);
        assert_eq!((page.failure(), &suits(&page).failure), (None, &None));
        // An answer that cannot be read is a failure too, and what was known stays.
        for ask in page.asks(&mission(2, "")) {
            page.take(&ask, &Ok(json!("no answer")), now());
        }
        assert_eq!(suits(&page).failure.as_deref(), Some(UNREADABLE));
        assert_eq!((suits(&page).rows.len(), page.asked().is_some()), (3, true));
    }

    /// Another run of the server counts its versions from the start.
    #[test]
    fn a_new_connection_has_all_that_is_open_asked_for_again() {
        let mut page = Page::new("m");
        let first = mission(1, "");
        settle(&mut page, &first, 3);
        let asks = page.asks(&mission(2, ""));
        for ask in &asks {
            page.take(ask, &Err(LOST.into()), now());
        }
        page.cut();
        assert_eq!(page.failure(), None, "it is asked again");
        assert_eq!(suits(&page).rows.len(), 3, "what is known stays");
        assert_eq!(settle(&mut page, &first, 4), 1);
        assert_eq!(suits(&page).rows.len(), 4);
    }

    #[test]
    fn what_the_page_shows_now_is_asked_for_once_while_the_question_stands() {
        let mut page = Page::new("m");
        let is_page = |asks: &[Ask]| {
            asks.iter()
                .filter(|ask| matches!(ask, Ask::Page(_)))
                .count()
        };
        let asking = mission(1, "other");
        let asks = page.asks(&asking);
        assert_eq!(is_page(&asks), 1);
        assert_eq!(page.shown(), &Shown::Asked);
        answer(&mut page, &asks, 1);
        assert!(matches!(page.shown(), Shown::Read(read) if read.count == 2));
        assert_eq!(is_page(&page.asks(&mission(2, "other"))), 0);
        page.look_again();
        let asks = page.asks(&asking);
        assert_eq!(is_page(&asks), 1);
        page.take(
            &Ask::Page("m".into()),
            &Err("It answered 500".into()),
            now(),
        );
        assert_eq!(page.shown(), &Shown::Failed("It answered 500".into()));
        page.asks(&mission(3, ""));
        assert_eq!(page.shown(), &Shown::Unasked, "the question is answered");
    }

    #[test]
    fn the_yes_is_to_what_was_just_read() {
        let mut page = Page::new("m");
        let asking = mission(1, "other");
        assert_eq!(page.keep(now()), None, "nothing was shown yet");
        settle(&mut page, &asking, 1);
        let yes = Some(Ask::KeepPage("m".into()));
        assert_eq!(page.keep(now() + Duration::minutes(9)), yes);
        assert_eq!(page.keep(now() + Duration::minutes(11)), None);
        assert_eq!(page.shown(), &Shown::Unasked);
        assert!(matches!(&page.asks(&asking)[..], [Ask::Page(_)]));
    }

    #[test]
    fn nothing_is_asked_of_a_file_that_cannot_be_read() {
        let state = json!({"missions": [{"id": "m", "state": "unreadable", "version": 1,
            "halt": {"kind": "file", "why": "It is damaged."}}]});
        let state = State::read(&state).expect("a state");
        let mission = &state.missions.expect("missions")[0];
        assert_eq!(Page::new("m").asks(mission), []);
    }

    /// A server that follows several lists answers more than is known here: it is shown all the same, and what does not
    /// say which list it is of is refused, which changes nothing.
    #[test]
    fn a_mission_of_two_lists_is_shown_by_the_first() {
        let answers: Value =
            serde_json::from_str(include_str!("mission/two-lists.json")).expect("the answers");
        let line = |name: &str| {
            let state = State::read(&json!({"missions": [answers[name].clone()]}));
            let missions = state.expect("a state").missions.expect("missions");
            missions.into_iter().next().expect("a mission")
        };
        let stands = |name: &str| line(name).stands(false, &|_| "then".into()).says;
        assert_eq!(
            stands("answers"),
            "Answers. Harbour.example: it can be read now, and what it shows waits for your yes."
        );
        assert_eq!(stands("judged"), "Last look then, next then");
        let mission = line("other");
        let mut page = Page::new(&mission.id);
        page.toggle_journal();
        let settle = |page: &mut Page, mission: &Mission| {
            for ask in page.asks(mission) {
                let answer = match &ask {
                    Ask::Asked(_) => Ok(answers["asked"].clone()),
                    Ask::Items {
                        standing: Standing::Suits,
                        ..
                    } => Ok(answers["items"].clone()),
                    Ask::Items { .. } => Ok(json!({"items": []})),
                    Ask::Journal { .. } => Ok(answers["journal"].clone()),
                    _ => Err(answers["page"].as_str().expect("why").to_owned()),
                };
                page.take(&ask, &answer, now());
            }
        };
        settle(&mut page, &mission);
        let asked = page.asked().expect("what was asked").clone();
        assert_eq!(asked.url, "https://homes.example/rent/rivermouth");
        let ids: Vec<u64> = suits(&page).rows.iter().map(|item| item.id).collect();
        assert_eq!(ids, [3, 2, 1], "those of both lists");
        assert_eq!(page.journal().rows.len(), 6);
        let refused = "This mission follows several lists, and this does not say which one it is of. Update the client.";
        assert_eq!(page.shown(), &Shown::Failed(refused.into()));
        assert_eq!(page.failure(), None);
        // Nothing was shown: there is no yes to send, and all that was there stays.
        assert_eq!(page.keep(now()), None);
        settle(&mut page, &mission);
        assert_eq!(page.asked(), Some(&asked));
        assert_eq!(suits(&page).rows.len(), 3);
    }

    /// A mission of terms is of a kind that is not known here: it is shown as one that found no item, and all else of it
    /// is there, the page that asks for a yes too.
    #[test]
    fn a_mission_of_terms_is_shown_without_a_fault() {
        let answers: Value =
            serde_json::from_str(include_str!("mission/terms.json")).expect("the answers");
        let line = |name: &str| {
            let state = State::read(&json!({"missions": [answers[name].clone()]}));
            let missions = state.expect("a state").missions.expect("missions");
            missions.into_iter().next().expect("a mission")
        };
        for name in ["quiet", "told"] {
            let mission = line(name);
            assert_eq!(mission.title, "Plans of Rivermouth");
            let stands = mission.stands(false, &|_| "then".into());
            assert_eq!(stands.says, "Last look then, next then");
            assert!(!stands.is_wrong);
            assert_eq!(mission.found(), None);
        }
        let mission = line("other");
        let mut page = Page::new(&mission.id);
        page.toggle_journal();
        for ask in page.asks(&mission) {
            let answer = match &ask {
                Ask::Asked(_) => answers["asked"].clone(),
                Ask::Items { .. } => answers["items"].clone(),
                Ask::Journal { .. } => answers["journal"].clone(),
                _ => answers["news"].clone(),
            };
            page.take(&ask, &Ok(answer), now());
        }
        assert_eq!(page.failure(), None);
        let asked = page.asked().expect("what was asked");
        assert_eq!(asked.url, "https://homes.example/plans");
        assert_eq!(asked.question, "Copies kept, By phone, 15 €");
        let pace = asked.pace(mission.counts.expect("the counts"));
        assert_eq!(
            pace,
            "Every day, 0 items read, 1 of 20 readings in 24 hours"
        );
        assert_eq!(suits(&page).rows, []);
        assert!(!page.journal().rows.is_empty());
        let Shown::Read(news) = page.shown() else {
            panic!("the page is shown: {:?}", page.shown());
        };
        assert_eq!(news.title.as_deref(), Some("News of the town"));
        assert!(news.is_a_list() && news.takes(asked.readings).is_none());
        assert_eq!(page.keep(now()), Some(Ask::KeepPage(mission.id.clone())));
        let terms = ListRead::read(&answers["page"], now()).expect("its rows");
        assert_eq!(terms.found(), "10 items on it.");
        assert_eq!(
            terms.first[2].0,
            "Storage › Copies kept: Seed: Not included, Grove: Not included, Forest: Included"
        );
    }

    /// A mission with a list of what the person has, and a private text: what it put apart stands nowhere here, and no more is
    /// said of it than is known. All else is shown.
    #[test]
    fn a_mission_with_something_private_is_shown_without_a_fault() {
        let answers: Value =
            serde_json::from_str(include_str!("mission/private.json")).expect("the answers");
        let line = |name: &str| {
            let state = State::read(&json!({"missions": [answers[name].clone()]}));
            let missions = state.expect("a state").missions.expect("missions");
            missions.into_iter().next().expect("a mission")
        };
        for (name, found) in [("listed", Some("1 to check")), ("taken", None)] {
            let mission = line(name);
            assert!(!mission.stands(false, &|_| "then".into()).is_wrong);
            assert_eq!(mission.found().as_deref(), found);
        }
        let mission = line("listed");
        let mut page = Page::new(&mission.id);
        page.toggle_journal();
        for ask in page.asks(&mission) {
            let answer = match &ask {
                Ask::Asked(_) => answers["asked"].clone(),
                Ask::Items { standing, .. } => answers["items"][standing.word()].clone(),
                _ => answers["journal"].clone(),
            };
            page.take(&ask, &Ok(answer), now());
        }
        assert_eq!(page.failure(), None);
        let asked = page.asked().expect("what was asked");
        assert_eq!(asked.keep_in_mind, ["Nothing that runs in a browser"]);
        assert_eq!(page.journal().rows.len(), 13);
        let (_, check) = &page.sections[1];
        let ids: Vec<u64> = check.rows.iter().map(|item| item.id).collect();
        assert_eq!(ids, [3]);
    }

    /// The answer about a mission that was left is not another's.
    #[test]
    fn another_missions_answer_is_dropped() {
        let mut page = Page::new("m");
        page.asks(&mission(1, ""));
        let before = page.clone();
        let other = Ask::Items {
            id: "n".into(),
            standing: Standing::Suits,
            before: None,
        };
        page.take(&other, &items(9, None), now());
        assert_eq!(page, before);
    }
}
