//! What the Bot asks the owner's yes for: a message, a thread, something to follow, a note, a memory. The
//! server keeps each as it will be done, and does that one alone. So all of it is shown, whole:
//! nothing is cut, and what would not show, or would push the rest out of sight, is named. What
//! this version cannot show whole cannot be agreed to from here, only refused.
//!
//! A mission is only proposed: no yes is given to it here. It opens as a filled form ([`Proposal`]), where
//! the owner says yes to what its page shows.

use chrono::{DateTime, Local, Utc};
use serde_json::{Map, Value};

use super::draft::{REPEATS, duration, written};
use super::mission::Amount;
use super::mission_draft::CURRENCIES;
use super::{Follow, Kind, unknown};
use crate::forge::{filled, one_line};
use crate::timeline::parse_time;
use crate::undrawn::command_parts;

/// `BotAsk`: one act that waits for the owner.
#[derive(Clone, Debug, Hash, PartialEq)]
pub struct Ask {
    pub id: String,
    pub at: Option<DateTime<Utc>>,
    /// "Write to a thread".
    pub title: String,
    /// Why the owner is asked, in the server's words.
    pub why: String,
    /// The owner agreed, and the server is doing it.
    pub doing: bool,
    /// The thread that it is about.
    pub thread: Option<String>,
    /// All that the act holds, in the order that it is read.
    pub parts: Vec<Part>,
    /// This version knows all that the act holds: else nobody could say yes to what they saw.
    pub whole: bool,
    /// What the form of the mission that it proposes begins with; `None` for any other act.
    pub proposal: Option<Proposal>,
}

/// A mission that the Bot proposes, as its form is filled. The mission made of it has the id of its ask:
/// said yes to on two devices, it is one mission, and the ask goes with it.
#[derive(Clone, Debug, Hash, PartialEq)]
pub struct Proposal {
    pub id: String,
    pub title: String,
    pub address: String,
    pub question: String,
    /// The most that an item may cost: its figures as they are typed, and its currency.
    pub most: Option<(String, String)>,
    pub minutes: u64,
}

/// One thing that an act holds, under its name.
#[derive(Clone, Debug, Hash, PartialEq)]
pub struct Part {
    pub name: &'static str,
    pub text: String,
}

/// An act as it is read: what is taken out of it is shown, and what is left is not known here.
struct Reader {
    left: Map<String, Value>,
    parts: Vec<Part>,
    whole: bool,
}

/// `text` whole, with what would not show named in it.
fn whole(text: &str) -> String {
    let parts = command_parts(text).into_iter();
    let shown = parts.map(|(part, named)| match named {
        true => format!("[{part}]"),
        false => part.into_owned(),
    });
    shown.collect()
}

impl Reader {
    fn of(value: &Value) -> Self {
        Self {
            left: value.as_object().cloned().unwrap_or_default(),
            parts: Vec::new(),
            whole: value.is_object(),
        }
    }

    /// The field `key`, which an act of this kind always has.
    fn take(&mut self, key: &str) -> Value {
        let value = self.left.remove(key);
        self.whole &= value.is_some();
        value.unwrap_or_default()
    }

    /// The words under `key`, which an act of this kind always has.
    fn words(&mut self, key: &str) -> String {
        let value = self.take(key);
        self.whole &= value.is_string();
        value.as_str().unwrap_or_default().to_owned()
    }

    fn has(&self, key: &str) -> bool {
        self.left.contains_key(key)
    }

    fn say(&mut self, name: &'static str, text: &str) {
        let text = whole(text);
        self.parts.push(Part { name, text });
    }

    /// Shows the words under `key`.
    fn show(&mut self, name: &'static str, key: &str) {
        let words = self.words(key);
        self.say(name, &words);
    }

    /// Nothing is left that was not shown.
    fn is_whole(&self) -> bool {
        self.whole && self.left.is_empty()
    }

    fn every(&mut self) -> u64 {
        let minutes = self.take("everyMinutes").as_u64();
        self.whole &= minutes.is_some();
        let minutes = minutes.unwrap_or_default();
        self.say("Looks every", &duration(minutes));
        minutes
    }

