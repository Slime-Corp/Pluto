//! The sheet of a server that keeps the Library: the sentence that says what to draw, whose words
//! are chosen from menus, and the request that has the server make the design's folder and its
//! project, which the other servers leave to this client.

use eframe::egui::{Color32, Id, Key, Pos2, Rect, Sense, Ui, Vec2, WidgetInfo, WidgetType};
use pluto_core::library_kinds::Kind;
use pluto_core::library_kinds::sheet::{Offer, PREPARE, Piece, Place, Prepared, Word};
use serde_json::Value;

use crate::app::App;
use crate::model::ModelSelection;
use crate::theme::{self, Weight, font};
use crate::ui::composer::TurnSend;
use crate::ui::context_menu::Item;
use crate::ui::drafts::ComposerDraft;
use crate::ui::forge::{Chosen, Menu, give_back};
use crate::ui::settings_parts::show_focus;
use crate::ui::widgets;

const KEY: &str = "design-prepare:";
const LOST: &str = "The connection dropped before the server answered. Ask again: the same design \
                    goes on.";
/// Of a line of the sentence.
const LINE: f32 = 36.0;

/// What a menu of the sheet changes.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Choosing {
    Kind,
    Word(Word),
}

pub(super) struct Opened {
    of: Choosing,
    menu: Menu,
    button: Id,
}

/// A design that the server makes ready.
pub(super) struct Preparing {
    key: String,
    title: String,
    /// What the agent is told: the brief, after what is said of the thread that it is beside.
    brief: String,
    /// The brief as it was typed, and what was attached.
    held: ComposerDraft,
    model: Value,
    /// How the agent may act (`RuntimeModePicker`).
    runtime: String,
    /// An agent draws it: it has no page to show beside its thread.
    is_drawn: bool,
    attachments: Vec<Value>,
}

impl App {
    /// Opens the sheet of the kind `id`.
    pub(crate) fn open_sheet(&mut self, id: &str) {
        // First what comes back: the kind and the place are those chosen now.
        self.take_back_design();
        self.design_home.sheet.turn_to(id);
        self.look_again();
        self.design_home.source = None;
        self.open_design_home();
    }

    /// The kind that the sheet asks for, on a server that keeps the Library.
    pub(super) fn sheet_kind(&self) -> Option<Kind> {
        let state = self.library.state()?;
        self.design_home.sheet.kind(&state).cloned()
    }

