//! The panel beside the page: the comment being written, those that are kept, and the button that
//! sends them.

use chrono::Utc;
use eframe::egui::{
    Align, Color32, CornerRadius, Id, Layout, Pos2, Rect, ScrollArea, Sense, Stroke, Ui, UiBuilder,
    Vec2, WidgetInfo, WidgetType,
};
use pluto_core::library_made::comments::{Comment, LONGEST, Places, State};
use serde_json::json;

use super::super::detail::Detail;
use super::{Draft, On, Panel, Wish};
use crate::app::App;
use crate::theme::{self, Weight, font};
use crate::ui::attachments;
use crate::ui::forge::{Field, ago};
use crate::ui::scheduled_tasks::parts::line;
use crate::ui::settings_parts::{
    self, Button, Look, Said, clamped, hairline, icon_button, paint_text, show_focus, wrapped,
};

/// How wide the panel is, and how much of a narrow window it takes at most.
const WIDE: f32 = 320.0;
const MOST: f32 = 0.6;
const PAD: f32 = 12.0;
const BUTTON: f32 = 24.0;
const THUMB: f32 = 44.0;
const FIELD: &str = "library-made-comment";

impl App {
    /// The panel's part of `body`, once it is open; the page has the rest.
    pub(in crate::ui::library::made) fn made_with_comments(
        &mut self,
        ui: &mut Ui,
        body: Rect,
    ) -> Rect {
        let Some(open) = &self.library.made.open else {
            return body;
        };
        if !open.panel.is_open || !self.has_comments(open) {
            return body;
        }
        let split = body.right() - WIDE.min(body.width() * MOST).round();
        let place = Rect::from_min_max(Pos2::new(split, body.top()), body.max);
        let edge = Stroke::new(1.0, theme::border());
        ui.painter().vline(split, body.y_range(), edge);
        let mut wishes = Vec::new();
        self.comments_panel(ui, place.with_min_x(split + 1.0), &mut wishes);
        for wish in wishes {
            self.do_comments(wish);
        }
        body.with_max_x(split)
    }