    /// The mission that the ask `id` proposes.
    fn proposal(&mut self, id: &str) -> Proposal {
        let title = self.words("title");
        self.say("Name", &title);
        let question = self.words("question");
        self.say("What it looks for", &question);
        let address = self.words("url");
        self.say("Address", &address);
        let most = self.has("most").then(|| self.take("most"));
        let most = most.and_then(|most| {
            let mut inner = Self::of(&most);
            inner.take("amount");
            inner.words("currency");
            let most = Amount::read(&most);
            // One that the form has no word for could not be seen there.
            let known = |most: &Amount| CURRENCIES.iter().any(|(sign, _)| *sign == most.currency);
            self.whole &= inner.is_whole() && most.as_ref().is_some_and(known);
            most
        });
        if let Some(most) = &most {
            self.say("Amount at most", &most.said());
        }
        Proposal {
            id: id.to_owned(),
            title,
            address,
            question,
            most: most.map(|most| (written(most.amount), most.currency)),
            minutes: self.every(),
        }
    }

    /// What a watch looks at. Returns its kind, and the thread when it is one.
    fn watch(&mut self, watch: &Value) -> (Kind, Option<String>) {
        let mut inner = Self::of(watch);
        let kind = Kind::of(&inner.words("type"));
        let mut thread = None;
        match kind {
            Kind::Thread => thread = Some(inner.words("threadId")),
            Kind::Page => {
                inner.show("Address", "url");
                let when = inner.take("when");
                inner.when(&when);
                inner.every();
            }
            Kind::Price => {
                inner.show("Address", "url");
                if inner.has("below") {
                    let below = inner.take("below");
                    inner.whole &= below.is_number();
                    inner.say("Tells when it is under", &below.to_string());
                }
                inner.every();
            }
            Kind::Release => {
                inner.show("Address", "url");
                let previews = inner.take("previews").as_bool();
                inner.whole &= previews.is_some();
                let word = if previews == Some(true) { "Yes" } else { "No" };
                inner.say("Previews too", word);
                inner.every();
            }
            Kind::Tests => {
                inner.show("Repository", "repository");
                if inner.has("branch") {
                    inner.show("Branch", "branch");
                }
                inner.every();
            }
            Kind::Reminder => {
                inner.show("Reminder", "text");
                let at = parse_time(&inner.words("at"));
                inner.whole &= at.is_some();
                let at = at.map(|at| at.with_timezone(&Local).format("%Y-%m-%d %H:%M"));
                let at = at.map(|at| at.to_string()).unwrap_or_default();
                inner.say("On this computer's clock", &at);
                inner.show("Time zone", "timeZone");
                let repeat = inner.words("repeat");
                let known = REPEATS.iter().find(|(word, _)| *word == repeat);
                inner.whole &= known.is_some();
                inner.say("Again", known.map_or(&repeat, |(_, words)| words));
            }
            Kind::Summary | Kind::Asks | Kind::Idea | Kind::Unknown(_) => inner.whole = false,
        }
        self.whole &= inner.is_whole();
        self.parts.append(&mut inner.parts);
        (kind, thread)
    }

    /// What a page has to do to be told.
    fn when(&mut self, when: &Value) {
        let mut inner = Self::of(when);
        let (name, text) = match inner.words("type").as_str() {
            "changes" => ("Tells when", "It changes".to_owned()),
            "shows" => ("Tells when it shows", inner.words("text")),
            "stopsShowing" => ("Tells when it stops showing", inner.words("text")),
            _ => {
                inner.whole = false;
                return self.whole = false;
            }
        };
        self.say(name, &text);
        self.whole &= inner.is_whole();
    }

    /// The model of a thread to start, with its options.
    fn model(&mut self) {
        let mut inner = Self::of(&self.take("modelSelection"));
        let mut said = vec![inner.words("model"), inner.words("instanceId")];
        if inner.has("options") {
            let options = inner.take("options");
            inner.whole &= options.is_array();
            for option in options.as_array().into_iter().flatten() {
                let mut option = Self::of(option);
                let (id, value) = (option.words("id"), option.take("value"));
                let value = value
                    .as_str()
                    .map_or_else(|| value.to_string(), str::to_owned);
                said.push(format!("{id} {value}"));
                inner.whole &= option.is_whole();
            }
        }
        self.whole &= inner.is_whole();
        self.say("Model", &said.join(", "));
    }
}

