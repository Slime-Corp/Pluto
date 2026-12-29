//! What the Bot follows, each with its menu, and the journal of what it looked at.

use chrono::Local;
use eframe::egui::text::LayoutJob;
use eframe::egui::{Id, Key, Pos2, Rect, Sense, Ui, Vec2, WidgetInfo, WidgetType};
use pluto_core::bot::draft::Draft;
use pluto_core::bot::{Call, Entry, Follow, Kind, State};

use super::List;
use super::parts::{
    DAY, Line, Listing, by_day, day_line, day_name, kind_icon, outcome_mark, small, standing_mark,
    words,
};
use crate::app::App;
use crate::theme::{self, Weight, font};
use crate::ui::context_menu::Item;
use crate::ui::forge::{Blank, Chosen, Menu, ago, give_back};
use crate::ui::in_view::Guess;
use crate::ui::scheduled_tasks::relative_label;
use crate::ui::settings_parts::{icon_button, show_focus};
use crate::ui::usage::segmented;
use crate::ui::widgets;

const ASIDE: f32 = 26.0;
const MORE: f32 = 28.0;
/// The line of the tabs.
const TABS: f32 = 44.0;

impl App {
    pub(super) fn bot_lists(&mut self, ui: &mut Ui, area: Rect, state: &State) {
        let labels = ["Follows", "Journal"];
        let active = usize::from(self.bot.list == List::Journal);
        let id = "bot-lists";
        let top = area.top() + 8.0;
        let (_, clicked) = segmented(ui, area.right() - 13.0, top, &labels, active, false, id);
        for (index, label) in labels.iter().enumerate() {
            if let Some(tab) = ui.ctx().read_response(ui.id().with((id, index))) {
                let on = index == active;
                tab.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, on, *label));
                show_focus(ui, &tab, tab.rect, 8);
            }
        }
        if let Some(index) = clicked {
            self.bot.list = [List::Follows, List::Journal][index];
        }
        let below = Rect::from_min_max(Pos2::new(area.left(), area.top() + TABS), area.max);
        match self.bot.list {
            List::Follows if state.follows.is_empty() => self.bot_follows_nothing(ui, below),
            List::Follows => self.bot_follows(ui, below, state),
            List::Journal => self.bot_journal(ui, below, state),
        }
    }

    fn bot_follows(&mut self, ui: &mut Ui, area: Rect, state: &State) {
        let key = |(place, follow): (usize, &Follow)| match follow.id.as_str() {
            "" => Id::new(("bot-follow-at", place)),
            id => Id::new(("bot-follow", id)),
        };
        let keys: Vec<Id> = state.follows.iter().enumerate().map(key).collect();
        let now = self.now;
        let mut opened = None;
        let guess = |_| Guess {
            height: 80.0,
            stops: true,
        };
        let listing = Listing {
            name: "What the Bot follows",
            from_end: false,
            widest: f32::INFINITY,
        };
        let leaving = |follow: &Follow| {
            let leaves = |call: &Call| matches!(call, Call::Unfollow { id } if *id == follow.id);
            self.bot.is_asking(leaves)
        };
        listing.show(ui, area, &keys, guess, |ui, place, at, width| {
            let follow = &state.follows[place];
            let leaving = leaving(follow);
            let height = follow_row(ui, at, width, follow, (leaving, state.paused), now);
            if !follow.id.is_empty() {
                let corner = Pos2::new(at.x + width - MORE + 6.0, at.y + 4.0);
                let place = Rect::from_min_size(corner, Vec2::splat(MORE));
                let name = format!("Actions for {}", follow.title);
                let id = ui.id().with("more");
                let more = icon_button(ui, place, id, "ellipsis", &name, !leaving);
                if more.clicked() {
                    opened = Some((follow.id.clone(), place, more.id));
                }
            }
            height
        });
        if let Some((id, place, button)) = opened {
            let same = |(open, ..): &(String, Menu, Id)| *open == id;
            self.bot.menu = match self.bot.menu.take().filter(same) {
                Some(_) => None,
                None => {
                    let under = Pos2::new(place.right(), place.bottom() + 4.0);
                    Some((id, Menu::under(under), button))
                }
            };
        }
    }

    /// The menu of what is followed, over the page.
    pub(super) fn bot_menu(&mut self, ui: &mut Ui, state: &State) {
        let Some((id, mut menu, back)) = self.bot.menu.take() else {
            return;
        };
        let Some(follow) = state.follow(&id) else {
            return;
        };
        let listens = self.bot_listens();
        let now = self.now.with_timezone(&Local);
        let draft = Draft::of(follow, now.naive_local(), &Local);
        let mut items = Vec::new();
        // The server hears of a thread by itself, and a reminder is no look.
        if !matches!(follow.kind, Kind::Thread | Kind::Reminder) {
            let asks = |call: &Call| matches!(call, Call::Look { id: asked } if *asked == id);
            let looks = follow.looking || self.bot.is_asking(asks);
            items.push(Item {
                disabled: !listens || state.paused || looks,
                ..Item::new("look", "Look now").icon("refresh-cw")
            });
        }
        items.push(Item {
            disabled: !listens || draft.is_none(),
            ..Item::new("edit", "Edit\u{2026}").icon("pencil")
        });
        items.push(Item {
            disabled: !listens,
            ..Item::new("leave", "Stop following").icon("eye-off")
        });
        match menu.show(ui, &mut items) {
            Chosen::Nothing => self.bot.menu = Some((id, menu, back)),
            Chosen::Closed => {
                // egui takes the keyboard from the button at the same key.
                if ui.input(|input| input.key_pressed(Key::Escape)) {
                    give_back(ui, back);
                }
            }
            Chosen::Item(chosen) => match (chosen.as_str(), draft) {
                ("look", _) => self.ask_bot(Call::Look { id }),
                ("edit", Some(draft)) => self.open_bot_form(Some(draft)),
                ("leave", _) => self.ask_bot(Call::Unfollow { id }),
                _ => {}
            },
        }
    }

    fn bot_journal(&mut self, ui: &mut Ui, area: Rect, state: &State) {
        if state.journal.is_empty() {
            let blank = Blank {
                icon: "list-checks",
                title: "It has not looked at anything yet",
                text: "Each look shows here, with what came of it.",
                buttons: &[],
            };
            blank.show(ui, area);
            return;
        }
        let lines = by_day(state.journal.iter().map(|entry| entry.at));
        let mut twice = std::collections::HashMap::new();
        let key = |line: &Line| match line {
            Line::Day(day) => Id::new(("bot-journal-day", day)),
            Line::One(place) => {
                // An entry has no name of its own: the server writes several in one moment.
                let entry = &state.journal[*place];
                let id = Id::new(("bot-journal", entry.at, &entry.title, entry.outcome.word()));
                let times = twice.entry(id).or_insert(0);
                *times += 1;
                id.with(*times)
            }
        };
        let keys: Vec<Id> = lines.iter().map(key).collect();
        let now = self.now;
        let guess = |place: usize| Guess {
            height: match &lines[place] {
                Line::Day(_) => DAY,
                Line::One(_) => 48.0,
            },
            stops: false,
        };
        let listing = Listing {
            name: "Journal",
            from_end: false,
            widest: f32::INFINITY,
        };
        listing.show(
            ui,
            area,
            &keys,
            guess,
            |ui, place, at, width| match &lines[place] {
                Line::Day(day) => day_line(ui, at, width, &day_name(*day, now)),
                Line::One(place) => entry_row(ui, at, width, &state.journal[*place]),
            },
        );
    }
}

