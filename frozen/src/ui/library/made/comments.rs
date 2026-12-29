//! The owner's comments on the page of the one that is open (docs/rules/what-agents-made.md): put on
//! an element or on a region of it, listed beside it, then sent together to its conversation.
//!
//! The server keeps them. This module holds what is being written and what was asked of the server;
//! `list` draws the panel, `page` what is over the page.

mod list;
mod page;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use eframe::egui::{Pos2, Rect};
use pluto_core::library_made::comments::{
    Batch, CAPABILITY, Comment, Comments, Places, Spot, State, Written,
};
use pluto_core::library_made::{Call, FileType};
use serde_json::{Value, json};

use super::detail::{Detail, UNREADABLE};
use crate::app::App;
use crate::ui::attachments;
use crate::ui::composer::TurnSend;
use crate::ui::toasts::{Action, Kind, Toast};
use page::Glance;
pub(super) use page::Shown;

/// What is said of one thing made, kept while something is being written or sent, though it closed.
#[derive(Default)]
pub(super) struct Remarks {
    kept: Option<Comments>,
    /// The request that `kept` answered: an older one that comes later says nothing new.
    kept_by: u64,
    failure: Option<String>,
    draft: Option<Draft>,
    leaving: Option<Leaving>,
}

/// The message on its way.
enum Leaving {
    /// The server is gathering its comments.
    Gathered,
    /// The command that dispatches it, and its id.
    Sent(String, String),
}

/// A comment being written.
struct Draft {
    on: On,
    text: String,
    /// It is to be kept as soon as its picture is cut.
    wanted: bool,
    /// The request that keeps it.
    asked: Option<u64>,
    failure: Option<String>,
}

enum On {
    New(Box<New>),
    /// One that the server keeps, by its id.
    Old(String),
}

struct New {
    id: String,
    file: String,
    version: Option<String>,
    spot: Spot,
    /// Cut on a thread of its own: unset until then, and none when there is nothing to show.
    picture: Arc<OnceLock<Option<String>>>,
}

impl Remarks {
    fn listed(&self) -> &[Comment] {
        self.kept.as_ref().map_or(&[], |kept| &kept.listed)
    }

    pub(super) fn is_busy(&self) -> bool {
        self.draft.is_some() || self.leaving.is_some()
    }

    /// The comments as the server has them now, by its answer to the request `number`.
    fn keep(&mut self, number: u64, comments: Comments) {
        let Some(draft) = &mut self.draft else {
            return self.replace(number, comments);
        };
        let id = match &draft.on {
            On::New(new) => new.id.clone(),
            On::Old(id) => id.clone(),
        };
        let saved = comments.listed.iter().find(|comment| comment.id == id);
        if let Some(saved) = saved {
            let same = saved.text == draft.text.trim();
            let asked = draft.asked == Some(number);
            if asked {
                draft.asked = None;
            }
            match draft.on {
                // Kept, though its answer may have been lost.
                On::New(_) if same => self.draft = None,
                // Written on since: what is new changes the one that is kept.
                On::New(_) => draft.on = On::Old(id),
                On::Old(_) if same && asked => self.draft = None,
                On::Old(_) => {}
            }
        }
        self.replace(number, comments);
    }

    fn replace(&mut self, number: u64, comments: Comments) {
        if number >= self.kept_by {
            self.kept = Some(comments);
            self.kept_by = number;
            self.failure = None;
        }
    }

    /// What the button that sends them says; none when none waits.
    fn send_label(&self) -> Option<String> {
        self.kept.as_ref()?.send_label()
    }
}

/// The panel beside the page, and what the page told.
#[derive(Default)]
pub(super) struct Panel {
    pub(super) is_open: bool,
    /// The pointer picks an element instead of using the page.
    picking: bool,
    /// The last point that the page was asked about.
    pointed: Option<Pos2>,
    /// The region being drawn.
    drawn: Option<Rect>,
    /// The one whose place is shown.
    chosen: Option<String>,
    /// The one to scroll to, once the page shows its file.
    brought: Option<String>,
    /// The one that is about to be removed, once the owner says yes.
    to_remove: Option<String>,
    places: Option<Places>,
    look: Glance,
    /// The field has just come: what is typed goes to it.
    takes_keys: bool,
    /// How high each row of the list was: far from what is in view, its place is kept, not drawn.
    heights: HashMap<String, f32>,
}

/// What was asked of the panel while it was drawn.
enum Wish {
    Pick,
    Keep,
    Drop,
    Edit(String),
    AskRemoval(String),
    Remove(String),
    Show(String),
    Send,
}

impl Panel {
    /// Whether the page's own clicks are taken from it.
    pub(super) fn picks(&self) -> bool {
        self.is_open && self.picking
    }
}

