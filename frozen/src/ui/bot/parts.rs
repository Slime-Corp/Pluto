//! What the page draws its lists with: the marks of a kind and of an outcome, which always go with
//! their word, a text that a screen reader hears whole, the days, and a long list of which only
//! what is in view is drawn.

use chrono::{DateTime, Datelike, Local, NaiveDate, Utc};
use eframe::egui::scroll_area::State;
use eframe::egui::style::ScrollAnimation;
use eframe::egui::{
    Color32, Context, FontId, Id, Pos2, Rect, ScrollArea, Sense, Ui, UiBuilder, Vec2, WidgetInfo,
    WidgetType,
};
use pluto_core::bot::{Kind, Outcome, Standing};

use crate::theme::{self, Weight, font};
use crate::ui::command_output::scrolled_by_keys;
use crate::ui::in_view::{self, Guess};
use crate::ui::settings_parts::{clamped, show_focus};
use crate::ui::widgets;

/// How much of what was read stays in view when a key turns the page.
const KEPT: f32 = 36.0;

pub(super) fn kind_icon(kind: &Kind) -> &'static str {
    match kind {
        Kind::Thread => "square-terminal",
        Kind::Page => "globe",
        Kind::Price => "trending-down",
        Kind::Release => "package",
        Kind::Tests => "flask-conical",
        Kind::Reminder => "clock",
        Kind::Summary => "layers",
        Kind::Asks => "message-circle-question-mark",
        Kind::Idea => "lightbulb",
        Kind::Unknown(_) => "info",
    }
}

pub(super) fn standing_mark(standing: &Standing) -> (&'static str, Color32) {
    let muted = theme::muted_foreground();
    match standing {
        Standing::New => ("circle-dashed", muted),
        Standing::Same => ("minus", muted),
        Standing::Changed => ("circle-dot", theme::BLUE_400),
        Standing::Unreachable => ("triangle-alert", theme::warning_foreground()),
        Standing::Waiting => ("clock", muted),
        Standing::Ended => ("circle-check", muted),
        Standing::Unknown(_) => ("info", muted),
    }
}

pub(super) fn outcome_mark(outcome: &Outcome) -> (&'static str, Color32) {
    let muted = theme::muted_foreground();
    match outcome {
        Outcome::Same => ("minus", muted),
        Outcome::Changed => ("circle-dot", theme::BLUE_400),
        Outcome::Unreachable => ("triangle-alert", theme::warning_foreground()),
        Outcome::Reminded => ("clock", muted),
        Outcome::Paused => ("pause", muted),
        Outcome::Resumed => ("play", muted),
        Outcome::Started => ("zap", muted),
        Outcome::Asked => ("message-circle-question-mark", muted),
        Outcome::Acted => ("circle-check", muted),
        Outcome::Declined => ("x", muted),
        Outcome::Failed => ("triangle-alert", theme::warning_foreground()),
        Outcome::Wrote => ("message-circle", muted),
        Outcome::Silent => ("minus", muted),
        Outcome::Unknown(_) => ("info", muted),
    }
}

/// `text` from `at` on, on `rows` lines at most, whole in a tip when it is cut and for a screen
/// reader in any case. Returns its height.
pub(super) fn words(
    ui: &Ui,
    id: &str,
    at: Pos2,
    text: &str,
    (font, color): (FontId, Color32),
    width: f32,
    rows: usize,
) -> f32 {
    let line = widgets::line_height_for(font.size);
    let laid = clamped(ui, text, font, color, line, width, rows);
    let (place, cut) = (Rect::from_min_size(at, laid.size()), laid.elided);
    ui.painter().galley(at, laid, color);
    let said = ui.interact(place, ui.id().with(id), Sense::hover());
    said.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, text));
    if cut {
        said.on_hover_text(text);
    }
    place.height()
}

pub(super) fn small(color: Color32) -> (FontId, Color32) {
    (font(12.0, Weight::Regular), color)
}

/// A line of a list that is told day by day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Line {
    /// `None` for what has no date.
    Day(Option<NaiveDate>),
    /// By its place among what the list tells.
    One(usize),
}

/// What was at `times`, under the days that this computer calls them.
pub(super) fn by_day(times: impl Iterator<Item = Option<DateTime<Utc>>>) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut last = None;
    for (place, at) in times.enumerate() {
        let day = at.map(|at| at.with_timezone(&Local).date_naive());
        if last != Some(day) {
            lines.push(Line::Day(day));
            last = Some(day);
        }
        lines.push(Line::One(place));
    }
    lines
}

/// "Today", "Yesterday", "Friday 12 December".
pub(super) fn day_name(day: Option<NaiveDate>, now: DateTime<Utc>) -> String {
    let Some(day) = day else {
        return "On an unknown day".into();
    };
    let today = now.with_timezone(&Local).date_naive();
    match (today - day).num_days() {
        0 => "Today".into(),
        1 => "Yesterday".into(),
        _ if day.year() == today.year() => day.format("%A %-d %B").to_string(),
        _ => day.format("%A %-d %B %Y").to_string(),
    }
}