impl Ask {
    /// `None` for what has no id: nothing could be answered. `follows` is what the Bot follows now.
    pub(super) fn read(value: &Value, follows: &[Follow]) -> Option<Self> {
        let id = filled(&value["id"])?;
        let mut act = Reader::of(&value["act"]);
        let kind = act.words("type");
        let mut thread = None;
        let mut proposal = None;
        let title = match kind.as_str() {
            "write" => {
                thread = Some(act.words("threadId"));
                act.show("Thread", "threadTitle");
                act.words("projectId");
                act.show("Project", "projectTitle");
                act.show("Message", "text");
                "Write to a thread".to_owned()
            }
            "start" => {
                act.words("projectId");
                act.show("Project", "projectTitle");
                act.show("Thread", "title");
                act.show("Message", "text");
                act.model();
                let mode = act.words("runtimeMode");
                let does = match mode.as_str() {
                    "approval-required" => "Asks you before each change",
                    "auto-accept-edits" => {
                        "Changes the project's files, and asks you to reach further"
                    }
                    "auto" => "Edits files and runs commands that are judged safe",
                    "full-access" => "Does anything without asking you",
                    _ => {
                        act.whole = false;
                        &mode
                    }
                };
                act.say("Its agent", does);
                "Start a thread".to_owned()
            }
            "follow" => {
                let edits = act.has("followId").then(|| act.words("followId"));
                let named = follows.iter().find(|one| Some(&one.id) == edits.as_ref());
                if let Some(follow) = named {
                    act.say("Followed now as", &follow.title);
                }
                if act.has("title") {
                    act.show("Name", "title");
                }
                let watch = act.take("watch");
                let (kind, followed) = act.watch(&watch);
                thread = followed;
                // Its own title: the name above is the one that the Bot gives it.
                if kind == Kind::Thread {
                    act.show("Thread", "threadTitle");
                }
                match (edits, kind) {
                    (Some(_), _) => "Change what it follows".to_owned(),
                    (None, Kind::Thread) => "Follow a thread".into(),
                    (None, Kind::Page) => "Follow a page".into(),
                    (None, Kind::Price) => "Follow a price".into(),
                    (None, Kind::Release) => "Follow releases".into(),
                    (None, Kind::Tests) => "Follow tests".into(),
                    (None, Kind::Reminder) => "Remind you".into(),
                    (None, _) => "Follow something".into(),
                }
            }
            "unfollow" => {
                act.words("followId");
                act.show("Followed as", "title");
                "Stop following something".into()
            }
            "note" => {
                let old = act.has("old").then(|| act.words("old"));
                let text = act.words("text");
                if let Some(old) = &old {
                    let name = if text.is_empty() {
                        "Takes out"
                    } else {
                        "In place of"
                    };
                    act.say(name, old);
                }
                if !text.is_empty() {
                    act.say("Writes", &text);
                }
                match old {
                    Some(_) => "Change its notebook".into(),
                    None => "Write in its notebook".into(),
                }
            }
            "remember" => {
                let old = act.has("memoryId").then(|| {
                    act.words("memoryId");
                    act.whole &= act.take("version").is_u64();
                    act.words("old")
                });
                let text = act.words("text");
                let title = match (&old, text.is_empty()) {
                    (Some(old), true) => {
                        act.say("Forgets", old);
                        "Forget something about you"
                    }
                    (Some(old), false) => {
                        act.say("In place of", old);
                        "Correct what it remembers"
                    }
                    (None, _) => "Remember something about you",
                };
                if !text.is_empty() {
                    act.say("Remembers", &text);
                }
                if act.has("subject") {
                    act.show("Subject", "subject");
                }
                if act.has("guessed") {
                    act.whole &= act.take("guessed") == true;
                    act.say("How it knows", "It guessed it: you did not say it");
                }
                title.into()
            }
            "mission" => {
                proposal = Some(act.proposal(&id));
                "Follow a list".into()
            }
            word => {
                act.whole = false;
                unknown(&one_line(word)).to_owned()
            }
        };
        let said = |text: &Value| one_line(text.as_str().unwrap_or_default());
        let known = |key: &String| ["id", "at", "act", "why", "doing"].contains(&key.as_str());
        let around = value.as_object().is_some_and(|ask| ask.keys().all(known));
        Some(Self {
            id,
            at: value["at"].as_str().and_then(parse_time),
            title,
            why: said(&value["why"]),
            doing: value["doing"] == true,
            thread: thread.filter(|thread| !thread.is_empty()),
            whole: around && act.is_whole(),
            parts: act.parts,
            proposal,
        })
    }

