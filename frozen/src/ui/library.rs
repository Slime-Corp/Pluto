//! The Library (docs/library.md): what an agent can be asked to draw, on a page of its own with a
//! row in the sidebar. A kind opens the sheet that a design is asked with (`design_home`).
//!
//! The server keeps the kinds and tells them whole at each change (`followed`), whatever page
//! shows: the sheet opens at once, and what another client changes is here too. Nothing of the
//! Library is there on a server without it (`CAPABILITY`).
//!
//! `kinds` draws them, with what changes them; `pluto_core::library_kinds` reads them and holds the
//! rules. This is a plain page: the one on uwui is drawn already.

mod design;
mod kinds;
mod made;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::sync::Arc;

use eframe::egui::{self, Pos2, Rect, ScrollArea, Ui, UiBuilder, Vec2};
use pluto_core::library_kinds::draft::Draft;
use pluto_core::library_kinds::sheet::{self, CodeProject, Look};
use pluto_core::library_kinds::{CAPABILITY, Call, SUBSCRIBE, State};
use serde_json::Value;

use crate::app::{App, Page};
use crate::theme::{self, Weight, font};
use crate::ui::followed::Followed;
use crate::ui::forge::{Blank, Notice};
use crate::ui::settings_parts::{hairline, paint_text};
use crate::ui::toasts::{self, Kind, Toast};
use crate::ui::widgets;
use design::Designs;
pub(crate) use kinds::kind_icon;
use kinds::{Form, Opened};
use made::MadeThings;

const PREFIX: &str = "library-kinds:";
const LIVE: &str = "library-kinds:live";
const LOST: &str =
    "The connection dropped before the server answered, which may have done it all the same.";
/// Under what of the page is read: a notice's button too.
const TRY_AGAIN: &str = "Try again";
/// The widest that the page's content is.
const WIDEST: f32 = 960.0;
/// How long a notice offers to put back what was just taken off, in seconds.
const UNDO: f64 = 10.0;

/// What a client knows of the Library of the server that it is on.
pub(crate) struct Library {
    live: Followed,
    /// As the server last said it.
    state: Option<Arc<State>>,
    /// The menu that is open over the page.
    menu: Option<Opened>,
    form: Option<Form>,
    /// Apart: the client is moved whole on the stack, which has room for no more.
    made: Box<MadeThings>,
    design: Box<Designs>,
    calls: BTreeMap<u64, Sent>,
    /// How many requests were sent, for each to have a number of its own.
    sent: u64,
}

/// A request on its way.
struct Sent {
    call: Call,
    /// The name of its kind, as it was then.
    name: String,
    /// What undoes it.
    undo: Option<Call>,
}

impl Default for Library {
    fn default() -> Self {
        Self {
            live: Followed::new(LIVE, SUBSCRIBE),
            state: None,
            menu: None,
            form: None,
            made: Box::default(),
            design: Box::default(),
            calls: BTreeMap::new(),
            sent: 0,
        }
    }
}

impl Library {
    /// Another server: nothing of the last one's stays, nor the answers to come from it.
    pub(crate) fn forget_server(&mut self) {
        let mut made = std::mem::take(&mut self.made);
        made.forget_server();
        *self = Self {
            made,
            design: Box::new(self.design.of_another_server()),
            sent: self.sent,
            ..Self::default()
        };
    }

    /// The pages that the client's browser holds for the Library.
    pub(crate) fn tabs(&self) -> impl Iterator<Item = u64> {
        self.made.tabs()
    }

    pub(crate) fn forget_tabs(&mut self) {
        self.made.forget_tabs();
    }

    pub(crate) fn state(&self) -> Option<Arc<State>> {
        self.state.clone()
    }

    /// Why the state does not come, or could not be read.
    pub(crate) fn failure(&self) -> Option<&str> {
        self.live.failure()
    }

    fn is_asking(&self, wanted: impl Fn(&Call) -> bool) -> bool {
        self.calls.values().any(|sent| wanted(&sent.call))
    }
}

impl App {
    pub(crate) fn open_library(&mut self) {
        self.page = Some(Page::Library);
        self.open_menu = None;
    }

    /// Whether the server keeps the Library: without it, nothing says a word of it.
    pub(crate) fn has_library(&self) -> bool {
        self.capability(CAPABILITY)
    }

    /// Whether something can be asked of the Library now.
    pub(crate) fn library_listens(&self) -> bool {
        self.connected() && self.library.live.is_fresh()
    }

    /// The projects whose look a design can take.
    pub(crate) fn library_looks(&self) -> Vec<Look> {
        let scratch = self.state.config["scratchWorkspaceRoot"].as_str();
        sheet::looks(&self.state.projects, scratch)
    }

    /// The projects that a design can be built in.
    fn code_projects(&self) -> Vec<CodeProject> {
        let scratch = self.state.config["scratchWorkspaceRoot"].as_str();
        sheet::code_projects(&self.state.projects, scratch)
    }

