//! What a chat's Python made goes with the chat, for good (`chats.madeFiles`, Pluto's server). The
//! owner is told how many files before they are deleted, and even where they want no question before
//! a deletion: a conversation can be read again before it goes, and files are easily forgotten.
//! The server counts: a fork still reads the files of its chat, which then stay.

use serde_json::{Value, json};

pub const READ: &str = "chats.madeFiles";
/// A server without it keeps the files, and is asked nothing.
pub const CAPABILITY: &str = "chatsMadeFiles";

/// What is about to be deleted: chats, or a project with all of its chats.
pub fn request<'a>(threads: impl IntoIterator<Item = &'a str>, project: Option<&str>) -> Value {
    let threads: Vec<&str> = threads.into_iter().collect();
    let mut payload = json!({"threadIds": threads});
    if let Some(project) = project {
        payload["projectId"] = json!(project);
    }
    payload
}

/// What the question says of files that could not be counted.
pub fn unknown() -> String {
    "The files that were made there, if any, are deleted too.".into()
}

/// What the question before the deletion says of the files; nothing when there is none.
pub fn warning(answer: &Result<Value, String>) -> Option<String> {
    let known = answer.as_ref().ok();
    let count = known.and_then(|told| told["count"].as_u64());
    let is_more = known.is_some_and(|told| told["isMore"] == true);
    Some(match count {
        // The server stopped before it found one.
        Some(0) if is_more => unknown(),
        Some(0) => return None,
        Some(1) if !is_more => "The file that was made there is deleted too.".into(),
        Some(count) => {
            let count = crate::chat_usage::grouped(count);
            let more = if is_more { " or more" } else { "" };
            format!("The {count}{more} files that were made there are deleted too.")
        }
        None => unknown(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(count: u64, is_more: bool) -> Option<String> {
        warning(&Ok(json!({"count": count, "isMore": is_more})))
    }

    #[test]
    fn the_files_are_told_only_where_there_are_some() {
        assert_eq!(told(0, false), None);
        let one = "The file that was made there is deleted too.";
        assert_eq!(told(1, false).as_deref(), Some(one));
        let some = "The 12 files that were made there are deleted too.";
        assert_eq!(told(12, false).as_deref(), Some(some));
        let one = "The 1 or more files that were made there are deleted too.";
        assert_eq!(told(1, true).as_deref(), Some(one));
        let most = "The 1,000 or more files that were made there are deleted too.";
        assert_eq!(told(1_000, true).as_deref(), Some(most));
    }

    #[test]
    fn what_could_not_be_counted_is_said_so() {
        let unknown = Some(super::unknown());
        assert_eq!(told(0, true), unknown);
        assert_eq!(warning(&Err("No.".into())), unknown);
        assert_eq!(warning(&Ok(json!({"files": 2}))), unknown);
        assert_eq!(warning(&Ok(json!({"count": -1}))), unknown);
    }

    #[test]
    fn a_project_is_named_beside_the_chats() {
        assert_eq!(request(["a", "b"], None), json!({"threadIds": ["a", "b"]}));
        let whole = request([], Some("p"));
        assert_eq!(whole, json!({"threadIds": [], "projectId": "p"}));
    }
}
