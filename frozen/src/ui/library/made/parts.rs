//! What there is of the one that is open beside its page (`pluto_core::library_design`): the
//! directions drawn for one request, the look that it gives a project, and what was built from it,
//! compared with it. A strip over the page turns to each.
//!
//! No page of the client's browser lives while one of these shows: they are pictures and words.

#[cfg(test)]
mod tests;

use std::sync::Arc;

use chrono::Utc;
use eframe::egui::{
    Align, Color32, Id, Layout, Pos2, Rect, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder,
    Vec2, WidgetInfo, WidgetType,
};
use pluto_core::library_design::{self, Build, BuildAsked, Call, LOOK_FILE, Parts, Proposed};
use pluto_core::library_made::Given;
use serde_json::Value;

use super::detail::{Detail, UNREADABLE};
use super::views::say;
use crate::app::{App, Page};
use crate::theme::{self, Weight, font};
use crate::ui::attachments::{self, Fetch, MediaState};
use crate::ui::drafts::ComposerDraft;
use crate::ui::forge::{Notice, ago};
use crate::ui::scheduled_tasks::parts::{line, note, read_only, toggles};
use crate::ui::settings_parts::{Button, Look, hairline, paint_text, show_focus};
use crate::ui::toasts::{Kind, Toast};
use crate::ui::widgets;

const STRIP: f32 = 44.0;
const BUTTON: f32 = 24.0;
const PAD: f32 = 16.0;
const APART: f32 = 16.0;
/// The narrowest that one of several pictures is before they scroll sideways, and the widest.
const NARROWEST: f32 = 240.0;
const WIDEST: f32 = 1280.0;
/// Of the list of what was built, beside a comparison.
const LIST: f32 = 280.0;

/// What shows of the one that is open.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Body {
    #[default]
    Page,
    Directions,
    Look,
    Builds,
}

/// What there is beside its page, and which of it shows.
#[derive(Default)]
pub(super) struct Beside {
    /// The server answered, or never will: until then nothing tells what to show first.
    is_known: bool,
    parts: Parts,
    /// The request that `parts` answered: an older one that comes later says nothing new.
    parts_by: u64,
    failure: Option<String>,
    body: Body,
    /// The requests on their way that change something.
    keeping: Option<u64>,
    building: Option<u64>,
    writing: Option<u64>,
    proposed: Option<Result<Proposed, String>>,
    /// The request that `proposed` answered.
    proposed_by: u64,
    /// The comparison that shows, and its pictures.
    compared: Option<String>,
    pictures: Option<Result<Vec<(String, Given)>, String>>,
}

impl Beside {
    /// Its page shows, and may live.
    pub(super) fn shows_page(&self) -> bool {
        self.is_known && self.body == Body::Page
    }

    /// Its page shows, or will unless there is something else to show first.
    pub(super) fn wants_page(&self) -> bool {
        self.body == Body::Page
    }

    pub(super) fn turn_to(&mut self, body: Body) {
        self.body = body;
    }

    pub(super) fn is_building(&self) -> bool {
        self.building.is_some()
    }

    /// What can be turned to, each with its words. Empty when there is its page alone.
    fn tabs(&self) -> Vec<(Body, String)> {
        let parts = &self.parts;
        let directions = parts.directions.len();
        let builds = parts.builds.len();
        let others = [
            (directions > 0).then(|| (Body::Directions, format!("{directions} directions"))),
            parts
                .look
                .is_some()
                .then(|| (Body::Look, "Its look".to_owned())),
            (builds > 0).then(|| (Body::Builds, format!("Built ({builds})"))),
        ];
        let others: Vec<_> = others.into_iter().flatten().collect();
        match others.is_empty() {
            true => others,
            false => std::iter::once((Body::Page, "Page".to_owned()))
                .chain(others)
                .collect(),
        }
    }

