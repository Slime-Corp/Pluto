//! The pages of the one that is open: one, or two versions side by side. Each has a page of its own
//! in the client's browser, with its own files, for as long as it is drawn.

use eframe::egui::{
    Align, Layout, Pos2, Rect, ScrollArea, Stroke, StrokeKind, Ui, UiBuilder, Vec2,
};
use pluto_core::library_made::{Call, FileType, Given};
use serde_json::Value;

use super::comments::Shown;
use super::detail::Detail;
use crate::app::App;
use crate::theme::{self, Weight, font};
use crate::ui::attachments::{self, Fetch, MediaState};
use crate::ui::design::Width;
use crate::ui::design::fit::Fit;
use crate::ui::forge::Blank;
use crate::ui::preview::PageInput;
use crate::ui::scheduled_tasks::parts::line;
use crate::ui::settings_parts::{hairline, paint_text};
use crate::ui::widgets;

/// The line over each of two views, with its version.
const VIEW_BAR: f32 = 36.0;

/// What shows of the one that is open, as it is now or as a version had it.
#[derive(Default)]
pub(super) struct View {
    pub(super) version: Option<String>,
    address: Address,
    pub(super) tab: Option<u64>,
    /// What the tab loaded.
    loaded: Option<String>,
    /// How many documents the tab had shown when it was asked to load that.
    before: u64,
    fit: Fit,
}

/// Where the server gives its file.
#[derive(Default)]
enum Address {
    #[default]
    Wanted,
    /// Asked for, by the request of this number.
    Asked(u64),
    Given(Given),
    Failed(String),
}

impl View {
    pub(super) fn show(&mut self, version: Option<String>) {
        self.version = version;
        self.drop_address();
    }

    /// Asks for another address: another file is wanted.
    pub(super) fn drop_address(&mut self) {
        self.address = Address::Wanted;
    }

    /// What it shows was written since: a version never is.
    pub(super) fn renew(&mut self) {
        if self.version.is_none() {
            self.drop_address();
        }
    }

    /// Its page is closed. An address lasts an hour: it is asked for another when it shows again.
    pub(super) fn leave(&mut self) {
        self.tab = None;
        if matches!(self.address, Address::Given(_)) {
            self.drop_address();
        }
    }

    pub(super) fn try_again(&mut self) {
        if matches!(self.address, Address::Failed(_)) {
            self.drop_address();
        }
    }
}

impl App {
    /// Asks an address for each view that wants one.
    pub(super) fn ask_made_views(&mut self) {
        let wants = |open: &mut Detail| open.beside.wants_page();
        let Some(mut open) = self.library.made.open.take_if(wants) else {
            return;
        };
        let file = open.file_name().map(str::to_owned);
        for view in &mut open.views {
            if matches!(view.address, Address::Wanted) {
                view.address = Address::Asked(self.ask_made(Call::Open {
                    id: open.made.id.clone(),
                    version: view.version.clone(),
                    file: file.clone(),
                }));
            }
        }
        self.library.made.open = Some(open);
    }

    pub(super) fn made_opened(&mut self, number: u64, result: &Result<Value, String>) {
        let server = url::Url::parse(self.connect.server.trim()).ok();
        let Some(open) = &mut self.library.made.open else {
            return;
        };
        let asked = |view: &&mut View| matches!(view.address, Address::Asked(it) if it == number);
        let Some(view) = open.views.iter_mut().find(asked) else {
            return;
        };
        view.address = match result {
            Err(why) => Address::Failed(why.clone()),
            Ok(told) => match server.and_then(|server| Given::read(told, &server)) {
                Some(given) => Address::Given(given),
                None => Address::Failed(super::detail::UNREADABLE.into()),
            },
        };
    }

    pub(super) fn close_made_tabs(&mut self, tabs: Vec<u64>) {
        for tab in tabs {
            if let Some(engine) = &self.preview.engine {
                engine.close(tab);
            }
            self.preview.forget(tab);
        }
    }

    /// Every frame: the pages of the last one are closed when they were not drawn.
    pub(super) fn watch_made_pages(&mut self) {
        let Some(open) = &mut self.library.made.open else {
            return;
        };
        if !std::mem::take(&mut open.is_drawn) {
            self.close_made_pages();
        }
    }

    /// Closes the pages of the one that is open, which stays so.
    pub(super) fn close_made_pages(&mut self) {
        let Some(open) = &mut self.library.made.open else {
            return;
        };
        let tabs: Vec<u64> = open.tabs().collect();
        open.forget_tabs();
        self.close_made_tabs(tabs);
    }