    /// Before the page is drawn: the keys of a menu.
    pub(super) fn begin_sheet(&mut self, ui: &Ui) {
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
        offer: Offer,
    ) -> f32 {
        let look = font(24.0, Weight::SemiBold);
        // A word to choose stays whole, and what begins with a comma stays with what is before it.
        let mut parts: Vec<(String, Option<Word>)> = Vec::new();
        for piece in self.design_home.sheet.sentence(offer) {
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
                    Some(word) => self.sheet_word(ui, rect, &text, word, 24.0, offer),
                    None => {
                        widgets::text_in(ui, rect, &text, look.clone(), theme::foreground());
                    }
                }
            }
            y += LINE;
        }
        y
    }

    /// Who draws, with its settings, between `chip` and `create`. What does not fit is cut, the
    /// settings last.
    pub(super) fn sheet_drawing(&mut self, ui: &mut Ui, chip: Rect, create: Rect, offer: Offer) {
        let mut right = create.left() - 8.0;
        // The clip that attaches stands after the chip.
        let left = chip.right() + 48.0;
        let pieces = self.design_home.sheet.drawing(offer);
        for Piece { text, word } in pieces.into_iter().rev() {
            let Some(word) = word else { continue };
            let wide = widgets::text_width(ui, &text, font(13.0, Weight::Medium)) + 20.0;
            let wide = wide.min(right - left);
            if wide < 40.0 {
                break;
            }
            let at = Pos2::new(right - wide, create.top() + 1.0);
            let rect = Rect::from_min_size(at, Vec2::new(wide, 30.0));
            self.sheet_word(ui, rect, &text, word, 13.0, offer);
            right = rect.left() - 12.0;
        }
    }

    /// What to know before asking for a kind that is drawn: that nobody can, or that who draws has
    /// nothing left.
    pub(super) fn sheet_notices(&self, offer: Offer) -> Vec<(String, Color32)> {
        let sheet = &self.design_home.sheet;
        if let Some(why) = sheet.refusal(offer) {
            return vec![(why.to_owned(), theme::warning_foreground())];
        }
        let Some(limit) = sheet.limit(offer, chrono::Utc::now()) else {
            return Vec::new();
        };
        let back = crate::ui::drawn_image::return_line(limit.resets_at);
        let said = [Some(limit.text.clone()), back];
        let said: Vec<String> = said.into_iter().flatten().collect();
        vec![(said.join(" "), theme::warning_foreground())]
    }

    /// A word that a menu changes, its text `size` high.
    fn sheet_word(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        text: &str,
        word: Word,
        size: f32,
        offer: Offer,
    ) {
        let name = self.design_home.sheet.title(offer, &word);
        let id = Id::new(("sheet-word", &word));
        let response = ui.interact(rect, id, Sense::click());
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(WidgetType::ComboBox, true, &name);
            info.current_text_value = Some(text.to_owned());
            info
        });
        let color = match response.hovered() {
            true => theme::foreground(),
            false => theme::muted_foreground(),
        };
        let words = Rect::from_min_max(rect.min, rect.max - Vec2::new(18.0, 0.0));
        let weight = match size > 20.0 {
            true => Weight::SemiBold,
            false => Weight::Medium,
        };
        widgets::text_in(ui, words, text, font(size, weight), color);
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
    pub(super) fn sheet_menu(&mut self, ui: &mut Ui, offer: Offer) {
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
        let mut items: Vec<Item> = match &opened.of {
            Choosing::Kind => {
                let row = state.row.iter().enumerate();
                row.map(|(place, one)| {
                    let icon = crate::ui::library::kind_icon(&state, one);
                    item(place, &one.name, one.id == offer.kind.id).icon(icon)
                })
                .collect()
            }
            Choosing::Word(word) => {
                let choices = sheet.choices(offer, word, chrono::Utc::now());
                let mut items = Vec::new();
                let mut under = None;
                for (place, choice) in choices.into_iter().enumerate() {
                    if choice.group != under
                        && let Some(group) = &choice.group
                    {
                        items.push(Item {
                            note: Some(theme::muted_foreground()),
                            ..Item::new(format!("group-{place}"), group)
                        });
                    }
                    items.push(item(place, &choice.name, choice.chosen));
                    under = choice.group;
                }
                items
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
                    Choosing::Word(word) => sheet.choose(offer, &word, place),
                }
            }
        }
    }

    /// Asks the server for the design's folder and its project. The thread starts once it answers.
    pub(super) fn prepare_design(&mut self, selection: &ModelSelection, offer: Offer) {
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
        // An agent that draws does nothing else: the server holds it to that.
        let is_drawn = offer.kind.is_drawn;
        let runtime = match is_drawn {
            true => "approval-required".to_owned(),
            false => self.composer_runtime_mode(true),
        };
        let held = self.held_design();
        let voice = self
            .read_aloud_settings()
            .voice_of_a_design(self.voice_environment());
        let home = &mut self.design_home;
        let brief = home.brief.trim().to_owned();
        let place = match &home.source {
            Some(source) => Some(Place::Thread(source.thread_id.clone())),
            None if home.folder.trim().is_empty() => None,
            None => Some(Place::Folder(home.folder.trim().to_owned())),
        };
        let payload = home.sheet.prepare(offer, &brief, place.as_ref(), voice);
        // The request's own id stands for the design, and this for one try at it.
        let key = format!("{KEY}{}", uuid::Uuid::new_v4());
        home.error = None;
        home.menu = None;
        home.preparing = Some(Preparing {
            key: key.clone(),
            title: super::title_of(&brief),
            brief: match &home.source {
                Some(source) => format!("{}\n\n{brief}", source.introduction()),
                None => brief,
            },
            model: pluto_core::model_options::wire(selection),
            runtime,
            is_drawn,
            held,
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
            Err(why) => self.give_design_back(preparing.held, why.to_owned()),
        }
        true
    }

    /// Nothing will answer any more: what was asked is there to be asked again.
    pub(crate) fn design_lost(&mut self) {
        if let Some(preparing) = self.design_home.preparing.take() {
            self.give_design_back(preparing.held, LOST.to_owned());
        }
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
            thread_id,
            before: Vec::new(),
            message: input,
            launch: true,
            uploads: crate::ui::attachments::upload_payload(&preparing.held.images),
            redirect: None,
        };
        send.set_attachments(Value::Array(preparing.attachments));
        let pages = (!preparing.is_drawn).then_some(prepared.folder.as_str());
        self.launch_design(send, preparing.held, pages);
    }
}
