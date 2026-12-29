//! The comments over the page: where each is, asked again as the page moves, and the element or the
//! region that the owner picks to put another on.

use std::io::Cursor;
use std::sync::{Arc, OnceLock};

use base64::Engine as _;
use eframe::egui::{
    Align2, ColorImage, CursorIcon, Id, Key, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder,
    Vec2, WidgetInfo, WidgetType,
};
use pluto_core::library_made::comments::{Area, Comment, PICTURE_BYTES, Places, Spot, State};

use super::{Draft, New, On, Panel};
use crate::app::App;
use crate::preview::{Preview, TabState};
use crate::theme::{self, Weight, font};
use crate::ui::design::outline_element;

const PIN: f32 = 18.0;
/// The least that is a region, in CSS pixels: less is a click that slipped.
const REGION: f32 = 8.0;
/// The seconds between two looks for the elements, on a page that moves.
const LOOKS: f64 = 0.25;
/// The seconds after which a page that did not answer is asked again.
const LATE: f64 = 5.0;
/// The longest side of a picture, in pixels; smaller when the file would be too large.
const SIDES: [u32; 3] = [1_024, 512, 256];

/// The last look for the elements on the page.
#[derive(Default)]
pub(super) struct Glance {
    asked: u64,
    waits: bool,
    at: f64,
    page: (u64, u64),
    seen: Option<Seen>,
    frame: u64,
}

/// What moves the elements of a page.
#[derive(Clone, PartialEq)]
struct Seen {
    width: Option<(f32, f32)>,
    height: Option<f32>,
    scroll: f32,
    comments: Vec<String>,
}

/// The page as it is drawn.
pub(in crate::ui::library::made) struct Shown {
    pub(in crate::ui::library::made) frame: Rect,
    pub(in crate::ui::library::made) tab: u64,
    pub(in crate::ui::library::made) state: TabState,
    pub(in crate::ui::library::made) zoom: f32,
}

impl Shown {
    /// A place of the page, on the screen.
    fn on_screen(&self, area: Area) -> Rect {
        let corner = Vec2::new(area.x, area.y - self.state.scroll.0) * self.zoom;
        let size = Vec2::new(area.width, area.height) * self.zoom;
        Rect::from_min_size(self.frame.min + corner, size)
    }

    /// A point of the screen, in CSS pixels of what is in view.
    fn in_view(&self, at: Pos2) -> Pos2 {
        ((at.clamp(self.frame.min, self.frame.max) - self.frame.min) / self.zoom).to_pos2()
    }
}

impl Panel {
    /// Asks where the elements are when the page may have moved them.
    fn look_for(&mut self, ui: &Ui, engine: &Preview, shown: &Shown, here: &[&Comment]) {
        let (state, look) = (&shown.state, &mut self.look);
        let page = (shown.tab, state.documents);
        if look.page != page {
            (look.page, look.waits, look.seen) = (page, false, None);
            (self.places, self.pointed) = (None, None);
        }
        if look.waits {
            let late = look.at + LATE - ui.input(|input| input.time);
            match late > 0.0 {
                true => {
                    let late = std::time::Duration::from_secs_f64(late);
                    ui.ctx().request_repaint_after(late);
                }
                // What it said before may be true no more.
                false => self.places = None,
            }
        }
        if look.waits
            && let Some(told) = state.located.as_ref().filter(|it| it.asked == look.asked)
        {
            look.waits = false;
            // A page that gave no answer says nothing of its elements, nor do its former answers.
            self.places = told.places.as_ref().and_then(Places::read);
        }
        if here.is_empty() || state.loading || state.frame.is_none() {
            return;
        }
        let seen = Seen {
            width: state.content_width,
            height: state.content_height,
            scroll: state.scroll.0,
            comments: here.iter().map(|comment| comment.id.clone()).collect(),
        };
        let moved = look.seen.as_ref() != Some(&seen) || look.frame != state.frame_seq;
        if !moved && self.brought.is_none() {
            return;
        }
        let since = ui.input(|input| input.time) - look.at;
        let least = match look.waits {
            true => LATE,
            false if look.seen.is_none() || self.brought.is_some() => 0.0,
            false => LOOKS,
        };
        if since < least {
            let rest = std::time::Duration::from_secs_f64(least - since);
            ui.ctx().request_repaint_after(rest);
            return;
        }
        look.asked += 1;
        (look.waits, look.at) = (true, look.at + since);
        (look.seen, look.frame) = (Some(seen), state.frame_seq);
        let wanted = Places::wanted(here.iter().copied());
        let on_page = |id: &String| here.iter().any(|comment| comment.id == *id);
        let brought = self.brought.take().filter(on_page);
        engine.locate(shown.tab, look.asked, wanted, brought);
        // This frame may be the last, when the page does not answer.
        let late = std::time::Duration::from_secs_f64(LATE);
        ui.ctx().request_repaint_after(late);
    }