    /// What the server says there is, by its answer to the request `number`.
    fn keep(&mut self, number: u64, parts: Parts) {
        if number < self.parts_by {
            return;
        }
        let is_first = !self.is_known;
        (self.parts, self.parts_by) = (parts, number);
        (self.is_known, self.failure) = (true, None);
        if is_first && self.body == Body::Page {
            let unkept = self.parts.look.as_ref().is_some_and(|look| !look.is_kept);
            if self.parts.awaits_choice() {
                self.body = Body::Directions;
            } else if unkept {
                self.body = Body::Look;
            }
        }
        if !self.tabs().iter().any(|(body, _)| *body == self.body) {
            self.body = Body::Page;
        }
        let compared = self.compared.as_ref();
        if compared.is_some_and(|id| self.parts.compared(id).is_none()) {
            self.compared = None;
            self.pictures = None;
        }
    }
}

/// What was asked while it was drawn.
enum Wish {
    Turn(Body),
    /// Shows that file, live.
    Open(String),
    /// Keeps the direction of that file, or none.
    Keep(Option<String>),
    WriteLook,
    Compare(String),
    Conversation(String),
    TryAgain,
}

/// One of several pictures side by side.
struct Column {
    name: String,
    about: Option<String>,
    picture: Shown,
    /// What its button says, and whether it can be used.
    button: Option<(&'static str, Look, bool)>,
    /// A click on its picture opens it.
    opens: bool,
}

enum Shown {
    Ready(String, Arc<image::RgbaImage>),
    Said(&'static str),
}

enum Pressed {
    Picture(usize),
    Button(usize),
}

impl App {
    /// Whether what shows can be handed to a project of code.
    pub(super) fn can_build(&self, open: &Detail) -> bool {
        let beside = &open.beside;
        // Beside the directions, no page says which one would be built.
        let is_open_choice = beside.body == Body::Directions && beside.parts.awaits_choice();
        let is_one = open.views.len() == 1 && beside.parts.look.is_none();
        let is_told = beside.is_known && beside.failure.is_none();
        self.can_design()
            && is_told
            && is_one
            && !is_open_choice
            && !self.code_projects().is_empty()
    }

    pub(super) fn ask_parts(&mut self, id: &str) {
        if self.can_design() {
            self.ask_design(Call::Parts { id: id.into() });
            if self.library.made.open.as_ref().is_some_and(|open| {
                open.beside.parts.look.is_some() && open.beside.writing.is_none()
            }) {
                self.ask_design(Call::ProposedLook { id: id.into() });
            }
        } else if let Some(open) = &mut self.library.made.open {
            open.beside.is_known = true;
        }
    }

