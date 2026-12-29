//! The row of kinds, each with its menu, what was taken off it, and the dialog of a kind of the
//! owner's own.

use eframe::egui::{
    CornerRadius, Id, Key, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, WidgetType,
};
use pluto_core::library_kinds::draft::{Draft, LONGEST_NAME, LONGEST_RULE};
use pluto_core::library_kinds::{Call, Kind, State, Way};

use crate::app::App;
use crate::theme::{self, Weight, font};
use crate::ui::context_menu::Item;
use crate::ui::forge::{Chosen, Menu, give_back};
use crate::ui::scheduled_tasks::parts::{
    CONTROL, Dialog, Field, GAP, Said, label, labeled, line, select,
};
use crate::ui::settings_parts::{icon_button, show_focus};
use crate::ui::widgets;

const TILE: Vec2 = Vec2::new(204.0, 44.0);
const APART: f32 = 8.0;
const MORE: f32 = 28.0;
const SHAPE: &str = "library-shape";
const NAME: &str = "library-name";
const RULE: &str = "library-rule";

/// A menu over the page, and the button that opened it.
pub(super) struct Opened {
    /// Of the kind of this id, or what can be added.
    of: Option<String>,
    pub(super) menu: Menu,
    button: Id,
}

pub(super) struct Form {
    draft: Draft,
    /// Why it was not taken: the server's own words, or what the form saw first.
    problem: Option<String>,
    /// The number of its request on its way.
    sending: Option<u64>,
}

impl Form {
    pub(super) fn new(draft: Draft) -> Self {
        Self {
            draft,
            problem: None,
            sending: None,
        }
    }

    pub(super) fn waits_for(&self, number: u64) -> bool {
        self.sending == Some(number)
    }

    /// The server did not take it: it is there to be sent again.
    pub(super) fn refused(&mut self, error: &str) {
        self.sending = None;
        self.problem = Some(error.to_owned());
    }
}

/// What stands for `kind`: its sheet, or a picture.
pub(crate) fn kind_icon(state: &State, kind: &Kind) -> &'static str {
    match kind.is_drawn {
        true => "image",
        false => shape_icon(&state.shape_of(kind).id),
    }
}

/// What stands for a sheet of the shape `id`.
fn shape_icon(id: &str) -> &'static str {
    match id {
        "phone" => "smartphone",
        "slide" => "layers",
        "page" => "file-text",
        "square" => "square",
        _ => "monitor",
    }
}

impl App {
    pub(super) fn library_kinds(&mut self, ui: &mut Ui, state: &State) {
        let heading = line(ui, 28.0);
        let medium = font(14.0, Weight::Medium);
        let title = "Make something new";
        widgets::text_in(ui, heading, title, medium, theme::foreground());
        let listens = self.library_listens();
        let (start, width) = (ui.cursor().min, ui.available_width());
        let across = (((width + APART) / (TILE.x + APART)).floor() as usize).max(1);
        let size = Vec2::new(
            (width - APART * (across - 1) as f32) / across as f32,
            TILE.y,
        );
        let place = |index: usize| {
            let (column, row) = ((index % across) as f32, (index / across) as f32);
            let corner = start + Vec2::new(column * (size.x + APART), row * (size.y + APART));
            Rect::from_min_size(corner, size)
        };
        let mut opened = None;
        for (index, kind) in state.row.iter().enumerate() {
            let rect = place(index);
            let id = Id::new(("library-kind", &kind.id));
            let leaving = |call: &Call| matches!(call, Call::TakeOff { id } if *id == kind.id);
            let leaving = self.library.is_asking(leaving);
            let icon = kind_icon(state, kind);
            if tile(ui, rect, id, icon, &kind.name, !leaving) {
                self.open_sheet(&kind.id);
            }
            let corner = Pos2::new(rect.right() - MORE - 8.0, rect.center().y - MORE / 2.0);
            let more = Rect::from_min_size(corner, Vec2::splat(MORE));
            let name = format!("Change {}", kind.name);
            let button = icon_button(ui, more, id.with("more"), "ellipsis", &name, !leaving);
            if button.clicked() {
                opened = Some((Some(kind.id.clone()), more, button.id));
            }
        }
        let last = place(state.row.len());
        let id = Id::new("library-add");
        if tile(ui, last, id, "plus", "Add a kind", listens) {
            if state.off.is_empty() {
                self.open_library_form(Draft::new(state));
            } else {
                opened = Some((None, last, id));
            }
        }
        line(ui, last.bottom() - start.y);
        if let Some((of, anchor, button)) = opened {
            let same = |open: &Opened| open.of == of;
            self.library.menu = match self.library.menu.take().filter(same) {
                Some(_) => None,
                None => Some(Opened {
                    menu: match of {
                        Some(_) => Menu::under(anchor.right_bottom() + Vec2::new(0.0, 4.0)),
                        None => Menu::onwards_from(anchor.left_bottom() + Vec2::new(0.0, 4.0)),
                    },
                    of,
                    button,
                }),
            };
        }
    }