    /// The element under the pointer, and a click or a drag that picks it or a region.
    fn pick(&mut self, ui: &Ui, engine: &Preview, shown: &Shown) {
        if ui.input(|input| input.key_pressed(Key::Escape)) {
            self.picking = false;
            return;
        }
        let id = Id::new("library-made-comments-layer");
        let response = ui.interact(shown.frame, id, Sense::click_and_drag());
        let pressed = ui.input(|input| input.pointer.press_origin());
        let from = pressed.filter(|_| response.dragged());
        if let (Some(from), Some(to)) = (from, response.interact_pointer_pos()) {
            ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
            let to = to.clamp(shown.frame.min, shown.frame.max);
            let drawn = Rect::from_two_pos(from, to);
            outline(ui, drawn, true);
            self.drawn = Some(drawn);
            return;
        }
        if let Some(drawn) = self.drawn.take().filter(|_| response.drag_stopped()) {
            let at = shown.in_view(drawn.min);
            let size = shown.in_view(drawn.max) - at;
            let is_region = size.x >= REGION && size.y >= REGION;
            let size = is_region.then_some((size.x, size.y));
            engine.inspect(shown.tab, at.x, at.y, size, true);
            return;
        }
        let Some(at) = response.hover_pos() else {
            return;
        };
        ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
        let at = shown.in_view(at);
        if self.pointed != Some(at) {
            self.pointed = Some(at);
            engine.inspect(shown.tab, at.x, at.y, None, false);
        }
        if response.clicked() {
            engine.inspect(shown.tab, at.x, at.y, None, true);
        }
        if let Some(element) = &shown.state.inspected {
            outline_element(ui, shown.frame, element, shown.zoom);
        }
    }

    /// The number of a comment where it is; whether it was clicked.
    fn pin(&self, ui: &Ui, number: usize, comment: &Comment, place: Rect) -> bool {
        let is_chosen = self.chosen.as_ref() == Some(&comment.id);
        if is_chosen || comment.region.is_some() {
            outline(ui, place, is_chosen);
        }
        // Whole, on an element that starts at the page's edge.
        let page = ui.max_rect().shrink(PIN / 2.0);
        let center = Pos2::new(place.left().max(page.left()), place.top());
        let center = match place.top() < page.top() && place.bottom() > page.top() {
            true => Pos2::new(center.x, page.top()),
            false => center,
        };
        let pin = Rect::from_center_size(center, Vec2::splat(PIN));
        if !ui.is_rect_visible(pin) {
            return false;
        }
        let id = Id::new(("library-made-pin", &comment.id));
        let response = ui.interact(pin, id, Sense::click());
        let name = format!("Comment {number} on the page");
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, &name));
        let (fill, color) = match comment.state {
            State::Sent => (theme::accent(), theme::foreground()),
            _ => (theme::primary(), theme::primary_foreground()),
        };
        let edge = Stroke::new(1.0, theme::background());
        ui.painter().circle(center, PIN / 2.0, fill, edge);
        let small = font(11.0, Weight::Medium);
        let (middle, text) = (Align2::CENTER_CENTER, number.to_string());
        ui.painter().text(center, middle, text, small, color);
        response.on_hover_text(&comment.text).clicked()
    }
}

