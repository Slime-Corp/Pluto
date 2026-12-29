//! What the chats remember of the owner, on a server that keeps it itself (docs/rules/memory.md):
//! its part of Settings, Personalization, a chat project's memories, and the form that writes one.
//!
//! The server tells the whole at each change (`followed`), whatever page shows, so that what a chat
//! just learned is there at once. A change names the version it replaces, and what was typed stays
//! in the form until the server took it: nothing is lost, nor written over. On an older server the
//! page writes files instead (`memory_settings`).

mod page;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::sync::Arc;

use eframe::egui::{self, Rect, Ui};
use pluto_core::memory::written::{AWAY, Brought, Writes};
use pluto_core::memory::{CAPABILITY, Call, Made, SUBSCRIBE, State};
use serde_json::Value;

use crate::app::App;
use crate::ui::followed::Followed;
use crate::ui::memory_settings::{Pressed, SHORT, TextDialog, text_dialog};
use crate::ui::toasts::{self, Kind, Toast};

const PREFIX: &str = "memory:";
const LIVE: &str = "memory:live";
const LOST: &str =
    "The connection dropped before the server answered, which may have done it all the same.";
/// How long a notice offers to undo what was just changed, in seconds. The page offers it for 30
/// days.
const UNDO: f64 = 10.0;

/// What a client knows of the memories of the server that it is on.
pub(crate) struct Memory {
    live: Followed,
    /// As the server last said it.
    state: Option<Arc<State>>,
    form: Option<Form>,
    /// What another assistant said, until it is kept or refused.
    brought: Vec<Brought>,
    /// The request that keeps it.
    keeping: Option<u64>,
    /// The page lists every change, not only the latest.
    every_change: bool,
    calls: BTreeMap<u64, Call>,
    /// How many requests were sent, for each to have a number of its own.
    sent: u64,
}

/// What the form writes.
#[derive(Clone, Debug, PartialEq)]
enum Fills {
    Memory(Writes),
    /// What another assistant answered.
    Answer,
}

struct Form {
    fills: Fills,
    text: String,
    /// The field takes the keyboard.
    focus: bool,
    /// The request that carries it.
    waits: Option<u64>,
    refusal: Option<String>,
}

impl Form {
    /// What was typed stays, to be changed or tried again.
    fn refuse(&mut self, why: impl Into<String>) {
        self.waits = None;
        self.refusal = Some(why.into());
        self.focus = true;
    }
}

impl Default for Memory {
    fn default() -> Self {
        Self {
            live: Followed::new(LIVE, SUBSCRIBE),
            state: None,
            form: None,
            brought: Vec::new(),
            keeping: None,
            every_change: false,
            calls: BTreeMap::new(),
            sent: 0,
        }
    }
}

impl Memory {
    /// Another server: nothing of the last one's stays, nor the answers to come from it.
    pub(crate) fn forget_server(&mut self) {
        *self = Self {
            sent: self.sent,
            ..Self::default()
        };
    }

    pub(crate) fn state(&self) -> Option<Arc<State>> {
        self.state.clone()
    }
}

impl App {
    /// Whether the server keeps the memories itself.
    pub(crate) fn keeps_memory(&self) -> bool {
        self.capability(CAPABILITY)
    }

    /// Whether something can be asked of the memory now.
    fn memory_listens(&self) -> bool {
        self.connected() && self.remembered.live.is_fresh()
    }

    /// Every frame: follows the state for as long as the server keeps the memories.
    pub(crate) fn watch_memory(&mut self, ctx: &egui::Context) {
        if !self.keeps_memory() {
            if self.remembered.live.is_followed() {
                let stop = self.remembered.live.forget();
                self.remembered.forget_server();
                self.send(stop);
            }
        } else if self.connected()
            && let Some(ask) = self.remembered.live.watch(ctx)
        {
            self.send(ask);
        }
    }

    fn retry_memory(&mut self) {
        if let Some(stop) = self.remembered.live.retry() {
            self.send(stop);
        }
    }