    fn comments_panel(&mut self, ui: &mut Ui, place: Rect, wishes: &mut Vec<Wish>) {
        let listens = self.connected();
        let made = &mut self.library.made;
        let Some(open) = &mut made.open else {
            return;
        };
        let remarks = made.remarks.entry(open.made.id.clone()).or_default();
        let inner = place.shrink(PAD);
        let foot = Rect::from_min_max(Pos2::new(inner.left(), inner.bottom() - BUTTON), inner.max);
        let words = match open.panel.picking {
            true => "Stop commenting",
            false => "Comment on the page",
        };
        let pick = Button::new(words, Look::Outline).icon("message-square-plus");
        let writes = remarks.draft.as_ref().is_some_and(|draft| {
            matches!(draft.on, On::Old(_)) || draft.asked.is_some() || draft.wanted
        });
        let pick = pick.enabled(!writes);
        let id = Id::new("library-made-comments-pick");
        if pick.show(ui, inner.min, id).clicked() && !writes {
            wishes.push(Wish::Pick);
        }
        let mut under = foot.bottom();
        if let Some(label) = remarks.send_label() {
            let is_leaving = remarks.leaving.is_some();
            let label = match is_leaving {
                true => "Sending\u{2026}".into(),
                false => label,
            };
            let can = listens && !is_leaving && open.made.thread.is_some();
            let send = Button::new(&label, Look::Primary)
                .icon("send-arrow")
                .enabled(can);
            let id = Id::new("library-made-comments-send");
            if send.show(ui, foot.min, id).clicked() && can {
                wishes.push(Wish::Send);
            }
            under = foot.top() - PAD;
            if open.made.thread.is_none() {
                let said = "It has no conversation to send them to.";
                let at = Pos2::new(foot.left(), under - 32.0);
                wrapped(ui, at, said, 12.0, theme::muted_foreground(), foot.width());
                under = at.y - PAD;
            }
            hairline(ui, place.left(), place.right(), under);
        }
        let top = inner.top() + BUTTON + PAD;
        let area = Rect::from_min_max(
            Pos2::new(inner.left(), top),
            Pos2::new(inner.right(), under),
        );
        let builder = UiBuilder::new().max_rect(area).id_salt("made-comments");
        let mut child = ui.new_child(builder.layout(Layout::top_down(Align::Min)));
        child.set_clip_rect(area.expand2(Vec2::new(4.0, 0.0)).intersect(ui.clip_rect()));
        ScrollArea::vertical().show(&mut child, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            self.comments_list(ui, wishes);
        });
        self.comment_removal(ui, wishes);
    }

    fn comments_list(&mut self, ui: &mut Ui, wishes: &mut Vec<Wish>) {
        let width = ui.available_width();
        let listens = self.connected();
        let made = &mut self.library.made;
        let Some(open) = &mut made.open else {
            return;
        };
        let Some(remarks) = made.remarks.get_mut(&open.made.id) else {
            return;
        };
        let told = |ui: &mut Ui, text: &str, color| {
            let at = ui.cursor().min;
            let height = wrapped(ui, at, text, 13.0, color, width);
            line(ui, height + 12.0);
        };
        let problem = remarks.kept.as_ref().and_then(|kept| kept.problem.clone());
        for said in remarks.failure.iter().chain(&problem) {
            told(ui, said, theme::warning_foreground());
        }
        if let Some(draft) = &mut remarks.draft {
            if std::mem::take(&mut open.panel.takes_keys) {
                ui.memory_mut(|memory| memory.request_focus(Id::new(FIELD)));
            }
            draft.show(ui, width, listens, wishes);
        }
        if remarks.listed().is_empty() {
            if remarks.draft.is_none() {
                let said = match (&remarks.kept, open.panel.picking) {
                    (None, _) if remarks.failure.is_some() => return,
                    (None, _) => "Loading\u{2026}",
                    (_, true) => "Click an element, or drag over a part of the page.",
                    (_, false) => "Nothing was said of it yet.",
                };
                told(ui, said, theme::muted_foreground());
            }
            return;
        }
        let server = &self.connect.server;
        let mut heights = std::mem::take(&mut open.panel.heights);
        let row = Row {
            width,
            listens,
            open,
            leaving: remarks.leaving.is_some(),
        };
        let mut to_load = Vec::new();
        // A screen more on each side: the keyboard goes from a row to the next, which must be there.
        let clip = ui.clip_rect();
        let near = clip.expand2(Vec2::new(0.0, clip.height()));
        for (at, comment) in remarks.listed().iter().enumerate() {
            let top = ui.cursor().top();
            if let Some(height) = heights.get(&comment.id)
                && (top > near.bottom() || top + height < near.top())
            {
                line(ui, *height);
                continue;
            }
            let key = format!("comment:{server}:{}", comment.id);
            let place = row.show(ui, at + 1, comment, &key, wishes);
            let height = ui.cursor().top() - top;
            match heights.get_mut(&comment.id) {
                Some(known) => *known = height,
                None => drop(heights.insert(comment.id.clone(), height)),
            }
            if let Some(picture) = &comment.picture
                && ui.is_rect_visible(place)
                && attachments::media_state(&key).is_none()
            {
                to_load.push((key, json!({"relativeUrl": picture})));
            }
        }
        open.panel.heights = heights;
        for (key, picture) in to_load {
            attachments::mark_loading(&key);
            self.attachment_url(&key, Ok(picture), ui.ctx());
        }
    }

    fn comment_removal(&mut self, ui: &mut Ui, wishes: &mut Vec<Wish>) {
        let Some(open) = &mut self.library.made.open else {
            return;
        };
        let Some(id) = &open.panel.to_remove else {
            return;
        };
        let (title, about) = ("Remove this comment?", "What you wrote is not kept.");
        let screen = ui.ctx().content_rect();
        match settings_parts::confirm(ui, screen, title, about, "Remove") {
            Some(Said::Go) => wishes.push(Wish::Remove(id.clone())),
            Some(Said::Close) => {}
            None => return,
        }
        open.panel.to_remove = None;
    }
}