    pub(super) fn made_views(&mut self, ui: &mut Ui, body: Rect) {
        let count = self.library.made.open.as_ref();
        let count = count.map_or(0, |open| open.views.len());
        if count < 2 {
            self.made_view(ui, body, 0);
            return;
        }
        let split = body.center().x.round();
        ui.painter()
            .vline(split, body.y_range(), Stroke::new(1.0, theme::border()));
        for index in 0..count {
            let half = match index {
                0 => Rect::from_min_max(body.min, Pos2::new(split - 1.0, body.bottom())),
                _ => Rect::from_min_max(Pos2::new(split + 1.0, body.top()), body.max),
            };
            let under = half.top() + VIEW_BAR;
            let bar = Rect::from_min_max(half.min, Pos2::new(half.right(), under));
            hairline(ui, half.left(), half.right(), under - 1.0);
            self.made_view_bar(ui, bar, index);
            let page = Rect::from_min_max(Pos2::new(half.left(), under), half.max);
            self.made_view(ui, page, index);
        }
    }

    /// Draws one view in `area`.
    fn made_view(&mut self, ui: &mut Ui, area: Rect, index: usize) {
        let Some(mut open) = self.library.made.open.take() else {
            return;
        };
        let file_type = open.shown_type().cloned();
        let width = open.width;
        let (about, is_wrong) = open.about(index);
        let pictured = open.shows_pictured(index).then(|| open.made.clone());
        let picking = open.panel.picks();
        let mut tries_again = false;
        let mut restarts = false;
        let mut shown = None;
        if let Some(view) = open.views.get_mut(index) {
            let file_type = match &view.address {
                Address::Given(given) => given.file_type.clone().or(file_type),
                _ => file_type,
            };
            match (&view.address, file_type) {
                (Address::Failed(why), _) => {
                    tries_again = offers_again(ui, area, index, "Could not open it", why);
                }
                (Address::Given(given), Some(FileType::Image)) => {
                    let given = given.url.to_string();
                    let above = foot(ui, area, index, &about, is_wrong);
                    image(ui, above, &given);
                }
                (Address::Given(given), Some(FileType::Page)) => {
                    let url = given.url.to_string();
                    let area = foot(ui, area, index, &about, is_wrong);
                    let failure = &self.preview_engine(ui.ctx()).failure;
                    let failure = failure.lock().ok().and_then(|failure| failure.clone());
                    match failure {
                        Some(why) => {
                            restarts = offers_again(ui, area, index, "Could not show it", &why);
                        }
                        None => shown = self.made_document(ui, area, view, &url, width, picking),
                    }
                }
                (Address::Given(_), Some(_)) => {
                    let picture = pictured.and_then(|made| self.picture_of_made(&made));
                    let mut about = about;
                    if picture.is_some() {
                        about.push("This is a picture of it. Save it to open it.".into());
                    }
                    let area = foot(ui, area, index, &about, is_wrong);
                    if let Some((key, picture)) = picture {
                        let white = eframe::egui::Color32::WHITE;
                        attachments::paint_contain(ui, area.shrink(16.0), &key, &picture, white);
                        self.library.made.open = Some(open);
                        return;
                    }
                    let blank = Blank {
                        icon: "file",
                        title: "This file opens in another program",
                        text: "Save it to open it there.",
                        buttons: &[],
                    };
                    let mut child = ui.new_child(UiBuilder::new().max_rect(area).id_salt(index));
                    blank.show(&mut child, area);
                }
                _ => say(ui, area, "Loading\u{2026}"),
            }
            if tries_again {
                view.drop_address();
            }
        }
        self.library.made.open = Some(open);
        if let Some(shown) = shown {
            self.comments_on_page(ui, &shown);
        }
        if restarts {
            self.restart_pages();
        }
        if tries_again {
            self.ask_made_views();
        }
    }