    /// The answers about the one that is open.
    pub(in crate::ui::library) fn parts_answered(
        &mut self,
        number: u64,
        call: Call,
        result: Result<&Value, String>,
    ) {
        let server = url::Url::parse(self.connect.server.trim()).ok();
        let is_here = self.page == Some(Page::Library) && self.settings_page.is_none();
        let open = self.library.made.open.as_mut();
        let of_open = |id: &str| open.as_ref().is_some_and(|open| open.made.id == id);
        match call {
            Call::Parts { id } if of_open(&id) => {
                let Some(open) = open else { return };
                let beside = &mut open.beside;
                if number < beside.parts_by {
                    return;
                }
                match result.and_then(|told| Parts::read(told).ok_or(UNREADABLE.into())) {
                    Ok(parts) => {
                        let had_look = beside.parts.look.is_some();
                        beside.keep(number, parts);
                        if beside.parts.look.is_some() && !had_look {
                            self.ask_design(Call::ProposedLook { id });
                        }
                    }
                    // It is asked again after a lost connection.
                    Err(why) if beside.is_known && why == crate::ui::library::LOST => {}
                    Err(why) => (beside.is_known, beside.failure) = (true, Some(why)),
                }
                self.ask_made_views();
            }
            Call::KeepDirection { id, .. } => {
                let parts = result.and_then(|told| Parts::read(told).ok_or(UNREADABLE.into()));
                if let Some(open) = open.filter(|open| open.made.id == id) {
                    open.beside.keeping.take_if(|kept| *kept == number);
                    if let Ok(parts) = &parts {
                        // Beside the pictures, the page turns to the choice: the first file.
                        let shown = open.file_name();
                        let is_one = shown.is_some_and(|file| parts.direction(file).is_some());
                        if is_one && open.beside.body == Body::Directions {
                            open.show_first_file();
                        }
                        open.beside.keep(number, parts.clone());
                    }
                }
                if let Err(why) = parts {
                    self.made_failed("Could not keep this direction", why);
                }
            }
            Call::ProposedLook { id } if of_open(&id) => {
                let Some(open) = open.filter(|open| number >= open.beside.proposed_by) else {
                    return;
                };
                let told = result.and_then(|told| Proposed::read(told).ok_or(UNREADABLE.into()));
                let is_lost = told
                    .as_ref()
                    .is_err_and(|why| why == crate::ui::library::LOST);
                if !(is_lost && matches!(open.beside.proposed, Some(Ok(_)))) {
                    (open.beside.proposed, open.beside.proposed_by) = (Some(told), number);
                }
            }
            Call::KeepLook { id, .. } => {
                if let Some(open) = open.filter(|open| open.made.id == id) {
                    open.beside.writing = None;
                }
                let is_cut = matches!(&result, Err(why) if why == crate::ui::library::LOST);
                let done = library_design::kept_look;
                match result.and_then(|told| done(told).ok_or(UNREADABLE.into())) {
                    Ok(done) => {
                        let title = format!("{LOOK_FILE} is written");
                        self.toasts
                            .add(Toast::new(Kind::Success, title).description(done));
                    }
                    Err(why) => self.made_failed("Could not write DESIGN.md", why),
                }
                // Whatever came of it, both texts are shown as they are now; after a cut, they are
                // asked again once the Library is heard.
                let open = self.library.made.open.as_ref();
                if !is_cut && open.is_some_and(|open| open.made.id == id) {
                    self.ask_parts(&id);
                }
            }
            Call::Build { id, .. } => {
                let asked = result.and_then(|told| BuildAsked::read(told).ok_or(UNREADABLE.into()));
                let still = open.is_some_and(|open| {
                    let waits = open.made.id == id && open.beside.building == Some(number);
                    open.beside.building.take_if(|_| waits);
                    waits
                });
                match asked {
                    Ok(asked) if still && is_here => {
                        self.start_draft(Some(asked.project));
                        self.put_composer(ComposerDraft {
                            text: asked.brief,
                            ..ComposerDraft::default()
                        });
                    }
                    // Who left meanwhile stays where they went.
                    Ok(_) => {}
                    Err(why) => self.made_failed("Could not hand it over", why),
                }
            }
            Call::Comparison { comparison, .. } => {
                let Some(open) = open else { return };
                if open.beside.compared.as_ref() == Some(&comparison) {
                    let pictures = result.and_then(|told| {
                        let server = server.ok_or(UNREADABLE)?;
                        library_design::pictures(told, &server).ok_or(UNREADABLE.into())
                    });
                    open.beside.pictures = Some(pictures);
                }
            }
            _ => {}
        }
    }

    /// Hands what shows to the project `project`: a new conversation there has the words to send.
    pub(super) fn build_made(&mut self, project: String) {
        let Some(open) = &self.library.made.open else {
            return;
        };
        // Its page shows the file to build; elsewhere, the one opened last says nothing.
        let shown = open.file_name().filter(|_| open.beside.body == Body::Page);
        let call = Call::Build {
            id: open.made.id.clone(),
            version: open.lasting(),
            file: shown.map(str::to_owned),
            project,
        };
        let number = self.ask_design(call);
        if let Some(open) = &mut self.library.made.open {
            open.beside.building = Some(number);
        }
    }