    /// Every frame: follows the state for as long as the server has a Library.
    pub(crate) fn watch_library(&mut self, ctx: &egui::Context) {
        if !self.has_library() {
            if self.library.live.is_followed() {
                let stop = self.library.live.forget();
                self.library.forget_server();
                self.send(stop);
            }
        } else if self.connected()
            && let Some(ask) = self.library.live.watch(ctx)
        {
            self.send(ask);
        }
        if self.page != Some(Page::Library) {
            self.library.menu = None;
        }
        self.watch_library_made(ctx);
    }

    pub(crate) fn retry_library(&mut self) {
        if let Some(stop) = self.library.live.retry() {
            self.send(stop);
        }
    }

    /// Asks what a notice still offers. While the server is not heard, it says so, and the offer
    /// stays.
    pub(crate) fn ask_library_again(&mut self, call: Call) {
        if self.library_listens() {
            self.ask_library(call);
        } else {
            let why = "The server does not answer for now. Try again once it does.";
            self.offer_to_put_back(call, why);
        }
    }

    /// Sends a change, whose answer says what came of it. Returns its number.
    fn ask_library(&mut self, call: Call) -> u64 {
        self.library.sent += 1;
        let number = self.library.sent;
        let id = match &call {
            Call::Add { .. } => None,
            Call::Change { id, .. }
            | Call::Move { id, .. }
            | Call::TakeOff { id }
            | Call::PutBack { id, .. } => Some(id),
        };
        let state = self.library.state.as_ref().zip(id);
        let name = state.and_then(|(state, id)| Some(state.kind(id)?.name.clone()));
        let undo = match &call {
            Call::TakeOff { id } => {
                let state = self.library.state.as_ref();
                state.and_then(|state| state.back_in_place(id))
            }
            _ => None,
        };
        self.send_request(
            format!("{PREFIX}call:{number}"),
            call.method(),
            call.payload(),
        );
        let name = name.unwrap_or_default();
        self.library.calls.insert(number, Sent { call, name, undo });
        number
    }

    /// The answers to all that this module asks.
    pub(crate) fn library_result(&mut self, key: &str, result: &Result<Value, String>) -> bool {
        let Some(rest) = key.strip_prefix(PREFIX) else {
            return self.library_made_result(key, result)
                || self.library_design_result(key, result);
        };
        match rest.strip_prefix("call:").map(str::parse) {
            Some(Ok(number)) => self.library_answered(number, result),
            Some(Err(_)) => {}
            None => {
                if let Some(state) = self.library.live.hear(result, State::read) {
                    self.library.state = Some(Arc::new(state));
                }
                if self.library.live.is_over() {
                    // A new connection would open it twice.
                    self.streams.retain(|(open, ..)| open != LIVE);
                }
            }
        }
        true
    }

    fn library_answered(&mut self, number: u64, result: &Result<Value, String>) {
        let Some(Sent { call, name, undo }) = self.library.calls.remove(&number) else {
            return;
        };
        let failure = result.as_ref().err();
        let form = self.library.form.as_mut();
        if let Some(form) = form.filter(|form| form.waits_for(number)) {
            match failure {
                None => self.library.form = None,
                Some(error) => form.refused(error),
            }
            return;
        }
        let Some(error) = failure else {
            if let Some(undo) = undo {
                let title = format!("Taken off: {name}");
                let mut toast =
                    Toast::new(Kind::Success, title).description("What was made with it stays.");
                let undo = toasts::Action::AskLibrary(Box::new(undo));
                toast.action = Some(("Undo".into(), undo));
                toast.timeout = Some(UNDO);
                self.toasts.add(toast);
            }
            return;
        };
        let title = match call {
            Call::PutBack { .. } => return self.offer_to_put_back(call, error),
            Call::Add { .. } => "Could not add the kind".to_owned(),
            Call::Change { .. } => format!("Could not change: {name}"),
            Call::Move { .. } => format!("Could not move: {name}"),
            Call::TakeOff { .. } => format!("Could not take off: {name}"),
        };
        self.toasts
            .add(Toast::new(Kind::Error, title).description(error.clone()));
    }

    /// Says that `call`, which puts back a kind, was not done, and offers to ask it again.
    fn offer_to_put_back(&mut self, call: Call, why: &str) {
        let mut toast = Toast::new(Kind::Error, "Could not put the kind back").description(why);
        let again = toasts::Action::AskLibrary(Box::new(call));
        toast.action = Some((TRY_AGAIN.into(), again));
        toast.timeout = None;
        self.toasts.add(toast);
    }

