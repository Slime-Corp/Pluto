//! The questions before a deletion, which say how many files go with a chat
//! (`pluto_core::deleted_chat_files`). The server counts them while the question is read. An answer
//! that comes before the count waits for it, and is asked again if there are files.

use std::collections::VecDeque;

use pluto_core::deleted_chat_files as files;
use serde_json::Value;

use crate::app::App;
use crate::ui::side_chat;
use crate::ui::thread_menu::Confirm;

/// What the keys of its requests start with; the id of the command that deletes follows.
const PREFIX: &str = "deleted-chat-files:";

#[derive(Default)]
pub(crate) struct DeletedChatFiles {
    /// The commands whose files the server is counting.
    counting: Vec<String>,
    /// The deletions that wait for their count, and whether the owner already said yes.
    held: Vec<(Confirm, bool)>,
    /// Those that are to be asked about once no other question is open.
    asked_next: VecDeque<Confirm>,
}

/// What is known, for now, of the files that go with a deletion.
#[derive(PartialEq)]
pub(crate) enum Count {
    /// There are none, or the server keeps them.
    Nothing,
    /// The server is counting them.
    Asked,
    /// They could not be counted.
    Unknown,
}

fn id_of(confirm: &Confirm) -> &str {
    confirm.command["commandId"].as_str().unwrap_or_default()
}

/// Says of the files what the server counted, under what the question says already.
fn add(confirm: &mut Confirm, warning: &str) {
    confirm.message = format!("{}\n{warning}", confirm.message);
}

impl App {
    /// What the server is asked about `confirm`; nothing for what deletes no chat.
    fn made_files_request(&self, confirm: &Confirm) -> Option<Value> {
        let kind = confirm.command["type"].as_str()?;
        if kind == "project.delete" {
            return Some(files::request([], confirm.command["projectId"].as_str()));
        }
        if kind != "thread.delete" && kind != side_chat::DELETE_COMMAND {
            return None;
        }
        // An archived thread is not known here: the server tells.
        let may_be_chat = |id: &&str| {
            let thread = self.state.threads.get(id);
            thread.is_none_or(|thread| self.is_chat_thread(thread))
        };
        let all = std::iter::once(&confirm.command).chain(&confirm.more);
        let threads = all.filter_map(|command| command["threadId"].as_str());
        let chats: Vec<&str> = threads.filter(may_be_chat).collect();
        (!chats.is_empty()).then(|| files::request(chats, None))
    }

    /// Asks before threads are deleted. Gives `confirm` back when it is to be done at once: the
    /// owner wants no question, and no file goes with it.
    pub(crate) fn ask_deletion(&mut self, mut confirm: Confirm) -> Option<Confirm> {
        let asks = self.client_setting("confirmThreadDelete") != false;
        match self.count_files(&mut confirm) {
            Count::Nothing if !asks => return Some(confirm),
            Count::Asked if !asks => self.deleted_chat_files.held.push((confirm, false)),
            _ => self.confirm = Some(confirm),
        }
        None
    }

    /// Has the server count the files that go with what `confirm` deletes. Without a connection
    /// their number is not known, and `confirm` says so.
    pub(crate) fn count_files(&mut self, confirm: &mut Confirm) -> Count {
        let request = self.made_files_request(confirm);
        let Some(payload) = request.filter(|_| self.capability(files::CAPABILITY)) else {
            return Count::Nothing;
        };
        if !self.connected() {
            add(confirm, &files::unknown());
            return Count::Unknown;
        }
        let id = id_of(confirm).to_owned();
        self.send_request(format!("{PREFIX}{id}"), files::READ, payload);
        self.deleted_chat_files.counting.push(id);
        Count::Asked
    }

    /// The owner said yes to `confirm`, which is given back unless its files are still counted.
    pub(crate) fn hold_for_files(&mut self, confirm: Confirm) -> Option<Confirm> {
        let files = &mut self.deleted_chat_files;
        if !files.counting.iter().any(|id| id == id_of(&confirm)) {
            return Some(confirm);
        }
        files.held.push((confirm, true));
        None
    }

    pub(crate) fn deleted_chat_files_result(
        &mut self,
        key: &str,
        result: &Result<Value, String>,
    ) -> bool {
        let Some(id) = key.strip_prefix(PREFIX) else {
            return false;
        };
        let counting = &mut self.deleted_chat_files.counting;
        // One that was lost was answered for already.
        if let Some(at) = counting.iter().position(|counted| counted == id) {
            counting.swap_remove(at);
            self.files_counted(id, files::warning(result));
        }
        true
    }

    fn files_counted(&mut self, id: &str, warning: Option<String>) {
        let held = &mut self.deleted_chat_files.held;
        let at = held.iter().position(|(confirm, _)| id_of(confirm) == id);
        let held = at.map(|at| held.remove(at));
        match (held, warning) {
            (Some((confirm, agreed)), None) => self.carry_out(confirm, agreed),
            (Some((mut confirm, _)), Some(warning)) => {
                add(&mut confirm, &warning);
                self.deleted_chat_files.asked_next.push_back(confirm);
                self.ask_next_deletion();
            }
            (None, Some(warning)) => {
                let confirm = self.confirm.as_mut();
                // Another question may have come since, or none be left.
                if let Some(confirm) = confirm.filter(|confirm| id_of(confirm) == id) {
                    add(confirm, &warning);
                }
            }
            (None, None) => {}
        }
    }

    /// Asks about a deletion whose files are known, where no other question is open.
    pub(crate) fn ask_next_deletion(&mut self) {
        if self.confirm.is_none() {
            self.confirm = self.deleted_chat_files.asked_next.pop_front();
        }
    }

    /// The connection dropped, and with it the counts: they are said not to be known.
    pub(crate) fn deleted_chat_files_lost(&mut self) {
        for id in std::mem::take(&mut self.deleted_chat_files.counting) {
            self.files_counted(&id, Some(files::unknown()));
        }
    }
}
