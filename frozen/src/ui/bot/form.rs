//! The dialog that has the Bot follow something, or changes what it follows: its kind first, then
//! what that kind needs. What was typed stays until the server took it (`pluto_core::bot::draft`
//! says the limits first, and the server has the last word).

use chrono::Local;
use eframe::egui::{Id, Key, Modifiers, Rect, Ui};
use pluto_core::bot::Kind;
use pluto_core::bot::draft::{Draft, LONGEST_SOUGHT, LONGEST_TITLE, MOST, REPEATS, When, duration};
use pluto_core::forge::one_line;

use super::page::FOLLOW;
use crate::app::App;
use crate::ui::chat::read_time_zone;
use crate::ui::forge::{Choice, Choices, Choosing, Chose};
use crate::ui::scheduled_tasks::parts::{
    CONTROL, Dialog, Field, GAP, Said, label, labeled, line, pair, select, switch_line, toggles,
    trigger,
};

const THREAD: &str = "bot-thread";
const EVERY: &str = "bot-every";
const NO_THREAD: &str = "Choose a thread";

pub(super) struct Form {
    draft: Draft,
    /// Why it was not taken: the server's own words, or what the form saw first.
    problem: Option<String>,
    /// The number of its request on its way.
    sending: Option<u64>,
    /// The title of the thread that is chosen.
    thread: String,
    threads: Option<Threads>,
    /// The name of the time zone that this computer's hours are read in, shown beside the hour. It is
    /// read again when the form is sent, as the hour is.
    pub(super) zone: Option<String>,
}

/// The threads to choose from, while their list is open.
struct Threads {
    choices: Choices,
    /// Worked out when the list opens and when its search changes: the threads are thousands.
    rows: Option<(Vec<String>, Vec<Choice>)>,
}

impl Form {
    pub(super) fn waits_for(&self, number: u64) -> bool {
        self.sending == Some(number)
    }

    /// The server did not take it: it is there to be sent again.
    pub(super) fn refused(&mut self, error: &str) {
        self.sending = None;
        self.problem = Some(error.to_owned());
    }
}

/// What the dialog says of a kind.
fn about(kind: &Kind) -> &'static str {
    match kind {
        Kind::Thread => "The Bot tells you when the thread ends, fails or waits for you.",
        Kind::Page => {
            "The Bot looks at a page from time to time, and tells you when what you chose happens."
        }
        Kind::Price => {
            "The Bot looks at a price from time to time, and tells you when it changes, or only \
             once it is under the one you give."
        }
        Kind::Release => {
            "The Bot tells you when a new version of something is out: a repository on GitHub, or \
             any feed (Atom or RSS)."
        }
        Kind::Tests => {
            "The Bot tells you when the tests of a repository on GitHub start failing, and when \
             they pass again."
        }
        Kind::Reminder => "The Bot reminds you at the hour you choose, on this computer's clock.",
        Kind::Summary | Kind::Asks | Kind::Idea | Kind::Unknown(_) => "",
    }
}

impl App {
    /// Opens the form for something new, or to change what `draft` holds.
    pub(super) fn open_bot_form(&mut self, draft: Option<Draft>) {
        let new = || Draft::new(self.now.with_timezone(&Local).naive_local());
        let draft = draft.unwrap_or_else(new);
        let thread = draft.thread.as_deref();
        let thread = thread.map(|id| match self.listed_thread(id) {
            Some(thread) => one_line(&thread.title),
            None => "A thread that is no longer in the list".to_owned(),
        });
        self.open_menu = None;
        self.bot.form = Some(Form {
            draft,
            problem: None,
            sending: None,
            thread: thread.unwrap_or_else(|| NO_THREAD.to_owned()),
            threads: None,
            zone: read_time_zone(),
        });
    }