    pub(super) fn library_menu(&mut self, ui: &mut Ui, state: &State) {
        let Some(mut opened) = self.library.menu.take() else {
            return;
        };
        let listens = self.library_listens();
        let can = |item: Item, can: bool| Item {
            disabled: !listens || !can,
            ..item
        };
        let mut items = Vec::new();
        match &opened.of {
            Some(id) => {
                let step = |way| state.step(id, way).is_some();
                let edit = Item::new("change", "Change\u{2026}").icon("pencil");
                items.push(can(edit, true));
                let left = Item::new("left", "Move left").icon("arrow-left");
                items.push(can(left, step(Way::Left)));
                let right = Item::new("right", "Move right").icon("arrow-right");
                items.push(can(right, step(Way::Right)));
                items.push(can(Item::new("off", "Take off").icon("x"), true));
            }
            None => {
                // Its id is free text of the server's: the place in the list stands for it.
                for (place, kind) in state.off.iter().enumerate() {
                    let icon = kind_icon(state, kind);
                    let back = Item::new(place.to_string(), &kind.name).icon(icon);
                    items.push(can(back, true));
                }
                let own = Item::new("own", "One of your own\u{2026}");
                items.push(can(own.icon("plus").separated(), true));
            }
        }
        let chosen = match opened.menu.show(ui, &mut items) {
            Chosen::Nothing => {
                self.library.menu = Some(opened);
                return;
            }
            Chosen::Closed => {
                // egui takes the keyboard from the button at the same key.
                if ui.input(|input| input.key_pressed(Key::Escape)) {
                    give_back(ui, opened.button);
                }
                return;
            }
            Chosen::Item(chosen) => chosen,
        };
        let call = match (opened.of, chosen.as_str()) {
            (Some(id), "change") => {
                if let Some(kind) = state.kind(&id) {
                    self.open_library_form(Draft::change(kind));
                }
                None
            }
            (Some(id), "left") => state.step(&id, Way::Left),
            (Some(id), "right") => state.step(&id, Way::Right),
            (Some(id), _) => Some(Call::TakeOff { id }),
            (None, "own") => {
                self.open_library_form(Draft::new(state));
                None
            }
            (None, place) => {
                let place = place.parse().ok();
                let kind = place.and_then(|place: usize| state.off.get(place));
                kind.map(|kind| Call::PutBack {
                    id: kind.id.clone(),
                    before: None,
                })
            }
        };
        if let Some(call) = call {
            self.ask_library(call);
        }
    }