    /// Sends a change, whose answer says what came of it. Returns its number.
    fn ask_memory(&mut self, call: Call) -> u64 {
        self.remembered.sent += 1;
        let number = self.remembered.sent;
        let key = format!("{PREFIX}call:{number}");
        self.send_request(key, call.method(), call.payload());
        self.remembered.calls.insert(number, call);
        number
    }

    /// Asks what a notice still offers. While the server is not heard, the offer stays.
    pub(crate) fn ask_memory_again(&mut self, call: Call) {
        if self.memory_listens() {
            self.ask_memory(call);
        } else {
            let toast = Toast::new(Kind::Error, "Could not undo it").description(AWAY);
            self.offer_memory_undo(toast, "Try again", call, None);
        }
    }

    /// Asks a change of the page's, unless the server is not heard.
    pub(crate) fn change_remembered(&mut self, call: Call) {
        if self.memory_listens() {
            self.ask_memory(call);
        } else {
            let toast = Toast::new(Kind::Error, "The memory was not changed");
            self.toasts.add(toast.description(AWAY));
        }
    }

    fn offer_memory_undo(
        &mut self,
        mut toast: Toast,
        label: &str,
        call: Call,
        timeout: Option<f64>,
    ) {
        let action = toasts::Action::AskMemory(Box::new(call));
        toast.action = Some((label.into(), action));
        toast.timeout = timeout;
        self.toasts.add(toast);
    }

    /// The answers to all that this module asks.
    pub(crate) fn memory_result(&mut self, key: &str, result: &Result<Value, String>) -> bool {
        let Some(rest) = key.strip_prefix(PREFIX) else {
            return false;
        };
        match rest.strip_prefix("call:").map(str::parse) {
            Some(Ok(number)) => self.memory_answered(number, result),
            Some(Err(_)) => {}
            None => {
                if let Some(state) = self.remembered.live.hear(result, State::read) {
                    self.remembered.state = Some(Arc::new(state));
                }
                if self.remembered.live.is_over() {
                    // A new connection would open it twice.
                    self.streams.retain(|(open, ..)| open != LIVE);
                }
            }
        }
        true
    }

    fn memory_answered(&mut self, number: u64, result: &Result<Value, String>) {
        let Some(call) = self.remembered.calls.remove(&number) else {
            return;
        };
        let made = result.as_ref().map(Made::read);
        if self.remembered.keeping == Some(number) {
            self.remembered.keeping = None;
            if made.is_ok() {
                self.remembered.brought.clear();
            }
        }
        let form = self.remembered.form.as_mut();
        if let Some(form) = form.filter(|form| form.waits == Some(number)) {
            match &made {
                Ok(_) => self.remembered.form = None,
                Err(error) => {
                    form.refuse(*error);
                    return;
                }
            }
        }
        match made {
            Ok(made) => self.memory_changed(&call, made),
            Err(error) => {
                let title = match call {
                    Call::Undo { .. } => "Could not undo it",
                    _ => "The memory was not changed",
                };
                let toast = Toast::new(Kind::Error, title).description(error.clone());
                self.toasts.add(toast);
            }
        }
    }

    /// Says what a change did, and offers to undo it.
    fn memory_changed(&mut self, call: &Call, made: Made) {
        let Some(title) = call.said(&made) else {
            return;
        };
        let kind = match made.change {
            Some(_) => Kind::Success,
            None => Kind::Info,
        };
        let mut toast = Toast::new(kind, title);
        if made.left > 0 {
            let left = format!("{} changed meanwhile, and stay as they are.", made.left);
            toast = toast.description(left);
        }
        match made.change {
            Some(change) => {
                self.offer_memory_undo(toast, "Undo", Call::Undo { change }, Some(UNDO))
            }
            None => {
                self.toasts.add(toast);
            }
        }
    }

    /// The connection dropped: nothing tells whether what was on its way arrived, until the state
    /// comes again.
    pub(crate) fn memory_lost(&mut self) {
        self.remembered.live.lose();
        let calls: Vec<u64> = self.remembered.calls.keys().copied().collect();
        for number in calls {
            self.memory_answered(number, &Err(LOST.into()));
        }
    }

