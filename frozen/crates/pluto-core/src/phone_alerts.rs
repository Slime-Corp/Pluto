//! The alerts that the server pushes to the phone (docs/rules/phone-alerts.md): what one says once
//! the phone has decrypted it, and what the server keeps of those it sent.
//!
//! The server decides what is worth an alert and what may be answered without the app. The phone
//! shows it, and offers a yes only to what it shows whole.

use std::collections::HashSet;

use chrono::{DateTime, Duration, Utc};
use serde_json::Value;

use crate::forge::{filled, one_line, words};
use crate::timeline::parse_time;
use crate::undrawn::named;

/// The capability of a server that pushes.
pub const CAPABILITY: &str = "phoneAlerts";

/// The only form of a push that this version reads.
const VERSION: u64 = 1;
/// How much of a text is shown, in characters. The server sends less.
const LONGEST: usize = 2000;
/// How long an alert may be on its way before it counts as one that did not come.
const ON_ITS_WAY: Duration = Duration::minutes(2);
/// The time that the page's figures are of.
const WEEK: Duration = Duration::days(7);

words! {
    /// Why the phone is alerted.
    Kind {
        Asks = "asks",
        Finished = "finished",
        Failed = "failed",
        Limit = "limit",
        Test = "test",
        Bot = "bot",
    }
}
words! {
    /// What became of an alert on the server.
    Sending {
        Held = "held",
        Sending = "sending",
        Sent = "sent",
        Dropped = "dropped",
        Failed = "failed",
    }
}

/// What a typed answer does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reply {
    /// Answers the question.
    Answer,
    /// Refuses, and says what to do instead.
    Instead,
    /// Sends a message to what has finished.
    Message,
}

/// What an alert says.
#[derive(Clone, Debug, PartialEq)]
pub struct Alert {
    /// Its number on the server, higher for a later one.
    pub id: u64,
    pub kind: Kind,
    /// The server that sent it.
    pub environment: String,
    /// The conversation to open; without one, what the Bot says opens its page.
    pub thread: Option<String>,
    pub bot: Option<FromBot>,
    pub title: String,
    pub say: String,
    pub text: Option<String>,
    /// When the usage limit ends.
    pub until: Option<String>,
    pub approve: bool,
    pub decline: bool,
    pub reply: Option<Reply>,
}

/// That the Bot says it, whatever its kind.
#[derive(Clone, Debug, PartialEq)]
pub struct FromBot {
    /// As the owner calls it.
    pub name: String,
    /// What it is about: a newer alert of the same takes its place.
    pub about: String,
    /// When the Bot said it.
    pub at: Option<DateTime<Utc>>,
}

/// What came through the push service.
#[derive(Clone, Debug, PartialEq)]
pub enum Push {
    Alert(Box<Alert>),
    /// The alert of this number was answered elsewhere.
    Over(u64),
    /// The session with this server ended: nothing more will come from it.
    SignedOut {
        environment: String,
    },
}

impl Push {
    /// `None` for what this version cannot read, of a newer server.
    pub fn read(text: &str) -> Option<Self> {
        let push: Value = serde_json::from_str(text).ok()?;
        (push["v"] == VERSION).then_some(())?;
        match push["type"].as_str()? {
            "over" => Some(Self::Over(push["id"].as_u64()?)),
            "alert" => Some(Self::Alert(Box::new(Alert::read(&push)?))),
            "signedOut" => Some(Self::SignedOut {
                environment: push["environmentId"].as_str()?.to_owned(),
            }),
            _ => None,
        }
    }
}

impl FromBot {
    fn read(push: &Value) -> Option<Self> {
        let bot = &push["bot"];
        Some(Self {
            name: one_line(&filled(&bot["name"])?),
            about: filled(&bot["about"])?,
            at: push["at"].as_str().and_then(parse_time),
        })
    }
}

