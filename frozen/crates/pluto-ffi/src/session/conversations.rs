//! A chat with its versions, which the lists show as one conversation (`pluto_core::chat_versions`),
//! and the message that a search opens it at.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use pluto_core::chat_versions::{Versions, links};
use pluto_core::message_search::Match;
use pluto_core::model::Thread;
use pluto_core::timeline::{self, Showing};

use super::Session;
use crate::views::message_key;

/// How many pages are read back, at most, to reach a message.
const PAGES: usize = 20;

/// A message to be shown.
pub struct Sought {
    thread: String,
    message: String,
    /// The pages asked for on the way.
    pages: HashSet<String>,
    /// Its row, once it is there.
    row: Option<String>,
}

impl Session {
    /// The links between chats that are versions of one another, once their file was read.
    fn version_links(&self) -> Option<HashMap<String, String>> {
        crate::memory::versions_file(self).as_deref().map(links)
    }

    /// One chat for each conversation among `chats`, which are the latest first, with the chat of
    /// it that was used last: its place in the list.
    pub fn conversations(&self, chats: Vec<Arc<Thread>>) -> Vec<(Arc<Thread>, Arc<Thread>)> {
        let links = self.version_links();
        let versions = Versions {
            thread: |id: &str| self.state.threads.get(id),
            links: links.as_ref(),
        };
        let mut latest: HashMap<String, Arc<Thread>> = HashMap::new();
        for chat in &chats {
            let root = versions.root(&chat.id);
            latest.entry(root).or_insert_with(|| chat.clone());
        }
        let shown = versions.conversations(chats, self.selected.as_deref());
        let shown = shown.into_iter().map(|(root, chat)| {
            let last = latest.remove(&root).unwrap_or_else(|| chat.clone());
            (chat, last)
        });
        shown.collect()
    }

    /// The conversations where `query` was said, each at its best match; but for those of `named`,
    /// which the search found by their title.
    pub fn said_in(&self, query: &str, named: &[&Arc<Thread>]) -> Vec<(Arc<Thread>, &Match)> {
        let links = self.version_links();
        let versions = Versions {
            thread: |id: &str| self.state.threads.get(id),
            links: links.as_ref(),
        };
        let named = named.iter().map(|chat| versions.root(&chat.id));
        let mut told: HashSet<String> = named.collect();
        let said = self.said(query).iter().filter_map(|(id, found)| {
            let chat = self.thread(id).filter(|chat| chat.archived_at.is_none())?;
            told.insert(versions.root(id)).then_some((chat, found))
        });
        said.collect()
    }

    /// Every version of the chat `id`, itself included, the first made first; a thread of code
    /// stands alone.
    pub fn versions_of(&self, id: &str) -> Vec<Arc<Thread>> {
        let Some(thread) = self.thread(id) else {
            return Vec::new();
        };
        if !self.space(&thread).is_chat() || thread.is_aside() {
            return vec![thread];
        }
        let threads = self.state.threads.iter().filter(|other| {
            other.archived_at.is_none() && !other.is_aside() && self.space(other).is_chat()
        });
        let chats: Vec<Arc<Thread>> = threads.cloned().collect();
        let links = self.version_links();
        let versions = Versions {
            thread: |id: &str| self.state.threads.get(id),
            links: links.as_ref(),
        };
        versions.family(id, &chats)
    }

    /// Opens `thread` at `message`, as soon as it is there.
    pub fn seek_message(&mut self, thread: String, message: String) {
        self.sought = Some(Sought {
            thread,
            message,
            pages: HashSet::new(),
            row: None,
        });
        self.go_on_seeking();
    }

    /// The row to go to in `thread`, once, when it is there.
    pub fn take_sought(&mut self, thread: &str) -> Option<String> {
        let sought = &mut self.sought;
        let sought = sought.take_if(|sought| sought.row.is_some() && sought.thread == thread)?;
        sought.row
    }

    /// Reads back as far as the message sought, and opens what folds it away.
    pub(super) fn go_on_seeking(&mut self) {
        let Some(sought) = &mut self.sought else {
            return;
        };
        if self.selected.as_deref() != Some(sought.thread.as_str()) {
            self.sought = None;
            return;
        }
        let detail = self.state.detail.clone();
        let detail = detail.filter(|detail| detail.id() == sought.thread);
        let thread = self.state.threads.get(&sought.thread).cloned();
        let waits = sought.row.is_some() || !self.state.detail_synced;
        let (Some(detail), Some(thread), false) = (detail, thread, waits) else {
            return;
        };
        if let Some(role) = timeline::message_role(&detail, &sought.message) {
            let entry = &sought.message;
            let showing = Showing::default();
            timeline::unfold(&thread, &detail, &showing, entry, &mut self.expansion);
            sought.row = Some(message_key(&role, entry));
            return;
        }
        let why = if detail.history.has_more {
            if detail.history.loading {
                return;
            }
            let cursor = detail.history.cursor.as_deref().unwrap_or("first");
            if sought.pages.len() < PAGES && sought.pages.insert(cursor.to_owned()) {
                let (thread, message) = (sought.thread.clone(), sought.message.clone());
                self.load_earlier_through(&thread, Some(&message));
                return;
            }
            "Could not load the message found. Load the earlier turns to read it."
        } else {
            "The message found is not there any more."
        };
        self.sought = None;
        self.show_toast(why);
    }
}

#[cfg(test)]
mod tests;