    pub(super) fn bot_form_dialog(&mut self, ui: &mut Ui) {
        let Some(mut form) = self.bot.form.take() else {
            return;
        };
        if let Some(threads) = &mut form.threads {
            threads.choices.keys(ui);
        }
        let mut open = self.open_menu.take();
        let listens = self.bot_listens();
        let busy = form.sending.is_some();
        let editing = form.draft.editing().is_some();
        let words = match (busy, editing) {
            (true, _) => "Sending\u{2026}",
            (false, true) => "Save",
            (false, false) => "Follow",
        };
        let says = self.bot_says();
        let edit = format!("Edit what {} follows", self.bot_within());
        let count = self.bot.state.as_ref().map_or(0, |state| state.followed());
        let full =
            format!("{says} follows {MOST} things at most: stop following one of them first.");
        let notice = match () {
            _ if busy => None,
            _ if !listens => Some("Not connected: this can be sent once the connection is back."),
            _ if !editing && count >= MOST => Some(full.as_str()),
            _ => None,
        };
        let problem = form.problem.clone();
        let kind = form.draft.kind.clone();
        let dialog = Dialog {
            id: "bot-form",
            page: kind.word(),
            title: if editing { &edit } else { FOLLOW },
            about: about(&kind),
            width: 520.0,
            closes: !busy,
            covered: open.is_some() || form.threads.is_some(),
            notice,
            problem: problem.as_deref(),
            buttons: [("Cancel", !busy), (words, listens && !busy)],
        };
        let screen = ui.ctx().content_rect();
        let sends = listens && !busy && !dialog.covered && return_in(ui, &LINES);
        let mut chooses = None;
        let said = dialog.show(ui, screen, |ui| {
            if busy {
                // What was typed now would go with the form once it is taken.
                ui.disable();
            }
            Some(fields(ui, &mut form, &mut open, &mut chooses))
        });
        self.open_menu = open;
        if let Some(place) = chooses {
            form.threads = match form.threads.take() {
                Some(_) => None,
                None => Some(Threads {
                    choices: Choices::onwards_from(place, Id::new(THREAD)),
                    rows: None,
                }),
            };
        }
        self.bot_threads(ui, &mut form);
        match said.or(sends.then_some(Said::Button(1))) {
            Some(Said::Close | Said::Button(0)) => return,
            Some(Said::Button(_)) => {
                let now = chrono::Utc::now();
                form.zone = read_time_zone();
                match form.draft.call(now, &Local, form.zone.as_deref()) {
                    // Nothing was changed.
                    Ok(None) => return,
                    Ok(Some(call)) => {
                        self.ask_bot(call);
                        form.sending = Some(self.bot.sent);
                        form.problem = None;
                    }
                    Err(problem) => form.problem = Some(problem),
                }
            }
            None => {}
        }
        self.bot.form = Some(form);
    }

    /// The list of threads, over the form.
    fn bot_threads(&mut self, ui: &mut Ui, form: &mut Form) {
        let Some(mut threads) = form.threads.take() else {
            return;
        };
        let (ids, rows) = match threads.rows.take() {
            Some(rows) => rows,
            None => {
                let state = self.bot.state.as_ref();
                let own = form.draft.thread.as_deref();
                let followed = |id: &str| {
                    Some(id) != own
                        && state.is_some_and(|state| state.follow_of_thread(id).is_some())
                };
                let found = self.threads_named(threads.choices.query()).into_iter();
                let rows = found.map(|(thread, project)| {
                    let title = one_line(&thread.title);
                    let followed = followed(&thread.id);
                    let choice = Choice {
                        name: match title.is_empty() {
                            true => "Untitled thread".to_owned(),
                            false => title,
                        },
                        about: if followed { "Followed" } else { project }.to_owned(),
                        disabled: followed,
                        ..Choice::default()
                    };
                    (thread.id.clone(), choice)
                });
                rows.unzip()
            }
        };
        let offer = Choosing {
            title: "Thread to follow",
            hint: Some("Search threads or projects\u{2026}"),
            nested: false,
            rows: &rows,
            note: rows.is_empty().then_some("No thread is named so."),
        };
        match threads.choices.show(ui, &offer) {
            Chose::Closed => return,
            Chose::Row(row) => {
                if let (Some(id), Some(choice)) = (ids.get(row), rows.get(row)) {
                    form.draft.thread = Some(id.clone());
                    form.thread = choice.name.clone();
                    form.problem = None;
                }
                threads.choices.release(ui);
                return;
            }
            Chose::Typed => ui.ctx().request_repaint(),
            Chose::Nothing | Chose::Back => threads.rows = Some((ids, rows)),
        }
        form.threads = Some(threads);
    }
}