impl Alert {
    fn read(push: &Value) -> Option<Self> {
        let raw = filled(&push["text"]);
        let text = raw
            .as_deref()
            .map(|raw| named(raw).chars().take(LONGEST).collect::<String>());
        let answers = &push["answers"];
        // The server says when it cut the text; one that was changed here is not whole either.
        let is_whole = raw.is_some() && text == raw && push["partial"] != true;
        Some(Self {
            id: push["id"].as_u64()?,
            kind: Kind::of(push["kind"].as_str()?),
            environment: push["environmentId"].as_str()?.to_owned(),
            thread: filled(&push["threadId"]),
            bot: FromBot::read(push),
            title: one_line(push["title"].as_str()?),
            say: one_line(push["say"].as_str()?),
            text,
            until: filled(&push["until"]),
            // What the Bot asks is agreed to in the app alone.
            approve: answers["approve"] == true && is_whole && push["bot"].is_null(),
            decline: answers["decline"] == true,
            reply: match answers["reply"].as_str() {
                Some("answer") => Some(Reply::Answer),
                Some("instead") => Some(Reply::Instead),
                Some("message") => Some(Reply::Message),
                _ => None,
            },
        })
    }

    /// What a locked screen shows: that something waits, and nothing of what.
    pub fn locked(&self) -> &'static str {
        match self.kind {
            Kind::Bot => "News from your Bot",
            Kind::Asks if self.bot.is_some() => "Your Bot needs you",
            Kind::Asks => "An agent needs you",
            Kind::Finished => "An agent has finished",
            Kind::Failed | Kind::Limit => "An agent has stopped",
            Kind::Test => "Alerts reach this phone",
            Kind::Unknown(_) => "News from an agent",
        }
    }
}

/// An alert as the server keeps it.
#[derive(Clone, Debug, PartialEq)]
pub struct Sent {
    pub id: u64,
    pub kind: Kind,
    pub at: Option<DateTime<Utc>>,
    pub title: String,
    pub thread: Option<String>,
    pub sending: Sending,
    pub sent_at: Option<DateTime<Utc>>,
    pub received_at: Option<DateTime<Utc>>,
    /// Answered elsewhere since: a phone that never had it missed nothing.
    pub over: bool,
}

impl Sent {
    fn read(alert: &Value) -> Option<Self> {
        let time = |key: &str| alert[key].as_str().and_then(parse_time);
        Some(Self {
            id: alert["id"].as_u64()?,
            kind: Kind::of(alert["kind"].as_str()?),
            at: time("at"),
            title: one_line(alert["title"].as_str().unwrap_or_default()),
            thread: filled(&alert["threadId"]),
            sending: Sending::of(alert["state"].as_str()?),
            sent_at: time("sentAt"),
            received_at: time("receivedAt"),
            over: alert["over"] == true,
        })
    }

    /// Whether it should have come by `now` and did not.
    pub fn is_missing(&self, now: DateTime<Utc>) -> bool {
        self.received_at.is_none()
            && !self.over
            && match self.sending {
                Sending::Failed => true,
                Sending::Sent => self.sent_at.is_some_and(|at| now - at > ON_ITS_WAY),
                _ => false,
            }
    }
}

/// What the server says of the phone's alerts (`phoneAlerts.open`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Alerts {
    /// By which the push service knows the server.
    pub server_key: String,
    pub registered: bool,
    /// Why the alerts do not leave.
    pub problem: Option<String>,
    /// The chats whose answers alert.
    pub chats: HashSet<String>,
    /// Those of the last days, the oldest first.
    pub sent: Vec<Sent>,
}

/// What a week of alerts came to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Week {
    /// Those that a push service took, or never did, but for what was answered before it came.
    pub sent: usize,
    pub came: usize,
    pub missing: usize,
    /// Of those that came: the time that half of them took at most, then the slowest.
    pub half_within: Option<Duration>,
    pub slowest: Option<Duration>,
}

impl Alerts {
    pub fn read(state: &Value) -> Self {
        let list = |key: &str| state[key].as_array().into_iter().flatten();
        Self {
            server_key: state["serverKey"].as_str().unwrap_or_default().to_owned(),
            registered: state["registered"] == true,
            problem: filled(&state["problem"]).map(|text| one_line(&text)),
            chats: list("chats")
                .filter_map(|id| id.as_str().map(str::to_owned))
                .collect(),
            sent: list("alerts").filter_map(Sent::read).collect(),
        }
    }

    /// Those that never came, but for the ones already `named`, the oldest first. A test is not
    /// one: whoever asked for it saw that it did not come.
    pub fn missing(&self, named: &[u64], now: DateTime<Utc>) -> Vec<&Sent> {
        let is_told = |sent: &Sent| named.contains(&sent.id) || sent.kind == Kind::Test;
        self.sent
            .iter()
            .filter(|sent| !is_told(sent) && sent.is_missing(now))
            .collect()
    }