    /// Draws what turns from one part to another, over what shows of the one that is open. Returns
    /// what room is left.
    pub(super) fn made_strip(&mut self, ui: &mut Ui, area: Rect) -> Rect {
        let Some(open) = &self.library.made.open else {
            return area;
        };
        let beside = &open.beside;
        let mut wish = None;
        let mut area = area;
        if let Some(why) = &beside.failure {
            let text = format!("What was done with it could not be read. {why}");
            let place = Rect::from_min_size(
                area.min + Vec2::splat(8.0),
                Vec2::new(area.width() - 16.0, 0.0),
            );
            let mut child = ui.new_child(UiBuilder::new().max_rect(place).id_salt("made-failure"));
            let notice = Notice {
                icon: "triangle-alert",
                color: theme::warning_foreground(),
                text: &text,
                button: Some(super::super::TRY_AGAIN),
            };
            if notice.show(&mut child, Id::new("made-failure"), place.width()) {
                wish = Some(Wish::TryAgain);
            }
            area.min.y = child.min_rect().bottom() + 8.0;
        }
        let tabs = beside.tabs();
        if !tabs.is_empty() {
            let split = area.top() + STRIP;
            let place = Rect::from_min_max(
                Pos2::new(area.left() + 8.0, area.top() + 6.0),
                Pos2::new(area.right() - 8.0, split),
            );
            hairline(ui, area.left(), area.right(), split - 1.0);
            let each = tabs.iter();
            let each = each.map(|(body, words)| (words.as_str(), *body == beside.body, true));
            let each: Vec<_> = each.collect();
            let mut child = ui.new_child(UiBuilder::new().max_rect(place).id_salt("made-strip"));
            if let Some(chosen) = toggles(&mut child, "library-made-part", 10.0, &each) {
                wish = Some(Wish::Turn(tabs[chosen].0));
            }
            area.min.y = split;
        }
        if let Some(wish) = wish {
            self.do_beside(wish);
        }
        area
    }

    /// Draws what shows in place of the page; false when it is the page.
    pub(super) fn made_beside(&mut self, ui: &mut Ui, area: Rect) -> bool {
        let Some(open) = &self.library.made.open else {
            return false;
        };
        let (is_known, body) = (open.beside.is_known, open.beside.body);
        if body == Body::Page {
            if !is_known {
                say(ui, area, "Loading\u{2026}");
            }
            return !is_known;
        }
        self.close_made_pages();
        let wish = match body {
            Body::Page => None,
            Body::Directions => self.made_directions(ui, area),
            Body::Look => self.made_look(ui, area),
            Body::Builds => self.made_builds(ui, area),
        };
        if let Some(wish) = wish {
            self.do_beside(wish);
        }
        true
    }

    fn do_beside(&mut self, wish: Wish) {
        let Some(open) = &mut self.library.made.open else {
            return;
        };
        let id = open.made.id.clone();
        match wish {
            Wish::Turn(body) => {
                open.beside.turn_to(body);
                self.ask_made_views();
            }
            Wish::Open(file) => {
                open.beside.turn_to(Body::Page);
                self.show_made_file_now(&file);
                self.ask_made_views();
            }
            Wish::Keep(file) => {
                let number = self.ask_design(Call::KeepDirection { id, file });
                if let Some(open) = &mut self.library.made.open {
                    open.beside.keeping = Some(number);
                }
            }
            Wish::WriteLook => {
                let proposed = open.beside.proposed.as_ref();
                let proposed = proposed.and_then(|told| told.as_ref().ok());
                if let Some(call) = proposed.and_then(|proposed| proposed.keep(&id)) {
                    let number = self.ask_design(call);
                    if let Some(open) = &mut self.library.made.open {
                        open.beside.writing = Some(number);
                    }
                }
            }
            Wish::Compare(comparison) => self.show_comparison(comparison),
            Wish::Conversation(thread) => self.select_thread(Some(thread)),
            Wish::TryAgain => {
                // Without a connection, it is asked again once there is one.
                if self.connected() {
                    self.ask_parts(&id);
                }
            }
        }
    }

