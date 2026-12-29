//! The line under a chat's answer that says what it did, and what it opens
//! (`pluto_core::answer_traces`, docs/chat.md). Drawn plainly: its look is the next client's.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use eframe::egui::{self, Pos2, Rect, Sense, Ui, Vec2};
use pluto_core::answer_traces::{Opens, Runs, Source, Step, Trace};
use pluto_core::memory::{Call, State};

use crate::app::App;
use crate::theme::{self, Weight, font};
use crate::ui::widgets;

/// Where the text of a step begins, after its word.
const TEXT: f32 = 84.0;
const LINE: f32 = 18.0;
/// Between two steps.
const GAP: f32 = 6.0;

/// What the answers on screen did, read again once the thread or the memory changed.
#[derive(Default)]
pub(crate) struct AnswerTraces {
    /// The state's revision, the thread and the memory that `runs` and `read` come from.
    of: (u64, Option<String>, Option<Arc<State>>),
    runs: Runs,
    read: HashMap<String, Arc<Trace>>,
    /// The runs whose line is open.
    open: HashSet<String>,
}

/// What a press under an answer asks.
enum Asked {
    Open(Opens),
    Page(String),
    Correct(String),
    Undo(String),
}

impl App {
    /// What the answer of `run` did, in a chat.
    fn answer_trace(&mut self, run: &str) -> Option<Arc<Trace>> {
        let thread = self.current_thread()?;
        if !self.is_chat_thread(&thread) {
            return None;
        }
        let memory = self.remembered.state();
        let revision = self.rows_revision();
        let (at, of, from) = &self.answer_traces.of;
        let same_memory = match (from, &memory) {
            (Some(from), Some(memory)) => Arc::ptr_eq(from, memory),
            (from, memory) => from.is_none() && memory.is_none(),
        };
        if *at != revision || of.as_ref() != Some(&thread.id) || !same_memory {
            let detail = self.current_detail()?;
            let traces = &mut self.answer_traces;
            traces.of = (revision, Some(thread.id.clone()), memory.clone());
            traces.runs = Runs::of(&detail);
            traces.read.clear();
        }
        if let Some(trace) = self.answer_traces.read.get(run) {
            return Some(trace.clone());
        }
        let title = |id: &str| self.thread_title(id);
        let trace = self.answer_traces.runs.trace(run, memory.as_deref(), title);
        let trace = Arc::new(trace);
        let read = &mut self.answer_traces.read;
        read.insert(run.to_owned(), trace.clone());
        Some(trace)
    }

    /// The line under the answer of `run`, and below it what it opens.
    pub(crate) fn answer_trace_row(&mut self, ui: &mut Ui, run: &str, width: f32) {
        let Some(trace) = self.answer_trace(run).filter(|trace| !trace.is_empty()) else {
            return;
        };
        let is_open = self.answer_traces.open.contains(run);
        ui.add_space(8.0);
        if line(ui, run, &trace, is_open, width).clicked() {
            let open = &mut self.answer_traces.open;
            if !open.remove(run) {
                open.insert(run.to_owned());
            }
            self.keep_scroll = true;
        }
        if !is_open {
            return;
        }
        let mut asked = None;
        for (at, step) in trace.steps.iter().enumerate() {
            ui.add_space(GAP);
            asked = step_row(ui, (run, at), step, width).or(asked);
        }
        for (at, source) in trace.sources.iter().enumerate() {
            ui.add_space(GAP);
            asked = source_row(ui, (run, at), source, width).or(asked);
        }
        match asked {
            Some(Asked::Open(Opens::Chat(thread))) => {
                // One deleted since has nothing to show.
                if self.state.threads.iter().any(|listed| listed.id == thread) {
                    self.open_thread_route(thread);
                }
            }
            Some(Asked::Open(Opens::File(path))) => self.open_answer_file(&path),
            Some(Asked::Page(url)) => ui.ctx().open_url(egui::OpenUrl::new_tab(url)),
            Some(Asked::Correct(memory)) => self.correct_remembered(&memory),
            Some(Asked::Undo(change)) => self.change_remembered(Call::Undo { change }),
            None => {}
        }
    }
}

/// "4 sources · Used your memory, kept one thing", and whether it is open.
fn line(ui: &mut Ui, run: &str, trace: &Trace, is_open: bool, width: f32) -> egui::Response {
    let said = [trace.sources_label(), trace.summary.clone()];
    let said: Vec<String> = said.into_iter().flatten().collect();
    let said = said.join(" \u{b7} ");
    let (row, _) = ui.allocate_exact_size(Vec2::new(width, 24.0), Sense::hover());
    let shown = widgets::text_width(ui, &said, font(12.0, Weight::Medium)).min(width - 22.0);
    let button = Rect::from_min_size(row.min, Vec2::new(shown + 22.0, row.height()));
    let response = ui.interact(button, ui.id().with(("answer-trace", run)), Sense::click());
    widgets::name_button(&response, &said);
    let color = if response.hovered() {
        theme::foreground()
    } else {
        theme::muted_foreground()
    };
    let text = Rect::from_min_size(button.min, Vec2::new(shown + 1.0, row.height()));
    widgets::text_in(ui, text, &said, font(12.0, Weight::Medium), color);
    let chevron = Rect::from_min_size(
        Pos2::new(text.right() + 4.0, row.top() + 5.0),
        Vec2::splat(14.0),
    );
    let icon = if is_open {
        "chevron-down"
    } else {
        "chevron-right"
    };
    theme::paint_icon(ui, icon, chevron, 14.0, color);
    response
}

