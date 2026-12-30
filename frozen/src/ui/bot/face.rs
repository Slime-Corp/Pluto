//! The Bot's face, a small moon with two eyes, as `docs/design/desktop/parts/bot.js` draws it. The
//! eyes move when what they say changes, and at rest nothing is drawn again for them.

use std::f32::consts::PI;

use eframe::egui::epaint::Mesh;
use eframe::egui::{
    Color32, Context, CornerRadius, Id, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
    WidgetInfo, WidgetType,
};
use pluto_core::bot::face::{Colour, Mood};
use pluto_core::notifications::{Status, status};

use crate::app::App;
use crate::theme;
use crate::ui::motion;
use crate::ui::settings_parts::show_focus;
use crate::ui::widgets::draw_again_in;

/// Beside a name.
pub(crate) const SMALL: f32 = 20.0;
/// How long the eyes take to move, in seconds.
const MOVES: f32 = 0.2;
/// How long it smiles, in seconds: after a new face, and after a yes or the first meeting.
pub(super) const A_MOMENT: f64 = 0.9;
pub(super) const HAPPY: f64 = 1.8;

/// The drawing is 24 units wide.
const UNITS: f32 = 24.0;
const BALL: f32 = 10.5;
/// The craters: where, and how wide.
const PITS: [(f32, f32, f32); 3] = [(17.9, 18.0, 1.3), (14.6, 4.6, 1.2), (5.2, 15.2, 0.9)];
/// The left corner of each eye, and their size.
const EYES: [f32; 2] = [7.7, 13.8];
const EYE_TOP: f32 = 10.2;
const EYE: Vec2 = Vec2::new(2.5, 4.8);
/// What the eyes grow and shrink from.
const BETWEEN: Pos2 = Pos2::new(12.0, 12.6);
/// The left end of each eye that smiles, and how it goes up.
const SMILES: [f32; 2] = [7.4, 13.6];
const SMILE_FOOT: f32 = 13.6;
const SMILE: Vec2 = Vec2::new(3.0, 1.45);
const SMILE_LINE: f32 = 1.6;
/// How finely the dusk and a smile are cut.
const STEPS: usize = 32;

/// How the eyes are held: how far from their place, how large, and how much they smile.
#[derive(Clone, Copy)]
struct Pose {
    moved: Vec2,
    size: Vec2,
    smile: f32,
}

impl Pose {
    fn of(mood: Mood) -> Self {
        let (x, y, wide, high, smile) = match mood {
            Mood::Watch => (0.0, 0.0, 1.0, 1.0, 0.0),
            Mood::Tell => (0.0, 0.0, 1.14, 1.14, 0.0),
            Mood::Sleep => (0.0, 1.2, 1.0, 0.26, 0.0),
            Mood::Think => (1.8, -2.4, 1.0, 1.0, 0.0),
            Mood::Joy => (0.0, 0.0, 1.0, 1.0, 1.0),
        };
        Self {
            moved: Vec2::new(x, y),
            size: Vec2::new(wide, high),
            smile,
        }
    }

    /// On its way to `mood`, for the face that `id` names.
    fn towards(mood: Mood, ui: &Ui, id: Id) -> Self {
        let end = Self::of(mood);
        let time = motion::time(ui.ctx(), MOVES);
        let go = |part: &str, value| {
            let id = id.with(part);
            ui.ctx().animate_value_with_time(id, value, time)
        };
        Self {
            moved: Vec2::new(go("x", end.moved.x), go("y", end.moved.y)),
            size: Vec2::new(go("wide", end.size.x), go("high", end.size.y)),
            smile: go("smile", end.smile),
        }
    }
}

/// The face, to be painted.
#[derive(Clone)]
pub(crate) struct Face {
    pub colour: Colour,
    pub mood: Mood,
}

impl Face {
    /// Paints it in the square `rect`, over `ground`. `id` is its own, for its eyes to move.
    pub(crate) fn paint(&self, ui: &Ui, id: Id, rect: Rect, ground: Color32) {
        let unit = rect.width() / UNITS;
        let at = |x: f32, y: f32| rect.min + Vec2::new(x, y) * unit;
        let of = |[red, green, blue]: [u8; 3]| Color32::from_rgb(red, green, blue);
        let is_black = self.colour == Colour::Black;
        let painter = ui.painter();
        let ball = match self.mood {
            Mood::Sleep => theme::mix(ground, of(self.colour.ball()), 0.58),
            _ => of(self.colour.ball()),
        };
        let edge = match is_black {
            true => Stroke::new((0.7 * unit).max(1.0), Color32::from_white_alpha(0x3d)),
            false => Stroke::NONE,
        };
        painter.circle(at(12.0, 12.0), BALL * unit, ball, edge);
        let shade = |light: f32, dark: f32| {
            let opacity = if is_black { dark } else { light };
            Color32::from_black_alpha((opacity * 255.0) as u8)
        };
        painter.add(dusk(at(12.0, 12.0), unit, shade(0.10, 0.24)));
        for (x, y, radius) in PITS {
            painter.circle_filled(at(x, y), radius * unit, shade(0.13, 0.28));
        }

        let eyes = of(self.colour.eyes());
        let pose = Pose::towards(self.mood, ui, id);
        let place = |x: f32, y: f32| {
            let from = Pos2::new(x, y) - BETWEEN;
            BETWEEN + pose.moved + from * pose.size
        };
        let open = theme::alpha(eyes, 1.0 - pose.smile);
        for left in EYES {
            let (min, max) = (place(left, EYE_TOP), place(left + EYE.x, EYE_TOP + EYE.y));
            let eye = Rect::from_min_max(at(min.x, min.y), at(max.x, max.y));
            let round = eye.width().min(eye.height()) / 2.0;
            painter.rect(eye, round, open, Stroke::NONE, StrokeKind::Inside);
        }
        if pose.smile > 0.0 {
            let line = Stroke::new(SMILE_LINE * unit, theme::alpha(eyes, pose.smile));
            for left in SMILES {
                let points: Vec<Pos2> = (0..=STEPS)
                    .map(|step| {
                        let along = step as f32 / STEPS as f32;
                        let up = 4.0 * along * (1.0 - along) * SMILE.y;
                        at(left + along * SMILE.x, SMILE_FOOT - up)
                    })
                    .collect();
                for end in [points[0], points[STEPS]] {
                    painter.circle_filled(end, line.width / 2.0, line.color);
                }
                painter.add(Shape::line(points, line));
            }
        }
    }
}

