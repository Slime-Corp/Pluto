//! What the Bot asks the owner's yes for, under what it said: all that it holds, as the server will
//! do it, why the owner is asked, and Yes or No. `pluto_core::bot::asks` reads it, and says when
//! this version cannot show it whole: it can only be refused then. The yes to a mission is its form's, which
//! its button opens.

use eframe::egui::{CornerRadius, Id, Pos2, Rect, Stroke, StrokeKind, Ui, Vec2};
use pluto_core::bot::asks::Ask;

use super::page::{Go, Goes};
use super::parts::{small, words};
use crate::theme::{self, Weight, font};
use crate::ui::request_wait;
use crate::ui::settings_parts::{BUTTON, Button, Look};
use crate::ui::widgets;

const PAD: f32 = 14.0;
const UNKNOWN: &str = "This version of Pluto cannot show all of this. Update it to say yes.";

/// Where an ask stands with its owner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Stands {
    /// Its buttons do something, once it was there long enough to be read (`ready`).
    Waits { ready: bool, paused: bool },
    /// Answered here, or being done by the server.
    Answered,
    /// The Bot is not heard.
    Away,
}

/// Draws `ask` from `at` on, and returns its height. `answer` is what the owner says to it; "true" to a
/// mission that is proposed opens its form.
pub(super) fn card(
    ui: &mut Ui,
    at: Pos2,
    width: f32,
    ask: &Ask,
    stands: Stands,
    answer: &mut Option<bool>,
    go: &mut Goes,
) -> f32 {
    let (muted, plain) = (theme::muted_foreground(), theme::foreground());
    let top = at.y + 8.0;
    let (left, room) = (at.x + PAD, width - 2.0 * PAD);
    let painter = ui.painter().clone();
    // What is under the words has their height, which is known once they are laid out.
    let under = painter.add(eframe::egui::Shape::Noop);
    let title = (font(14.0, Weight::SemiBold), plain);
    let mut y = top + PAD;
    y += words(ui, "title", Pos2::new(left, y), &ask.title, title, room, 2) + 2.0;
    y += words(
        ui,
        "why",
        Pos2::new(left, y),
        &ask.why,
        small(muted),
        room,
        4,
    );
    for (place, part) in ask.parts.iter().enumerate() {
        y += 10.0;
        let name = (font(12.0, Weight::Medium), muted);
        y += words(ui, part.name, Pos2::new(left, y), part.name, name, room, 1) + 2.0;
        let look = font(14.0, Weight::Regular);
        let laid = widgets::galley(ui, &part.text, look, plain, 20.0, room);
        let height = laid.size().y;
        let id = ui.id().with(("part", place));
        widgets::selectable_galley(ui, id, Pos2::new(left, y), laid, plain);
        y += height;
    }
    if !ask.whole {
        y += 10.0;
        let look = small(theme::warning_foreground());
        y += words(ui, "unknown", Pos2::new(left, y), UNKNOWN, look, room, 4);
    }
    y += 12.0;
    let (waits, ready, paused) = match stands {
        Stands::Waits { ready, paused } => (true, ready, paused),
        Stands::Answered | Stands::Away => (false, true, false),
    };
    let mut x = left;
    let agree = match ask.proposal {
        Some(_) => "Open the form",
        None => "Yes",
    };
    let yes = format!("{agree}, {}", ask.name());
    let no = format!("No, {}", ask.name());
    // A refusal is taken in a pause, and an act that cannot be shown whole is refused all the same.
    for (says, label, name, look, enabled) in [
        (
            true,
            agree,
            &yes,
            Look::Primary,
            waits && !paused && ask.whole,
        ),
        (false, "No", &no, Look::Outline, waits),
    ] {
        let button = Button::new(label, look).named(name).enabled(enabled);
        let id = ui.id().with(label);
        if request_wait::button(ui, ready || !enabled, |ui| {
            button.show(ui, Pos2::new(x, y), id)
        }) && enabled
        {
            *answer = Some(says);
        }
        x += button.width(ui) + 6.0;
    }
    if let Some(thread) = &ask.thread {
        let name = format!("Open the thread, {}", ask.name());
        let button = Button::new("Open the thread", Look::Outline).icon("square-terminal");
        let button = button.named(&name);
        if x + button.width(ui) > left + room {
            (x, y) = (left, y + BUTTON + 6.0);
        }
        if button
            .show(ui, Pos2::new(x, y), ui.id().with("thread"))
            .clicked()
        {
            *go = Some((String::new(), Go::Thread(thread.clone())));
        }
        x += button.width(ui) + 6.0;
    }
    let said = match stands {
        Stands::Answered => "Being done\u{2026}",
        Stands::Away => "It is not heard now.",
        Stands::Waits { paused: true, .. } => "It is paused: resume it to say yes.",
        Stands::Waits { .. } => "",
    };
    if !said.is_empty() {
        let own = widgets::text_width(ui, said, small(muted).0).ceil() + 1.0;
        if x + own > left + room {
            (x, y) = (left, y + BUTTON + 6.0);
        }
        let place = Pos2::new(x + 4.0, y + (BUTTON - 16.0) / 2.0);
        words(ui, "stands", place, said, small(muted), room, 1);
    }
    let bottom = y + BUTTON + PAD;
    let frame = Rect::from_min_max(Pos2::new(at.x, top), Pos2::new(at.x + width, bottom));
    let radius = CornerRadius::same(theme::CONTROL_RADIUS);
    let edge = Stroke::new(1.0, theme::input());
    let fill = theme::control_surface();
    let shape = eframe::egui::epaint::RectShape::new(frame, radius, fill, edge, StrokeKind::Inside);
    painter.set(under, shape);
    bottom + 8.0 - at.y
}

/// The line over what waits, and its height.
pub(super) fn heading(ui: &Ui, at: Pos2, width: f32) -> f32 {
    let look = (font(12.0, Weight::Medium), theme::muted_foreground());
    let at = at + Vec2::new(0.0, 14.0);
    words(ui, "asks", at, "Waits for your yes", look, width, 1);
    super::parts::DAY
}

/// What tells the asks on the page from others, and from the same ones elsewhere: they move
/// together, so they wait together to be read (`request_wait`). One that comes back after a failure
/// is another to read, with its own reason: `answered` names those whose answer is on its way.
pub(super) fn standing(asks: &[Ask], answered: &[&str], newest: u64) -> Id {
    Id::new((asks, answered, newest))
}
