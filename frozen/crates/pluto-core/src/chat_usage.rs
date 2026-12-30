//! What each answer of a chat used (`chats.usage`, Pluto's server): the tokens that its provider told
//! and what they come to at the model's list prices. Shown only where the owner asked for it
//! (`chat_tools::ChatTools::shows_usage`), and never guessed: what is not known is said so.
//!
//! The server is asked once for each chat in sight, and again when another of its answers is over.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use serde_json::{Value, json};

use crate::model::Thread;

pub const READ: &str = "chats.usage";
/// What the keys of its requests start with; the id of the chat follows.
pub const PREFIX: &str = "chat-usage:";

#[derive(Clone, Debug, PartialEq)]
pub struct Usage {
    /// None where the provider does not tell.
    pub tokens: Option<Tokens>,
    /// In dollars, none where the model has no known price.
    pub cost: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tokens {
    /// Those kept from the messages before included.
    pub input: u64,
    pub output: u64,
    /// A part of the work was not told, or is not in the cost.
    pub is_partial: bool,
}

/// What the finished runs of a chat used, by their ids.
pub type Usages = HashMap<String, Usage>;

/// None for an answer that cannot be read.
pub fn read(answer: &Value) -> Option<Usages> {
    let mut usages = Usages::new();
    for told in answer.as_array()? {
        let tokens = &told["tokens"];
        let tokens = match tokens {
            Value::Null => None,
            _ => Some(Tokens {
                input: tokens["input"].as_u64()?,
                output: tokens["output"].as_u64()?,
                is_partial: tokens["isPartial"] == true,
            }),
        };
        let cost = told["costUsd"].as_f64().filter(|cost| *cost >= 0.0);
        let run = told["runId"].as_str()?.to_owned();
        usages.insert(run, Usage { tokens, cost });
    }
    Some(usages)
}

impl Usage {
    /// For the line under an answer: "13,230 tokens, about $0.04".
    pub fn label(&self) -> String {
        let Some(tokens) = &self.tokens else {
            return "Tokens unknown".into();
        };
        let count = grouped(tokens.input.saturating_add(tokens.output));
        let at_least = if tokens.is_partial { "At least " } else { "" };
        match self.cost {
            Some(cost) => format!("{at_least}{count} tokens, {}", dollars(cost)),
            None => format!("{at_least}{count} tokens"),
        }
    }

    /// The whole of it: "12,400 tokens read, 830 written · about $0.04 at list prices".
    pub fn told(&self) -> String {
        let Some(tokens) = &self.tokens else {
            return "Unknown: the provider does not say what this answer used".into();
        };
        let (input, output) = (grouped(tokens.input), grouped(tokens.output));
        let cost = match self.cost {
            Some(cost) => format!("{} at list prices", dollars(cost)),
            None => "cost unknown".into(),
        };
        let part = match tokens.is_partial {
            true => " \u{b7} a part of the work is not in this",
            false => "",
        };
        format!("{input} tokens read, {output} written \u{b7} {cost}{part}")
    }
}

fn dollars(cost: f64) -> String {
    match cost {
        0.0 => "$0".into(),
        cost if cost < 0.01 => "under $0.01".into(),
        cost => format!("about ${cost:.2}"),
    }
}

/// `value` with its thousands apart: "13,230".
pub fn grouped(value: u64) -> String {
    let digits = value.to_string();
    let mut said = String::with_capacity(digits.len() + digits.len() / 3);
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            said.push(',');
        }
        said.push(digit);
    }
    said
}

/// The usage of the chats in sight, as the server last told it.
#[derive(Default)]
pub struct Followed {
    chats: BTreeMap<String, Chat>,
}

#[derive(Default)]
struct Chat {
    /// The last run that was over when the server was asked.
    asked: Option<String>,
    known: Option<Arc<Usages>>,
}

/// The request for what the chat `thread` used: its key and its payload.
pub fn request(thread: &str) -> (String, Value) {
    (format!("{PREFIX}{thread}"), json!({"threadId": thread}))
}

impl Followed {
    pub fn of(&self, thread: &str) -> Option<Arc<Usages>> {
        self.chats.get(thread)?.known.clone()
    }

    /// Keeps `in_sight` alone, and returns the chats to ask about now: those whose last run ended
    /// since they were asked about.
    pub fn watch(&mut self, in_sight: &[Arc<Thread>]) -> Vec<String> {
        let shown = |id: &String| in_sight.iter().any(|thread| thread.id == *id);
        self.chats.retain(|id, _| shown(id));
        let mut to_ask = Vec::new();
        for thread in in_sight {
            let over = thread.latest_run.as_ref();
            let over = over.filter(|_| thread.latest_run_settled());
            let Some(run) = over.map(|run| &run.run_id) else {
                continue;
            };
            if !self.chats.contains_key(&thread.id) {
                self.chats.insert(thread.id.clone(), Chat::default());
            }
            let chat = self.chats.get_mut(&thread.id);
            let chat = chat.filter(|chat| chat.asked.as_ref() != Some(run));
            if let Some(chat) = chat {
                chat.asked = Some(run.clone());
                to_ask.push(thread.id.clone());
            }
        }
        to_ask
    }