/// One thing that is followed, without its button; `leaving` while the server is asked to stop,
/// `paused` with the whole Bot. Returns its height.
fn follow_row(
    ui: &Ui,
    at: Pos2,
    width: f32,
    follow: &Follow,
    (leaving, paused): (bool, bool),
    now: chrono::DateTime<chrono::Utc>,
) -> f32 {
    let muted = theme::muted_foreground();
    let faded = follow.has_ended() || leaving;
    let strong = theme::alpha(theme::foreground(), if faded { 0.6 } else { 1.0 });
    let (left, mut y) = (at.x + ASIDE, at.y + 8.0);
    let icon = Rect::from_min_size(Pos2::new(at.x, y + 2.0), Vec2::splat(16.0));
    let response = ui.interact(icon, ui.id().with("kind"), Sense::hover());
    let source = follow.source();
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, &source));
    theme::paint_icon(ui, kind_icon(&follow.kind), icon, 16.0, muted);
    response.on_hover_text(&source);

    let title = (font(14.0, Weight::Medium), strong);
    let room = width - ASIDE - MORE;
    y += words(
        ui,
        "title",
        Pos2::new(left, y),
        &follow.title,
        title,
        room,
        2,
    );
    let room = width - ASIDE;
    if !follow.say.is_empty() {
        let look = (font(13.0, Weight::Regular), strong);
        y += 2.0
            + words(
                ui,
                "say",
                Pos2::new(left, y + 2.0),
                &follow.say,
                look,
                room,
                6,
            );
    }
    y += 4.0;
    let (icon, color) = standing_mark(&follow.standing);
    let place = Rect::from_min_size(Pos2::new(left, y + 1.0), Vec2::splat(14.0));
    theme::paint_icon(ui, icon, place, 14.0, color);
    let mut times = String::new();
    let last = follow.looked_at.as_deref().map(|at| ago(at, now));
    match last.as_deref() {
        _ if leaving => times.push_str(" \u{b7} stopping\u{2026}"),
        _ if follow.looking => times.push_str(" \u{b7} looking now"),
        Some("now") => times.push_str(" \u{b7} looked just now"),
        Some("") | None => {}
        Some(ago) => times.push_str(&format!(" \u{b7} looked {ago}")),
    }
    // Nothing is looked at while the Bot is paused, whatever was planned.
    let comes = !leaving && !follow.looking && !paused;
    let next = follow.next_at.as_deref().filter(|_| comes);
    let next = next.filter(|next| crate::timeline::parse_time(next).is_some_and(|at| at > now));
    if next.is_some() {
        times.push_str(&format!(" \u{b7} next {}", relative_label(next, now)));
    }
    // One text, for the times to go on under the word where they have no room beside it.
    let mut job = LayoutJob::default();
    let regular = font(12.0, Weight::Regular);
    let word = follow.standing.label();
    job.append(word, 0.0, widgets::format(regular.clone(), color, 16.0));
    job.append(&times, 0.0, widgets::format(regular, muted, 16.0));
    job.wrap.max_width = room - 20.0;
    let laid = widgets::center_rows(ui.fonts_mut(|fonts| fonts.layout_job(job)));
    let place = Rect::from_min_size(Pos2::new(left + 20.0, y), laid.size());
    ui.painter().galley(place.min, laid, muted);
    let said = format!("{word}{times}");
    ui.interact(place, ui.id().with("standing"), Sense::hover())
        .widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, &said));
    y + place.height() + 10.0 - at.y
}

