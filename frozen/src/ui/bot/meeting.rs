//! The first meeting, in place of the page of a Bot that never did anything: who it is, and the
//! hours when it is to leave the owner alone. Nothing is set before it is started, and no model is
//! chosen there.

use eframe::egui::text::LayoutJob;
use eframe::egui::{
    Align, Color32, FontId, Id, Pos2, Rect, ScrollArea, Sense, Ui, UiBuilder, Vec2, WidgetInfo,
    WidgetType,
};
use pluto_core::bot::Call;
use pluto_core::bot::settings::{Change, Quiet};

use super::settings::{AT_NIGHT, choose_hours, hours_width};
use crate::app::App;
use crate::theme::{self, Weight, font};
use crate::ui::chat::read_time_zone;
use crate::ui::scheduled_tasks::parts::line;
use crate::ui::settings_parts::{BUTTON, Button, Look};
use crate::ui::widgets;

const WIDTH: f32 = 420.0;
const FACE: f32 = 104.0;
const WHO: &str = "It follows your threads, watches the pages, prices, releases and tests that you \
                   name, and reminds you.";
const NO_MODEL: &str =
    "It wakes no model, and never writes to you first, until you choose one in its settings.";
const AWAY: &str = "Not connected: it can start once the connection is back.";
const NOT_HEARD: &str = "Pluto does not hear it for now, and tries again by itself.";
pub(super) const START: &str = "Start";

/// What is chosen there so far.
pub(super) struct Meeting {
    /// By its place among `Quiet::OFFERED`; none is never.
    night: Option<usize>,
}

impl Default for Meeting {
    fn default() -> Self {
        Self { night: Some(0) }
    }
}

impl App {
    pub(super) fn bot_meeting(&mut self, ui: &mut Ui, area: Rect) {
        let zone = read_time_zone().unwrap_or_else(|| "UTC".to_owned());
        let offered = Quiet::OFFERED.map(|hours| Quiet::new(hours, &zone));
        let asking = self
            .bot
            .is_asking(|call| matches!(call, Call::ChangeSettings(_)));
        let listens = self.bot_listens();
        let away = match self.connected() {
            true => NOT_HEARD,
            false => AWAY,
        };
        let face = self.bot_face(ui.ctx());
        let mut started = false;
        let width = WIDTH.min(area.width() - 32.0);
        let mut view = ui.new_child(UiBuilder::new().max_rect(area).id_salt("bot-meeting"));
        let scroll = ScrollArea::vertical().auto_shrink([false, false]);
        scroll.show(&mut view, |ui| {
            let height = Id::new("bot-meeting-height");
            let known = ui.data(|data| data.get_temp::<f32>(height));
            let above = ((area.height() - known.unwrap_or(420.0)) / 2.0).max(24.0);
            let left = area.center().x - width / 2.0;
            let top = ui.cursor().top() + above.round();
            let column = Rect::from_min_size(
                Pos2::new(left.round(), top),
                Vec2::new(width, f32::INFINITY),
            );
            let drawn = ui.scope_builder(UiBuilder::new().max_rect(column), |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                let place = line(ui, FACE);
                let place = Rect::from_center_size(place.center(), Vec2::splat(FACE));
                face.paint(ui, Id::new("bot-meeting-face"), place, theme::background());
                ui.add_space(20.0);
                let title = font(24.0, Weight::SemiBold);
                centred(ui, "Meet your Bot", title, 32.0, theme::foreground());
                ui.add_space(8.0);
                let small = |size| font(size, Weight::Regular);
                let muted = theme::muted_foreground();
                centred(ui, WHO, small(14.0), 20.0, muted);
                ui.add_space(24.0);
                let title = font(14.0, Weight::Medium);
                centred(ui, "Quiet hours", title, 20.0, theme::foreground());
                ui.add_space(8.0);
                let wide = hours_width(ui, &offered).min(width);
                let mut row = ui.available_rect_before_wrap();
                row = row.with_min_x((row.center().x - wide / 2.0).round());
                row.set_width(wide);
                ui.scope_builder(UiBuilder::new().max_rect(row), |ui| {
                    choose_hours(
                        ui,
                        "bot-meeting-hours",
                        &offered,
                        &mut self.bot.meeting.night,
                    );
                });
                ui.add_space(8.0);
                centred(ui, AT_NIGHT, small(12.0), 16.0, muted);
                ui.add_space(24.0);
                let row = line(ui, BUTTON);
                let start = Button::new(START, Look::Primary).enabled(listens && !asking);
                let at = Pos2::new(row.center().x - start.width(ui) / 2.0, row.top());
                started = start.show(ui, at.round(), Id::new("bot-start")).clicked();
                ui.add_space(10.0);
                match listens {
                    true => centred(ui, NO_MODEL, small(12.0), 16.0, muted),
                    false => centred(ui, away, small(12.0), 16.0, theme::warning_foreground()),
                }
                ui.add_space(24.0);
            });
            let tall = drawn.response.rect.height();
            if known != Some(tall) {
                ui.data_mut(|data| data.insert_temp(height, tall));
                ui.ctx().request_repaint();
            }
        });
        if started {
            // Never is sent too: it says that the owner was there.
            let quiet = self.bot.meeting.night.map(|place| offered[place].clone());
            self.ask_bot(Call::ChangeSettings(Change {
                quiet: Some(quiet),
                ..Change::default()
            }));
        }
    }
}

/// `text` in the middle of the column, on lines of `high`, which a screen reader hears.
fn centred(ui: &mut Ui, text: &str, font: FontId, high: f32, color: Color32) {
    let mut job = LayoutJob::single_section(text.to_owned(), widgets::format(font, color, high));
    job.wrap.max_width = ui.available_width();
    job.halign = Align::Center;
    let laid = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let size = Vec2::new(ui.available_width(), laid.size().y);
    let (place, response) = ui.allocate_exact_size(size, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, text));
    ui.painter().galley(place.center_top(), laid, color);
}