/// A moment by this computer's clock, within a sentence: "14:02", "yesterday, 14:02", "Friday, 14:02",
/// "12 December, 14:02".
pub(super) fn moment(at: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let (at, today) = (
        at.with_timezone(&Local),
        now.with_timezone(&Local).date_naive(),
    );
    let day = at.date_naive();
    let hour = widgets::hour_minute(at);
    let day = match (day - today).num_days() {
        0 => return hour,
        -1 => "yesterday".into(),
        1 => "tomorrow".into(),
        -6..=6 => day.format("%A").to_string(),
        _ if day.year() == today.year() => day.format("%-d %B").to_string(),
        _ => day.format("%-d %B %Y").to_string(),
    };
    format!("{day}, {hour}")
}

/// How high a day's line is.
pub(super) const DAY: f32 = 36.0;

/// The name of a day over what follows it.
pub(super) fn day_line(ui: &Ui, at: Pos2, width: f32, name: &str) -> f32 {
    let look = (font(12.0, Weight::Medium), theme::muted_foreground());
    words(ui, "day", at + Vec2::new(0.0, 14.0), name, look, width, 1);
    DAY
}

/// A long list, of which only what is in view is laid out. The keyboard goes through its controls,
/// and scrolls it with the arrows once Tab came to the list itself.
pub(super) struct Listing {
    /// What a screen reader calls it.
    pub name: &'static str,
    /// It starts at its end, and stays there as it grows.
    pub from_end: bool,
    /// Its lines are no wider, and stand in the middle.
    pub widest: f32,
}

impl Listing {
    /// Draws, in `area`, the lines that `keys` names; `draw` is given where one starts and how wide
    /// it is, and returns its height. Returns what egui keeps of its place under.
    pub fn show(
        &self,
        ui: &mut Ui,
        area: Rect,
        keys: &[Id],
        guess: impl Fn(usize) -> Guess,
        mut draw: impl FnMut(&mut Ui, usize, Pos2, f32) -> f32,
    ) -> Id {
        let id = ui.id().with(("bot-list", self.name));
        // The last frame's: egui's place, where it left it, and how far it goes.
        let last: Option<(Id, f32, f32)> = ui.data(|data| data.get_temp(id));
        let (offset, room) = last.map_or((0.0, 0.0), |(_, offset, room)| (offset, room));
        let mut to = None;
        if room > 0.5 {
            let whole = ui.interact(area, id, Sense::focusable_noninteractive());
            whole.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, self.name));
            show_focus(ui, &whole, area.shrink(2.0), 6);
            if whole.has_focus() {
                to = scrolled_by_keys(ui, id, offset, area.height() - KEPT, room);
            }
        }
        let mut child = ui.new_child(UiBuilder::new().max_rect(area).id_salt(id));
        child.set_clip_rect(area.intersect(ui.clip_rect()));
        // `stick_to_bottom` would hold it against `in_view`, which brings what the keyboard goes to.
        let start = last.and_then(|(area, ..)| State::load(ui.ctx(), area));
        let start = start.map(|state| state.offset.y);
        let shown = ScrollArea::vertical()
            .id_salt("lines")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                if let Some(to) = to {
                    let by = Vec2::new(0.0, offset - to);
                    ui.scroll_with_delta_animation(by, ScrollAnimation::none());
                }
                let width = (area.width() - 32.0).min(self.widest);
                let left = (area.center().x - width / 2.0).round();
                in_view::follow(ui, |ui| {
                    let key = |place: usize| keys[place];
                    in_view::column(ui, keys.len(), key, guess, |ui, place| {
                        ui.push_id(keys[place], |ui| {
                            let at = Pos2::new(left, ui.cursor().top());
                            let height = draw(ui, place, at, width);
                            let size = Vec2::new(ui.available_width(), height);
                            ui.allocate_exact_size(size, Sense::hover());
                        });
                    });
                });
                ui.add_space(12.0);
            });
        in_view::keep_in_place(ui.ctx(), shown.id);
        let left = shown.state.offset.y;
        let was_at_end = start.is_none_or(|start| start >= room - 1.0 && left >= start - 0.5);
        let room = (shown.content_size.y - shown.inner_rect.height()).max(0.0);
        if self.from_end && was_at_end {
            stay_at_end(ui.ctx(), shown.id, left, room);
        }
        ui.data_mut(|data| data.insert_temp(id, (shown.id, left, room)));
        shown.id
    }
}

/// Has a list that was at its end go on to it, `room` further than its start, unless the keyboard
/// led up from `left`.
fn stay_at_end(ctx: &Context, area: Id, left: f32, room: f32) {
    let Some(mut state) = State::load(ctx, area) else {
        return;
    };
    if state.offset.y < left - 0.5 || state.offset.y >= room - 0.5 {
        return;
    }
    state.offset.y = room;
    state.store(ctx, area);
    ctx.request_discard("the list goes on to its end");
    // The heights of what comes into view may still move it.
    ctx.request_repaint();
}
