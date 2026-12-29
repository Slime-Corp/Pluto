//! The versions of a conversation, which the lists show as one chat.
//!
//! A version is a thread: a fork of the chat at the run before the message that was written again,
//! or, for a first message, a new chat that `.pluto/versions.json` links to the first one.

use std::collections::HashMap;
use std::sync::Arc;

use serde_json::Value;

use crate::model::Thread;

/// More than anyone forks: threads never loop, but the data may be bad.
const DEEPEST: usize = 256;

/// What says which chats are versions of one another.
pub struct Versions<'a, F> {
    /// A thread by its id, unless it was deleted.
    pub thread: F,
    /// Each new first message's chat, with the conversation's first one; none until read.
    pub links: Option<&'a HashMap<String, String>>,
}

/// The links that the file holds ([`crate::chat_files::FileKind::Versions`]).
pub fn links(file: &Value) -> HashMap<String, String> {
    let links = file["roots"].as_object().into_iter().flatten();
    links
        .filter_map(|(chat, first)| Some((chat.clone(), first.as_str()?.to_owned())))
        .collect()
}

/// When something was last asked in a chat.
pub fn last_used(thread: &Thread) -> &str {
    let asked = thread.latest_user_message_at.as_deref();
    asked.unwrap_or(&thread.updated_at)
}

impl<'a, F: Fn(&str) -> Option<&'a Arc<Thread>>> Versions<'a, F> {
    /// Follows `parent` up from `id`, as far as it leads to a known thread.
    pub fn climb(&self, id: &str, parent: impl Fn(&Thread) -> Option<String>) -> String {
        let mut id = id.to_owned();
        for _ in 0..DEEPEST {
            match (self.thread)(&id).and_then(|thread| parent(thread)) {
                Some(parent) if (self.thread)(&parent).is_some() => id = parent,
                _ => break,
            }
        }
        id
    }

    /// The thread that `thread` was made from, and the run it was forked at; no run for a new first
    /// message.
    pub fn source<'t>(&'t self, thread: &'t Thread) -> Option<(&'t str, Option<&'t str>)> {
        match &thread.forked_from {
            Some(from) if from["type"] == "run" => {
                Some((from["threadId"].as_str()?, from["runId"].as_str()))
            }
            _ => Some((self.links?.get(&thread.id)?, None)),
        }
    }

    /// The chat that `thread` is a version of, if any: one that a version switcher leads back to,
    /// since the lists show one of them. So neither a side chat nor a fork of one is a version, nor
    /// a fork from the last run of its source, which it goes on from.
    pub fn parent(&self, thread: &Thread) -> Option<String> {
        let (source, run) = self.source(thread)?;
        let parent = (self.thread)(source)?;
        let branches = run.is_none_or(|run| parent.latest_run_id.as_deref() != Some(run));
        (branches && !thread.is_aside() && !parent.is_aside()).then(|| source.to_owned())
    }

    /// The first chat of the conversation that `id` is a version of.
    pub fn root(&self, id: &str) -> String {
        self.climb(id, |thread| self.parent(thread))
    }

    /// The versions of `id`'s conversation among `chats`, itself included, the first made first.
    pub fn family(&self, id: &str, chats: &[Arc<Thread>]) -> Vec<Arc<Thread>> {
        let root = self.root(id);
        let versions = chats.iter().filter(|chat| self.root(&chat.id) == root);
        let mut versions: Vec<Arc<Thread>> = versions.cloned().collect();
        versions.sort_by(|a, b| a.created_at.cmp(&b.created_at).then(a.id.cmp(&b.id)));
        versions
    }

    /// One thread for each conversation among `chats`, with its first chat: the `open` one, else the
    /// one used last. They keep the order of `chats`.
    pub fn conversations(
        &self,
        chats: Vec<Arc<Thread>>,
        open: Option<&str>,
    ) -> Vec<(String, Arc<Thread>)> {
        let mut places: HashMap<String, usize> = HashMap::new();
        let mut shown: Vec<(String, Arc<Thread>)> = Vec::new();
        let is_open = |thread: &Thread| open == Some(thread.id.as_str());
        for chat in chats {
            let root = self.root(&chat.id);
            match places.get(&root) {
                None => {
                    places.insert(root.clone(), shown.len());
                    shown.push((root, chat));
                }
                Some(&place) => {
                    let kept = &mut shown[place].1;
                    let is_later = last_used(&chat) > last_used(kept);
                    if !is_open(kept) && (is_open(&chat) || is_later) {
                        *kept = chat;
                    }
                }
            }
        }
        shown
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn chat(id: &str, used: &str, fields: Value) -> Arc<Thread> {
        let mut thread = json!({"id": id, "projectId": "chats", "title": id, "updatedAt": used,
            "createdAt": used, "latestUserMessageAt": used, "latestRunId": format!("{id}-last")});
        for (field, value) in fields.as_object().unwrap() {
            thread[field] = value.clone();
        }
        Arc::new(serde_json::from_value(thread).unwrap())
    }

    fn fork(id: &str, used: &str, of: &str, run: &str) -> Arc<Thread> {
        let from = json!({"type": "run", "threadId": of, "runId": run});
        chat(id, used, json!({"forkedFrom": from}))
    }

    fn shown(chats: &[Arc<Thread>], links: &[(&str, &str)], open: Option<&str>) -> Vec<String> {
        let links = links
            .iter()
            .map(|(chat, first)| ((*chat).into(), (*first).into()));
        let links: HashMap<String, String> = links.collect();
        let versions = Versions {
            thread: |id: &str| chats.iter().find(|chat| chat.id == id),
            links: Some(&links),
        };
        let shown = versions.conversations(chats.to_vec(), open).into_iter();
        shown
            .map(|(root, chat)| format!("{} of {root}", chat.id))
            .collect()
    }

    #[test]
    fn a_conversation_is_listed_once_by_the_version_used_last() {
        let chats = [
            chat("other", "9", json!({})),
            chat("a", "1", json!({})),
            fork("b", "3", "a", "a-1"),
            fork("c", "2", "b", "b-1"),
        ];
        assert_eq!(shown(&chats, &[], None), ["other of other", "b of a"]);
        assert_eq!(shown(&chats, &[], Some("c")), ["other of other", "c of a"]);
        let versions = Versions {
            thread: |id: &str| chats.iter().find(|chat| chat.id == id),
            links: None,
        };
        let family = versions.family("c", &chats).into_iter();
        let family: Vec<String> = family.map(|chat| chat.id.clone()).collect();
        assert_eq!(family, ["a", "c", "b"]);
    }

    #[test]
    fn a_new_first_message_is_linked_by_the_file() {
        let chats = [chat("a", "1", json!({})), chat("b", "2", json!({}))];
        assert_eq!(shown(&chats, &[("b", "a")], None), ["b of a"]);
        assert_eq!(shown(&chats, &[("b", "gone")], None), ["a of a", "b of b"]);
        // Links that go round in circles still end.
        assert!(!shown(&chats, &[("a", "b"), ("b", "a")], None).is_empty());
        let read = links(&json!({"version": 1, "roots": {"b": "a", "c": 3}}));
        assert_eq!(read, HashMap::from([("b".to_owned(), "a".to_owned())]));
        assert!(links(&json!("x")).is_empty());
    }

    #[test]
    fn a_chat_that_goes_on_from_the_end_of_another_is_its_own() {
        let chats = [chat("a", "1", json!({})), fork("b", "2", "a", "a-last")];
        assert_eq!(shown(&chats, &[], None), ["a of a", "b of b"]);
    }
}