    fn show_comparison(&mut self, comparison: String) {
        let Some(open) = &mut self.library.made.open else {
            return;
        };
        let beside = &mut open.beside;
        let Some((build, _)) = beside.parts.compared(&comparison) else {
            return;
        };
        let build = build.id.clone();
        beside.pictures = None;
        beside.compared = Some(comparison.clone());
        self.ask_design(Call::Comparison { build, comparison });
    }

    fn made_directions(&mut self, ui: &mut Ui, area: Rect) -> Option<Wish> {
        let listens = self.connected();
        let open = self.library.made.open.as_ref()?;
        let (id, parts) = (open.made.id.clone(), open.beside.parts.clone());
        let can = listens && open.beside.keeping.is_none();
        let mut columns = Vec::new();
        for one in &parts.directions {
            let picture = match &one.picture {
                None => Shown::Said("It has no picture. Open it."),
                Some(picture) => {
                    let server = &self.connect.server;
                    let key = format!("still:{server}:{id}:{}:{picture}", one.file);
                    let still = Call::Still {
                        id: id.clone(),
                        file: one.file.clone(),
                    };
                    self.picture_of(key, still.method(), still.payload())
                }
            };
            let button = match parts.is_kept(one) {
                true => ("Kept", Look::Primary, can),
                false => ("Keep it", Look::Outline, can),
            };
            columns.push(Column {
                name: one.name.clone(),
                about: one.about.clone(),
                picture,
                button: Some(button),
                opens: true,
            });
        }
        let pressed = side_by_side(ui, area, &parts.about_directions(), &columns)?;
        let file = |at: usize| parts.directions.get(at).map(|one| one.file.clone());
        match pressed {
            Pressed::Picture(at) => file(at).map(Wish::Open),
            Pressed::Button(at) => {
                let is_kept = parts
                    .directions
                    .get(at)
                    .is_some_and(|one| parts.is_kept(one));
                Some(Wish::Keep(file(at).filter(|_| !is_kept)))
            }
        }
    }

    /// The look that a design proposes for its project, beside what the project says now.
    fn made_look(&mut self, ui: &mut Ui, area: Rect) -> Option<Wish> {
        let listens = self.connected();
        let open = self.library.made.open.as_ref()?;
        let look = open.beside.parts.look.as_ref()?;
        let proposed = match &open.beside.proposed {
            None => {
                say(ui, area, "Loading\u{2026}");
                return None;
            }
            // Its agent has not written it yet, most often: the server says so.
            Some(Err(why)) => {
                say(ui, area, why);
                return None;
            }
            Some(Ok(proposed)) => proposed,
        };
        let inner = area.shrink(PAD);
        let mut child = ui.new_child(UiBuilder::new().max_rect(inner).id_salt("made-look"));
        let ui = &mut child;
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        let color = theme::foreground();
        note(ui, &look.about(), 14.0, color);
        line(ui, 4.0);
        note(ui, &proposed.about(), 13.0, theme::muted_foreground());
        let warning = theme::warning_foreground();
        if let Some(problem) = &proposed.problem() {
            line(ui, 4.0);
            note(ui, problem, 13.0, warning);
        }
        line(ui, 12.0);
        let mut wish = None;
        if !proposed.is_kept() {
            let place = line(ui, BUTTON);
            let writes = open.beside.writing.is_some();
            let words = if writes {
                "Writing\u{2026}"
            } else {
                proposed.verb()
            };
            let can = listens && !writes && proposed.keep(&open.made.id).is_some();
            let write = Button::new(words, Look::Primary).enabled(can);
            let write = write.show(ui, place.min, Id::new("library-look-write"));
            if can && write.clicked() {
                wish = Some(Wish::WriteLook);
            }
            line(ui, 12.0);
        }
        let left = ui.available_rect_before_wrap();
        let now = proposed.of.now.as_ref().filter(|_| !proposed.is_kept());
        let texts = [
            now.map(|now| (format!("{LOOK_FILE} now"), &now.text)),
            Some(("As it was read".to_owned(), &proposed.text.text)),
        ];
        let texts: Vec<_> = texts.into_iter().flatten().collect();
        let count = texts.len() as f32;
        let wide = (left.width() - APART * (count - 1.0)) / count;
        for (at, (title, text)) in texts.into_iter().enumerate() {
            let corner = left.min + Vec2::new(at as f32 * (wide + APART), 0.0);
            let place = Rect::from_min_size(corner, Vec2::new(wide, left.height()));
            let mut column = ui.new_child(UiBuilder::new().max_rect(place).id_salt(at));
            let id = Id::new(("library-look-text", at));
            read_only(
                &mut column,
                id,
                &title,
                text,
                (left.height() - 48.0).max(80.0),
            );
        }
        wish
    }