    /// Whether the server knows that the phone had the alert `id`, or keeps it no more. One newer
    /// than all that it says came while it answered.
    pub fn knows(&self, id: u64) -> bool {
        match self.sent.iter().find(|sent| sent.id == id) {
            Some(sent) => sent.received_at.is_some(),
            None => self.sent.iter().any(|sent| sent.id > id),
        }
    }

    /// The figures of the last seven days, the tests included.
    pub fn week(&self, now: DateTime<Utc>) -> Week {
        let recent = || {
            let since = now - WEEK;
            self.sent
                .iter()
                .filter(move |sent| sent.at.is_some_and(|at| at > since))
        };
        let mut delays: Vec<Duration> = recent()
            .filter_map(|sent| Some((sent.received_at? - sent.sent_at?).max(Duration::zero())))
            .collect();
        delays.sort_unstable();
        let missing = recent().filter(|sent| sent.is_missing(now)).count();
        Week {
            sent: delays.len() + missing,
            came: delays.len(),
            missing,
            half_within: delays.get(delays.len().saturating_sub(1) / 2).copied(),
            slowest: delays.last().copied(),
        }
    }
}

/// Names what did not come, for the notice at the app's opening; `None` when nothing is missing.
pub fn named_missing(missing: &[&Sent]) -> Option<String> {
    let quoted = |sent: &Sent| format!("“{}”", sent.title);
    // One conversation is named once, however many alerts it lost.
    let mut seen = HashSet::new();
    let names: Vec<String> = missing
        .iter()
        .rev()
        .filter(|sent| seen.insert((&sent.thread, &sent.title)))
        .map(|sent| quoted(sent))
        .collect();
    let first = names.first()?;
    Some(match (missing.len(), names.as_slice()) {
        (1, _) => format!("An alert did not reach this phone: {first}."),
        (count, [_]) => format!("{count} alerts did not reach this phone, all of {first}."),
        (count, [_, second]) => {
            format!("{count} alerts did not reach this phone: {first} and {second}.")
        }
        (count, _) => format!(
            "{count} alerts did not reach this phone: {first}, {} and {} more.",
            names[1],
            names.len() - 2
        ),
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn alert(more: Value) -> Value {
        let mut alert = json!({"v": 1, "type": "alert", "id": 7, "kind": "asks",
            "at": "2026-12-28T12:00:00.000Z", "environmentId": "here", "threadId": "a",
            "title": "Fix the build", "say": "Waits for your approval to run a command",
            "text": "pnpm test", "answers": {"approve": true, "decline": true, "reply": "instead"}});
        for (key, value) in more.as_object().unwrap() {
            alert[key] = value.clone();
        }
        alert
    }
    fn read(more: Value) -> Alert {
        match Push::read(&alert(more).to_string()) {
            Some(Push::Alert(alert)) => *alert,
            other => panic!("not an alert: {other:?}"),
        }
    }

    #[test]
    fn an_alert_says_what_is_asked_and_what_can_be_done() {
        let alert = read(json!({}));
        assert_eq!(alert.thread.as_deref(), Some("a"));
        assert_eq!(alert.text.as_deref(), Some("pnpm test"));
        assert_eq!(
            (alert.approve, alert.decline, alert.reply),
            (true, true, Some(Reply::Instead))
        );
        assert_eq!(alert.locked(), "An agent needs you");
    }

    #[test]
    fn only_what_is_shown_whole_is_approved() {
        let long = "a".repeat(LONGEST + 1);
        for more in [
            json!({"partial": true}),
            json!({"text": null}),
            json!({"text": "rm \u{202e}txt"}),
            json!({ "text": long }),
        ] {
            let alert = read(more.clone());
            assert!(!alert.approve, "{more}");
            assert!(alert.decline);
        }
    }

    #[test]
    fn what_the_bot_says_is_under_its_name_and_never_approved_from_outside() {
        let from = json!({"name": "Io", "about": "ask:1"});
        let asks = read(json!({"threadId": null, "bot": from}));
        let bot = asks.bot.clone().unwrap();
        assert_eq!((&*bot.name, &*bot.about), ("Io", "ask:1"));
        assert_eq!((asks.approve, asks.decline), (false, true));
        assert_eq!(asks.locked(), "Your Bot needs you");
        let news = read(json!({"kind": "bot", "bot": from}));
        assert_eq!(news.locked(), "News from your Bot");
        // Nothing would tell its place among the notifications.
        assert_eq!(read(json!({"bot": {"name": "Io"}})).bot, None);
    }

    #[test]
    fn what_cannot_be_read_is_no_alert() {
        for text in ["", "{", "[]", "{}"] {
            assert_eq!(Push::read(text), None, "{text}");
        }
        for more in [
            json!({"v": 2}),
            json!({"type": "x"}),
            json!({"id": -1}),
            json!({"kind": 1}),
        ] {
            assert_eq!(Push::read(&alert(more.clone()).to_string()), None, "{more}");
        }
        let later = read(json!({"kind": "later", "answers": {"reply": "sing"}}));
        assert_eq!((later.locked(), later.reply), ("News from an agent", None));
        let over = json!({"v": 1, "type": "over", "id": 3}).to_string();
        assert_eq!(Push::read(&over), Some(Push::Over(3)));
    }

    /// The server's list at `now`, an alert sent each `minutes` ago with what else is so of it.
    fn alerts(now: DateTime<Utc>, rows: &[(u64, &str, i64, Value)]) -> Alerts {
        let ago = |seconds: i64| (now - Duration::seconds(seconds)).to_rfc3339();
        let rows: Vec<Value> = rows
            .iter()
            .map(|(id, title, minutes, more)| {
                let mut row = json!({"id": id, "kind": "finished", "title": title,
                    "threadId": title, "state": "sent", "at": ago(minutes * 60),
                    "sentAt": ago(minutes * 60)});
                if let Some(took) = more["took"].as_i64() {
                    row["receivedAt"] = json!(ago(minutes * 60 - took));
                }
                for (key, value) in more.as_object().unwrap() {
                    row[key] = value.clone();
                }
                row
            })
            .collect();
        Alerts::read(
            &json!({"serverKey": "key", "registered": true, "chats": ["c"],
            "alerts": rows}),
        )
    }

    #[test]
    fn what_never_came_is_named_once_and_what_was_answered_is_not() {
        let now = Utc::now();
        let alerts = alerts(
            now,
            &[
                (1, "Named before", 300, json!({})),
                (2, "Came", 200, json!({"took": 2})),
                (3, "Lost", 100, json!({})),
                (4, "Answered", 90, json!({"over": true})),
                (5, "Never taken", 80, json!({"state": "failed"})),
                (6, "A test", 70, json!({"kind": "test"})),
                (7, "Read at the desk", 60, json!({"state": "dropped"})),
                (8, "On its way", 1, json!({})),
            ],
        );
        let missing = alerts.missing(&[1], now);
        let ids: Vec<u64> = missing.iter().map(|sent| sent.id).collect();
        assert_eq!(ids, [3, 5]);
        assert_eq!(
            named_missing(&missing).as_deref(),
            Some("2 alerts did not reach this phone: “Never taken” and “Lost”.")
        );
        assert_eq!(named_missing(&[]), None);
        assert!(
            named_missing(&missing[..1])
                .unwrap()
                .starts_with("An alert did not")
        );
        let same = [missing[0], missing[0], missing[0]];
        assert!(
            named_missing(&same)
                .unwrap()
                .ends_with("3 alerts did not reach this phone, all of “Lost”.")
        );
    }

    #[test]
    fn a_week_counts_what_came_and_how_long_it_took() {
        let now = Utc::now();
        let day = 24 * 60;
        let alerts = alerts(
            now,
            &[
                (1, "Too old", 8 * day, json!({"took": 900})),
                (2, "a", 5 * day, json!({"took": 1})),
                (3, "b", 4 * day, json!({"took": 3})),
                (4, "c", 3 * day, json!({"took": 60})),
                (5, "d", 2 * day, json!({})),
                (6, "e", day, json!({"over": true})),
                (7, "f", day, json!({"state": "sending"})),
            ],
        );
        assert_eq!(
            alerts.week(now),
            Week {
                sent: 4,
                came: 3,
                missing: 1,
                half_within: Some(Duration::seconds(3)),
                slowest: Some(Duration::seconds(60)),
            }
        );
        assert_eq!(Alerts::default().week(now), Week::default());
    }
}