impl Panel {
    /// What is said of where a comment is; nothing where it is found.
    fn whereabouts(&self, comment: &Comment, file: Option<&str>, is_now: bool) -> Option<String> {
        if file != Some(comment.file.as_str()) {
            return Some(comment.file.clone());
        }
        let places = self.places.as_ref()?;
        let said = match (places.is_lost(comment), is_now) {
            (true, true) => "Its element is gone",
            (true, false) => "Not in this version",
            _ if places.is_hidden(comment) => "Hidden at this width",
            _ if places.is_changed(comment) => "Its text has changed",
            _ => return None,
        };
        Some(said.into())
    }
}

impl Draft {
    /// Draws the field and its buttons.
    fn show(&mut self, ui: &mut Ui, width: f32, listens: bool, wishes: &mut Vec<Wish>) {
        let title = match &self.on {
            On::New(new) if new.spot.region.is_some() => {
                format!("On a part of {}", new.spot.element.label())
            }
            On::New(new) => format!("On {}", new.spot.element.label()),
            On::Old(_) => "Change the comment".into(),
        };
        let place = line(ui, 24.0);
        let medium = font(13.0, Weight::Medium);
        let laid = clamped(ui, &title, medium, theme::foreground(), 20.0, width, 1);
        paint_text(ui, place.min, laid, &title);
        let field = Field {
            id: Id::new(FIELD),
            name: "Comment",
            hint: "What should change?",
            rows: 3,
            most: LONGEST,
        };
        let typed = field.show(ui, width, &mut self.text);
        let is_going = self.wanted || self.asked.is_some();
        let can = listens && !is_going && !typed.too_long && !self.text.trim().is_empty();
        if let Some(why) = &self.failure {
            let at = ui.cursor().min + Vec2::new(0.0, 6.0);
            let height = wrapped(ui, at, why, 12.0, theme::error_foreground(), width);
            line(ui, height + 6.0);
        }
        line(ui, 8.0);
        let place = line(ui, BUTTON);
        let words = match (is_going, &self.on) {
            (true, _) => "Saving\u{2026}",
            (_, On::New(_)) => "Add comment",
            (_, On::Old(_)) => "Save",
        };
        let keep = Button::new(words, Look::Primary).enabled(can);
        let kept = keep.show(ui, place.min, Id::new("library-made-comment-keep"));
        if can && (kept.clicked() || typed.sent) {
            wishes.push(Wish::Keep);
        }
        let drop = Button::new("Cancel", Look::Plain).enabled(!is_going);
        let at = place.min + Vec2::new(keep.width(ui) + 6.0, 0.0);
        let dropped = drop.show(ui, at, Id::new("library-made-comment-drop"));
        if dropped.clicked() && !is_going {
            wishes.push(Wish::Drop);
        }
        line(ui, 16.0);
    }
}

/// What all the comments of the list are drawn with.
struct Row<'a> {
    width: f32,
    listens: bool,
    open: &'a Detail,
    /// A message is on its way.
    leaving: bool,
}