/// One line of the journal. Returns its height.
fn entry_row(ui: &Ui, at: Pos2, width: f32, entry: &Entry) -> f32 {
    let muted = theme::muted_foreground();
    let (left, mut right, mut y) = (at.x + ASIDE, at.x + width, at.y + 6.0);
    let (icon, color) = outcome_mark(&entry.outcome);
    let place = Rect::from_min_size(Pos2::new(at.x + 1.0, y + 2.0), Vec2::splat(14.0));
    theme::paint_icon(ui, icon, place, 14.0, color);
    if let Some(time) = entry.at {
        let hour = widgets::hour_minute(time.with_timezone(&Local));
        let own = widgets::text_width(ui, &hour, small(muted).0).ceil() + 1.0;
        right -= own;
        words(
            ui,
            "hour",
            Pos2::new(right, y + 1.0),
            &hour,
            small(muted),
            own,
            1,
        );
        right -= 8.0;
    }
    let title = (font(13.0, Weight::Medium), theme::foreground());
    y += words(
        ui,
        "title",
        Pos2::new(left, y),
        &entry.title,
        title,
        right - left,
        1,
    );
    let word = entry.outcome.label();
    let told = match entry.detail.as_str() {
        "" => word.to_owned(),
        detail => format!("{word}: {detail}"),
    };
    let room = width - ASIDE;
    y += words(
        ui,
        "outcome",
        Pos2::new(left, y),
        &told,
        small(muted),
        room,
        6,
    );
    if let Some(read) = &entry.read {
        let at = Pos2::new(left, y);
        y += words(ui, "read", at, &read.said(), small(muted), room, 6);
    }
    y + 6.0 - at.y
}
