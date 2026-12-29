//! What agents made (docs/library.md), under the kinds: searched, filtered, and read further as it
//! is scrolled. One of them opens over the page (`detail`).
//!
//! The server says when the list may have changed, and is asked for it only while the Library's page
//! shows. `pluto_core::library_made` reads what it answers and holds the rules of the list.

mod comments;
mod detail;
mod parts;
#[cfg(not(test))]
mod save;
#[cfg(test)]
mod tests;
mod views;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use chrono::Utc;
use eframe::egui::{
    self, CornerRadius, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, WidgetType,
};
use pluto_core::library_made::shelf::{Shelf, Show};
use pluto_core::library_made::{CAPABILITY, Call, FileType, Made, WATCH};
use serde_json::Value;

use crate::app::{App, Page};
use crate::theme::{self, Weight, font};
use crate::ui::attachments::{self, MediaState};
use crate::ui::followed::Followed;
use crate::ui::forge::{Notice, ago};
use crate::ui::scheduled_tasks::parts::{CONTROL, Field, line, toggles};
use crate::ui::settings_parts::show_focus;
use crate::ui::widgets;
use comments::Remarks;
use detail::Detail;
pub(super) use detail::UNREADABLE;

const PREFIX: &str = "library-made:";
const LIVE: &str = "library-made:live";
const LIST: &str = "library-made:list";
/// The narrowest that a card is, and the space between two.
const CARD: f32 = 224.0;
const APART: f32 = 16.0;
/// The two lines under a picture.
const WORDS: f32 = 52.0;
/// The pictures asked for at once: the server draws one at a time.
const DRAWN_AT_ONCE: usize = 4;

/// What a client knows of what was made, on the server that it is on.
pub(crate) struct MadeThings {
    live: Followed,
    shelf: Shelf,
    /// What is typed in the search.
    search: String,
    /// The pictures on their way, by the name that their image is kept under.
    pictures: HashSet<String>,
    /// Those that the server answered, for the next frame to load.
    drawn: Vec<(String, Result<Value, String>)>,
    /// Those that did not come: asked for again once the server is followed anew.
    failed: HashSet<String>,
    open: Option<Detail>,
    /// What the owner says of each that is open, or was and has something on its way.
    remarks: HashMap<String, Remarks>,
    calls: BTreeMap<u64, Call>,
    /// How many requests were sent, for each to have a number of its own.
    sent: u64,
    /// What would have been saved: a test opens no window of the system's.
    #[cfg(test)]
    saved: Vec<pluto_core::library_made::Given>,
}

impl Default for MadeThings {
    fn default() -> Self {
        Self {
            live: Followed::new(LIVE, WATCH),
            shelf: Shelf::default(),
            search: String::new(),
            pictures: HashSet::new(),
            drawn: Vec::new(),
            failed: HashSet::new(),
            open: None,
            remarks: HashMap::new(),
            calls: BTreeMap::new(),
            sent: 0,
            #[cfg(test)]
            saved: Vec::new(),
        }
    }
}

impl MadeThings {
    /// Another server: nothing of the last one's stays, nor the answers to come from it.
    pub(super) fn forget_server(&mut self) {
        let drawn = self.drawn.drain(..).map(|(key, _)| key);
        for key in self.pictures.drain().chain(drawn) {
            attachments::ask_again(&key);
        }
        *self = Self {
            sent: self.sent,
            ..Self::default()
        };
    }

    /// The version of a design is being written back.
    fn is_restoring(&self, id: &str) -> bool {
        let restores = |call: &Call| matches!(call, Call::Restore { id: one, .. } if one == id);
        self.calls.values().any(restores)
    }

    /// The pages of the one that is open, which the client's browser holds.
    pub(super) fn tabs(&self) -> impl Iterator<Item = u64> {
        self.open.iter().flat_map(Detail::tabs)
    }

    /// Their browser is gone.
    pub(super) fn forget_tabs(&mut self) {
        if let Some(open) = &mut self.open {
            open.forget_tabs();
        }
    }
}

impl App {
    /// Whether the server lists what was made: without it, nothing says a word of it.
    fn has_library_made(&self) -> bool {
        self.capability(CAPABILITY)
    }

    /// Every frame: follows the list for as long as the page shows.
    pub(super) fn watch_library_made(&mut self, ctx: &egui::Context) {
        let made = &mut self.library.made;
        for (key, answer) in std::mem::take(&mut made.drawn) {
            self.attachment_url(&key, answer, ctx);
        }
        self.watch_made_pages();
        self.keep_written_comments();
        let shows = self.page == Some(Page::Library) && self.settings_page.is_none();
        if !(shows && self.has_library_made()) {
            if self.library.made.live.is_followed() {
                let stop = self.library.made.live.forget();
                self.send(stop);
            }
            return;
        }
        if !self.connected() {
            return;
        }
        if let Some(ask) = self.library.made.live.watch(ctx) {
            self.send(ask);
        }
        if let Some(call) = self.library.made.shelf.next_call() {
            self.send_request(LIST.into(), call.method(), call.payload());
        }
    }

