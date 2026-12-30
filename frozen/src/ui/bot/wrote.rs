//! Under a message that the Bot wrote when nobody asked: that it did, and once opened what woke it,
//! what it read and what it cost. Under an idea, the thread that it is about, and "Fewer like this".

use chrono::{DateTime, Local, Utc};
use eframe::egui::{Pos2, Rect, Sense, Ui, Vec2};
use pluto_core::bot::Call;
use pluto_core::bot::wrote::Wrote;
use pluto_core::timeline::Message;

use super::parts::{day_name, small, words};
use crate::app::App;
use crate::theme::{self, Weight, font};
use crate::ui::settings_parts::{BUTTON, Button, Look, show_focus};
use crate::ui::widgets;

const OPEN: &str = "Open the thread";
const FEWER: &str = "Fewer like this";
const NOTED: &str = "Noted: fewer ideas like this";
/// Where what is told begins, after its word.
const TEXT: f32 = 84.0;
const LINE: f32 = 18.0;

impl App {
    /// Whether the Bot wrote `message` by itself: it is then of no turn. Why it did may be unknown,
    /// not told yet or no more.
    pub(crate) fn bot_wrote(&self, message: &Message) -> bool {
        message.run_id.is_none() && self.bot_context()
    }

    /// The line under the message `id` of the conversation, when the Bot wrote it by itself.
    pub(crate) fn bot_wrote_row(&mut self, ui: &mut Ui, id: &str, width: f32) {
        let Some(state) = self.bot.state.clone() else {
            return;
        };
        let Some(wrote) = state.wrote(id).filter(|_| self.bot_context()) else {
            return;
        };
        ui.push_id(("bot-wrote", id), |ui| {
            ui.add_space(8.0);
            let is_open = self.bot.whys.contains(id);
            let what = match wrote.idea {
                true => format!("An idea of {}'s own", state.within()),
                false => format!("{} wrote this by itself", state.says()),
            };
            if line(ui, wrote, &what, is_open, width, self.now) {
                if !self.bot.whys.remove(id) {
                    self.bot.whys.insert(id.to_owned());
                }
                self.keep_scroll = true;
            }
            if is_open {
                for (word, said) in wrote.origin() {
                    ui.add_space(6.0);
                    origin_row(ui, word, &said, width);
                }
            }
            if wrote.idea {
                self.idea_row(ui, wrote, width);
            }
            // Another one may follow it, with no question between them.
            ui.add_space(12.0);
        });
    }

    /// What can be done with an idea.
    fn idea_row(&mut self, ui: &mut Ui, wrote: &Wrote, width: f32) {
        ui.add_space(8.0);
        let (row, _) = ui.allocate_exact_size(Vec2::new(width, BUTTON), Sense::hover());
        let mut x = row.left();
        if let Some(thread) = &wrote.thread {
            let open = Button::new(OPEN, Look::Outline).icon("square-terminal");
            let clicked = open.show(ui, Pos2::new(x, row.top()), ui.id().with("open"));
            x += open.width(ui) + 6.0;
            if clicked.clicked() {
                match self.listed_thread(thread).is_some() {
                    true => self.open_thread_route(thread.clone()),
                    false => self.thread_is_gone(),
                }
            }
        }
        if wrote.fewer {
            let at = Pos2::new(x, row.center().y - 8.0);
            let look = small(theme::muted_foreground());
            words(ui, "fewer", at, NOTED, look, row.right() - x, 1);
            return;
        }
        let asked = |call: &Call| matches!(call, Call::Fewer { id } if *id == wrote.id);
        let may = self.bot_listens() && !self.bot.is_asking(asked);
        let fewer = Button::new(FEWER, Look::Plain).enabled(may);
        let pressed = fewer.show(ui, Pos2::new(x, row.top()), ui.id().with("fewer"));
        if pressed.clicked() {
            let id = wrote.id.clone();
            self.ask_bot(Call::Fewer { id });
        }
    }
}

/// "The Bot wrote this by itself · Why", whether it is open, and when it was written. Returns whether
/// it was pressed.
fn line(
    ui: &mut Ui,
    wrote: &Wrote,
    what: &str,
    is_open: bool,
    width: f32,
    now: DateTime<Utc>,
) -> bool {
    let said = format!("{what} \u{b7} Why");
    let look = font(12.0, Weight::Medium);
    let (row, _) = ui.allocate_exact_size(Vec2::new(width, 24.0), Sense::hover());
    let shown = widgets::text_width(ui, &said, look.clone()).min(width - 22.0);
    let button = Rect::from_min_size(row.min, Vec2::new(shown + 22.0, row.height()));
    let response = ui.interact(button, ui.id().with("why"), Sense::click());
    widgets::name_button(&response, &said);
    show_focus(ui, &response, button, 6);
    let color = match response.hovered() {
        true => theme::foreground(),
        false => theme::muted_foreground(),
    };
    let text = Rect::from_min_size(button.min, Vec2::new(shown + 1.0, row.height()));
    widgets::text_in(ui, text, &said, look, color);
    let at = Pos2::new(text.right() + 4.0, row.top() + 5.0);
    let icon = if is_open {
        "chevron-down"
    } else {
        "chevron-right"
    };
    theme::paint_icon(
        ui,
        icon,
        Rect::from_min_size(at, Vec2::splat(14.0)),
        14.0,
        color,
    );
    let from = Pos2::new(at.x + 22.0, row.center().y - 8.0);
    let room = row.right() - from.x;
    if let Some(at) = wrote.at.filter(|_| room > 40.0) {
        let day = at.with_timezone(&Local);
        let hour = widgets::hour_minute(day);
        let when = match day.date_naive() == now.with_timezone(&Local).date_naive() {
            true => hour,
            false => format!("{}, {hour}", day_name(Some(day.date_naive()), now)),
        };
        words(
            ui,
            "when",
            from,
            &when,
            small(theme::muted_foreground()),
            room,
            1,
        );
    }
    response.clicked()
}

fn origin_row(ui: &mut Ui, word: &str, said: &str, width: f32) {
    let look = font(13.0, Weight::Regular);
    let color = theme::foreground();
    let laid = widgets::galley(ui, said, look, color, LINE, width - TEXT);
    let size = Vec2::new(width, laid.size().y.max(LINE));
    let (row, _) = ui.allocate_exact_size(size, Sense::hover());
    let place = Rect::from_min_size(row.min, Vec2::new(TEXT - 8.0, LINE));
    let muted = theme::muted_foreground();
    widgets::text_in(ui, place, word, font(12.0, Weight::Medium), muted);
    let at = Pos2::new(row.left() + TEXT, row.top());
    widgets::selectable_galley(ui, ui.id().with(word), at, laid, color);
}
