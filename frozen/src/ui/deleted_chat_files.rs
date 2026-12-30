//! The questions before a deletion, which say how many files go with a chat
//! (`pluto_core::deleted_chat_files`). The server counts them while the question is read. An answer
//! that comes before the count waits for it, and is asked again if there are files.

use pluto_core::deleted_chat_files as files;
use serde_json::Value;

use crate::app::App;
use crate::ui::side_chat;
use crate::ui::thread_menu::Confirm;

/// What the keys of its requests start with; the id of the command that deletes follows.
const PREFIX: &str = "deleted-chat-files:";

#[derive(Default)]
pub(crate) struct DeletedChatFiles {
    /// The command whose files the server is counting.
    counting: Option<String>,
    /// The deletion that waits for the count, and whether the owner already said yes.
    held: Option<(Confirm, bool)>,
}

fn id_of(confirm: &Confirm) -> &str {
    confirm.command["commandId"].as_str().unwrap_or_default()
}

/// What the server is asked about `confirm`; nothing for what deletes no thread.
fn payload(confirm: &Confirm) -> Option<Value> {
    let kind = confirm.command["type"].as_str()?;
    if kind == "project.delete" {
        return Some(files::request([], confirm.command["projectId"].as_str()));
    }
    let deletes = kind == "thread.delete" || kind == side_chat::DELETE_COMMAND;
    let all = std::iter::once(&confirm.command).chain(&confirm.more);
    let threads = all.filter_map(|command| command["threadId"].as_str());
    deletes.then(|| files::request(threads, None))
}

impl App {
    /// Asks before threads are deleted. Gives `confirm` back when it is to be done at once: the
    /// owner wants no question, and the server keeps the files.
    pub(crate) fn ask_deletion(&mut self, confirm: Confirm) -> Option<Confirm> {
        let is_counted = self.count_files(&confirm);
        if self.client_setting("confirmThreadDelete") != false {
            self.confirm = Some(confirm);
        } else if is_counted {
            self.deleted_chat_files.held = Some((confirm, false));
        } else {
            return Some(confirm);
        }
        None
    }

    /// Has the server count the files that go with what `confirm` deletes, if it deletes them.
    pub(crate) fn count_files(&mut self, confirm: &Confirm) -> bool {
        self.deleted_chat_files = DeletedChatFiles::default();
        let Some(payload) = payload(confirm) else {
            return false;
        };
        if !self.connected() || !self.capability(files::CAPABILITY) {
            return false;
        }
        let id = id_of(confirm).to_owned();
        self.send_request(format!("{PREFIX}{id}"), files::READ, payload);
        self.deleted_chat_files.counting = Some(id);
        true
    }

    /// The owner said yes to `confirm`, which is given back unless its files are still counted.
    pub(crate) fn hold_for_files(&mut self, confirm: Confirm) -> Option<Confirm> {
        let counting = self.deleted_chat_files.counting.as_deref();
        if counting != Some(id_of(&confirm)) {
            return Some(confirm);
        }
        self.deleted_chat_files.held = Some((confirm, true));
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
        // One that was asked about before the last is over.
        if self.deleted_chat_files.counting.as_deref() == Some(id) {
            self.files_counted(files::warning(result));
        }
        true
    }

    fn files_counted(&mut self, warning: Option<String>) {
        let id = self.deleted_chat_files.counting.take();
        let held = self.deleted_chat_files.held.take();
        let add = |confirm: &mut Confirm, warning: String| {
            confirm.message = format!("{}\n{warning}", confirm.message);
        };
        match (held, warning) {
            (Some((confirm, agreed)), None) => self.carry_out(confirm, agreed),
            // Another question that came meanwhile stays: nothing is deleted.
            (Some((mut confirm, _)), Some(warning)) if self.confirm.is_none() => {
                add(&mut confirm, warning);
                self.confirm = Some(confirm);
            }
            (None, Some(warning)) => {
                let confirm = self.confirm.as_mut();
                let confirm = confirm.filter(|confirm| Some(id_of(confirm)) == id.as_deref());
                if let Some(confirm) = confirm {
                    add(confirm, warning);
                }
            }
            _ => {}
        }
    }

    /// The connection dropped, and with it the count: it is said not to be known.
    pub(crate) fn deleted_chat_files_lost(&mut self) {
        if self.deleted_chat_files.counting.is_some() {
            self.files_counted(files::warning(&Err(String::new())));
        }
    }
}