    /// The connection dropped: nothing tells whether what was on its way arrived, until the state
    /// comes again.
    pub(crate) fn library_lost(&mut self) {
        self.library.live.lose();
        self.library_made_lost();
        self.library_design_lost();
        let calls: Vec<u64> = self.library.calls.keys().copied().collect();
        for number in calls {
            self.library_answered(number, &Err(LOST.into()));
        }
    }

    pub(crate) fn library_page(&mut self, ui: &mut Ui, rect: Rect) {
        ui.painter().rect_filled(rect, 0.0, theme::background());
        if let Some(opened) = &mut self.library.menu {
            opened.menu.keys(ui);
        }
        let top = rect.top() + theme::TOPBAR_HEIGHT;
        let bar = Rect::from_min_max(rect.min, Pos2::new(rect.right(), top));
        let body = Rect::from_min_max(Pos2::new(rect.left(), top), rect.max);
        hairline(ui, rect.left(), rect.right(), top - 1.0);
        let (medium, color) = (font(14.0, Weight::Medium), theme::foreground());
        let left = self.titlebar_left(bar);
        let title = widgets::galley(ui, "Library", medium, color, 20.0, bar.right() - left);
        paint_text(ui, Pos2::new(left, bar.center().y - 10.0), title, "Library");
        if self.made_page(ui, body) {
            return;
        }
        match self.library.state() {
            Some(state) => self.library_known(ui, body, &state),
            None => self.library_unknown(ui, body),
        }
        self.library_form(ui);
    }

    fn library_known(&mut self, ui: &mut Ui, body: Rect, state: &State) {
        let mut child = ui.new_child(UiBuilder::new().max_rect(body).id_salt("library"));
        child.set_clip_rect(body.intersect(ui.clip_rect()));
        ScrollArea::vertical()
            .id_salt("library-scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                let width = (body.width() - 32.0).min(WIDEST);
                let left = (body.center().x - width / 2.0).round();
                let place = Rect::from_min_size(
                    Pos2::new(left, ui.cursor().top() + 16.0),
                    Vec2::new(width, 0.0),
                );
                let mut column =
                    ui.new_child(UiBuilder::new().max_rect(place).id_salt("library-column"));
                self.library_notices(&mut column, state, width);
                self.library_kinds(&mut column, state);
                self.library_made(&mut column);
                let end = column.min_rect().bottom() + 24.0;
                ui.allocate_space(Vec2::new(body.width(), end - ui.cursor().top()));
            });
        self.library_menu(ui, state);
    }

    /// What to know before reading what is known, over it.
    fn library_notices(&mut self, ui: &mut Ui, state: &State, width: f32) {
        let mut notices = Vec::new();
        let warning = theme::warning_foreground();
        if !self.connected() {
            let text = format!(
                "{} is not connected. Its Library can be changed again once the connection is back.",
                self.environment_label()
            );
            notices.push(("wifi-off", theme::muted_foreground(), text, None));
        } else if let Some(failure) = self.library.failure() {
            let text = format!("What follows may be old. {failure}");
            notices.push(("triangle-alert", warning, text, Some(TRY_AGAIN)));
        }
        if let Some(problem) = &state.problem {
            notices.push(("info", warning, problem.clone(), None));
        }
        for (icon, color, text, button) in &notices {
            let notice = Notice {
                icon,
                color: *color,
                text,
                button: *button,
            };
            if notice.show(ui, egui::Id::new(("library-notice", icon)), width) {
                self.retry_library();
            }
            ui.add_space(8.0);
        }
    }

    /// This server never told its Library.
    fn library_unknown(&mut self, ui: &mut Ui, body: Rect) {
        let (title, text, can_retry) = self.library_absence();
        let blank = Blank {
            icon: "panels-top-left",
            title: &title,
            text: &text,
            buttons: if can_retry { &[TRY_AGAIN] } else { &[] },
        };
        if blank.show(ui, body).is_some() {
            self.retry_library();
        }
    }

    /// Why nothing is known of the Library, in a title and a line, and whether asking again may
    /// help.
    pub(crate) fn library_absence(&self) -> (String, String, bool) {
        let loading = || ("Loading\u{2026}".to_owned(), String::new(), false);
        if !self.connected() {
            let away = format!("{} is not connected", self.environment_label());
            let text = "Its Library shows again when it reconnects.".to_owned();
            return (away, text, false);
        }
        // Until the server has said what it is, nothing tells what it lacks.
        if self.state.config.is_null() {
            return loading();
        }
        if !self.has_library() {
            let text = "It came with a later version of it.".to_owned();
            return ("This server has no Library".to_owned(), text, false);
        }
        match self.library.failure() {
            Some(failure) => {
                let title = "Could not read the Library".to_owned();
                (title, failure.to_owned(), true)
            }
            None => loading(),
        }
    }

    /// Opens the form for a kind of the owner's own, or to change one.
    fn open_library_form(&mut self, draft: Draft) {
        self.open_menu = None;
        self.library.form = Some(Form::new(draft));
    }
}