    /// What it is about, after what it does: "Write to a thread: Fix the build".
    pub fn name(&self) -> String {
        match self.parts.first() {
            Some(part) => format!("{}: {}", self.title, one_line(&part.text)),
            None => self.title.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bot::{Call, State};
    use serde_json::json;

    fn read(act: Value) -> Ask {
        let ask = json!({"id": "a", "at": "2026-12-29T10:00:00.000Z", "act": act,
            "why": "This project is not entrusted to the Bot."});
        Ask::read(&ask, &[]).expect("an ask")
    }

    fn write(text: &str) -> Value {
        json!({"type": "write", "threadId": "t1", "threadTitle": "Fix the build",
            "projectId": "p", "projectTitle": "uwui", "text": text})
    }

    fn parts(ask: &Ask) -> Vec<(&str, &str)> {
        ask.parts
            .iter()
            .map(|part| (part.name, &*part.text))
            .collect()
    }

    #[test]
    fn a_message_is_shown_whole() {
        let long = "A line that is read.\n".repeat(2_000);
        let ask = read(write(&long));
        assert_eq!(ask.title, "Write to a thread");
        assert_eq!(ask.why, "This project is not entrusted to the Bot.");
        assert_eq!(ask.thread.as_deref(), Some("t1"));
        assert_eq!(ask.name(), "Write to a thread: Fix the build");
        assert!(ask.whole && !ask.doing);
        let expected = [
            ("Thread", "Fix the build"),
            ("Project", "uwui"),
            ("Message", &long),
        ];
        assert_eq!(parts(&ask), expected);
    }

    /// The server takes such characters out: one that came all the same is not hidden.
    #[test]
    fn what_would_not_show_or_would_hide_the_rest_is_named() {
        let ask = read(write(&format!("Yes\u{202e}no{}rm -rf /", "\n".repeat(400))));
        assert_eq!(
            ask.parts[2].text,
            "Yes[U+202E]no\n[399 empty lines]\nrm -rf /"
        );
    }

    #[test]
    fn a_thread_to_start_says_its_model_and_what_its_agent_may_do() {
        let ask = read(
            json!({"type": "start", "projectId": "p", "projectTitle": "uwui",
            "title": "Glass", "text": "Look at the blur",
            "modelSelection": {"instanceId": "claude", "model": "opus",
                "options": [{"id": "effort", "value": "high"}, {"id": "fast", "value": true}]},
            "runtimeMode": "auto-accept-edits"}),
        );
        assert!(ask.whole, "{ask:?}");
        assert_eq!(ask.title, "Start a thread");
        let expected = [
            ("Project", "uwui"),
            ("Thread", "Glass"),
            ("Message", "Look at the blur"),
            ("Model", "opus, claude, effort high, fast true"),
            (
                "Its agent",
                "Changes the project's files, and asks you to reach further",
            ),
        ];
        assert_eq!(parts(&ask), expected);
    }

    #[test]
    fn what_it_wants_to_follow_is_told_with_its_address() {
        let url = "https://a.example/?q=what+it+knows";
        let ask = read(
            json!({"type": "follow", "title": "A", "watch": {"type": "page", "url": url,
            "when": {"type": "shows", "text": "Open"}, "everyMinutes": 60}}),
        );
        assert!(ask.whole, "{ask:?}");
        assert_eq!(ask.title, "Follow a page");
        let expected = [
            ("Name", "A"),
            ("Address", url),
            ("Tells when it shows", "Open"),
            ("Looks every", "1 hour"),
        ];
        assert_eq!(parts(&ask), expected);
        for (watch, title) in [
            (
                json!({"type": "price", "url": url, "below": 600, "everyMinutes": 60}),
                "Follow a price",
            ),
            (
                json!({"type": "release", "url": url, "previews": false, "everyMinutes": 60}),
                "Follow releases",
            ),
            (
                json!({"type": "tests", "repository": "a/b", "branch": "main", "everyMinutes": 5}),
                "Follow tests",
            ),
            (
                json!({"type": "reminder", "text": "Call", "at": "2026-12-31T13:00:00.000Z",
                    "timeZone": "Europe/Paris", "repeat": "daily"}),
                "Remind you",
            ),
            (
                json!({"type": "thread", "threadId": "t6"}),
                "Follow a thread",
            ),
        ] {
            let mut act = json!({"type": "follow", "watch": watch});
            if title == "Follow a thread" {
                assert!(!read(act.clone()).whole, "nobody could tell which one");
                act["threadTitle"] = json!("Glass: the blur");
            }
            let ask = read(act);
            assert_eq!((ask.whole, &*ask.title), (true, title), "{ask:?}");
        }
        let act = json!({"type": "follow", "title": "Mine", "threadTitle": "Glass: the blur",
            "watch": {"type": "thread", "threadId": "t6"}});
        let expected = [("Name", "Mine"), ("Thread", "Glass: the blur")];
        assert_eq!(parts(&read(act)), expected);
    }

    #[test]
    fn a_change_says_what_it_changes() {
        let state = State::read(&json!({
        "follows": [{"id": "f", "title": "Ticket office", "watch": {"type": "thread"}}],
        "asks": [
            {"id": "a", "act": {"type": "follow", "followId": "f", "threadTitle": "Blur",
                "watch": {"type": "thread", "threadId": "t6"}}},
            {"id": "b", "act": {"type": "unfollow", "followId": "f", "title": "Ticket office"}},
            {"id": "c", "act": {"type": "note", "old": "Tea", "text": "Coffee"}},
            {"id": "d", "act": {"type": "note", "old": "Tea", "text": ""}},
            {"id": "e", "act": {"type": "note", "text": "Tea"}},
        ]}));
        let asks = state.and_then(|state| state.asks).expect("asks");
        let names: Vec<_> = asks.iter().map(Ask::name).collect();
        let expected = [
            "Change what it follows: Ticket office",
            "Stop following something: Ticket office",
            "Change its notebook: Tea",
            "Change its notebook: Tea",
            "Write in its notebook: Tea",
        ];
        assert_eq!(names, expected);
        assert!(asks.iter().all(|ask| ask.whole));
        assert_eq!(
            parts(&asks[2]),
            [("In place of", "Tea"), ("Writes", "Coffee")]
        );
        assert_eq!(parts(&asks[3]), [("Takes out", "Tea")]);
    }

    #[test]
    fn a_memory_is_shown_with_what_it_replaces() {
        let new = read(
            json!({"type": "remember", "text": "Drinks tea", "subject": "Taste",
            "guessed": true}),
        );
        assert_eq!(new.name(), "Remember something about you: Drinks tea");
        let expected = [
            ("Remembers", "Drinks tea"),
            ("Subject", "Taste"),
            ("How it knows", "It guessed it: you did not say it"),
        ];
        assert_eq!((new.whole, parts(&new)), (true, expected.to_vec()));
        let change = |text: &str| {
            json!({"type": "remember", "memoryId": "m", "version": 2, "old": "Lives in Lyon",
                "text": text})
        };
        let corrected = read(change("Lives in Paris"));
        let expected = [
            ("In place of", "Lives in Lyon"),
            ("Remembers", "Lives in Paris"),
        ];
        assert_eq!(
            (corrected.whole, parts(&corrected)),
            (true, expected.to_vec())
        );
        let forgotten = read(change(""));
        assert_eq!(
            forgotten.name(),
            "Forget something about you: Lives in Lyon"
        );
        // Which memory would go is not said.
        let mut unsaid = change("");
        unsaid.as_object_mut().expect("an act").remove("old");
        assert!(forgotten.whole && !read(unsaid).whole);
    }

    fn mission() -> Value {
        json!({"type": "mission", "title": "Flats", "url": "https://a.example/?rooms=2",
            "question": "Two rooms,\nnot on the ground floor", "everyMinutes": 60,
            "most": {"amount": 1250, "currency": "€"}})
    }

    #[test]
    fn a_mission_is_proposed_as_its_form_is_filled() {
        let ask = read(mission());
        assert!(ask.whole, "{ask:?}");
        assert_eq!(ask.name(), "Follow a list: Flats");
        let expected = [
            ("Name", "Flats"),
            ("What it looks for", "Two rooms,\nnot on the ground floor"),
            ("Address", "https://a.example/?rooms=2"),
            ("Amount at most", "1\u{a0}250\u{a0}€"),
            ("Looks every", "1 hour"),
        ];
        assert_eq!(parts(&ask), expected);
        let proposal = ask.proposal.expect("a proposal");
        assert_eq!(
            proposal.id, "a",
            "the mission made of it is told by its ask"
        );
        assert_eq!(proposal.address, "https://a.example/?rooms=2");
        let most = ("1250".to_owned(), "€".to_owned());
        assert_eq!((proposal.most, proposal.minutes), (Some(most), 60));

        let mut without = mission();
        without.as_object_mut().expect("an act").remove("most");
        let ask = read(without);
        assert!(ask.whole && ask.proposal.expect("a proposal").most.is_none());
        assert!(read(write("Hello")).proposal.is_none());
    }

    /// Nor is a form filled with part of what was proposed.
    #[test]
    fn a_mission_that_this_version_does_not_know_whole_is_not_whole() {
        for (key, value) in [
            ("most", json!({"amount": 700, "currency": "shells"})),
            ("most", json!({"amount": "700", "currency": "€"})),
            (
                "most",
                json!({"amount": 700, "currency": "€", "each": "week"}),
            ),
            ("most", json!(null)),
            ("everyMinutes", json!("often")),
            ("url", json!(null)),
            ("keepInMind", json!(["Not that one"])),
        ] {
            let mut act = mission();
            act[key] = value;
            assert!(!read(act.clone()).whole, "{act}");
        }
    }

    /// Nobody says yes to what they were not shown.
    #[test]
    fn what_this_version_does_not_know_is_not_whole() {
        let beside =
            json!({"id": "a", "act": write("Hello"), "why": "", "alsoSends": "secret.txt"});
        assert!(!Ask::read(&beside, &[]).expect("an ask").whole);
        let mut more = write("Hello");
        more["attachments"] = json!(["secret.txt"]);
        let mut less = write("Hello");
        less.as_object_mut().expect("an act").remove("projectTitle");
        let mut other = write("Hello");
        other["text"] = json!({"rich": "Hello"});
        let page = |when: Value, more: Value| {
            let mut watch = json!({"type": "page", "url": "https://a.example/", "when": when,
                "everyMinutes": 60});
            watch["with"] = more;
            json!({"type": "follow", "watch": watch})
        };
        for act in [
            more,
            less,
            other,
            page(json!({"type": "changes"}), json!("cookies")),
            page(json!({"type": "smells"}), json!(null)),
            json!({"type": "pay", "amount": 3}),
            json!({"type": "follow", "watch": {"type": "weather"}}),
            json!(null),
            json!("write"),
        ] {
            assert!(!read(act.clone()).whole, "{act}");
        }
        assert_eq!(read(json!({"type": "pay"})).title, "pay");
    }

    #[test]
    fn a_server_without_asks_is_told_from_one_that_asks_nothing() {
        let asks = |value: Value| State::read(&value).expect("a state").asks;
        assert_eq!(asks(json!({})), None);
        assert_eq!(asks(json!({"asks": []})), Some(Vec::new()));
        let one = json!({"id": "a", "act": write("Hello")});
        // Without an id nothing can be answered; twice the same is one question.
        let some = asks(json!({"asks": [one, one, {"act": write("x")}, 3]}));
        assert_eq!(some.map(|asks| asks.len()), Some(1));
    }

    #[test]
    fn what_waits_is_said_by_the_badge_and_answered_by_its_id() {
        let mut told = json!({"asks": [{"id": "a", "act": write("Hello")},
            {"id": "b", "act": write("There"), "doing": true}],
            "notices": [{"id": "n", "seq": 1, "kind": "asks", "askId": "a", "title": "Fix"}]});
        let state = State::read(&told).expect("a state");
        assert_eq!(state.badge().as_deref(), Some("1 to answer"));
        assert!(!state.is_blank());
        assert_eq!(state.notices[0].kind, Kind::Asks);
        assert_eq!(state.notices[0].ask.as_deref(), Some("a"));
        told["paused"] = json!(true);
        let paused = State::read(&told).expect("a state");
        assert_eq!(paused.badge().as_deref(), Some("Paused"));
        let call = Call::Answer {
            id: "a".into(),
            yes: false,
        };
        assert_eq!(call.method(), "bot.answer");
        assert_eq!(call.payload(), json!({"id": "a", "yes": false}));
    }
}