impl Row<'_> {
    /// Draws one, and gives where.
    fn show(
        &self,
        ui: &mut Ui,
        number: usize,
        it: &Comment,
        key: &str,
        wishes: &mut Vec<Wish>,
    ) -> Rect {
        let start = ui.cursor().min + Vec2::new(0.0, 8.0);
        let picture = it.picture.as_ref().map(|_| THUMB + 8.0).unwrap_or_default();
        let left = start.x + picture;
        let width = self.width - picture;
        let label = format!("{number}. {}", it.label());
        let (medium, regular) = (font(13.0, Weight::Medium), font(13.0, Weight::Regular));
        let (strong, muted) = (theme::foreground(), theme::muted_foreground());
        let label_laid = clamped(ui, &label, medium, strong, 20.0, width, 1);
        let text_laid = clamped(ui, &it.text, regular, strong, 18.0, width, 4);
        let (about, is_wrong) = self.about(it);
        let small = font(12.0, Weight::Regular);
        let color = if is_wrong {
            theme::warning_foreground()
        } else {
            muted
        };
        let about_laid = clamped(ui, &about, small, color, 16.0, width - 60.0, 2);
        let (text_y, about_y) = (start.y + 20.0, start.y + 24.0 + text_laid.size().y);
        let end = (about_y + about_laid.size().y.max(BUTTON)).max(start.y + picture);
        let place = Rect::from_min_max(start, Pos2::new(start.x + self.width, end));
        let whole = place.expand2(Vec2::new(4.0, 4.0));
        let id = Id::new(("library-made-comment", &it.id));
        let response = ui.interact(whole, id, Sense::click());
        response.widget_info(|| {
            WidgetInfo::labeled(WidgetType::Button, true, format!("Comment {number}"))
        });
        let radius = CornerRadius::same(theme::CONTROL_RADIUS);
        if self.open.panel.chosen.as_ref() == Some(&it.id) || response.hovered() {
            ui.painter()
                .rect_filled(whole, radius, theme::overlay(0.04));
        }
        if picture > 0.0 {
            let place = Rect::from_min_size(start, Vec2::splat(THUMB));
            ui.painter()
                .rect_filled(place, radius, theme::overlay(0.032));
            if let Some(image) = attachments::cached_image(key) {
                let white = Color32::WHITE;
                attachments::paint_contain(ui, place, key, &image, white);
            }
        }
        paint_text(ui, Pos2::new(left, start.y), label_laid, &label);
        paint_text(ui, Pos2::new(left, text_y), text_laid, &it.text);
        paint_text(ui, Pos2::new(left, about_y + 4.0), about_laid, &about);
        let mut right = place.right();
        let mut button = |ui: &mut Ui, icon: &str, name: &str| {
            right -= BUTTON + 2.0;
            let place = Rect::from_min_size(Pos2::new(right, about_y), Vec2::splat(BUTTON));
            let id = Id::new(("library-made-comment", icon, &it.id));
            icon_button(ui, place, id, icon, name, self.listens).clicked()
        };
        let is_going = it.state == State::Sending;
        if !is_going && button(ui, "trash-2", &format!("Remove comment {number}")) {
            wishes.push(Wish::AskRemoval(it.id.clone()));
        }
        let waits = it.state == State::ToSend;
        if waits && button(ui, "pencil", &format!("Change comment {number}")) {
            wishes.push(Wish::Edit(it.id.clone()));
        }
        if response.clicked() {
            wishes.push(Wish::Show(it.id.clone()));
        }
        show_focus(ui, &response, whole, theme::CONTROL_RADIUS);
        ui.advance_cursor_after_rect(place);
        line(ui, 8.0);
        place
    }

    /// Whether it was sent, and where it is; whether something is wrong with it.
    fn about(&self, it: &Comment) -> (String, bool) {
        let state = match &it.state {
            State::ToSend => "To send".to_owned(),
            State::Sending if self.leaving => "Sending\u{2026}".to_owned(),
            State::Sending => "Its message was cut: send it again".to_owned(),
            State::Sent => match it.sent_at {
                Some(at) => format!("Sent {}", ago(&at.to_rfc3339(), Utc::now())),
                None => "Sent".to_owned(),
            },
            State::Unknown(word) => word.clone(),
        };
        let (panel, file) = (&self.open.panel, self.open.shown_name());
        let is_now = self.open.views[0].version.is_none();
        let place = panel.whereabouts(it, file, is_now);
        let is_lost = |places: &Places| places.is_lost(it);
        let wrong = is_now && file == Some(&it.file) && panel.places.as_ref().is_some_and(is_lost);
        let said = [Some(state), place];
        let said: Vec<_> = said.into_iter().flatten().collect();
        (said.join(" \u{b7} "), wrong)
    }
}