    /// Asks the server something, whose answer comes to `made_answered`. Returns its number.
    fn ask_made(&mut self, call: Call) -> u64 {
        let made = &mut self.library.made;
        made.sent += 1;
        let number = made.sent;
        let (method, payload) = (call.method(), call.payload());
        made.calls.insert(number, call);
        self.send_request(format!("{PREFIX}call:{number}"), method, payload);
        number
    }

    /// The answers to all that this module asks.
    pub(super) fn library_made_result(
        &mut self,
        key: &str,
        result: &Result<Value, String>,
    ) -> bool {
        let Some(rest) = key.strip_prefix(PREFIX) else {
            return false;
        };
        let made = &mut self.library.made;
        if key == LIVE {
            let was_followed = made.live.is_fresh();
            if made.live.hear(result, Value::as_u64).is_some() {
                if !was_followed {
                    for key in made.failed.drain() {
                        attachments::ask_again(&key);
                    }
                }
                made.shelf.changed();
                self.made_may_have_changed();
            }
            if self.library.made.live.is_over() {
                // A new connection would open it twice.
                self.streams.retain(|(open, ..)| open != LIVE);
            }
        } else if key == LIST {
            made.shelf.answered(result);
        } else if let Some(picture) = rest.strip_prefix("picture:") {
            if made.pictures.remove(picture) {
                made.drawn.push((picture.to_owned(), result.clone()));
            }
        } else if let Some(Ok(number)) = rest.strip_prefix("call:").map(str::parse)
            && let Some(call) = made.calls.remove(&number)
        {
            self.made_answered(number, call, result);
        }
        true
    }

    /// The connection dropped: what was asked is asked again, but for what changes something.
    pub(super) fn library_made_lost(&mut self) {
        let made = &mut self.library.made;
        made.live.lose();
        made.shelf.lost();
        for key in made.pictures.drain() {
            attachments::ask_again(&key);
        }
        for (number, call) in std::mem::take(&mut made.calls) {
            self.made_answered(number, call, &Err(super::LOST.into()));
        }
    }

    /// Draws the list, `ui` being as wide as the page's content is.
    pub(super) fn library_made(&mut self, ui: &mut Ui) {
        if !self.has_library_made() {
            return;
        }
        line(ui, 24.0);
        let heading = line(ui, 28.0);
        let medium = font(14.0, Weight::Medium);
        widgets::text_in(ui, heading, "What was made", medium, theme::foreground());
        self.made_search(ui, heading);
        line(ui, 4.0);
        self.made_filters(ui);
        line(ui, 12.0);
        let width = ui.available_width();
        let made = &mut self.library.made;
        let failure = made.shelf.failure().or(made.live.failure());
        if let Some(failure) = failure.map(str::to_owned) {
            let text = match made.shelf.made().is_empty() {
                true => failure,
                false => format!("What follows may be old. {failure}"),
            };
            let notice = Notice {
                icon: "triangle-alert",
                color: theme::warning_foreground(),
                text: &text,
                button: Some(super::TRY_AGAIN),
            };
            if notice.show(ui, Id::new("library-made-notice"), width) {
                self.retry_made();
            }
            line(ui, 8.0);
        }
        self.made_cards(ui);
    }

    fn retry_made(&mut self) {
        self.library.made.shelf.retry();
        if self.library.made.live.failure().is_some()
            && let Some(stop) = self.library.made.live.retry()
        {
            self.send(stop);
        }
    }

    /// The search, at the end of the line of the heading.
    fn made_search(&mut self, ui: &mut Ui, heading: Rect) {
        let width = (heading.width() / 2.0).min(240.0);
        let corner = Pos2::new(heading.right() - width, heading.center().y - CONTROL / 2.0);
        let field = Field {
            id: Id::new("library-made-search"),
            name: "Search what was made",
            example: "Search",
            secret: false,
        };
        let made = &mut self.library.made;
        let place = Rect::from_min_size(corner, Vec2::new(width, CONTROL));
        if field.show(ui, place, &mut made.search).changed() {
            made.shelf.look_for(&made.search);
        }
    }

    fn made_filters(&mut self, ui: &mut Ui) {
        let shelf = &mut self.library.made.shelf;
        let shown = shelf.shown();
        let each = Show::EACH.map(|show| (show.label(), show == shown, true));
        if let Some(chosen) = toggles(ui, "library-made-show", 10.0, &each) {
            shelf.show(Show::EACH[chosen]);
        }
    }