/// The fields, from the top down. Returns the first, where the keyboard begins; `chooses` is where
/// the list of threads opens, once it is asked for.
fn fields(
    ui: &mut Ui,
    form: &mut Form,
    open: &mut Option<String>,
    chooses: &mut Option<Rect>,
) -> Id {
    let draft = &mut form.draft;
    let mut first = None;
    if draft.editing().is_none() {
        label(ui, "What to follow", "");
        let kinds: Vec<_> = Kind::FOLLOWED
            .iter()
            .map(|kind| (kind.label(), *kind == draft.kind, true))
            .collect();
        if let Some(chosen) = toggles(ui, "bot-kind", 10.0, &kinds) {
            draft.kind = Kind::FOLLOWED[chosen].clone();
            form.problem = None;
        }
        first = Some(Id::new(("bot-kind", 0_usize)));
        ui.add_space(GAP);
    }
    let own = match draft.kind {
        Kind::Thread => {
            label(ui, "Thread", "");
            let place = line(ui, CONTROL);
            let icon = Some("square-terminal");
            if trigger(ui, place, Id::new(THREAD), "Thread", &form.thread, icon) {
                *chooses = Some(place);
            }
            Id::new(THREAD)
        }
        Kind::Page => page(ui, draft),
        Kind::Price => {
            pair(ui, |ui, index| match index {
                0 => address(ui, draft, "https://shop.example/a-thing"),
                _ => {
                    let below = field("bot-below", "Tell me under", "600");
                    let hint = "optional: else any change";
                    labeled(ui, below.name, hint, &below, &mut draft.below);
                }
            });
            Id::new(ADDRESS)
        }
        Kind::Release => {
            address(ui, draft, "https://github.com/owner/name");
            ui.add_space(GAP);
            let about = "Betas and release candidates, not only the finished versions.";
            let previews = &mut draft.previews;
            switch_line(ui, "bot-previews", "Previews too", about, previews);
            Id::new(ADDRESS)
        }
        Kind::Tests => {
            let repository = field("bot-repository", "Repository", "owner/name");
            let first = repository.id;
            pair(ui, |ui, index| match index {
                0 => labeled(ui, repository.name, "", &repository, &mut draft.repository),
                _ => {
                    let branch = field("bot-branch", "Branch", "main");
                    let hint = "optional: the default one";
                    labeled(ui, branch.name, hint, &branch, &mut draft.branch);
                }
            });
            first
        }
        Kind::Reminder => reminder(ui, draft, form.zone.as_deref().unwrap_or_default()),
        Kind::Summary | Kind::Asks | Kind::Idea | Kind::Unknown(_) => Id::new("bot-title"),
    };
    if draft.looks() {
        ui.add_space(GAP);
        label(ui, "Look every", draft.limits());
        let place = line(ui, CONTROL);
        let (times, chosen) = (draft.times(), draft.minutes());
        let names: Vec<String> = times.iter().map(|time| duration(*time)).collect();
        let choices: Vec<_> = names
            .iter()
            .zip(&times)
            .map(|(name, time)| (name.as_str(), *time == chosen))
            .collect();
        let now = duration(chosen);
        if let Some(picked) = select(ui, place, open, EVERY, "Look every", &now, &choices) {
            draft.look_every(times[picked]);
        }
    }
    ui.add_space(GAP);
    let example = match draft.kind {
        Kind::Thread => "The thread's own title",
        _ => "It finds one",
    };
    let title = field("bot-title", "Name", example);
    let hint = format!("optional, {LONGEST_TITLE} characters at most");
    labeled(ui, title.name, &hint, &title, &mut draft.title);
    first.unwrap_or(own)
}

const ADDRESS: &str = "bot-address";
/// The lines that are typed in.
const LINES: [&str; 9] = [
    ADDRESS,
    "bot-below",
    "bot-repository",
    "bot-branch",
    "bot-sought",
    "bot-reminder",
    "bot-day",
    "bot-hour",
    "bot-title",
];

/// Whether Return was pressed in one of `lines`, which keeps the keyboard.
pub(super) fn return_in(ui: &Ui, lines: &[&str]) -> bool {
    let typed_in = ui.memory(|memory| memory.focused());
    typed_in.is_some_and(|id| lines.iter().any(|line| Id::new(line) == id))
        && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Enter))
}

fn field<'a>(id: &str, name: &'a str, example: &'a str) -> Field<'a> {
    Field {
        id: Id::new(id),
        name,
        example,
        secret: false,
    }
}

fn address(ui: &mut Ui, draft: &mut Draft, example: &str) {
    let address = field(ADDRESS, "Address", example);
    labeled(ui, address.name, "", &address, &mut draft.address);
}

fn page(ui: &mut Ui, draft: &mut Draft) -> Id {
    address(ui, draft, "https://example.org/releases");
    ui.add_space(GAP);
    label(ui, "Tell me when", "");
    let choices = When::ALL.map(|(when, words)| (words, when == draft.when, true));
    if let Some(chosen) = toggles(ui, "bot-when", 10.0, &choices) {
        draft.when = When::ALL[chosen].0;
    }
    if draft.when != When::Changes {
        ui.add_space(GAP);
        let sought = field("bot-sought", "The text to look for", "In stock");
        let hint = format!("{LONGEST_SOUGHT} characters at most");
        labeled(ui, sought.name, &hint, &sought, &mut draft.sought);
    }
    Id::new(ADDRESS)
}

fn reminder(ui: &mut Ui, draft: &mut Draft, zone: &str) -> Id {
    let text = field("bot-reminder", "Remind me", "To call the garage");
    labeled(ui, text.name, "", &text, &mut draft.text);
    ui.add_space(GAP);
    pair(ui, |ui, index| match index {
        0 => {
            let day = field("bot-day", "Day", "2026-12-31");
            labeled(ui, day.name, "year-month-day", &day, &mut draft.day);
        }
        _ => {
            let hour = field("bot-hour", "Hour", "14:30");
            labeled(ui, hour.name, zone, &hour, &mut draft.hour);
        }
    });
    ui.add_space(GAP);
    label(ui, "Again", "");
    let choices = REPEATS.map(|(word, words)| (words, word == draft.repeat, true));
    if let Some(chosen) = toggles(ui, "bot-repeat", 10.0, &choices) {
        draft.repeat = REPEATS[chosen].0.to_owned();
    }
    text.id
}