    fn write_memory(&mut self, fills: Fills, text: String) {
        self.remembered.form = Some(Form {
            fills,
            text,
            focus: true,
            waits: None,
            refusal: None,
        });
    }

    /// Opens the form for a new memory, of a chat project or of the owner's.
    pub(crate) fn add_remembered(&mut self, project: Option<String>) {
        self.write_memory(Fills::Memory(Writes::new(project)), String::new());
    }

    /// Opens the form on the memory `id`.
    pub(crate) fn correct_remembered(&mut self, id: &str) {
        let state = self.remembered.state();
        if let Some(entry) = state.as_ref().and_then(|state| state.entry(id)) {
            let (id, version) = (entry.id.clone(), entry.version);
            let correction = Writes::Correction { id, version };
            self.write_memory(Fills::Memory(correction), entry.text.clone());
        }
    }

    pub(crate) fn forget_remembered(&mut self, id: &str) {
        let state = self.remembered.state();
        if let Some(entry) = state.as_ref().and_then(|state| state.entry(id)) {
            self.change_remembered(entry.forget());
        }
    }

    /// Forgets all that every chat knows, or the memories of a chat project.
    pub(crate) fn forget_all_remembered(&mut self, project: Option<&str>) {
        let state = self.remembered.state();
        if let Some(call) = state.and_then(|state| state.forget_all(project)) {
            self.change_remembered(call);
        }
    }

    /// The form, over whatever page shows.
    pub(crate) fn memory_form(&mut self, ui: &mut Ui, screen: Rect) {
        let Some(form) = &mut self.remembered.form else {
            return;
        };
        let (title, hint, save) = match &form.fills {
            Fills::Memory(Writes::New { .. }) => ("Add a memory", "What to remember", "Add"),
            Fills::Memory(Writes::Correction { .. }) => {
                ("Correct a memory", "What to remember", "Save")
            }
            Fills::Memory(Writes::Sentence) => (
                "Say what to change",
                "\u{201c}I moved to Lyon\u{201d}, or \u{201c}Forget the cooking\u{201d}",
                "Change",
            ),
            Fills::Answer => ("What it answered", "Paste its answer here", "Read it"),
        };
        let shown = TextDialog {
            title,
            hint,
            save,
            tall: SHORT,
            forget: matches!(form.fills, Fills::Memory(Writes::Correction { .. })),
            note: match (&form.refusal, form.waits) {
                (_, Some(_)) => Some("Asking the server\u{2026}"),
                (Some(refusal), None) => Some(refusal),
                (None, None) => None,
            },
            waits: form.waits.is_some(),
        };
        let focus = std::mem::take(&mut form.focus);
        match text_dialog(ui, screen, &shown, &mut form.text, focus) {
            None => {}
            Some(Pressed::Close) => self.remembered.form = None,
            Some(Pressed::Save) => self.send_written(),
            Some(Pressed::Forget) => {
                let form = self.remembered.form.take();
                let fills = form.map(|form| form.fills);
                if let Some(Fills::Memory(Writes::Correction { id, .. })) = fills {
                    self.forget_remembered(&id);
                }
            }
        }
    }

    /// Sends what the form holds, which stays there until the server took it.
    fn send_written(&mut self) {
        let listens = self.memory_listens();
        let state = self.remembered.state();
        let Some(form) = &mut self.remembered.form else {
            return;
        };
        let Fills::Memory(writes) = &form.fills else {
            match Brought::read(&form.text) {
                Ok(lines) => {
                    self.remembered.brought = lines;
                    self.remembered.form = None;
                }
                Err(why) => form.refuse(why),
            }
            return;
        };
        if !listens {
            form.refuse(AWAY);
            return;
        }
        let known = state.unwrap_or_default();
        let call = match writes.call(&known, &form.text, form.refusal.as_deref()) {
            Ok(call) => call,
            Err(why) => return form.refuse(why),
        };
        let number = self.ask_memory(call);
        if let Some(form) = &mut self.remembered.form {
            form.waits = Some(number);
            form.refusal = None;
        }
    }
}