    pub(super) fn library_form(&mut self, ui: &mut Ui) {
        let Some(mut form) = self.library.form.take() else {
            return;
        };
        let state = self.library.state().unwrap_or_default();
        let mut open = self.open_menu.take();
        let listens = self.library_listens();
        let busy = form.sending.is_some();
        let words = match (busy, form.draft.is_new()) {
            (true, _) => "Sending\u{2026}",
            (false, true) => "Add",
            (false, false) => "Save",
        };
        let cut = "Not connected: this can be sent once the connection is back.";
        let problem = form.problem.clone();
        let dialog = Dialog {
            id: "library-form",
            page: "kind",
            title: match form.draft.is_new() {
                true => "A kind of your own",
                false => "Change this kind",
            },
            about: "What was made with it already stays as it is.",
            width: 520.0,
            closes: !busy,
            covered: open.is_some(),
            notice: (!busy && !listens).then_some(cut),
            problem: problem.as_deref(),
            buttons: [("Cancel", !busy), (words, listens && !busy)],
        };
        let screen = ui.ctx().content_rect();
        let said = dialog.show(ui, screen, |ui| {
            if busy {
                // What was typed now would go with the form once it is taken.
                ui.disable();
            }
            Some(fields(ui, &mut form.draft, &mut open, &state))
        });
        self.open_menu = open;
        match said {
            Some(Said::Close | Said::Button(0)) => return,
            Some(Said::Button(_)) => match form.draft.call() {
                // Nothing was changed.
                Ok(None) => return,
                Ok(Some(call)) => {
                    form.sending = Some(self.ask_library(call));
                    form.problem = None;
                }
                Err(problem) => form.problem = Some(problem),
            },
            None => {}
        }
        self.library.form = Some(form);
    }
}

/// The fields, from the top down. Returns the first, where the keyboard begins.
fn fields(ui: &mut Ui, draft: &mut Draft, open: &mut Option<String>, state: &State) -> Id {
    let name = Field {
        id: Id::new(NAME),
        name: "Name",
        example: "Menu",
        secret: false,
    };
    let limit = format!("{LONGEST_NAME} characters at most");
    labeled(ui, name.name, &limit, &name, &mut draft.name);
    ui.add_space(GAP);
    label(ui, "Drawn on", "");
    let place = line(ui, CONTROL);
    let shapes = state.shapes.iter();
    let choices: Vec<_> = shapes
        .map(|shape| (shape.name.as_str(), shape.id == draft.shape))
        .collect();
    let now = choices.iter().find(|(_, chosen)| *chosen);
    let now = now
        .map_or(draft.shape.as_str(), |(name, _)| name)
        .to_owned();
    if let Some(chosen) = select(ui, place, open, SHAPE, "Drawn on", &now, &choices) {
        draft.shape = state.shapes[chosen].id.clone();
    }
    ui.add_space(GAP);
    let rule = Field {
        id: Id::new(RULE),
        name: "What to keep in mind each time",
        example: "Prices on the right, in euros",
        secret: false,
    };
    let limit = format!("optional, {LONGEST_RULE} characters at most");
    labeled(ui, rule.name, &limit, &rule, &mut draft.rule);
    name.id
}

/// A kind of the row, or what adds one. Returns whether it was clicked.
fn tile(ui: &Ui, rect: Rect, id: Id, icon: &str, name: &str, enabled: bool) -> bool {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let response = ui.interact(rect, id, sense);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, name));
    let hovered = enabled && response.hovered();
    let fill = match hovered {
        true => theme::accent(),
        false => theme::card(),
    };
    let stroke = Stroke::new(1.0, theme::border());
    let radius = CornerRadius::same(theme::RADIUS);
    ui.painter()
        .rect(rect, radius, fill, stroke, StrokeKind::Inside);
    let faded = if enabled { 1.0 } else { 0.5 };
    let middle = Pos2::new(rect.left() + 22.0, rect.center().y);
    let place = Rect::from_center_size(middle, Vec2::splat(16.0));
    let muted = theme::alpha(theme::muted_foreground(), faded);
    theme::paint_icon(ui, icon, place, 16.0, muted);
    let words = Rect::from_min_max(
        Pos2::new(rect.left() + 40.0, rect.top()),
        Pos2::new(rect.right() - MORE - 12.0, rect.bottom()),
    );
    let color = theme::alpha(theme::foreground(), faded);
    widgets::text_in(ui, words, name, font(14.0, Weight::Medium), color);
    show_focus(ui, &response, rect, theme::RADIUS);
    response.clicked()
}