impl Detail {
    /// Whether what shows can be commented: one page, whole.
    fn takes_comments(&self) -> bool {
        self.beside.shows_page()
            && self.views.len() == 1
            && self.shown_type() == Some(&FileType::Page)
    }
}

impl App {
    /// Whether the panel is offered on `open`.
    pub(super) fn has_comments(&self, open: &Detail) -> bool {
        self.capability(CAPABILITY) && open.takes_comments()
    }

    /// The button of the bar: how many wait to be sent.
    pub(super) fn comments_label(&self, id: &str) -> String {
        let remarks = self.library.made.remarks.get(id);
        let listed = remarks.map_or(&[][..], Remarks::listed);
        let waits = |comment: &&Comment| comment.state != State::Sent;
        match listed.iter().filter(waits).count() {
            0 => "Comments".into(),
            count => format!("Comments ({count})"),
        }
    }

    pub(super) fn ask_comments(&mut self, id: &str) {
        if self.capability(CAPABILITY) {
            self.ask_made(Call::Comments { id: id.into() });
        }
    }

    /// Opens or closes the panel. Opened with nothing in it, it is there to put a first one.
    pub(super) fn toggle_comments(&mut self) {
        let made = &mut self.library.made;
        let Some(open) = &mut made.open else {
            return;
        };
        let remarks = made.remarks.get(&open.made.id);
        let is_empty = remarks.is_none_or(|it| it.listed().is_empty() && it.draft.is_none());
        let panel = &mut open.panel;
        panel.is_open = !panel.is_open;
        panel.picking = panel.is_open && is_empty;
    }

    fn do_comments(&mut self, wish: Wish) {
        let made = &mut self.library.made;
        let Some(open) = &mut made.open else {
            return;
        };
        let id = open.made.id.clone();
        let remarks = made.remarks.entry(id.clone()).or_default();
        let panel = &mut open.panel;
        match wish {
            Wish::Pick => {
                panel.picking = !panel.picking;
                panel.pointed = None;
            }
            Wish::Keep => {
                if let Some(draft) = &mut remarks.draft {
                    draft.wanted = true;
                }
            }
            Wish::Drop => remarks.draft = None,
            Wish::Edit(comment) => {
                let kept = remarks.listed().iter().find(|one| one.id == comment);
                if let Some(kept) = kept.filter(|_| remarks.draft.is_none()) {
                    remarks.draft = Some(Draft::new(On::Old(comment), kept.text.clone()));
                    panel.picking = false;
                    panel.takes_keys = true;
                }
            }
            Wish::AskRemoval(comment) => panel.to_remove = Some(comment),
            Wish::Remove(comment) => {
                self.ask_made(Call::RemoveComment { id, comment });
            }
            Wish::Show(comment) => {
                let file = remarks.listed().iter().find(|one| one.id == comment);
                let file = file.map(|comment| comment.file.clone());
                panel.chosen = Some(comment.clone());
                panel.brought = Some(comment);
                if let Some(file) = file {
                    self.show_made_file(&file);
                }
            }
            Wish::Send => {
                remarks.leaving = Some(Leaving::Gathered);
                self.ask_made(Call::GatherComments { id });
            }
        }
    }

    /// Every frame: keeps what is written, once its picture is cut.
    pub(super) fn keep_written_comments(&mut self) {
        let ready = self.library.made.remarks.iter_mut().filter_map(|(id, it)| {
            let draft = it.draft.as_mut().filter(|draft| draft.wanted)?;
            let call = match &draft.on {
                On::Old(comment) => Call::ChangeComment {
                    id: id.clone(),
                    comment: comment.clone(),
                    text: draft.text.clone(),
                },
                On::New(new) => Call::AddComment {
                    id: id.clone(),
                    comment: Box::new(Written {
                        id: new.id.clone(),
                        text: draft.text.clone(),
                        file: new.file.clone(),
                        version: new.version.clone(),
                        spot: new.spot.clone(),
                        picture: new.picture.get()?.clone(),
                    }),
                },
            };
            (draft.wanted, draft.failure) = (false, None);
            Some((id.clone(), call))
        });
        for (id, call) in ready.collect::<Vec<_>>() {
            let number = self.ask_made(call);
            let remarks = self.library.made.remarks.get_mut(&id);
            if let Some(draft) = remarks.and_then(|remarks| remarks.draft.as_mut()) {
                draft.asked = Some(number);
            }
        }
    }