    fn made_cards(&mut self, ui: &mut Ui) {
        let shelf = &self.library.made.shelf;
        let said = match shelf.nothing() {
            Some(nothing) => Some(nothing),
            None if shelf.is_loading() && self.connected() => Some("Loading\u{2026}".into()),
            None => None,
        };
        if let Some(said) = said {
            let place = line(ui, 20.0);
            let regular = font(13.0, Weight::Regular);
            widgets::text_in(ui, place, &said, regular, theme::muted_foreground());
            return;
        }
        let made = shelf.made().to_vec();
        let (start, width) = (ui.cursor().min, ui.available_width());
        let across = (((width + APART) / (CARD + APART)).floor() as usize).max(1);
        let wide = (width - APART * (across - 1) as f32) / across as f32;
        let size = Vec2::new(wide, (wide * 0.625).round() + WORDS);
        let rows = made.len().div_ceil(across);
        let mut opened = None;
        for (index, one) in made.iter().enumerate() {
            let (column, row) = ((index % across) as f32, (index / across) as f32);
            let corner = start + Vec2::new(column * (wide + APART), row * (size.y + APART));
            let rect = Rect::from_min_size(corner, size);
            if ui.is_rect_visible(rect) && self.made_card(ui, rect, one) {
                opened = Some(one.clone());
            }
        }
        let height = rows as f32 * (size.y + APART);
        let end = line(ui, height + 1.0);
        if ui.clip_rect().bottom() + size.y > end.bottom() {
            self.library.made.shelf.reached_end();
        }
        if let Some(one) = opened {
            self.open_made(one);
        }
    }

    /// One of them; whether it was clicked.
    fn made_card(&mut self, ui: &mut Ui, rect: Rect, one: &Made) -> bool {
        let id = Id::new(("library-made", &one.id));
        let response = ui.interact(rect, id, Sense::click());
        let place = one.place().unwrap_or_default();
        response.widget_info(|| {
            let name = format!("{}, {}, {place}", one.title, one.label());
            WidgetInfo::labeled(WidgetType::Button, true, name)
        });
        let picture = Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.bottom() - WORDS));
        let radius = CornerRadius::same(theme::RADIUS);
        ui.painter()
            .rect_filled(picture, radius, theme::overlay(0.032));
        self.made_picture(ui, picture, one, radius);
        let edge = match response.hovered() {
            true => theme::muted_foreground(),
            false => theme::border(),
        };
        let stroke = Stroke::new(1.0, edge);
        ui.painter()
            .rect_stroke(picture, radius, stroke, StrokeKind::Inside);
        let words = |top: f32| {
            let corner = Pos2::new(rect.left(), picture.bottom() + top);
            Rect::from_min_size(corner, Vec2::new(rect.width(), 20.0))
        };
        let (medium, small) = (font(13.0, Weight::Medium), font(12.0, Weight::Regular));
        widgets::text_in(ui, words(6.0), &one.title, medium, theme::foreground());
        let when = one.at.map(|at| ago(&at.to_rfc3339(), Utc::now()));
        let parts = [Some(one.label().to_owned()), when, Some(place.to_owned())];
        let parts = parts.into_iter().flatten().filter(|part| !part.is_empty());
        let about = parts.collect::<Vec<_>>().join(" \u{b7} ");
        widgets::text_in(ui, words(26.0), &about, small, theme::muted_foreground());
        show_focus(ui, &response, rect.expand(2.0), theme::RADIUS);
        response.clicked()
    }

    /// Its picture, or else the icon of what it is.
    fn made_picture(&mut self, ui: &Ui, rect: Rect, one: &Made, radius: CornerRadius) {
        if let Some((key, image)) = self.picture_of_made(one) {
            attachments::paint_cover(ui, rect, &key, &image, radius);
            return;
        }
        let place = Rect::from_center_size(rect.center(), Vec2::splat(24.0));
        let muted = theme::alpha(theme::muted_foreground(), 0.6);
        theme::paint_icon(ui, icon_of(&one.file_type), place, 24.0, muted);
    }

    /// Its picture and the name that it is kept under, asked for the first time that it shows.
    fn picture_of_made(&mut self, one: &Made) -> Option<(String, Arc<image::RgbaImage>)> {
        let picture = one.picture.as_ref()?;
        let key = format!("made:{}:{}:{picture}", self.connect.server, one.id);
        match attachments::media_state(&key) {
            Some(MediaState::Ready(image)) => return Some((key, image)),
            Some(MediaState::Failed) => _ = self.library.made.failed.insert(key),
            Some(_) => {}
            None => {
                let call = Call::Picture { id: one.id.clone() };
                self.ask_made_picture(key, call.method(), call.payload());
            }
        }
        None
    }

    /// Asks for a picture that the server draws, to be kept under `key`.
    fn ask_made_picture(&mut self, key: String, method: &'static str, payload: Value) {
        if !self.connected() || self.library.made.pictures.len() >= DRAWN_AT_ONCE {
            return;
        }
        attachments::mark_loading(&key);
        self.send_request(format!("{PREFIX}picture:{key}"), method, payload);
        self.library.made.pictures.insert(key);
    }
}

fn icon_of(file_type: &FileType) -> &'static str {
    match file_type {
        FileType::Page | FileType::Document => "file-text",
        FileType::Slides => "layers",
        FileType::Sheet => "table-2",
        FileType::Object => "box",
        FileType::Video => "play",
        FileType::Audio => "volume-2",
        FileType::Image => "image",
        FileType::Unknown(_) => "file",
    }
}