    /// The projects that it was handed to, with what was compared there; one comparison beside them.
    fn made_builds(&mut self, ui: &mut Ui, area: Rect) -> Option<Wish> {
        let open = self.library.made.open.as_ref()?;
        let beside = &open.beside;
        // The latest shows first.
        if beside.compared.is_none() && self.connected() {
            let mut builds = beside.parts.builds.iter();
            if let Some(latest) = builds.find_map(|build| build.comparisons.first()) {
                return Some(Wish::Compare(latest.id.clone()));
            }
        }
        let is_cut = matches!(&beside.pictures, Some(Err(why)) if why == crate::ui::library::LOST);
        if is_cut && self.connected() {
            return beside.compared.clone().map(Wish::Compare);
        }
        let shown = beside.compared.as_ref();
        let shown = shown.and_then(|id| beside.parts.compared(id));
        let split = match shown {
            Some(_) => area.left() + LIST.min(area.width() * 0.4).round(),
            None => area.right(),
        };
        let list = area.with_max_x(split);
        let mut wish = None;
        let mut child = ui.new_child(UiBuilder::new().max_rect(list).id_salt("made-builds"));
        child.set_clip_rect(list.intersect(ui.clip_rect()));
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                line(ui, 8.0);
                for build in &beside.parts.builds {
                    build_lines(ui, build, beside.compared.as_deref(), &mut wish);
                }
            });
        let (build, one) = shown?;
        let stroke = Stroke::new(1.0, theme::border());
        ui.painter().vline(split, area.y_range(), stroke);
        let beyond = area.with_min_x(split + 1.0);
        let about = match &one.note {
            Some(note) => format!("{} in {}. {note}", one.name, build.project_name),
            None => format!("{} in {}.", one.name, build.project_name),
        };
        match &beside.pictures {
            None => say(ui, beyond, "Loading\u{2026}"),
            Some(Err(why)) => say(ui, beyond, why),
            Some(Ok(pictures)) => {
                let columns = pictures.iter().map(|(name, given)| Column {
                    name: name.clone(),
                    about: None,
                    picture: given_picture(ui, given),
                    button: None,
                    opens: false,
                });
                let columns: Vec<_> = columns.collect();
                side_by_side(ui, beyond, &about, &columns);
            }
        }
        wish
    }

    /// The picture kept under `key`, asked for the first time that it shows.
    fn picture_of(&mut self, key: String, method: &'static str, payload: Value) -> Shown {
        match attachments::media_state(&key) {
            Some(MediaState::Ready(image)) => return Shown::Ready(key, image),
            Some(MediaState::Failed) => {
                self.library.made.failed.insert(key);
                return Shown::Said("Its picture did not come. Open it.");
            }
            Some(_) => {}
            None => self.ask_made_picture(key, method, payload),
        }
        Shown::Said("Loading\u{2026}")
    }
}

/// A picture that the server gives at `given`.
fn given_picture(ui: &Ui, given: &Given) -> Shown {
    let url = given.url.to_string();
    match attachments::media_state(&url) {
        Some(MediaState::Ready(image)) => Shown::Ready(url, image),
        Some(MediaState::Loading) => Shown::Said("Loading\u{2026}"),
        Some(_) => Shown::Said("This image could not be read."),
        None => {
            attachments::load_direct(&url, &url, Fetch::Clicked, ui.ctx());
            Shown::Said("Loading\u{2026}")
        }
    }
}

