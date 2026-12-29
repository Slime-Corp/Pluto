//! What the Library does of a design beside showing it, on a server that can
//! (`pluto_core::library_design`): this holds the requests and the look of the project that the sheet
//! takes; `made::parts` what there is of one that is open.

use std::collections::BTreeMap;

use eframe::egui::{Id, Pos2, Rect, Ui, UiBuilder, Vec2};
use pluto_core::library_design::{CAPABILITY, Call, LOOK_FILE, Look, LookAsked};
use pluto_core::library_kinds::sheet::Offer;
use serde_json::Value;

use super::made::UNREADABLE;
use crate::app::{App, Page};
use crate::model::ModelSelection;
use crate::theme;
use crate::ui::composer::TurnSend;
use crate::ui::forge::Notice;
use crate::ui::scheduled_tasks::parts::{Dialog, Said, read_only};
use crate::ui::toasts::{Kind, Toast};

const PREFIX: &str = "library-design:";

/// What was asked, and the look that the sheet shows.
#[derive(Default)]
pub(super) struct Designs {
    calls: BTreeMap<u64, Call>,
    /// How many requests were sent, for each to have a number of its own.
    sent: u64,
    seen: Option<Seen>,
    reading: Option<Reading>,
}

/// The look of the project that the sheet takes it from.
struct Seen {
    project: String,
    /// None while it is asked.
    told: Option<Result<Look, String>>,
    /// Its text shows, over the page.
    is_open: bool,
}

/// An agent asked to read the look of a project, until its thread started.
struct Reading {
    project: String,
    /// Asked again under this id, the server answers the same design.
    request: String,
    model: Value,
    runtime: String,
    /// The server is making it ready.
    waits: bool,
    /// Its thread on its way (`TurnSend::send_key`).
    launch: Option<String>,
}

impl Designs {
    pub(super) fn of_another_server(&self) -> Self {
        Self {
            sent: self.sent,
            ..Self::default()
        }
    }

    /// The look of `project` changed.
    fn forget(&mut self) {
        self.seen = None;
    }
}

impl App {
    pub(super) fn can_design(&self) -> bool {
        self.capability(CAPABILITY)
    }

    /// Asks the server something, whose answer comes to `design_answered`. Returns its number.
    pub(super) fn ask_design(&mut self, call: Call) -> u64 {
        let designs = &mut self.library.design;
        designs.sent += 1;
        let number = designs.sent;
        let (method, payload) = (call.method(), call.payload());
        designs.calls.insert(number, call);
        self.send_request(format!("{PREFIX}call:{number}"), method, payload);
        number
    }

    /// The answers to all that this module and `made::parts` ask.
    pub(super) fn library_design_result(
        &mut self,
        key: &str,
        result: &Result<Value, String>,
    ) -> bool {
        let Some(rest) = key.strip_prefix(PREFIX) else {
            return false;
        };
        if let Some(Ok(number)) = rest.strip_prefix("call:").map(str::parse)
            && let Some(call) = self.library.design.calls.remove(&number)
        {
            self.design_answered(number, call, result);
        }
        true
    }

    /// The connection dropped: nothing will answer any more.
    pub(super) fn library_design_lost(&mut self) {
        for (number, call) in std::mem::take(&mut self.library.design.calls) {
            self.design_answered(number, call, &Err(super::LOST.into()));
        }
    }

    fn design_answered(&mut self, number: u64, call: Call, result: &Result<Value, String>) {
        let result = result.as_ref().map_err(String::clone);
        match call {
            Call::Look { project } => {
                let seen = self.library.design.seen.as_mut();
                if let Some(seen) = seen.filter(|seen| seen.project == project) {
                    let told = result.and_then(|told| Look::read(told).ok_or(UNREADABLE.into()));
                    seen.told = Some(told);
                }
            }
            Call::ReadLook { .. } => {
                let asked = result.and_then(|told| LookAsked::read(told).ok_or(UNREADABLE.into()));
                match asked {
                    Ok(asked) => self.start_look_reader(&asked),
                    Err(why) => {
                        if let Some(reading) = &mut self.library.design.reading {
                            reading.waits = false;
                        }
                        self.made_failed("Could not have the look read", why);
                    }
                }
            }
            call => {
                if matches!(call, Call::KeepLook { .. }) {
                    self.library.design.forget();
                }
                self.parts_answered(number, call, result);
            }
        }
    }

    /// The sheet opens: a look read before may have changed since.
    pub(crate) fn look_again(&mut self) {
        self.library.design.forget();
    }

