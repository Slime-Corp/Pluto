//! What the Bot says on the desktop. Each event is told once, from one run of the client to the
//! next: at the start and after a connection came back, all that is new makes one alert; several
//! notices that arrive together make one; and a thread whose end or whose request the client told by
//! itself is not told again.
//!
//! The server sends a thread's news twice, in the list of threads and in the Bot's notices, in no
//! order that a client can count on. So a notice about a thread waits a little for the client's own
//! alert, which may itself wait (`notifications::Scanner`), and what arrived with it waits too. What
//! arrives later has a wait of its own, and a cut makes every wait start over: the list of threads
//! may come back after the Bot's state.
//!
//! What is new is what has a higher number than the last notice that came. The server starts its
//! numbers again when its data is put back to an earlier day, and in a run where its Bot is off or
//! its list could not be read. The last notice is then no longer there under its number, and what is
//! new is what the server wrote later than that one: both times are its own.

use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};

use super::{Kind, Notice, State};
use crate::timeline::parse_time;

/// How long a thread's notice waits for the client to tell the same: a little more than the client
/// itself waits before it tells some ends.
pub const GRACE: Duration = Duration::from_secs(6);
/// What the client told of a thread stands for all that happened to it until then, and a little
/// after: a notice bears the server's time, and what was told this machine's. Two machines that
/// keep their clocks set differ by less than a second, and by a few when one of them has not been
/// set for a while; the Bot may also write its notice a moment after the end that the client saw.
/// Longer, it would hide what the thread does next while the client keeps quiet about it.
const MARGIN: TimeDelta = TimeDelta::seconds(10);
/// Of how many threads what was told is kept: as many as the notices that the server keeps, each of
/// which may be about another one.
const MOST_TOLD: usize = 200;
/// How many titles an alert about several notices has.
const TITLES: usize = 3;