    /// Hears the server about `thread`. Returns why it could not tell, which is not asked again
    /// before the next answer; what was known stays.
    pub fn hear(&mut self, thread: &str, result: &Result<Value, String>) -> Option<String> {
        let chat = self.chats.get_mut(thread)?;
        let read = result.as_ref().map_err(String::clone);
        let read = read.and_then(read_or_refuse);
        match read {
            Ok(usages) => {
                chat.known = Some(Arc::new(usages));
                None
            }
            Err(why) => Some(why),
        }
    }

    /// The connection dropped, and with it the answers on their way: the next one asks again.
    pub fn lose(&mut self) {
        for chat in self.chats.values_mut() {
            chat.asked = None;
        }
    }
}

fn read_or_refuse(answer: &Value) -> Result<Usages, String> {
    read(answer).ok_or_else(|| "The server's answer cannot be read.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::RunSummary;

    fn usage(tokens: Value, cost: Value) -> Usage {
        let told = json!([{"runId": "r", "tokens": tokens, "costUsd": cost}]);
        read(&told).unwrap().remove("r").unwrap()
    }

    #[test]
    fn what_an_answer_used_is_told_with_its_cost() {
        let known = json!({"input": 12_400, "cached": 9_000, "output": 830, "isPartial": false});
        let known = usage(known, json!(0.0412));
        assert_eq!(known.label(), "13,230 tokens, about $0.04");
        let told = "12,400 tokens read, 830 written \u{b7} about $0.04 at list prices";
        assert_eq!(known.told(), told);
    }

    #[test]
    fn what_is_not_known_is_said_so() {
        let hidden = usage(Value::Null, Value::Null);
        assert_eq!(hidden.label(), "Tokens unknown");
        assert!(hidden.told().starts_with("Unknown"));
        let partial = json!({"input": 900, "cached": 0, "output": 20, "isPartial": true});
        let partial = usage(partial, Value::Null);
        assert_eq!(partial.label(), "At least 920 tokens");
        assert!(partial.told().contains("cost unknown"));
        assert!(partial.told().contains("not in this"));
    }

    #[test]
    fn a_small_cost_is_not_said_to_be_nothing() {
        assert_eq!(dollars(0.0), "$0");
        assert_eq!(dollars(0.002), "under $0.01");
        assert_eq!(dollars(12.345), "about $12.35");
    }

    #[test]
    fn thousands_are_set_apart() {
        let said = [0, 999, 1_000, 1_234_567].map(grouped);
        assert_eq!(said, ["0", "999", "1,000", "1,234,567"]);
    }

    #[test]
    fn an_answer_of_the_wrong_kind_is_refused() {
        assert_eq!(read(&json!({"runs": []})), None);
        assert_eq!(read(&json!([{"runId": "r", "tokens": 3}])), None);
        assert_eq!(read(&json!([{"tokens": null}])), None);
    }

    fn thread(id: &str, run: &str, status: &str) -> Arc<Thread> {
        Arc::new(Thread {
            id: id.into(),
            latest_run: Some(RunSummary {
                run_id: run.into(),
                status: status.into(),
                completed_at: (status == "completed").then(|| "2026-12-30T10:00:00Z".into()),
                ..Default::default()
            }),
            ..Default::default()
        })
    }

    #[test]
    fn the_server_is_asked_once_for_each_answer_that_ends() {
        let mut followed = Followed::default();
        assert_eq!(followed.watch(&[thread("c", "1", "running")]), [""; 0]);
        let over = [thread("c", "1", "completed")];
        assert_eq!(followed.watch(&over), ["c"]);
        assert_eq!(followed.watch(&over), [""; 0]);
        let one = json!([{"runId": "1", "tokens": null, "costUsd": null}]);
        assert_eq!(followed.hear("c", &Ok(one)), None);
        // While the next one is written, the last stays.
        assert_eq!(followed.watch(&[thread("c", "2", "running")]), [""; 0]);
        assert!(followed.of("c").unwrap().contains_key("1"));
        assert_eq!(followed.watch(&[thread("c", "2", "completed")]), ["c"]);
        let refused = followed.hear("c", &Err("No.".into()));
        assert_eq!(refused.as_deref(), Some("No."));
        assert!(followed.of("c").unwrap().contains_key("1"));
        assert_eq!(followed.watch(&[thread("c", "2", "completed")]), [""; 0]);
        followed.lose();
        assert_eq!(followed.watch(&[thread("c", "2", "completed")]), ["c"]);
        // Out of sight, it is forgotten, and an answer that comes late with it.
        assert_eq!(followed.watch(&[]), [""; 0]);
        assert_eq!(followed.hear("c", &Ok(json!([]))), None);
        assert!(followed.of("c").is_none());
    }
}
