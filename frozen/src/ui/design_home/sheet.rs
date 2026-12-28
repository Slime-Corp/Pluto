//! The sheet of a server that keeps the Library: the sentence that says what to draw, whose words
//! are chosen from menus, and the request that has the server make the design's folder and its
//! project, which the other servers leave to this client.

use eframe::egui::{Id, Key, Pos2, Rect, Sense, Ui, Vec2, WidgetInfo, WidgetType};
use pluto_core::library_kinds::Kind;
use pluto_core::library_kinds::sheet::{Look, PREPARE, Place, Prepared, Word};
use serde_json::{Value, json};

use super::DesignHome;
use crate::app::{App, Page};
use crate::model::ModelSelection;
use crate::theme::{self, Weight, font};
use crate::ui::attachments::{ComposerFile, ComposerImage};
use crate::ui::composer::TurnSend;
use crate::ui::context_menu::Item;
use crate::ui::forge::{Chosen, Menu, give_back};
use crate::ui::settings_parts::show_focus;
use crate::ui::widgets;

const KEY: &str = "design-prepare:";
const LOST: &str = "The connection dropped before the server answered. Ask again: the same design \
                    goes on.";
/// Of a line of the sentence.
const LINE: f32 = 36.0;

/// What a menu of the sheet changes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Choosing {
    Kind,
    Word(Word),
}

pub(super) struct Opened {
    of: Choosing,
    menu: Menu,
    button: Id,
}

/// A design that the server makes ready. What was attached is held here meanwhile, and given back
/// when it is refused.
pub(super) struct Preparing {
    key: String,
    title: String,
    brief: String,
    model: Value,
    /// How the agent may act (`RuntimeModePicker`).
    runtime: String,
    images: Vec<ComposerImage>,
    files: Vec<ComposerFile>,
    attachments: Vec<Value>,
}

impl App {
    /// Opens the sheet of the kind `id`.
    pub(crate) fn open_sheet(&mut self, id: &str) {
        self.design_home.sheet.turn_to(id);
        self.design_home.source = None;
        self.open_design_home();
    }

    /// The kind that the sheet asks for, on a server that keeps the Library.
    pub(super) fn sheet_kind(&self) -> Option<Kind> {
        let state = self.library.state()?;
        self.design_home.sheet.kind(&state).cloned()
    }

    /// Before the page is drawn: takes back what a refused design held, and the keys of a menu.
    pub(super) fn begin_sheet(&mut self, ui: &Ui) {
        if let Some((images, files)) = self.design_home.given_back.take() {
            self.composer_images.splice(0..0, images);
            self.composer_files.splice(0..0, files);
        }
        if let Some(opened) = &mut self.design_home.menu {
            opened.menu.keys(ui);
        }
    }

    /// The sentence, in the middle of `area` from `top` on. Returns where it ends.
    pub(super) fn sheet_sentence(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        top: f32,
        kind: &Kind,
        looks: &[Look],
    ) -> f32 {
        let look = font(24.0, Weight::SemiBold);
        // A word to choose stays whole, and what begins with a comma stays with what is before it.
        let mut parts: Vec<(String, Option<Word>)> = Vec::new();
        for piece in self.design_home.sheet.sentence(kind, looks) {
            match piece.word {
                Some(_) => parts.push((piece.text, piece.word)),
                None => {
                    let words = piece.text.split_inclusive(' ');
                    parts.extend(words.map(|word| (word.to_owned(), None)));
                }
            }
        }
        let room = (area.width() - 48.0).max(120.0);
        let mut lines: Vec<Vec<(String, Option<Word>, f32)>> = vec![Vec::new()];
        let mut filled = 0.0;
        for (text, word) in parts {
            let arrow = if word.is_some() { 18.0 } else { 0.0 };
            let own = widgets::text_width(ui, &text, look.clone()) + arrow;
            if filled > 0.0 && filled + own > room && !text.starts_with(',') {
                lines.push(Vec::new());
                filled = 0.0;
            }
            filled += own;
            if let Some(line) = lines.last_mut() {
                line.push((text, word, own.min(room)));
            }
        }
        let mut y = top;
        for line in lines {
            let whole: f32 = line.iter().map(|(.., own)| own).sum();
            let mut x = (area.center().x - whole / 2.0).round();
            for (text, word, own) in line {
                let rect = Rect::from_min_size(Pos2::new(x, y), Vec2::new(own + 1.0, LINE));
                x += own;
                match word {
                    Some(word) => self.sheet_word(ui, rect, &text, word),
                    None => {
                        widgets::text_in(ui, rect, &text, look.clone(), theme::foreground());
                    }
                }
            }
            y += LINE;
        }
        y
    }

