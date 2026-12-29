//! The dialog of the Bot's notebook, which the owner reads and corrects. The Bot may write in it
//! meanwhile: the server then refuses the correction, which stays as it was typed, with the text of
//! now under it. Saved again, it takes the place of that one.

use eframe::egui::{Id, Ui};
use pluto_core::bot::Call;
use pluto_core::bot::notebook::{Notebook as Book, length};
use serde_json::Value;

use super::{LOST, UNREADABLE};
use crate::app::App;
use crate::theme;
use crate::ui::request_wait::takes_presses;
use crate::ui::scheduled_tasks::parts::{
    Dialog, GAP, Said, TEXT_MAX, label, note, read_only, text_area, warning,
};

pub(super) const NOTEBOOK: &str = "Bot notebook";
const TEXT: &str = "bot-notebook-text";
const ABOUT: &str = "What the Bot keeps in mind from one day to the next. It is yours to correct.";
const CHANGED: &str = "The notebook changed since you opened it. What it holds now is below: take \
                       from it what you need, then save again to put your text in its place.";

pub(super) struct Notebook {
    /// The file as the server last sent it; none until it did.
    book: Option<Book>,
    text: String,
    /// It changed while the owner typed.
    changed: bool,
    /// The owner is asked whether to leave what they typed.
    leaving: bool,
    problem: Option<String>,
    /// The number of the request that reads it, and of the one that writes it.
    reading: Option<u64>,
    saving: Option<u64>,
}

impl Notebook {
    pub(super) fn waits_for(&self, number: u64) -> bool {
        [self.reading, self.saving].contains(&Some(number))
    }

    /// The owner typed something that is not saved.
    fn is_typed(&self) -> bool {
        self.book
            .as_ref()
            .is_some_and(|book| book.text != self.text)
    }

    /// What stays of it when the server has no Bot for now: what the owner typed. No answer comes.
    pub(super) fn left(mut self: Box<Self>) -> Option<Box<Self>> {
        (self.reading, self.saving) = (None, None);
        self.is_typed().then_some(self)
    }

    /// The file came.
    fn take(&mut self, answer: &Value) {
        let Some(book) = Book::read(answer) else {
            self.problem = Some(UNREADABLE.into());
            return;
        };
        match &self.book {
            None => self.text = book.text.clone(),
            // Nothing was typed: the text of now takes its place.
            Some(before) if before.text == self.text => self.text = book.text.clone(),
            // The owner's own text, saved without a word of it: the connection dropped then.
            Some(_) if book.text == self.text => (self.changed, self.problem) = (false, None),
            Some(before) => self.changed |= before.text != book.text,
        }
        self.book = Some(book);
    }
}

impl App {
    pub(super) fn open_bot_notebook(&mut self) {
        self.open_menu = None;
        self.ask_bot(Call::Notebook);
        self.bot.notebook = Some(Box::new(Notebook {
            book: None,
            text: String::new(),
            changed: false,
            leaving: false,
            problem: None,
            reading: Some(self.bot.sent),
            saving: None,
        }));
    }

    /// The answer to the request `number` of the dialog.
    pub(super) fn bot_notebook_answered(&mut self, number: u64, result: &Result<Value, String>) {
        let Some(mut notebook) = self.bot.notebook.take() else {
            return;
        };
        if notebook.reading == Some(number) {
            notebook.reading = None;
            match result {
                Ok(answer) => notebook.take(answer),
                Err(error) => notebook.problem = Some(error.clone()),
            }
        } else {
            notebook.saving = None;
            match result {
                Ok(_) => return,
                Err(error) => {
                    notebook.problem = Some(error.clone());
                    // The Bot may have written in it: what it holds now tells.
                    if error != LOST {
                        self.ask_bot(Call::Notebook);
                        notebook.reading = Some(self.bot.sent);
                    }
                }
            }
        }
        self.bot.notebook = Some(notebook);
    }