/// One project that it was handed to, and its comparisons.
fn build_lines(ui: &mut Ui, build: &Build, chosen: Option<&str>, wish: &mut Option<Wish>) {
    let place = line(ui, 28.0).shrink2(Vec2::new(PAD, 0.0));
    let (medium, small) = (font(13.0, Weight::Medium), font(12.0, Weight::Regular));
    let muted = theme::muted_foreground();
    let mut words = place;
    if let Some(thread) = &build.thread {
        let talk = Button::new("Conversation", Look::Outline)
            .named(build.thread_title.as_deref().unwrap_or("Conversation"));
        let at = Pos2::new(place.right() - talk.width(ui), place.top() + 2.0);
        words.max.x = at.x - 8.0;
        if talk
            .show(ui, at, Id::new(("made-build", &build.id)))
            .clicked()
        {
            *wish = Some(Wish::Conversation(thread.clone()));
        }
    }
    let when = |at: Option<chrono::DateTime<Utc>>| {
        at.map_or(String::new(), |at| {
            format!(" \u{b7} {}", ago(&at.to_rfc3339(), Utc::now()))
        })
    };
    let title = format!("{}{}", build.project_name, when(build.at));
    widgets::text_in(ui, words, &title, medium.clone(), theme::foreground());
    if build.comparisons.is_empty() {
        let mut child = ui.new_child(UiBuilder::new().max_rect(Rect::from_min_size(
            Pos2::new(place.left(), ui.cursor().top()),
            Vec2::new(place.width(), 0.0),
        )));
        note(&mut child, build.nothing(), 12.0, muted);
        let height = child.min_rect().height();
        line(ui, height);
    }
    for one in &build.comparisons {
        let row = line(ui, 28.0).shrink2(Vec2::new(8.0, 0.0));
        let response = ui.interact(row, Id::new(("made-compared", &one.id)), Sense::click());
        let is_chosen = chosen == Some(one.id.as_str());
        response.widget_info(|| {
            WidgetInfo::selected(WidgetType::SelectableLabel, true, is_chosen, &one.name)
        });
        let fill = match (is_chosen, response.hovered()) {
            (true, _) => theme::accent(),
            (false, true) => theme::overlay(0.04),
            (false, false) => Color32::TRANSPARENT,
        };
        ui.painter()
            .rect_filled(row, f32::from(theme::CONTROL_RADIUS), fill);
        let inner = row.shrink2(Vec2::new(8.0, 0.0));
        widgets::text_in(ui, inner, &one.name, small.clone(), theme::foreground());
        show_focus(ui, &response, row, theme::CONTROL_RADIUS);
        if response.clicked() && !is_chosen {
            *wish = Some(Wish::Compare(one.id.clone()));
        }
    }
    line(ui, 12.0);
}