    /// The answers about comments, whether or not their page is still open. False for another call.
    pub(super) fn comments_answered(
        &mut self,
        number: u64,
        call: &Call,
        result: &Result<Value, String>,
    ) -> bool {
        let id = match call {
            Call::Comments { id }
            | Call::AddComment { id, .. }
            | Call::ChangeComment { id, .. }
            | Call::RemoveComment { id, .. }
            | Call::GatherComments { id }
            | Call::ReleaseComments { id, .. } => id,
            _ => return false,
        };
        if let Call::GatherComments { .. } = call {
            let batch = result.as_ref().map_err(String::clone);
            match batch.and_then(|told| Batch::read(told).ok_or(UNREADABLE.into())) {
                Ok(batch) => self.send_comments(id, batch),
                Err(why) => {
                    if let Some(remarks) = self.library.made.remarks.get_mut(id) {
                        remarks.leaving = None;
                    }
                    self.made_failed("Comments not sent", why);
                    self.ask_comments(id);
                }
            }
            return true;
        }
        let comments = result.as_ref().map_err(String::clone);
        let comments = comments.and_then(|told| Comments::read(told).ok_or(UNREADABLE.into()));
        let server = self.connect.server.clone();
        let remarks = self.library.made.remarks.entry(id.clone()).or_default();
        match (comments, call) {
            (Ok(comments), _) => {
                // Each has a new address: one that did not come is asked for again.
                for comment in &comments.listed {
                    attachments::ask_again(&format!("comment:{server}:{}", comment.id));
                }
                let is_late = number < remarks.kept_by;
                remarks.keep(number, comments);
                if is_late {
                    // What it says is newer than what is shown, or older: only another tells.
                    self.ask_comments(id);
                }
            }
            (Err(why), Call::AddComment { .. } | Call::ChangeComment { .. }) => {
                let draft = remarks.draft.as_mut();
                if let Some(draft) = draft.filter(|draft| draft.asked == Some(number)) {
                    (draft.asked, draft.failure) = (None, Some(why));
                }
            }
            (Err(why), Call::RemoveComment { .. }) => {
                self.made_failed("Could not remove the comment", why);
            }
            // A lost connection is said elsewhere, and they are read again after it.
            (Err(why), _) if remarks.kept.is_some() && why == crate::ui::library::LOST => {}
            (Err(why), _) => remarks.failure = Some(why),
        }
        true
    }

    /// Sends the message of `batch`, as any other to its conversation. The server knows it by the ids
    /// that it gave: sent again after a cut, it is done once.
    fn send_comments(&mut self, id: &str, batch: Batch) {
        let remarks = self.library.made.remarks.entry(id.into()).or_default();
        remarks.leaving = Some(Leaving::Sent(batch.command.clone(), batch.message.clone()));
        let Some(thread) = self.listed_thread(&batch.thread) else {
            let why = "Its conversation is not in the list: it may be archived.";
            self.comments_unsent(&batch.command, Some(why));
            return;
        };
        let selection = &thread.model_selection;
        let mut model = json!({"instanceId": selection.instance_id, "model": selection.model});
        if let Some(options) = &selection.options {
            model["options"] = options.clone();
        }
        let (message, uploads) = batch.message(&model, self.inline_message_context());
        let sent = self.start_turn(TurnSend {
            thread_id: batch.thread,
            before: Vec::new(),
            message,
            launch: false,
            uploads,
            redirect: None,
        });
        if !sent {
            // It said why.
            self.comments_unsent(&batch.command, None);
        }
    }

    /// The thing made whose comments leave by the command `command`, which is over.
    fn comments_left(&mut self, command: &str) -> Option<(String, String)> {
        let each = &mut self.library.made.remarks;
        each.iter_mut().find_map(|(id, remarks)| {
            let is_it =
                |leaving: &mut Leaving| matches!(leaving, Leaving::Sent(it, _) if it == command);
            match remarks.leaving.take_if(is_it)? {
                Leaving::Sent(_, message) => Some((id.clone(), message)),
                Leaving::Gathered => None,
            }
        })
    }

    /// The server took the command `command`.
    pub(crate) fn comments_sent(&mut self, command: &str) {
        let Some((id, _)) = self.comments_left(command) else {
            return;
        };
        let mut toast = Toast::new(Kind::Success, "Comments sent");
        let open = self.library.made.open.as_ref();
        let thread = open.filter(|open| open.made.id == id);
        if let Some(thread) = thread.and_then(|open| open.made.thread.clone()) {
            toast.action = Some(("Open".into(), Action::OpenThread(thread)));
        }
        self.toasts.add(toast);
        self.ask_comments(&id);
    }

    /// The message of the command `command` did not leave: its comments are to send again. False
    /// when it is no message of comments. `why` is said, unless it was already.
    pub(crate) fn comments_unsent(&mut self, command: &str, why: Option<&str>) -> bool {
        let Some((id, message)) = self.comments_left(command) else {
            return false;
        };
        self.ask_made(Call::ReleaseComments { id, message });
        if let Some(why) = why {
            self.made_failed("Comments not sent", why.to_owned());
        }
        true
    }
}

impl Draft {
    fn new(on: On, text: String) -> Self {
        Self {
            on,
            text,
            wanted: false,
            asked: None,
            failure: None,
        }
    }
}