/// What is under `state`, as the owner sees it: a PNG in base64.
pub(super) fn cut(frame: &ColorImage, page: (f32, f32), top: f32, seen: Area) -> Option<String> {
    let [wide, high] = frame.size;
    let scale = (wide as f32 / page.0, high as f32 / page.1);
    let part = |start: f32, length: f32, scale: f32, most: usize| {
        let end = ((start + length) * scale).ceil().clamp(0.0, most as f32);
        let start = (start * scale).floor().clamp(0.0, most as f32);
        (start as usize, (end - start) as usize)
    };
    let (left, width) = part(seen.x, seen.width, scale.0, wide);
    let (top, height) = part(seen.y - top, seen.height, scale.1, high);
    if width == 0 || height == 0 {
        return None;
    }
    let rows = (top..top + height).flat_map(|row| {
        let start = row * wide + left;
        frame.pixels.get(start..start + width).unwrap_or_default()
    });
    let bytes: Vec<u8> = rows.flat_map(|pixel| pixel.to_array()).collect();
    let whole = image::RgbaImage::from_raw(width as u32, height as u32, bytes)?;
    let whole = image::DynamicImage::ImageRgba8(whole);
    SIDES.into_iter().find_map(|side| {
        let smaller = whole.width().max(whole.height()) > side;
        let resized = smaller.then(|| whole.thumbnail(side, side));
        let mut file = Vec::new();
        let format = image::ImageFormat::Png;
        let picture = resized.as_ref().unwrap_or(&whole);
        let written = picture.write_to(&mut Cursor::new(&mut file), format);
        let fits = written.is_ok() && file.len() <= PICTURE_BYTES;
        fits.then(|| base64::engine::general_purpose::STANDARD.encode(&file))
    })
}

impl App {
    /// Over the page: where the comments are, and the element to put another on.
    pub(in crate::ui::library::made) fn comments_on_page(&mut self, ui: &mut Ui, shown: &Shown) {
        let made = &mut self.library.made;
        let (Some(open), Some(engine)) = (&mut made.open, &self.preview.engine) else {
            return;
        };
        // Those picked just before the panel closed are not taken later.
        let picked = engine.take_picked(shown.tab).pop();
        if !open.panel.is_open || !open.takes_comments() {
            return;
        }
        let file = open.shown_name().unwrap_or_default().to_owned();
        let version = open.views[0].version.clone();
        let remarks = made.remarks.entry(open.made.id.clone()).or_default();
        let here: Vec<&Comment> = (remarks.listed().iter())
            .filter(|comment| comment.file == file)
            .collect();
        open.panel.look_for(ui, engine, shown, &here);
        let clip = shown.frame.intersect(ui.clip_rect());
        let mut over = ui.new_child(UiBuilder::new().max_rect(shown.frame).id_salt("comments"));
        over.set_clip_rect(clip);
        if open.panel.picking {
            open.panel.pick(&over, engine, shown);
        }
        for (at, comment) in remarks.listed().iter().enumerate() {
            let area = open.panel.places.as_ref();
            let area = area.filter(|_| comment.file == file);
            if let Some(area) = area.and_then(|places| places.area(comment))
                && open
                    .panel
                    .pin(&over, at + 1, comment, shown.on_screen(area))
            {
                open.panel.chosen = Some(comment.id.clone());
            }
        }
        let laid = shown.state.content_width.map(|(laid, _)| laid);
        if let Some(Draft {
            on: On::New(new), ..
        }) = &remarks.draft
            && (&new.file, &new.version) == (&file, &version)
            && laid == Some(new.spot.width)
        {
            outline(&over, shown.on_screen(new.spot.area()), true);
        }
        let Some(told) = picked else {
            return;
        };
        let is_free = |draft: &Draft| {
            matches!(draft.on, On::New(_)) && !draft.wanted && draft.asked.is_none()
        };
        if !remarks.draft.as_ref().is_none_or(is_free) {
            return;
        }
        let Some(spot) = Spot::read(&told) else {
            return;
        };
        let picture = Arc::new(OnceLock::new());
        if let (Some(frame), Some(page)) = (shown.state.frame.clone(), shown.state.display_size) {
            let (picture, ctx) = (picture.clone(), ui.ctx().clone());
            let (top, seen) = (shown.state.display_top, spot.seen);
            std::thread::spawn(move || {
                let _ = picture.set(cut(&frame, page, top, seen));
                ctx.request_repaint();
            });
        } else {
            let _ = picture.set(None);
        }
        let on = On::New(Box::new(New {
            id: uuid::Uuid::new_v4().to_string(),
            file,
            version,
            spot,
            picture,
        }));
        // What was typed is said of what was picked last.
        let text = remarks.draft.take().map(|draft| draft.text);
        remarks.draft = Some(Draft::new(on, text.unwrap_or_default()));
        open.panel.takes_keys = true;
    }
}

fn outline(ui: &Ui, place: Rect, is_strong: bool) {
    let color = theme::primary();
    if is_strong {
        let fill = theme::alpha(color, 0.12);
        ui.painter().rect_filled(place, 2.0, fill);
    }
    let stroke = Stroke::new(if is_strong { 2.0 } else { 1.0 }, color);
    let outside = StrokeKind::Outside;
    ui.painter().rect_stroke(place, 2.0, stroke, outside);
}