/// The part of the ball that is in the shade: between its lower right edge and a wider circle.
fn dusk(middle: Pos2, unit: f32, color: Color32) -> Mesh {
    const WIDER: f32 = 13.4;
    /// Towards the middle of the shade, from the one of the ball.
    const DOWN: f32 = 53.8 * PI / 180.0;
    let away = (WIDER * WIDER - BALL * BALL).sqrt();
    let other = middle - Vec2::angled(DOWN) * away * unit;
    let half = (BALL / WIDER).asin();
    let mut mesh = Mesh::default();
    for step in 0..=STEPS {
        let along = 2.0 * step as f32 / STEPS as f32 - 1.0;
        let edge = middle + Vec2::angled(DOWN + along * PI / 2.0) * BALL * unit;
        let inner = other + Vec2::angled(DOWN + along * half) * WIDER * unit;
        mesh.colored_vertex(edge, color);
        mesh.colored_vertex(inner, color);
        if let Some(last) = (2 * step as u32).checked_sub(2) {
            mesh.add_triangle(last, last + 1, last + 2);
            mesh.add_triangle(last + 1, last + 2, last + 3);
        }
    }
    mesh
}

/// The colours to choose from, on as many lines as they need. Returns the one clicked.
pub(super) fn colours(ui: &mut Ui, id: &str, chosen: &Colour) -> Option<Colour> {
    const PLACE: f32 = 44.0;
    const DRAWN: f32 = 30.0;
    const RADIUS: u8 = 12;
    let across = ((ui.available_width() / PLACE).floor() as usize).max(1);
    let rows = Colour::ALL.len().div_ceil(across);
    let size = Vec2::new(ui.available_width(), rows as f32 * PLACE);
    let (all, _) = ui.allocate_exact_size(size, Sense::hover());
    let mut clicked = None;
    for (index, colour) in Colour::ALL.into_iter().enumerate() {
        let at = Vec2::new((index % across) as f32, (index / across) as f32) * PLACE;
        let place = Rect::from_min_size(all.min + at, Vec2::splat(PLACE));
        let own = Id::new((id, index));
        let response = ui.interact(place, own, Sense::click());
        let (enabled, on) = (ui.is_enabled(), colour == *chosen);
        response.widget_info(|| {
            WidgetInfo::selected(WidgetType::RadioButton, enabled, on, colour.label())
        });
        let round = CornerRadius::same(RADIUS);
        if on {
            let ring = Stroke::new(1.5, theme::muted_foreground());
            ui.painter()
                .rect(place, round, theme::accent(), ring, StrokeKind::Inside);
        } else if response.hovered() {
            ui.painter().rect_filled(place, round, theme::overlay(0.06));
        }
        let face = Face {
            colour: colour.clone(),
            mood: Mood::Watch,
        };
        let drawn = Rect::from_center_size(place.center(), Vec2::splat(DRAWN));
        face.paint(ui, own.with("face"), drawn, theme::popover());
        show_focus(ui, &response, place, RADIUS);
        if response.on_hover_text(colour.label()).clicked() {
            clicked = Some(colour);
        }
    }
    clicked
}

impl App {
    /// The face as it is now. The window is drawn again when a smile ends.
    pub(crate) fn bot_face(&self, ctx: &Context) -> Face {
        let left = (self.bot.smiles_until).map(|until| until - ctx.input(|input| input.time));
        let colour = (self.bot.state.as_ref()).map_or(Colour::White, |state| state.colour());
        let mood = match (left.filter(|left| *left > 0.0), &self.bot.state) {
            (Some(left), _) => {
                draw_again_in(ctx, left as f32);
                Mood::Joy
            }
            // It wakes as the owner comes to meet it.
            (None, Some(state)) if self.bot_listens() && state.unmet && self.bot_in_sight() => {
                Mood::Tell
            }
            (None, Some(state)) if self.bot_listens() => state.mood(self.bot_talk()),
            // Nothing says how it is.
            _ => Mood::Sleep,
        };
        Face { colour, mood }
    }

    /// How its conversation is.
    fn bot_talk(&self) -> Status {
        let mut projects = self.state.projects.iter();
        let own = projects.find(|project| self.is_bot_space(project));
        let threads = own.map(|project| self.state.threads.of_project(&project.id));
        let first = threads.and_then(|threads| threads.into_iter().next());
        first.map_or(Status::Ready, |thread| status(thread))
    }

    /// "Bot", or the name that the owner gave it.
    pub(crate) fn bot_name(&self) -> String {
        let state = self.bot.state.as_ref();
        state.map_or("Bot", |state| state.name()).to_owned()
    }

    /// The same at the head of a sentence: "The Bot".
    pub(crate) fn bot_says(&self) -> String {
        let state = self.bot.state.as_ref();
        state.map_or("The Bot", |state| state.says()).to_owned()
    }

    /// The same within a sentence: "the Bot".
    pub(crate) fn bot_within(&self) -> String {
        let state = self.bot.state.as_ref();
        state.map_or("the Bot", |state| state.within()).to_owned()
    }
}
