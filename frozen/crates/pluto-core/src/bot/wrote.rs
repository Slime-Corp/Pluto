//! What the Bot wrote in the conversation when nobody asked: what woke it, what it read, what it
//! cost, and what the owner answers to an idea. The words are the thread's (`crate::timeline`),
//! where a message is known by its id.

use chrono::{DateTime, Utc};
use serde_json::Value;

use super::wakes::Reading;
use crate::forge::{filled, one_line};
use crate::timeline::parse_time;

/// `BotWrote`.
#[derive(Clone, Debug, PartialEq)]
pub struct Wrote {
    /// The message's own.
    pub id: String,
    pub at: Option<DateTime<Utc>>,
    /// What woke it, and what its agent was given and read, a line each.
    pub woke: Vec<String>,
    pub read: Vec<String>,
    pub reading: Option<Reading>,
    /// Nobody asked for it.
    pub idea: bool,
    /// The owner said that they want fewer like it.
    pub fewer: bool,
    pub thread: Option<String>,
    /// A text from outside may have wanted it.
    pub outside: bool,
}

impl Wrote {
    /// `None` for what no message answers to.
    pub(super) fn read(value: &Value) -> Option<Self> {
        let lines = |key: &str| {
            let lines = value[key].as_array().into_iter().flatten();
            let lines = lines.filter_map(filled).map(|line| one_line(&line));
            lines.collect()
        };
        Some(Self {
            id: filled(&value["id"])?,
            at: value["at"].as_str().and_then(parse_time),
            woke: lines("woke"),
            read: lines("read"),
            reading: Reading::read(&value["reading"]),
            idea: value["idea"] == true,
            fewer: value["fewer"] == true,
            thread: filled(&value["threadId"]),
            outside: value["outside"] == true,
        })
    }

    /// What a client shows of it, each under its word. What is not known is said to be so.
    pub fn origin(&self) -> Vec<(&'static str, String)> {
        let told = |lines: &[String]| match lines {
            [] => "The server does not say".to_owned(),
            lines => lines.join("\n"),
        };
        let cost = self.reading.as_ref().map(Reading::cost_said);
        let mut origin = vec![
            ("Woken by", told(&self.woke)),
            ("Read", told(&self.read)),
            ("Cost", cost.unwrap_or_else(|| told(&[]))),
        ];
        if self.outside {
            let text = "It read a text from outside, so it asks before it acts on it.";
            origin.push(("Careful", text.to_owned()));
        }
        origin
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::bot::{Call, State};

    fn wrote() -> Value {
        json!({"id": "message:bot:wrote:1", "at": "2026-12-29T10:00:00Z",
            "woke": ["Shop: 12 euros"], "read": ["Your memory and its notebook",
                "The thread \u{201c}Fix the login\u{201d}"],
            "reading": {"model": "haiku", "called": true, "inputTokens": 5000, "outputTokens": 90,
                "costUsd": 0.031}, "idea": true, "threadId": "t"})
    }

    #[test]
    fn a_message_says_where_it_comes_from() {
        let state = State::read(&json!({"wrote": [wrote(), {"woke": ["x"]}, 3]}));
        let state = state.expect("a state");
        let [one] = &state.wrote[..] else {
            panic!("{:?}", state.wrote);
        };
        assert!(one.idea && !one.fewer && !one.outside);
        assert_eq!(one.thread.as_deref(), Some("t"));
        assert_eq!(state.wrote("message:bot:wrote:1"), Some(one));
        assert_eq!(state.wrote("another"), None);
        let expected = [
            ("Woken by", "Shop: 12 euros".to_owned()),
            (
                "Read",
                "Your memory and its notebook\nThe thread \u{201c}Fix the login\u{201d}".into(),
            ),
            ("Cost", "$0.031, 5.09K tokens of haiku".into()),
        ];
        assert_eq!(one.origin(), expected);
    }

    #[test]
    fn what_is_not_known_or_came_from_outside_is_said() {
        let state = State::read(&json!({"wrote": [{"id": "a", "woke": "x", "outside": true}]}));
        let state = state.expect("a state");
        let origin = state.wrote[0].origin();
        let words: Vec<_> = origin.iter().map(|(word, _)| *word).collect();
        assert_eq!(words, ["Woken by", "Read", "Cost", "Careful"]);
        assert!(
            origin[..3]
                .iter()
                .all(|(_, said)| said == "The server does not say")
        );
    }

    #[test]
    fn fewer_ideas_are_asked_by_the_message() {
        let call = Call::Fewer { id: "m".into() };
        assert_eq!(
            (call.method(), call.payload()),
            ("bot.fewer", json!({"id": "m"}))
        );
    }
}