    /// Says on the sheet where the look of the project that it takes comes from, and offers to have
    /// it read. Returns how high that is.
    pub(crate) fn sheet_look(
        &mut self,
        ui: &mut Ui,
        offer: Offer,
        selection: &ModelSelection,
        at: Pos2,
        width: f32,
    ) -> f32 {
        let project = self.design_home.look_project(offer);
        let Some(project) = project.filter(|_| self.can_design()) else {
            return 0.0;
        };
        let seen = self.library.design.seen.as_ref();
        if seen.is_none_or(|seen| seen.project != project) {
            if !self.library_listens() {
                return 0.0;
            }
            self.library.design.seen = Some(Seen {
                project: project.clone(),
                told: None,
                is_open: false,
            });
            self.ask_design(Call::Look {
                project: project.clone(),
            });
        }
        let designs = &self.library.design;
        let Some(told) = designs.seen.as_ref().and_then(|seen| seen.told.as_ref()) else {
            return 0.0;
        };
        let reading = designs.reading.as_ref();
        let waits = reading.is_some_and(|reading| reading.waits);
        let muted = theme::muted_foreground();
        let (text, color, button) = match told {
            Err(why) => (why.clone(), theme::warning_foreground(), Some(AGAIN)),
            Ok(look) => match (&look.now, &look.problem) {
                (Some(_), _) => (look.about(), muted, Some(SEE)),
                (None, Some(problem)) => (problem.clone(), theme::warning_foreground(), None),
                (None, None) if waits => {
                    ("Making a design ready for it\u{2026}".into(), muted, None)
                }
                (None, None) => (look.about(), muted, Some(READ)),
            },
        };
        let place = Rect::from_min_size(at, Vec2::new(width, 0.0));
        let mut child = ui.new_child(UiBuilder::new().max_rect(place).id_salt("sheet-look"));
        let notice = Notice {
            icon: "palette",
            color,
            text: &text,
            button,
        };
        if notice.show(&mut child, Id::new("sheet-look"), width) {
            match button {
                Some(SEE) => {
                    if let Some(seen) = &mut self.library.design.seen {
                        seen.is_open = true;
                    }
                }
                Some(READ) => self.read_look(&project, selection),
                _ => self.look_again(),
            }
        }
        self.look_dialog(ui, selection);
        child.min_rect().height()
    }

    /// What the project's `DESIGN.md` says, over the page.
    fn look_dialog(&mut self, ui: &mut Ui, selection: &ModelSelection) {
        let Some(seen) = &self.library.design.seen else {
            return;
        };
        let Some(Ok(look)) = seen.told.as_ref().filter(|_| seen.is_open) else {
            return;
        };
        let Some(now) = &look.now else {
            return;
        };
        let title = format!("The look of {}", look.name);
        let dialog = Dialog {
            id: "library-look",
            page: &seen.project,
            title: &title,
            about: "What DESIGN.md says at the root of the project. To compare it with the code, have \
                    it read again: nothing is written before you have seen it.",
            width: 720.0,
            closes: true,
            covered: false,
            notice: now.is_cut.then_some("This is its start alone."),
            problem: look.problem.as_deref(),
            buttons: [
                (READ_AGAIN, look.problem.is_none() && self.library_listens()),
                ("Close", true),
            ],
        };
        let screen = ui.ctx().content_rect();
        let said = dialog.show(ui, screen, |ui| {
            let id = Id::new("library-look-text");
            read_only(ui, id, LOOK_FILE, &now.text, 480.0);
            Some(id)
        });
        let project = seen.project.clone();
        if said.is_some()
            && let Some(seen) = &mut self.library.design.seen
        {
            seen.is_open = false;
        }
        if said == Some(Said::Button(0)) {
            self.read_look(&project, selection);
        }
    }

    /// Asks for a design in which an agent reads the look of `project`: it proposes, and writes
    /// nothing in the project.
    fn read_look(&mut self, project: &str, selection: &ModelSelection) {
        let before = self.library.design.reading.as_ref();
        let before = before.filter(|reading| reading.project == project);
        if before.is_some_and(|reading| reading.waits)
            || !self.library_listens()
            || !self.may_start_turn(&selection.instance_id)
        {
            return;
        }
        let before = self.library.design.reading.take();
        let before = before.filter(|reading| reading.project == project);
        let new = || uuid::Uuid::new_v4().to_string();
        let request = before.map_or_else(new, |reading| reading.request);
        self.library.design.reading = Some(Reading {
            project: project.to_owned(),
            request: request.clone(),
            model: pluto_core::model_options::wire(selection),
            runtime: self.composer_runtime_mode(true),
            waits: true,
            launch: None,
        });
        self.ask_design(Call::ReadLook {
            request,
            project: project.to_owned(),
        });
    }

    /// The design is ready: starts its thread.
    fn start_look_reader(&mut self, asked: &LookAsked) {
        let Some(reading) = &mut self.library.design.reading else {
            return;
        };
        reading.waits = false;
        let thread_id = uuid::Uuid::new_v4().to_string();
        let mut input = crate::ui::composer::launch_input(
            &thread_id,
            &asked.place.project,
            &asked.title,
            &asked.brief,
            &reading.model,
            &reading.runtime,
            "default",
        );
        asked.place.lead(&mut input);
        let send = TurnSend {
            thread_id: thread_id.clone(),
            before: Vec::new(),
            message: input,
            launch: true,
            uploads: Vec::new(),
            redirect: None,
        };
        reading.launch = Some(send.send_key());
        if !self.start_turn(send) {
            // It said why.
            return;
        }
        self.mark_design_project(&asked.place.folder);
        // Who left the page meanwhile stays where they went.
        if self.page == Some(Page::Design) {
            self.select_thread(Some(thread_id));
        }
    }

    /// The thread of the message `key` started: the look read again is another design.
    pub(crate) fn look_read(&mut self, key: &str) {
        let reading = &mut self.library.design.reading;
        reading.take_if(|reading| reading.launch.as_deref() == Some(key));
    }

    pub(super) fn made_failed(&mut self, title: &str, why: String) {
        self.toasts
            .add(Toast::new(Kind::Error, title).description(why));
    }
}

const SEE: &str = "See it";
const READ: &str = "Read its look";
const READ_AGAIN: &str = "Read it again";
const AGAIN: &str = super::TRY_AGAIN;