/// Pictures side by side at one width, under `about`: each begins at the same height.
fn side_by_side(ui: &mut Ui, area: Rect, about: &str, columns: &[Column]) -> Option<Pressed> {
    let count = columns.len().max(1) as f32;
    let room = area.width() - 2.0 * PAD - APART * (count - 1.0);
    let wide = (room / count).clamp(NARROWEST, WIDEST).floor();
    let whole = wide * count + APART * (count - 1.0) + 2.0 * PAD;
    let muted = theme::muted_foreground();
    let mut pressed = None;
    let place = UiBuilder::new().max_rect(area).id_salt("side-by-side");
    let mut child = ui.new_child(place.layout(Layout::top_down(Align::Min)));
    child.set_clip_rect(area.intersect(ui.clip_rect()));
    ScrollArea::both()
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let start = ui.cursor().min + Vec2::splat(PAD);
            let regular = font(13.0, Weight::Regular);
            let laid = |ui: &Ui, text: &str, width: f32| {
                widgets::galley(ui, text, regular.clone(), muted, 20.0, width)
            };
            let said = laid(ui, about, (area.width() - 2.0 * PAD).max(NARROWEST));
            let mut top = start.y + said.size().y + 12.0;
            paint_text(ui, start, said, about);
            let left = |at: usize| start.x + at as f32 * (wide + APART);
            let ideas = columns.iter().map(|column| {
                let about = column.about.as_deref()?;
                Some((about, laid(ui, about, wide)))
            });
            let ideas: Vec<_> = ideas.collect();
            for (at, column) in columns.iter().enumerate() {
                let mut end = left(at) + wide;
                if let Some((words, look, can)) = column.button {
                    let name = format!("{words}: {}", column.name);
                    let button = Button::new(words, look).named(&name).enabled(can);
                    end -= button.width(ui);
                    let id = Id::new(("side-button", at));
                    if button.show(ui, Pos2::new(end, top), id).clicked() && can {
                        pressed = Some(Pressed::Button(at));
                    }
                    end -= 8.0;
                }
                let name =
                    Rect::from_min_max(Pos2::new(left(at), top), Pos2::new(end, top + BUTTON));
                let medium = font(14.0, Weight::Medium);
                widgets::text_in(ui, name, &column.name, medium, theme::foreground());
            }
            top += BUTTON + 4.0;
            let ideas_height = ideas.iter().flatten().map(|(_, laid)| laid.size().y);
            let ideas_height = ideas_height.fold(0.0, f32::max);
            for (at, idea) in ideas.into_iter().enumerate() {
                if let Some((words, laid)) = idea {
                    paint_text(ui, Pos2::new(left(at), top), laid, words);
                }
            }
            top += ideas_height + 8.0;
            let mut bottom = top;
            for (at, column) in columns.iter().enumerate() {
                let tall = match &column.picture {
                    Shown::Ready(_, image) => {
                        wide * image.height() as f32 / image.width().max(1) as f32
                    }
                    Shown::Said(_) => wide * 0.625,
                };
                let corner = Pos2::new(left(at), top);
                let frame = Rect::from_min_size(corner, Vec2::new(wide, tall.round()));
                bottom = bottom.max(frame.bottom());
                if picture_in(ui, frame, at, column) {
                    pressed = Some(Pressed::Picture(at));
                }
            }
            let origin = start - Vec2::splat(PAD);
            let size = Vec2::new(whole, bottom - origin.y + PAD);
            ui.allocate_rect(Rect::from_min_size(origin, size), Sense::hover());
        });
    pressed
}

/// One of the pictures, in `frame`; whether it was clicked.
fn picture_in(ui: &mut Ui, frame: Rect, at: usize, column: &Column) -> bool {
    if !ui.is_rect_visible(frame) {
        return false;
    }
    match &column.picture {
        Shown::Ready(key, image) => {
            attachments::paint_contain(ui, frame, key, image, Color32::WHITE);
        }
        Shown::Said(words) => {
            ui.painter().rect_filled(frame, 0.0, theme::overlay(0.032));
            say(ui, frame, words);
        }
    }
    let sense = match column.opens {
        true => Sense::click(),
        false => Sense::hover(),
    };
    let response = ui.interact(frame, Id::new(("side-picture", at)), sense);
    let edge = match column.opens && response.hovered() {
        true => theme::muted_foreground(),
        false => theme::border(),
    };
    ui.painter()
        .rect_stroke(frame, 0.0, Stroke::new(1.0, edge), StrokeKind::Outside);
    response.widget_info(|| match column.opens {
        true => {
            let name = format!("Open {}", column.name);
            WidgetInfo::labeled(WidgetType::Button, true, name)
        }
        false => WidgetInfo::labeled(WidgetType::Image, true, &column.name),
    });
    show_focus(ui, &response, frame, 0);
    column.opens && response.clicked()
}