    pub(super) fn bot_notebook_dialog(&mut self, ui: &mut Ui) {
        let Some(mut notebook) = self.bot.notebook.take() else {
            return;
        };
        let (listens, connected) = (self.bot_listens(), self.connected());
        let busy = notebook.reading.is_some() || notebook.saving.is_some();
        let known = notebook.book.is_some();
        let count = length(&notebook.text);
        let too_long = (notebook.book.as_ref()).is_some_and(|book| !book.takes(&notebook.text));
        notebook.leaving &= notebook.is_typed();
        let notice = match () {
            _ if notebook.saving.is_some() => None,
            _ if !connected => {
                Some("Not connected: this can be saved once the connection is back.")
            }
            _ if notebook.leaving => Some("What you typed is not saved. Save it, or discard it."),
            _ if notebook.changed => Some(CHANGED),
            _ if too_long => Some("This is too long for the Bot to read it whole each time."),
            _ => None,
        };
        // What it holds now says more than the server's refusal.
        let problem = notebook.problem.clone().filter(|_| !notebook.changed);
        let last = match (known, notebook.saving.is_some()) {
            (_, true) => ("Saving\u{2026}", false),
            (true, false) => ("Save", listens && !busy && !too_long),
            (false, false) => ("Try again", listens && !busy),
        };
        // It takes the place of the button that asked for it: a second click there discards nothing.
        let can_leave = takes_presses(ui.ctx(), "bot-notebook", notebook.leaving);
        let can_leave = can_leave || !notebook.leaving;
        let cancel = if notebook.leaving {
            "Discard"
        } else {
            "Cancel"
        };
        let dialog = Dialog {
            id: "bot-notebook",
            page: "",
            title: NOTEBOOK,
            about: ABOUT,
            width: 640.0,
            closes: notebook.saving.is_none(),
            covered: false,
            notice,
            problem: problem.as_deref(),
            buttons: [(cancel, notebook.saving.is_none() && can_leave), last],
        };
        let screen = ui.ctx().content_rect();
        let height = (screen.height() * 0.45).clamp(140.0, 420.0);
        let said = dialog.show(ui, screen, |ui| {
            let muted = theme::muted_foreground();
            let Some(book) = &notebook.book else {
                if notebook.reading.is_some() {
                    note(ui, "Loading\u{2026}", 14.0, muted);
                }
                return None;
            };
            if notebook.saving.is_some() {
                ui.disable();
            }
            let own = if notebook.changed {
                "Your text"
            } else {
                "What it holds"
            };
            label(ui, own, &count);
            let example = "Nothing yet. What you write here, the Bot knows.";
            text_area(ui, Id::new(TEXT), own, example, height, &mut notebook.text);
            if notebook.changed {
                ui.add_space(GAP);
                read_only(
                    ui,
                    Id::new("bot-notebook-now"),
                    "What it holds now",
                    &book.text,
                    TEXT_MAX,
                );
            }
            if !book.path.is_empty() {
                ui.add_space(6.0);
                note(
                    ui,
                    &format!("A file on the server's computer: {}", book.path),
                    12.0,
                    muted,
                );
            }
            if pluto_core::undrawn::named(&notebook.text) != notebook.text {
                ui.add_space(6.0);
                warning(ui, "It holds characters that do not show.");
            }
            Some(Id::new(TEXT))
        });
        match said {
            Some(Said::Close) if notebook.is_typed() => notebook.leaving = true,
            Some(Said::Button(0)) if notebook.is_typed() && !notebook.leaving => {
                notebook.leaving = true;
            }
            Some(Said::Close | Said::Button(0)) => return,
            Some(Said::Button(_)) => match &notebook.book {
                None => {
                    self.ask_bot(Call::Notebook);
                    notebook.reading = Some(self.bot.sent);
                    notebook.problem = None;
                }
                Some(book) if book.text == notebook.text => return,
                Some(book) => {
                    self.ask_bot(book.corrected(&notebook.text));
                    notebook.saving = Some(self.bot.sent);
                    notebook.problem = None;
                    (notebook.changed, notebook.leaving) = (false, false);
                }
            },
            None => {}
        }
        self.bot.notebook = Some(notebook);
    }
}