/// What a click on an alert opens.
#[derive(Clone, Debug, PartialEq)]
pub enum Opens {
    Bot,
    Mission(String),
    Thread(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Alert {
    pub title: String,
    pub body: String,
    /// Something went wrong.
    pub bad: bool,
    pub opens: Opens,
}

/// What there is to tell now.
#[derive(Debug, PartialEq)]
pub enum Telling {
    Nothing,
    /// To ask again in this time, or as soon as anything changes.
    Later(Duration),
    /// To ask again at once: something else may wait.
    Now(Alert),
}

/// What was told so far. The clock of its waits is the caller's: the time since any moment, the
/// same each time.
#[derive(Debug, Default)]
pub struct Teller {
    /// The last notice that came: its number, and when the server wrote it.
    heard: Option<(u64, Option<DateTime<Utc>>)>,
    /// Since when each of those that came and are not told yet waits, by its number.
    waits: BTreeMap<u64, Duration>,
    /// The state stopped coming: the waits start over with the next one.
    cut: bool,
    /// When the client itself last told of each thread.
    told: HashMap<String, DateTime<Utc>>,
}

impl Teller {
    /// At `at`, the client tells of the thread `id` by itself, or has it on the screen.
    pub fn told(&mut self, id: &str, at: DateTime<Utc>) {
        self.told.insert(id.to_owned(), at);
        if self.told.len() > MOST_TOLD {
            let oldest = self.told.iter().min_by_key(|(_, at)| **at);
            if let Some(oldest) = oldest.map(|(id, _)| id.clone()) {
                self.told.remove(&oldest);
            }
        }
    }

    /// Goes on from what another run `saved`; from nothing when it is null, or cannot be read.
    pub fn restore(&mut self, saved: &Value) {
        let at = saved["at"].as_str().and_then(parse_time);
        self.heard = saved["seq"].as_u64().map(|seq| (seq, at));
        let waits = saved["waits"].as_array().into_iter().flatten();
        // Since a time to come: their wait is a whole one again.
        let waits = waits.filter_map(|seq| Some((seq.as_u64()?, Duration::MAX)));
        self.waits = waits.collect();
    }

    /// What the next run needs to go on from here, `state` being the last that came; null before
    /// the first notice.
    pub fn saved(&self, state: &State) -> Value {
        let Some((seq, at)) = self.heard else {
            return Value::Null;
        };
        let waits = state.notices.iter().filter(|notice| {
            // The client may have told of its thread since.
            self.waits.contains_key(&notice.seq) && !self.was_told(notice)
        });
        let waits: Vec<u64> = waits.map(|notice| notice.seq).collect();
        json!({"seq": seq, "at": at.map(|at| at.to_rfc3339()), "waits": waits})
    }

    /// Everything in `state` is before the eyes of the user.
    pub fn seen(&mut self, state: &State) {
        self.hear(state);
        self.waits.clear();
    }

    fn hear(&mut self, state: &State) {
        if let Some(last) = state.notices.last() {
            self.heard = Some((last.seq, last.at));
        }
    }

    /// The state comes no more, for now.
    pub fn cut(&mut self) {
        self.cut = true;
    }

    /// What to tell of `state` at `now`, once: what is returned to tell is told. Nothing is said of
    /// the threads that are `in_sight`.
    pub fn tell(&mut self, state: &State, now: Duration, in_sight: &[String]) -> Telling {
        let mut notices = state.notices.iter();
        let numbers_go_on = notices.any(|notice| self.heard == Some((notice.seq, notice.at)));
        let is_new = |notice: &Notice| match self.heard {
            Some((seq, _)) if numbers_go_on => notice.seq > seq,
            // Those of the same time came with the last one. One without a time is told: twice is
            // better than never.
            Some((_, last)) => notice.at.zip(last).is_none_or(|(at, last)| at > last),
            None => true,
        };
        let since = |notice: &Notice| match self.waits.get(&notice.seq) {
            // A clock set back makes a wait start over, not last as long as it went back.
            Some(since) if !self.cut => Some((*since).min(now)),
            Some(_) => Some(now),
            None => is_new(notice).then_some(now),
        };
        // Those that came together, by when they came.
        let mut waiting: BTreeMap<Duration, Vec<&Notice>> = BTreeMap::new();
        for notice in &state.notices {
            if let Some(since) = since(notice)
                && !notice.read
                && !self.was_told(notice)
                && !is_of(notice, in_sight)
            {
                waiting.entry(since).or_default().push(notice);
            }
        }
        let mut due = Vec::new();
        let mut waits = BTreeMap::new();
        let mut next: Option<Duration> = None;
        for (since, notices) in waiting {
            let of_a_thread = notices.iter().any(|notice| thread_of(notice).is_some());
            let until = if of_a_thread { since + GRACE } else { since };
            let left = until.saturating_sub(now);
            if left.is_zero() {
                due.extend(notices);
            } else {
                next = Some(next.map_or(left, |next| next.min(left)));
                waits.extend(notices.iter().map(|notice| (notice.seq, since)));
            }
        }
        due.sort_by_key(|notice| notice.seq);
        self.hear(state);
        self.waits = waits;
        self.cut = false;
        match (alert(&due, state), next) {
            (Some(alert), _) => Telling::Now(alert),
            (None, Some(left)) => Telling::Later(left),
            (None, None) => Telling::Nothing,
        }
    }

    /// Whether what `notice` says is what the client told of its thread. One without a time is told:
    /// twice is better than never.
    fn was_told(&self, notice: &Notice) -> bool {
        let told = thread_of(notice).and_then(|id| self.told.get(id));
        told.zip(notice.at)
            .is_some_and(|(told, at)| at <= *told + MARGIN)
    }
}

fn is_of(notice: &Notice, threads: &[String]) -> bool {
    thread_of(notice).is_some_and(|id| threads.iter().any(|thread| thread == id))
}

/// The thread whose news a notice brings.
fn thread_of(notice: &Notice) -> Option<&str> {
    let of_a_thread = notice.kind == Kind::Thread;
    notice.thread.as_deref().filter(|_| of_a_thread)
}

/// One alert for all of `new`, which `state` holds, the newest last.
fn alert(new: &[&Notice], state: &State) -> Option<Alert> {
    let (last, others) = new.split_last()?;
    if others.is_empty() {
        let mission = state.mission_of(last);
        let thread = last.thread.clone();
        return Some(Alert {
            title: last.title.clone(),
            body: last.text.clone(),
            bad: last.bad,
            // An idea is read before the thread that it is about.
            opens: match (&last.kind, mission) {
                (Kind::Idea, _) => Opens::Bot,
                (_, Some(mission)) => Opens::Mission(mission.id.clone()),
                _ => thread.map_or(Opens::Bot, Opens::Thread),
            },
        });
    }
    let newest = new.iter().rev().take(TITLES);
    let mut lines: Vec<String> = newest.map(|notice| notice.title.clone()).collect();
    if let Some(more) = new.len().checked_sub(TITLES).filter(|more| *more > 0) {
        lines.push(format!("and {more} more"));
    }
    Some(Alert {
        title: format!("{} has {} things to tell you", state.says(), new.len()),
        body: lines.join("\n"),
        bad: new.iter().any(|notice| notice.bad),
        opens: Opens::Bot,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn notice(seq: u64, kind: &str) -> Value {
        written(seq, kind, 0)
    }

    /// A notice that the server writes at `second`.
    fn written(seq: u64, kind: &str, second: u32) -> Value {
        let mut notice = json!({"id": format!("n{seq}"), "seq": seq, "kind": kind,
            "at": hour(second).to_rfc3339(), "title": format!("Title {seq}"), "text": format!("Text {seq}"),
            "bad": false});
        if kind == "thread" {
            notice["threadId"] = json!(format!("t{seq}"));
        }
        notice
    }

    /// So many seconds after ten o'clock.
    fn hour(second: u32) -> DateTime<Utc> {
        let ten: DateTime<Utc> = "2026-12-26T10:00:00Z".parse().expect("a time");
        ten + TimeDelta::seconds(second.into())
    }

    fn state(notices: &[Value], read_through: u64) -> State {
        let state = json!({"notices": notices, "readThrough": read_through});
        State::read(&state).expect("a state")
    }

    fn at(seconds: f64) -> Duration {
        Duration::from_secs_f64(seconds)
    }

    fn told(title: &str, body: &str, opens: Opens) -> Telling {
        Telling::Now(Alert {
            title: title.into(),
            body: body.into(),
            bad: false,
            opens,
        })
    }

    fn one(seq: u64) -> Telling {
        told(&format!("Title {seq}"), &format!("Text {seq}"), Opens::Bot)
    }

    /// The notice of the thread of the same number.
    fn of_thread(seq: u64) -> Telling {
        let opens = Opens::Thread(format!("t{seq}"));
        told(&format!("Title {seq}"), &format!("Text {seq}"), opens)
    }

    fn several(count: usize, lines: &str) -> Telling {
        let title = format!("The Bot has {count} things to tell you");
        told(&title, lines, Opens::Bot)
    }

    /// Nothing is in sight.
    fn tell(teller: &mut Teller, state: &State, seconds: f64) -> Telling {
        teller.tell(state, at(seconds), &[])
    }

    #[test]
    fn a_new_notice_is_told_once() {
        let mut teller = Teller::default();
        let first = state(&[notice(1, "page")], 0);
        assert_eq!(tell(&mut teller, &first, 0.0), one(1));
        assert_eq!(tell(&mut teller, &first, 1.0), Telling::Nothing);
        let next = state(&[notice(1, "page"), notice(2, "price")], 0);
        assert_eq!(tell(&mut teller, &next, 2.0), one(2));
        assert_eq!(tell(&mut teller, &next, 90.0), Telling::Nothing);
    }

    #[test]
    fn what_was_read_elsewhere_is_not_told() {
        let mut teller = Teller::default();
        let read = state(&[notice(1, "page"), notice(2, "page")], 2);
        assert_eq!(tell(&mut teller, &read, 0.0), Telling::Nothing);
        let third = state(&[notice(2, "page"), notice(3, "page")], 2);
        assert_eq!(tell(&mut teller, &third, 1.0), one(3));
        // By itself, whatever is before it.
        let mut alone = notice(5, "page");
        alone["read"] = json!(true);
        let both = state(&[notice(3, "page"), notice(4, "page"), alone], 0);
        assert_eq!(tell(&mut teller, &both, 1.5), one(4));
        // It may be read while it waits.
        let mut teller = Teller::default();
        let ended = state(&[notice(1, "thread")], 0);
        assert_eq!(tell(&mut teller, &ended, 0.0), Telling::Later(GRACE));
        let read = state(&[notice(1, "thread")], 1);
        assert_eq!(tell(&mut teller, &read, 2.0), Telling::Nothing);
        assert_eq!(tell(&mut teller, &read, 9.0), Telling::Nothing);
    }

    /// At the start, at the return of a connection, or in one change.
    #[test]
    fn several_at_once_make_one_alert() {
        let notices: Vec<Value> = (1..=5).map(|seq| notice(seq, "release")).collect();
        let lines = "Title 5\nTitle 4\nTitle 3\nand 1 more";
        let told = tell(&mut Teller::default(), &state(&notices, 1), 0.0);
        assert_eq!(told, several(4, lines));
        let told = tell(&mut Teller::default(), &state(&notices, 3), 0.0);
        assert_eq!(told, several(2, "Title 5\nTitle 4"));
        let mut one_bad = notices.clone();
        one_bad[3]["bad"] = json!(true);
        let told = tell(&mut Teller::default(), &state(&one_bad, 1), 0.0);
        assert!(matches!(told, Telling::Now(Alert { bad: true, .. })));
    }

    /// Only while the mission is there: that of an erased one has nothing else to open.
    #[test]
    fn what_a_mission_tells_opens_it() {
        let of = |seq, missions: Value| {
            let mut notice = notice(seq, "page");
            notice["missions"] = missions;
            notice
        };
        let opened = |notices: &[Value]| {
            let state = json!({"notices": notices, "readThrough": 0, "missions": [{"id": "m1"}, {"id": "m2"}]});
            let state = State::read(&state).expect("a state");
            match tell(&mut Teller::default(), &state, 0.0) {
                Telling::Now(alert) => alert.opens,
                other => panic!("{other:?}"),
            }
        };
        assert_eq!(opened(&[of(1, json!(["m1"]))]), Opens::Mission("m1".into()));
        assert_eq!(opened(&[of(1, json!(["gone"]))]), Opens::Bot);
        assert_eq!(opened(&[of(1, json!(["m1", "m2"]))]), Opens::Bot);
        let two = [of(1, json!(["m1"])), of(2, json!(["m1"]))];
        assert_eq!(opened(&two), Opens::Bot);
    }

    #[test]
    fn a_thread_that_the_client_told_is_not_told_again() {
        // The list of threads comes first, then the notice.
        let mut teller = Teller::default();
        teller.told("t1", hour(0));
        let ended = state(&[notice(1, "thread")], 0);
        assert_eq!(tell(&mut teller, &ended, 10.2), Telling::Nothing);
        assert_eq!(tell(&mut teller, &ended, 60.0), Telling::Nothing);

        // Or the notice, then the list, before the wait is over.
        let mut teller = Teller::default();
        assert_eq!(tell(&mut teller, &ended, 10.0), Telling::Later(GRACE));
        assert_eq!(tell(&mut teller, &ended, 14.0), Telling::Later(at(2.0)));
        teller.told("t1", hour(5));
        assert_eq!(tell(&mut teller, &ended, 15.0), Telling::Nothing);
        assert_eq!(tell(&mut teller, &ended, 60.0), Telling::Nothing);
    }

    /// The notice may come long after: the connection was cut meanwhile. The server's clock may be
    /// a little ahead, and nothing hides what the thread does next.
    #[test]
    fn what_the_client_told_is_known_by_its_time() {
        for (written_at, telling) in [
            (0, Telling::Nothing),
            (100, Telling::Nothing),
            (110, Telling::Nothing),
            (111, Telling::Later(GRACE)),
            (3000, Telling::Later(GRACE)),
        ] {
            let mut teller = Teller::default();
            teller.told("t1", hour(100));
            let ended = state(&[written(1, "thread", written_at)], 0);
            assert_eq!(tell(&mut teller, &ended, 4000.0), telling, "{written_at}");
        }
        // Without a time, nothing says that it is the same.
        let mut teller = Teller::default();
        teller.told("t1", hour(100));
        let mut timeless = notice(1, "thread");
        timeless["at"] = json!("soon");
        let timeless = state(&[timeless], 0);
        assert_eq!(tell(&mut teller, &timeless, 0.0), Telling::Later(GRACE));
        assert_eq!(tell(&mut teller, &timeless, 6.0), of_thread(1));
    }

    /// What was told is kept for as many threads as the server has notices, the last ones.
    #[test]
    fn what_was_told_is_kept_for_the_last_threads() {
        let mut teller = Teller::default();
        for place in 1..=MOST_TOLD as u32 + 50 {
            teller.told(&format!("t{place}"), hour(place));
        }
        assert_eq!(teller.told.len(), MOST_TOLD);
        assert!(!teller.told.contains_key("t50") && teller.told.contains_key("t51"));
    }

    /// One of a project that the list leaves out, or that ended while the client was closed.
    #[test]
    fn a_thread_that_the_client_says_nothing_of_is_told() {
        let mut teller = Teller::default();
        teller.told("t9", hour(0));
        let ended = state(&[notice(1, "thread")], 0);
        assert_eq!(tell(&mut teller, &ended, 10.0), Telling::Later(GRACE));
        assert_eq!(tell(&mut teller, &ended, 16.0), of_thread(1));
        assert_eq!(tell(&mut teller, &ended, 17.0), Telling::Nothing);
    }

    /// Those that come together wait together, and go at once when no thread is left among them.
    #[test]
    fn what_comes_with_a_thread_waits_with_it() {
        let all = [notice(1, "thread"), notice(2, "page"), notice(3, "thread")];
        let all = state(&all, 0);
        let mut teller = Teller::default();
        assert_eq!(tell(&mut teller, &all, 0.0), Telling::Later(GRACE));
        assert_eq!(tell(&mut teller, &all, 4.0), Telling::Later(at(2.0)));
        let lines = "Title 3\nTitle 2\nTitle 1";
        assert_eq!(tell(&mut teller, &all, 6.0), several(3, lines));
        let mut teller = Teller::default();
        assert_eq!(tell(&mut teller, &all, 0.0), Telling::Later(GRACE));
        teller.told("t1", hour(1));
        teller.told("t3", hour(1));
        assert_eq!(tell(&mut teller, &all, 1.0), one(2));
        assert_eq!(tell(&mut teller, &all, 9.0), Telling::Nothing);
    }

    /// What comes later neither shortens the wait of the first nor has it for its own.
    #[test]
    fn each_notice_waits_its_own_time() {
        let mut teller = Teller::default();
        let mut notices = vec![notice(1, "thread")];
        let first = state(&notices, 0);
        assert_eq!(tell(&mut teller, &first, 0.0), Telling::Later(GRACE));
        notices.push(notice(2, "thread"));
        let both = state(&notices, 0);
        assert_eq!(tell(&mut teller, &both, 4.0), Telling::Later(at(2.0)));
        // A page waits for nothing, and leaves the threads to their time.
        notices.push(notice(3, "page"));
        let three = state(&notices, 0);
        assert_eq!(tell(&mut teller, &three, 5.0), one(3));
        assert_eq!(tell(&mut teller, &three, 5.0), Telling::Later(at(1.0)));
        assert_eq!(tell(&mut teller, &three, 6.0), of_thread(1));
        assert_eq!(tell(&mut teller, &three, 6.0), Telling::Later(at(4.0)));
        teller.told("t2", hour(9));
        assert_eq!(tell(&mut teller, &three, 9.0), Telling::Nothing);
        assert_eq!(tell(&mut teller, &three, 60.0), Telling::Nothing);
    }

    /// The list of threads comes back a moment after the state: every wait is a whole one again.
    #[test]
    fn a_cut_makes_the_waits_start_over() {
        let mut teller = Teller::default();
        let before = state(&[notice(1, "thread"), notice(2, "page")], 0);
        assert_eq!(tell(&mut teller, &before, 0.0), Telling::Later(GRACE));
        let page = [notice(1, "thread"), notice(2, "page"), notice(3, "page")];
        assert_eq!(tell(&mut teller, &state(&page, 0), 1.0), one(3));
        teller.cut();
        let after = [&page[..], &[notice(4, "thread")]].concat();
        let after = state(&after, 0);
        assert_eq!(tell(&mut teller, &after, 90.0), Telling::Later(GRACE));
        assert_eq!(tell(&mut teller, &after, 92.0), Telling::Later(at(4.0)));
        // What was told before it is not told again.
        let lines = "Title 4\nTitle 2\nTitle 1";
        assert_eq!(tell(&mut teller, &after, 96.0), several(3, lines));
        assert_eq!(tell(&mut teller, &after, 99.0), Telling::Nothing);
    }

    #[test]
    fn what_is_on_the_screen_is_not_told() {
        let mut teller = Teller::default();
        let shown = state(&[notice(1, "page"), notice(2, "thread")], 0);
        teller.seen(&shown);
        assert_eq!(tell(&mut teller, &shown, 0.0), Telling::Nothing);
        // It may be on its way out when it is seen.
        let mut teller = Teller::default();
        assert_eq!(tell(&mut teller, &shown, 0.0), Telling::Later(GRACE));
        teller.seen(&shown);
        assert_eq!(tell(&mut teller, &shown, 6.0), Telling::Nothing);
        // A thread that is opened while its notice waits, and what is said of it later.
        let mut teller = Teller::default();
        let ended = state(&[notice(1, "thread")], 0);
        assert_eq!(tell(&mut teller, &ended, 0.0), Telling::Later(GRACE));
        let in_sight = teller.tell(&ended, at(3.0), &["t1".to_owned()]);
        assert_eq!(in_sight, Telling::Nothing);
        assert_eq!(tell(&mut teller, &ended, 60.0), Telling::Nothing);
        let mut again = notice(2, "thread");
        again["threadId"] = json!("t1");
        let again = state(&[notice(1, "thread"), again], 0);
        assert_eq!(tell(&mut teller, &again, 61.0), Telling::Later(GRACE));
    }

    /// The server's data was put back: its numbers start lower, and what comes next is new.
    #[test]
    fn numbers_that_go_back_keep_nothing_quiet() {
        let mut teller = Teller::default();
        teller.seen(&state(&[notice(90, "page")], 0));
        let back = state(&[notice(40, "page")], 40);
        assert_eq!(tell(&mut teller, &back, 1.0), Telling::Nothing);
        let next = state(&[notice(40, "page"), notice(41, "page")], 40);
        assert_eq!(tell(&mut teller, &next, 2.0), one(41));
    }

    /// The Bot is off after a restart of the server, or its list could not be read: what it says
    /// then has the first number again. The list may be back later, with what was told of it.
    #[test]
    fn numbers_that_start_again_are_told_by_their_time() {
        let list = |last: u64| -> Vec<Value> {
            let seconds = 1..=last;
            seconds
                .map(|seq| written(seq, "page", seq as u32))
                .collect()
        };
        for heard in [1, 3] {
            let mut teller = Teller::default();
            let before = state(&list(heard), 0);
            assert!(matches!(tell(&mut teller, &before, 0.0), Telling::Now(_)));
            let off = state(&[written(1, "summary", 50)], 0);
            assert_eq!(tell(&mut teller, &off, 1.0), one(1), "{heard}");
            assert_eq!(tell(&mut teller, &off, 2.0), Telling::Nothing);
            // Nothing at all says nothing of what was told.
            let empty = tell(&mut teller, &State::default(), 3.0);
            assert_eq!(empty, Telling::Nothing);
            assert_eq!(tell(&mut teller, &before, 4.0), Telling::Nothing);
            let more = [list(heard), vec![written(heard + 1, "page", 60)]].concat();
            assert_eq!(tell(&mut teller, &state(&more, 0), 5.0), one(heard + 1));
        }
        // It went back, then past the last one that was told.
        let mut teller = Teller::default();
        teller.seen(&state(&list(4), 0));
        let mut back = list(2);
        back.extend((3..=6).map(|seq| written(seq, "page", 90)));
        let lines = "Title 6\nTitle 5\nTitle 4\nand 1 more";
        assert_eq!(tell(&mut teller, &state(&back, 0), 1.0), several(4, lines));
    }

    #[test]
    fn the_next_run_goes_on_from_what_was_saved() {
        let next = |teller: &Teller, state: &State| {
            let saved = teller.saved(state).to_string();
            let mut next = Teller::default();
            next.restore(&serde_json::from_str(&saved).expect("what was saved"));
            next
        };
        // Nothing came yet: all is new.
        let first = state(&[notice(1, "thread"), notice(2, "page")], 0);
        let teller = Teller::default();
        assert_eq!(teller.saved(&State::default()), Value::Null);
        let mut teller = next(&teller, &State::default());
        assert_eq!(tell(&mut teller, &first, 50.0), Telling::Later(GRACE));
        // Both wait, a whole wait again, with what came since.
        let mut teller = next(&teller, &first);
        let third = state(
            &[notice(1, "thread"), notice(2, "page"), notice(3, "page")],
            0,
        );
        assert_eq!(tell(&mut teller, &third, 0.0), Telling::Later(GRACE));
        let lines = "Title 3\nTitle 2\nTitle 1";
        assert_eq!(tell(&mut teller, &third, 6.0), several(3, lines));
        let mut teller = next(&teller, &third);
        assert_eq!(tell(&mut teller, &third, 0.0), Telling::Nothing);
        // The client tells of the thread as it closes: it waits no more.
        let ended = [notice(3, "page"), notice(4, "thread")];
        let ended = state(&ended, 0);
        assert_eq!(tell(&mut teller, &ended, 1.0), Telling::Later(GRACE));
        teller.told("t4", hour(0));
        let mut teller = next(&teller, &ended);
        assert_eq!(tell(&mut teller, &ended, 0.0), Telling::Nothing);
        // What is kept may be damaged.
        for saved in [
            json!(5),
            json!({"seq": "x", "waits": 3}),
            json!({"waits": ["x"]}),
        ] {
            let mut teller = Teller::default();
            teller.restore(&saved);
            assert_eq!(tell(&mut teller, &ended, 0.0), Telling::Later(GRACE));
        }
    }

    #[test]
    fn an_empty_state_says_nothing() {
        let mut teller = Teller::default();
        let nothing = tell(&mut teller, &State::default(), 0.0);
        assert_eq!(nothing, Telling::Nothing);
        let nothing = tell(&mut teller, &state(&[json!({})], 0), 1.0);
        assert_eq!(nothing, Telling::Nothing);
    }

    /// The clock of a client that starts again its window.
    #[test]
    fn a_clock_set_back_makes_the_wait_start_over() {
        let mut teller = Teller::default();
        let ended = state(&[notice(1, "thread")], 0);
        assert_eq!(tell(&mut teller, &ended, 100.0), Telling::Later(GRACE));
        assert_eq!(tell(&mut teller, &ended, 5.0), Telling::Later(GRACE));
        assert_eq!(tell(&mut teller, &ended, 11.0), of_thread(1));
    }
}
