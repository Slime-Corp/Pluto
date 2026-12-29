//! A search in what was said, through the server's `orchestration.searchThreads`: its words, and
//! the threads whose messages have them.

use serde_json::Value;

/// How many matches the server gives at most.
pub const MATCHES: usize = 50;
/// The shortest query that the server takes, in characters, and the longest, in UTF-16 units.
const SHORTEST: usize = 2;
const LONGEST: usize = 200;

/// A thread's best message match.
#[derive(Clone, Debug, PartialEq)]
pub struct Match {
    /// The user wrote it (else the agent).
    pub user: bool,
    pub snippet: String,
    /// The message, when the server says which.
    pub message_id: Option<String>,
}

/// `query` as the server takes it; none when it is too short for a search.
pub fn words(query: &str) -> Option<&str> {
    let query = query.trim();
    let mut units = 0;
    let end = query.char_indices().find(|(_, letter)| {
        units += letter.len_utf16();
        units > LONGEST
    });
    let words = query[..end.map_or(query.len(), |(at, _)| at)].trim_end();
    (words.chars().count() >= SHORTEST).then_some(words)
}

/// The user's and the agent's matches of an answer of the server, the best of each thread.
pub fn matches(answer: &Value) -> Vec<(String, Match)> {
    let mut out: Vec<(String, Match)> = Vec::new();
    for found in answer["matches"].as_array().into_iter().flatten() {
        let (Some(thread), Some(source)) = (found["threadId"].as_str(), found["source"].as_str())
        else {
            continue;
        };
        let written = source == "user" || source == "assistant";
        if !written || out.iter().any(|(other, _)| other == thread) {
            continue;
        }
        let message = Match {
            user: source == "user",
            snippet: found["snippet"].as_str().unwrap_or_default().to_owned(),
            message_id: found["messageId"].as_str().map(str::to_owned),
        };
        out.push((thread.to_owned(), message));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn matches_keep_each_thread_best_message() {
        let found = matches(&json!({"matches": [
            {"threadId": "a", "source": "assistant", "snippet": "the parser", "messageId": "m"},
            {"threadId": "a", "source": "user", "snippet": "later"},
            {"threadId": "b", "source": "title", "snippet": "x"},
            {"threadId": "c", "source": "user", "snippet": "fix the parser"},
        ]}));
        let ids: Vec<&str> = found.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(ids, ["a", "c"]);
        assert!(!found[0].1.user);
        assert_eq!(found[0].1.message_id.as_deref(), Some("m"));
        assert_eq!(found[1].1.snippet, "fix the parser");
        assert_eq!(found[1].1.message_id, None);
        assert_eq!(matches(&Value::Null), []);
    }

    #[test]
    fn a_query_is_cut_between_two_characters() {
        assert_eq!(words("  two words "), Some("two words"));
        assert_eq!((words(" a "), words("é"), words("")), (None, None, None));
        // Two units each: the last one would be cut in half.
        let long = format!("a{}", "🦀".repeat(120));
        assert_eq!(words(&long).unwrap().encode_utf16().count(), 199);
        let spaced = format!("{} b", "a".repeat(199));
        assert_eq!(words(&spaced), Some("a".repeat(199).as_str()));
    }
}