/// A press at the right of a row; the next one goes before it.
fn at_right(ui: &mut Ui, row: Rect, right: &mut f32, id: impl egui::AsIdSalt, label: &str) -> bool {
    let width = widgets::text_width(ui, label, font(12.0, Weight::Medium));
    let rect = Rect::from_min_size(Pos2::new(*right - width, row.top()), Vec2::new(width, LINE));
    *right = rect.left() - 12.0;
    let response = ui.interact(rect, ui.id().with(id), Sense::click());
    widgets::name_button(&response, label);
    let color = if response.hovered() {
        theme::foreground()
    } else {
        theme::muted_foreground()
    };
    widgets::text_in(
        ui,
        rect.expand2(Vec2::new(1.0, 0.0)),
        label,
        font(12.0, Weight::Medium),
        color,
    );
    response.clicked()
}

fn step_row(ui: &mut Ui, id: (&str, usize), step: &Step, width: f32) -> Option<Asked> {
    let labels = [
        step.memory.as_ref().map(|_| "Correct"),
        step.undo
            .as_ref()
            .map(|_| if step.undone { "Bring back" } else { "Undo" }),
    ];
    let taken: f32 = labels
        .iter()
        .flatten()
        .map(|label| widgets::text_width(ui, label, font(12.0, Weight::Medium)) + 12.0)
        .sum();
    let color = if step.undone {
        theme::muted_foreground()
    } else {
        theme::foreground()
    };
    let room = (width - TEXT - taken).max(80.0);
    let text = widgets::galley(
        ui,
        &step.text,
        font(13.0, Weight::Regular),
        color,
        LINE,
        room,
    );
    let size = Vec2::new(width, text.size().y.max(LINE));
    let (row, _) = ui.allocate_exact_size(size, Sense::hover());
    let word = Rect::from_min_size(row.min, Vec2::new(TEXT - 8.0, LINE));
    let word_color = theme::muted_foreground();
    widgets::text_in(
        ui,
        word,
        step.kind.word(),
        font(12.0, Weight::Medium),
        word_color,
    );
    let place = Rect::from_min_size(Pos2::new(row.left() + TEXT, row.top()), text.size());
    let mut asked = None;
    if let Some(opens) = &step.opens {
        let press = ui.interact(place, ui.id().with(("trace-open", id)), Sense::click());
        widgets::name_button(&press, &step.text);
        if press.hovered() {
            ui.painter()
                .hline(place.x_range(), place.bottom(), (1.0, color));
        }
        asked = press.clicked().then(|| Asked::Open(opens.clone()));
    }
    ui.painter().galley(place.min, text, color);
    if step.undone {
        // One line is struck; a memory that takes more is muted, which its button says as well.
        let middle = place.top() + LINE / 2.0;
        ui.painter().hline(place.x_range(), middle, (1.0, color));
    }
    let mut right = row.right();
    if let (Some(label), Some(change)) = (labels[1], &step.undo)
        && at_right(ui, row, &mut right, ("trace-undo", id), label)
    {
        asked = Some(Asked::Undo(change.clone()));
    }
    if let (Some(label), Some(memory)) = (labels[0], &step.memory)
        && at_right(ui, row, &mut right, ("trace-correct", id), label)
    {
        asked = Some(Asked::Correct(memory.clone()));
    }
    asked
}

fn source_row(ui: &mut Ui, id: (&str, usize), source: &Source, width: f32) -> Option<Asked> {
    let muted = theme::muted_foreground();
    let mut below = vec![source.host.clone()];
    below.extend(source.date.clone());
    if !source.given {
        below.push("the agent does not say that it found it".into());
    }
    let mut below = below.join(" \u{b7} ");
    if let Some(extract) = &source.extract {
        below = format!("{below}\n{extract}");
    }
    let room = width - TEXT;
    let below = widgets::galley(ui, &below, font(12.0, Weight::Regular), muted, 16.0, room);
    let size = Vec2::new(width, LINE + 2.0 + below.size().y);
    let (row, _) = ui.allocate_exact_size(size, Sense::hover());
    let word = Rect::from_min_size(row.min, Vec2::new(TEXT - 8.0, LINE));
    widgets::text_in(ui, word, "Source", font(12.0, Weight::Medium), muted);
    let title = Rect::from_min_size(
        Pos2::new(row.left() + TEXT, row.top()),
        Vec2::new(room, LINE),
    );
    let press = ui.interact(title, ui.id().with(("trace-source", id)), Sense::click());
    widgets::name_button(&press, &source.title);
    let color = if press.hovered() {
        theme::primary()
    } else {
        theme::foreground()
    };
    widgets::text_in(ui, title, &source.title, font(13.0, Weight::Medium), color);
    let under = Pos2::new(title.left(), title.bottom() + 2.0);
    ui.painter().galley(under, below, muted);
    // Its whole address, before it is opened.
    let press = press.on_hover_text(&source.url);
    press.clicked().then(|| Asked::Page(source.url.clone()))
}