    /// The page at `url`, as wide as `width` says, and drawn smaller where there is less room. Its
    /// clicks are not its own while an element is being picked. `None` until it shows.
    fn made_document(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        view: &mut View,
        url: &str,
        width: Width,
        picking: bool,
    ) -> Option<Shown> {
        let ctx = ui.ctx().clone();
        let is_new = view.tab.is_none();
        let tab = *view.tab.get_or_insert_with(|| {
            self.preview.next_tab += 1;
            self.preview.next_tab
        });
        let engine = self.preview.engine.as_ref()?;
        let state = engine.tab(tab).unwrap_or_default();
        let navigates = !is_new && view.loaded.as_deref() != Some(url);
        if is_new {
            engine.open_render(tab, url.to_owned());
        } else if navigates {
            engine.navigate(tab, url.to_owned());
        }
        if is_new || navigates {
            view.before = state.documents;
        }
        view.loaded = Some(url.to_owned());
        let asked = width.css().unwrap_or(area.width()).floor().max(1.0);
        let held = ui.input(|input| input.pointer.any_down());
        let (laid, zoom) = view.fit.layout(
            state.documents,
            asked,
            area.width(),
            state.content_width,
            held,
        );
        let wide = (laid * zoom).round();
        let left = (area.center().x - wide / 2.0).round();
        let frame =
            Rect::from_min_size(Pos2::new(left, area.top()), Vec2::new(wide, area.height()));
        engine.resize(
            tab,
            laid.round().max(1.0) as u32,
            (frame.height() / zoom).floor().max(1.0) as u32,
            ctx.pixels_per_point() * zoom,
        );
        if width.css().is_some() {
            ui.painter().rect_filled(area, 0.0, theme::overlay(0.02));
            let stroke = Stroke::new(1.0, theme::border());
            ui.painter()
                .rect_stroke(frame.expand(1.0), 0.0, stroke, StrokeKind::Outside);
        }
        ui.painter().rect_filled(frame, 0.0, theme::background());
        if let Some(error) = &state.error {
            say(ui, frame, error);
            return None;
        }
        let place = UiBuilder::new().max_rect(frame).id_salt(("made", tab));
        let mut page = ui.new_child(place.layout(Layout::top_down(Align::Min)));
        page.set_clip_rect(frame.intersect(ui.clip_rect()));
        self.page_link_card(&mut page, frame, tab);
        let input = PageInput {
            zoom,
            pointer: !picking,
            ..PageInput::default()
        };
        // The browser asks for a frame of the client's as each of its own comes.
        if !self.page_view(&mut page, frame, tab, &state, input) {
            say(ui, frame, "Loading\u{2026}");
        }
        // Until the page comes, the tab shows the one before it.
        let is_there = state.documents > view.before;
        is_there.then_some(Shown {
            frame,
            tab,
            state,
            zoom,
        })
    }
}

fn image(ui: &Ui, area: Rect, url: &str) {
    match attachments::media_state(url) {
        Some(MediaState::Ready(image)) => {
            let place = area.shrink(16.0);
            attachments::paint_contain(ui, place, url, &image, eframe::egui::Color32::WHITE);
        }
        Some(MediaState::Loading) => say(ui, area, "Loading\u{2026}"),
        Some(_) => say(ui, area, "This image could not be read."),
        None => attachments::load_direct(url, url, Fetch::Clicked, ui.ctx()),
    }
}

/// What is said of a file, at the foot of its view; gives what room is left above. The first line is
/// marked when it says a fault. More lines than half the view holds are scrolled.
fn foot(ui: &mut Ui, area: Rect, index: usize, about: &[String], is_wrong: bool) -> Rect {
    if about.is_empty() {
        return area;
    }
    let wide = area.width() - 32.0;
    let words: Vec<_> = (about.iter().enumerate())
        .map(|(at, text)| {
            let color = match at {
                0 if is_wrong => theme::warning_foreground(),
                _ => theme::muted_foreground(),
            };
            let galley = widgets::galley(ui, text, font(13.0, Weight::Regular), color, 20.0, wide);
            (text, galley)
        })
        .collect();
    let height: f32 = words.iter().map(|(_, galley)| galley.size().y).sum();
    let height = height.min(area.height() / 2.0) + 24.0;
    let split = (area.bottom() - height).round();
    hairline(ui, area.left(), area.right(), split);
    let place = Rect::from_min_max(
        Pos2::new(area.left() + 16.0, split + 12.0),
        Pos2::new(area.right() - 16.0, area.bottom() - 12.0),
    );
    let place = UiBuilder::new().max_rect(place).id_salt(("about", index));
    let mut child = ui.new_child(place.layout(Layout::top_down(Align::Min)));
    ScrollArea::vertical().show(&mut child, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (text, galley) in words {
            let place = line(ui, galley.size().y);
            paint_text(ui, place.min, galley, text);
        }
    });
    Rect::from_min_max(area.min, Pos2::new(area.right(), split))
}

/// Says that a view shows nothing, and why. Whether to try again.
fn offers_again(ui: &mut Ui, area: Rect, index: usize, title: &str, why: &str) -> bool {
    let blank = Blank {
        icon: "triangle-alert",
        title,
        text: why,
        buttons: &[super::super::TRY_AGAIN],
    };
    let mut child = ui.new_child(UiBuilder::new().max_rect(area).id_salt(index));
    blank.show(&mut child, area).is_some()
}

/// Words in the middle of `area`.
pub(super) fn say(ui: &Ui, area: Rect, text: &str) {
    let regular = font(13.0, Weight::Regular);
    let width = widgets::text_width(ui, text, regular.clone()).min(area.width() - 16.0);
    let place = Rect::from_center_size(area.center(), Vec2::new(width + 1.0, 18.0));
    widgets::text_in(ui, place, text, regular, theme::muted_foreground());
}