    /// A word of the sentence that a menu changes.
    fn sheet_word(&mut self, ui: &mut Ui, rect: Rect, text: &str, word: Word) {
        let (id, name) = match word {
            Word::Size => ("sheet-size", "What it is for"),
            Word::Look => ("sheet-look", "Its look"),
        };
        let id = Id::new(id);
        let response = ui.interact(rect, id, Sense::click());
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(WidgetType::ComboBox, true, name);
            info.current_text_value = Some(text.to_owned());
            info
        });
        let color = match response.hovered() {
            true => theme::foreground(),
            false => theme::muted_foreground(),
        };
        let words = Rect::from_min_max(rect.min, rect.max - Vec2::new(18.0, 0.0));
        widgets::text_in(ui, words, text, font(24.0, Weight::SemiBold), color);
        let arrow = Pos2::new(rect.right() - 10.0, rect.center().y + 1.0);
        let arrow = Rect::from_center_size(arrow, Vec2::splat(14.0));
        theme::paint_icon(ui, "chevron-down", arrow, 14.0, color);
        show_focus(ui, &response, rect, 6);
        if response.clicked() {
            self.toggle_sheet_menu(Choosing::Word(word), rect, id);
        }
    }

    pub(super) fn toggle_sheet_menu(&mut self, of: Choosing, under: Rect, button: Id) {
        self.open_menu = None;
        let open = self.design_home.menu.take();
        if open.is_none_or(|open| open.of != of) {
            let at = under.left_bottom() + Vec2::new(0.0, 4.0);
            let menu = Menu::onwards_from(at);
            self.design_home.menu = Some(Opened { of, menu, button });
        }
    }

    /// The menu that is open, over the page.
    pub(super) fn sheet_menu(&mut self, ui: &mut Ui, kind: &Kind, looks: &[Look]) {
        let Some(mut opened) = self.design_home.menu.take() else {
            return;
        };
        let Some(state) = self.library.state() else {
            return;
        };
        let sheet = &self.design_home.sheet;
        let item = |place: usize, name: &str, chosen| Item {
            selected: chosen,
            ..Item::new(place.to_string(), name)
        };
        let mut items: Vec<Item> = match opened.of {
            Choosing::Kind => {
                let row = state.row.iter().enumerate();
                row.map(|(place, one)| {
                    let icon = crate::ui::library::shape_icon(&state.shape_of(one).id);
                    item(place, &one.name, one.id == kind.id).icon(icon)
                })
                .collect()
            }
            Choosing::Word(word) => {
                let choices = sheet.choices(kind, looks, word).into_iter().enumerate();
                choices
                    .map(|(place, choice)| item(place, &choice.name, choice.chosen))
                    .collect()
            }
        };
        match opened.menu.show(ui, &mut items) {
            Chosen::Nothing => self.design_home.menu = Some(opened),
            Chosen::Closed => {
                // egui takes the keyboard from the button at the same key.
                if ui.input(|input| input.key_pressed(Key::Escape)) {
                    give_back(ui, opened.button);
                }
            }
            Chosen::Item(place) => {
                let place: usize = place.parse().unwrap_or_default();
                let sheet = &mut self.design_home.sheet;
                match opened.of {
                    Choosing::Kind => {
                        if let Some(kind) = state.row.get(place) {
                            sheet.turn_to(&kind.id);
                        }
                    }
                    Choosing::Word(word) => sheet.choose(kind, looks, word, place),
                }
            }
        }
    }

    /// Asks the server for the design's folder and its project. The thread starts once it answers.
    pub(super) fn prepare_design(&mut self, selection: &ModelSelection, kind: &Kind) {
        if !self.library_listens() || !self.may_start_turn(&selection.instance_id) {
            return;
        }
        let attachments = match self.file_attachments() {
            Ok(files) => files,
            Err(reason) => {
                self.design_home.error = Some(reason);
                return;
            }
        };
        let looks = self.library_looks();
        let runtime = self.composer_runtime_mode(true);
        let home = &mut self.design_home;
        let brief = home.brief.trim().to_owned();
        let place = match &home.source {
            Some(source) => Some(Place::Thread(source.thread_id.clone())),
            None if home.folder.trim().is_empty() => None,
            None => Some(Place::Folder(home.folder.trim().to_owned())),
        };
        let payload = home.sheet.prepare(kind, &looks, &brief, place.as_ref());
        // The request's own id stands for the design, and this for one try at it.
        let key = format!("{KEY}{}", uuid::Uuid::new_v4());
        let mut model = json!({"instanceId": selection.instance_id, "model": selection.model});
        if let Some(options) = &selection.options {
            model["options"] = options.clone();
        }
        home.error = None;
        home.menu = None;
        home.preparing = Some(Preparing {
            key: key.clone(),
            title: super::title_of(&brief),
            brief: match &home.source {
                Some(source) => format!("{}\n\n{brief}", source.introduction()),
                None => brief,
            },
            model,
            runtime,
            images: std::mem::take(&mut self.composer_images),
            files: std::mem::take(&mut self.composer_files),
            attachments,
        });
        self.send_request(key, PREPARE, payload);
    }

    /// The server's answer; true when `key` was its request.
    pub(super) fn design_prepared(&mut self, key: &str, result: &Result<Value, String>) -> bool {
        if !key.starts_with(KEY) {
            return false;
        }
        let ours = |preparing: &mut Preparing| preparing.key == key;
        let Some(preparing) = self.design_home.preparing.take_if(ours) else {
            return true;
        };
        let unreadable = "The server's answer is in a form that Pluto cannot read.";
        let read = |value| Prepared::read(value).ok_or(unreadable);
        match result.as_ref().map_err(String::as_str).and_then(read) {
            Ok(prepared) => self.start_prepared(preparing, &prepared),
            Err(why) => self.give_design_back(preparing, why),
        }
        true
    }

    /// Nothing will answer any more: what was asked is there to be asked again.
    pub(crate) fn design_lost(&mut self) {
        if let Some(preparing) = self.design_home.preparing.take() {
            self.give_design_back(preparing, LOST);
        }
    }

    fn give_design_back(&mut self, preparing: Preparing, why: &str) {
        // The composer may be another thread's by now: the page takes them as it shows.
        self.design_home.given_back = Some((preparing.images, preparing.files));
        self.design_home.error = Some(why.to_owned());
    }

    fn start_prepared(&mut self, preparing: Preparing, prepared: &Prepared) {
        let thread_id = uuid::Uuid::new_v4().to_string();
        let mut input = crate::ui::composer::launch_input(
            &thread_id,
            &prepared.project,
            &preparing.title,
            &preparing.brief,
            &preparing.model,
            &preparing.runtime,
            "default",
        );
        prepared.lead(&mut input);
        let mut send = TurnSend {
            thread_id: thread_id.clone(),
            before: Vec::new(),
            message: input,
            launch: true,
            uploads: crate::ui::attachments::upload_payload(&preparing.images),
            redirect: None,
        };
        send.set_attachments(Value::Array(preparing.attachments));
        self.start_turn(send);
        self.mark_design_project(&prepared.folder);
        let mut sheet = std::mem::take(&mut self.design_home.sheet);
        sheet.started();
        self.design_home = DesignHome {
            sheet,
            ..DesignHome::default()
        };
        // Who left the page while the server worked stays where they went.
        if self.page == Some(Page::Design) {
            self.select_thread(Some(thread_id));
        }
    }
}
