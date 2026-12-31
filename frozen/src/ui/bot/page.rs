//! The page: its header, what stands in the way of it, and what the Bot said and asks, beside the
//! lists or over them where the window is narrow.

use std::sync::Arc;

use chrono::Local;
use eframe::egui::{Id, Pos2, Rect, Ui, UiBuilder, Vec2};
use pluto_core::bot::mission_form::MissionForm;
use pluto_core::bot::{Call, Notice as Said, State};

use super::asks::{self, Stands};
use super::conversation::TALK;
use super::face::SMALL;
use super::mission_form::NEW_MISSION;
use super::notebook::NOTEBOOK;
use super::parts::{DAY, Line, Listing, by_day, day_line, day_name, kind_icon, small, words};
use super::settings::SETTINGS as BOT_SETTINGS;
use crate::app::App;
use crate::theme::{self, Weight, font};
use crate::ui::forge::{Blank, Notice};
use crate::ui::in_view::Guess;
use crate::ui::request_wait::takes_presses;
use crate::ui::settings_parts::{BUTTON, Button, Look, hairline, icon_button};
use crate::ui::widgets;

/// Under this width, the lists stand under what the Bot said, and the header's buttons are icons.
const NARROW: f32 = 768.0;
/// Of a line of what it said.
const WIDEST: f32 = 720.0;
/// Between the icon of a line and its words.
const ASIDE: f32 = 28.0;
/// Of a button of the header that is an icon alone.
const ICON_BUTTON: f32 = 28.0;
pub(super) const FOLLOW: &str = "Follow something";
const CAN: &str = "It can watch a thread, a page, a price, releases or tests, and remind you. When \
                   something happens, it says so here, and on your desktop if notifications are on.";
/// Leads to what the Bot wrote by itself.
pub(super) const READ_IT: &str = "Read its message";
const TRY_AGAIN: &str = "Try again";
const SETTINGS: &str = "Open settings";

/// What a line of what it said opens.
pub(super) enum Go {
    Thread(String),
    Web(String),
    /// Its page.
    Mission(String),
    /// What it wrote of it in the conversation.
    Talk,
}
/// What was clicked, with the id of the notice that it is in, or an empty one.
pub(super) type Goes = Option<(String, Go)>;

/// A line under what the Bot said.
enum Under {
    Said(Line),
    /// Over what waits for the owner's yes.
    Asks,
    /// By its place among what waits.
    Ask(usize),
}

impl App {
    pub(crate) fn bot_page(&mut self, ui: &mut Ui, rect: Rect) {
        ui.painter().rect_filled(rect, 0.0, theme::background());
        if let Some((_, menu, _)) = &mut self.bot.menu {
            menu.keys(ui);
        }
        let narrow = rect.width() < NARROW;
        let top = rect.top() + theme::TOPBAR_HEIGHT;
        let bar = Rect::from_min_max(rect.min, Pos2::new(rect.right(), top));
        let body = Rect::from_min_max(Pos2::new(rect.left(), top), rect.max);
        let state = self.bot.state.clone();
        let mission = state
            .as_ref()
            .and_then(|state| self.mission_in_sight(state));
        // The first meeting says who it is, and has nothing to do in a header yet.
        if self.bot.mission.is_some() && state.is_some() {
            hairline(ui, rect.left(), rect.right(), top - 1.0);
            self.mission_header(ui, bar, narrow, mission.as_ref());
        } else if !self.bot.state.as_ref().is_some_and(|state| state.unmet) {
            hairline(ui, rect.left(), rect.right(), top - 1.0);
            self.bot_header(ui, bar, narrow);
        }
        match self.bot.state.clone() {
            Some(state) if self.bot.mission.is_some() => {
                let body = self.bot_banners(ui, body, &state);
                self.mission_body(ui, body, &state, mission.as_ref());
            }
            Some(state) if state.unmet => self.bot_meeting(ui, rect),
            Some(state) => {
                let body = self.bot_banners(ui, body, &state);
                self.bot_known(ui, body, &state, narrow);
                self.bot_menu(ui, &state);
            }
            None => self.bot_unknown(ui, body),
        }
        self.mission_confirm(ui, mission.as_ref());
        self.bot_form_dialog(ui);
        self.mission_form_dialog(ui);
        self.bot_settings_dialog(ui);
        self.bot_notebook_dialog(ui);
    }

    /// The name, how much it follows, and what there is to do.
    fn bot_header(&mut self, ui: &mut Ui, bar: Rect, narrow: bool) {
        let listens = self.bot_listens();
        let state = self.bot.state.clone();
        let paused = state.as_ref().is_some_and(|state| state.paused);
        let mut right = bar.right() - 13.0;
        if state.is_some() {
            let pausing = self
                .bot
                .is_asking(|call| matches!(call, Call::SetPaused(_)));
            let (icon, label) = match paused {
                true => ("play", "Resume"),
                false => ("pause", "Pause"),
            };
            let opening = self.bot.is_asking(|call| *call == Call::OpenConversation);
            let mut buttons = vec![
                ("bot-pause", icon, label, listens && !pausing),
                ("bot-new", "plus", FOLLOW, listens),
            ];
            if state.as_ref().is_some_and(|state| state.talks) {
                let may = listens && !opening;
                buttons.push(("bot-talk", "message-circle", TALK, may));
            }
            if state.as_ref().is_some_and(|state| state.settings.is_some()) {
                buttons.insert(1, ("bot-settings", "settings-2", BOT_SETTINGS, listens));
            }
            if state.as_ref().is_some_and(|state| state.asks.is_some()) {
                buttons.insert(1, ("bot-notebook", "file-text", NOTEBOOK, listens));
            }
            let gap = if narrow { 4.0 } else { 6.0 };
            // The settings and the notebook are icons at any width: they are not opened often.
            let alone = |label| narrow || [BOT_SETTINGS, NOTEBOOK].contains(&label);
            let width = |icon, label| match alone(label) {
                true => ICON_BUTTON,
                false => Button::new(label, Look::Outline).icon(icon).width(ui),
            };
            let whole = buttons
                .iter()
                .map(|(_, icon, label, _)| width(icon, label) + gap);
            let whole: Vec<f32> = whole.collect();
            right -= whole.iter().sum::<f32>() - gap;
            // Drawn in the order that Tab follows.
            let mut x = right;
            for ((id, icon, label, enabled), whole) in buttons.into_iter().zip(whole) {
                let id = ui.id().with(id);
                let response = if alone(label) {
                    let at = Pos2::new(x, bar.center().y - ICON_BUTTON / 2.0);
                    let place = Rect::from_min_size(at, Vec2::splat(ICON_BUTTON));
                    icon_button(ui, place, id, icon, label, enabled)
                } else {
                    let button = Button::new(label, Look::Outline).icon(icon);
                    let at = Pos2::new(x, bar.center().y - BUTTON / 2.0);
                    button.enabled(enabled).show(ui, at.round(), id)
                };
                x += whole;
                match label {
                    _ if !response.clicked() => {}
                    FOLLOW => self.open_bot_form(None),
                    TALK => self.ask_bot(Call::OpenConversation),
                    BOT_SETTINGS => self.open_bot_settings(),
                    NOTEBOOK => self.open_bot_notebook(),
                    _ => self.ask_bot(Call::SetPaused(!paused)),
                }
            }
        }
        let medium = font(14.0, Weight::Medium);
        let left = self.titlebar_left(bar);
        let place = Pos2::new(left, bar.center().y - SMALL / 2.0).round();
        let place = Rect::from_min_size(place, Vec2::splat(SMALL));
        let face = self.bot_face(ui.ctx());
        face.paint(ui, ui.id().with("bot-face"), place, theme::background());
        let left = place.right() + 8.0;
        let name = self.bot_name();
        // A long name leaves its room to the buttons.
        let title = widgets::text_width(ui, &name, medium.clone()).ceil();
        let title = title.min((right - 8.0 - left).max(0.0));
        let at = Pos2::new(left, bar.center().y - 10.0);
        words(
            ui,
            "bot-title",
            at,
            &name,
            (medium, theme::foreground()),
            title + 1.0,
            1,
        );
        if let Some(state) = state {
            let at = Pos2::new(left + title + 10.0, bar.center().y - 8.0);
            let room = right - 8.0 - at.x;
            let look = small(theme::muted_foreground());
            // Less than a word would be a lone "…".
            if room >= 40.0 {
                words(ui, "bot-follows", at, &state.summary(), look, room, 1);
            }
        }
    }

    /// What to know before reading what is known, over it. Returns what is left of `body`.
    fn bot_banners(&mut self, ui: &mut Ui, body: Rect, state: &State) -> Rect {
        let mut notices = Vec::new();
        if !self.connected() {
            let text = format!(
                "{} is not connected. This is what {} last said; it can be asked again once \
                 the connection is back.",
                self.environment_label(),
                state.within()
            );
            let color = theme::muted_foreground();
            notices.push(("wifi-off", color, text, None));
        } else if let Some(failure) = &self.bot.failure {
            let text = format!("What follows may be old. {failure}");
            let color = theme::warning_foreground();
            notices.push(("triangle-alert", color, text, Some(TRY_AGAIN)));
        }
        if state.paused {
            let text = format!(
                "Paused: {} looks at nothing and tells you nothing until you resume it.",
                state.within()
            );
            let color = theme::muted_foreground();
            notices.push(("pause", color, text, None));
        } else if let Some(waits) = &state.waits {
            let hour = widgets::hour_minute(waits.until.with_timezone(&Local));
            let color = theme::muted_foreground();
            notices.push(("clock", color, waits.said(&hour), None));
        }
        if self.notifications_are_off() {
            let text = format!(
                "Notifications are off: what {} finds shows here, and not on your desktop.",
                state.within()
            );
            let color = theme::muted_foreground();
            notices.push(("info", color, text, Some(SETTINGS)));
        }
        if notices.is_empty() {
            return body;
        }
        let place = body.shrink2(Vec2::new(16.0, 12.0));
        let mut child = ui.new_child(UiBuilder::new().max_rect(place).id_salt("bot-banners"));
        child.spacing_mut().item_spacing = Vec2::ZERO;
        let mut clicked = None;
        for (icon, color, text, button) in &notices {
            let notice = Notice {
                icon,
                color: *color,
                text,
                button: *button,
            };
            if notice.show(&mut child, Id::new(("bot-banner", icon)), place.width()) {
                clicked = *button;
            }
            child.add_space(8.0);
        }
        match clicked {
            Some(TRY_AGAIN) => self.retry_bot(),
            Some(SETTINGS) => self.open_settings_result(0, "thread-notifications".into()),
            _ => {}
        }
        Rect::from_min_max(Pos2::new(body.left(), child.cursor().top()), body.max)
    }

    /// Nothing was ever said by this server.
    fn bot_unknown(&mut self, ui: &mut Ui, body: Rect) {
        let connected = self.connected();
        let away = format!("{} is not connected", self.environment_label());
        let (title, text, buttons): (&str, &str, &[&str]) = match &self.bot.failure {
            _ if !connected => (&away, "Its Bot shows again when it reconnects.", &[]),
            // Until the server has said what it is, nothing tells what it lacks.
            _ if self.state.config.is_null() => ("Loading\u{2026}", "", &[]),
            _ if !self.has_bot() => (
                "This server has no Bot",
                "It came with a later version of it.",
                &[],
            ),
            Some(failure) => ("Could not read the Bot", failure, &[TRY_AGAIN]),
            None => ("Loading\u{2026}", "", &[]),
        };
        let blank = Blank {
            icon: "bot",
            title,
            text,
            buttons,
        };
        if blank.show(ui, body).is_some() {
            self.retry_bot();
        }
    }

    fn bot_known(&mut self, ui: &mut Ui, body: Rect, state: &Arc<State>, narrow: bool) {
        if state.is_blank() {
            self.bot_follows_nothing(ui, body);
            return;
        }
        let (mut said, mut lists) = (body, body);
        if narrow {
            let middle = (body.top() + body.height() * 0.5).round();
            said.max.y = middle;
            lists.min.y = middle + 1.0;
            hairline(ui, body.left(), body.right(), middle);
        } else {
            let middle = body.right() - (body.width() * 0.36).clamp(300.0, 440.0).round();
            said.max.x = middle;
            lists.min.x = middle + 1.0;
            let line = Rect::from_min_max(
                Pos2::new(middle, body.top()),
                Pos2::new(lists.left(), body.bottom()),
            );
            ui.painter().rect_filled(line, 0.0, theme::border());
        }
        self.bot_said(ui, said, state);
        self.bot_lists(ui, lists, state);
    }

    pub(super) fn bot_follows_nothing(&mut self, ui: &mut Ui, area: Rect) {
        let state = self.bot.state.as_ref();
        let has_missions = state.is_some_and(|state| state.missions.is_some());
        let buttons: &[&str] = match (self.bot_listens(), has_missions) {
            (true, true) => &[FOLLOW, NEW_MISSION],
            (true, false) => &[FOLLOW],
            (false, _) => &[],
        };
        let blank = Blank {
            icon: "bot",
            title: &format!("{} follows nothing yet", self.bot_says()),
            text: CAN,
            buttons,
        };
        match blank.show(ui, area) {
            Some(0) => self.open_bot_form(None),
            Some(_) => self.open_new_mission(),
            None => {}
        }
    }

    /// What it said, the newest at the end, day by day, then what waits for the owner's yes.
    fn bot_said(&mut self, ui: &mut Ui, area: Rect, state: &State) {
        let waiting = state.asks();
        if state.notices.is_empty() && waiting.is_empty() {
            let blank = Blank {
                icon: "bot",
                title: "It has not told you anything yet",
                text: "What it finds shows here, the newest at the end.",
                buttons: &[],
            };
            blank.show(ui, area);
            return;
        }
        // What still waits is told once: by the ask itself.
        let waits = |notice: &Said| {
            let ask = notice.ask.as_ref();
            ask.is_some_and(|id| waiting.iter().any(|ask| ask.id == *id))
        };
        let notices = state.notices.iter().filter(|notice| !waits(notice));
        let notices: Vec<&Said> = notices.collect();
        let lines = by_day(notices.iter().map(|notice| notice.at)).into_iter();
        let mut lines: Vec<Under> = lines.map(Under::Said).collect();
        if !waiting.is_empty() {
            lines.push(Under::Asks);
            lines.extend((0..waiting.len()).map(Under::Ask));
        }
        let key = |line: &Under| match line {
            Under::Said(Line::Day(day)) => Id::new(("bot-day", day)),
            Under::Said(Line::One(place)) => Id::new(("bot-said", &notices[*place].id)),
            Under::Asks => Id::new("bot-asks"),
            Under::Ask(place) => Id::new(("bot-ask", &waiting[*place].id)),
        };
        let listens = self.bot_listens();
        let answers = |id: &str| {
            self.bot
                .is_asking(|call| matches!(call, Call::Answer { id: asked, .. } if asked == id))
        };
        let ids = waiting.iter().map(|ask| &*ask.id);
        let answered: Vec<&str> = ids.filter(|id| answers(id)).collect();
        let standing = asks::standing(waiting, &answered, state.newest());
        let ready = !waiting.is_empty() && takes_presses(ui.ctx(), "bot-asks", standing);
        let stands = |id: &str, doing: bool| match () {
            _ if doing || answers(id) => Stands::Answered,
            _ if !listens => Stands::Away,
            _ => Stands::Waits {
                ready,
                paused: state.paused,
            },
        };
        let mut answered = None;
        let mut proposed = None;
        let keys: Vec<Id> = lines.iter().map(key).collect();
        let now = self.now;
        let mut go = None;
        let guess = |place: usize| match &lines[place] {
            Under::Said(Line::Day(_)) | Under::Asks => Guess {
                height: DAY,
                stops: false,
            },
            Under::Ask(_) => Guess {
                height: 260.0,
                stops: true,
            },
            Under::Said(Line::One(place)) => {
                let notice = notices[*place];
                Guess {
                    height: 90.0,
                    stops: state.mission_of(notice).is_some()
                        || [&notice.thread, &notice.url, &notice.message]
                            .iter()
                            .any(|opens| opens.is_some()),
                }
            }
        };
        let listing = Listing {
            name: "What it said",
            from_end: true,
            widest: WIDEST,
        };
        let drawn = listing.show(
            ui,
            area,
            &keys,
            guess,
            |ui, place, at, width| match &lines[place] {
                Under::Said(Line::Day(day)) => day_line(ui, at, width, &day_name(*day, now)),
                Under::Said(Line::One(place)) => {
                    let notice = notices[*place];
                    let source = state.source(notice);
                    let mission = state.mission_of(notice).map(|mission| mission.id.clone());
                    said(ui, at, width, notice, (&source, mission), &mut go)
                }
                Under::Asks => asks::heading(ui, at, width),
                Under::Ask(place) => {
                    let ask = &waiting[*place];
                    let stands = stands(&ask.id, ask.doing);
                    let mut answer = None;
                    let height = asks::card(ui, at, width, ask, stands, &mut answer, &mut go);
                    match (answer, &ask.proposal) {
                        (Some(true), Some(proposal)) => proposed = Some(proposal.clone()),
                        (Some(yes), _) => {
                            let id = ask.id.clone();
                            answered = Some(Call::Answer { id, yes });
                        }
                        (None, _) => {}
                    }
                    height
                }
            },
        );
        self.bot.said = Some(drawn);
        if let Some(answer) = answered {
            self.ask_bot(answer);
        }
        if let Some(proposal) = proposed {
            let now = self.now.with_timezone(&Local).naive_local();
            self.open_mission_form(MissionForm::proposed(&proposal, now));
        }
        let Some((id, go)) = go else {
            return;
        };
        // The press may come before the window has the keyboard, and lead out of it.
        self.mark_read(|notice| notice.id == id);
        match go {
            // One that was deleted since would open on nothing.
            Go::Thread(id) if self.listed_thread(&id).is_none() => self.thread_is_gone(),
            Go::Thread(id) => self.open_thread_route(id),
            Go::Web(url) => self.browse(&url),
            Go::Mission(id) => self.open_mission(&id),
            Go::Talk => self.ask_bot(Call::OpenConversation),
        }
    }
}

/// One thing that it said: where it comes from and its hour, its title, its text and what it opens, the
/// page of the `mission` that it tells of too.
/// Returns its height; `go` is what was clicked in it, with its id.
fn said(
    ui: &Ui,
    at: Pos2,
    width: f32,
    notice: &Said,
    (source, mission): (&str, Option<String>),
    go: &mut Goes,
) -> f32 {
    let muted = theme::muted_foreground();
    let mut y = at.y + 8.0;
    let (left, mut right) = (at.x + ASIDE, at.x + width);
    let icon = Rect::from_min_size(Pos2::new(at.x, y), Vec2::splat(16.0));
    theme::paint_icon(ui, kind_icon(&notice.kind), icon, 16.0, muted);
    if let Some(time) = notice.at {
        let hour = widgets::hour_minute(time.with_timezone(&Local));
        let own = widgets::text_width(ui, &hour, small(muted).0).ceil() + 1.0;
        right -= own;
        words(ui, "hour", Pos2::new(right, y), &hour, small(muted), own, 1);
        right -= 8.0;
    }
    if notice.bad {
        let color = theme::warning_foreground();
        let own = widgets::text_width(ui, "Problem", small(color).0).ceil() + 1.0;
        right -= own;
        words(
            ui,
            "bad",
            Pos2::new(right, y),
            "Problem",
            small(color),
            own,
            1,
        );
        let sign = Rect::from_min_size(Pos2::new(right - 18.0, y + 1.0), Vec2::splat(14.0));
        theme::paint_icon(ui, "triangle-alert", sign, 14.0, color);
        right -= 26.0;
    }
    let room = right - left;
    y += words(
        ui,
        "source",
        Pos2::new(left, y),
        source,
        small(muted),
        room,
        1,
    ) + 2.0;
    let room = width - ASIDE;
    let title = (font(14.0, Weight::Medium), theme::foreground());
    y += words(
        ui,
        "title",
        Pos2::new(left, y),
        &notice.title,
        title,
        room,
        3,
    );
    if !notice.text.is_empty() && notice.text != notice.title {
        let look = font(14.0, Weight::Regular);
        let color = theme::alpha(theme::foreground(), 0.9);
        let laid = widgets::galley(ui, &notice.text, look, color, 20.0, room);
        let height = laid.size().y;
        let at = Pos2::new(left, y + 2.0);
        widgets::selectable_galley(ui, ui.id().with("text"), at, laid, color);
        y += height + 2.0;
    }
    let thread = notice.thread.clone().map(Go::Thread);
    let web = notice.url.clone().map(Go::Web);
    let talk = notice.message.as_ref().map(|_| Go::Talk);
    let mut x = left;
    let mission = mission.map(Go::Mission);
    if [&thread, &web, &talk, &mission]
        .iter()
        .any(|opens| opens.is_some())
    {
        y += 8.0;
    }
    for opens in [talk, mission, thread, web].into_iter().flatten() {
        let (id, icon, label, tip) = match &opens {
            Go::Thread(_) => ("thread", "square-terminal", "Open the thread", None),
            Go::Web(url) => ("web", "external-link", "Open the page", Some(url.clone())),
            Go::Mission(_) => ("mission", "target", "Open the mission", None),
            Go::Talk => ("talk", "message-circle", READ_IT, None),
        };
        let name = format!("{label}, {}", notice.title);
        let button = Button::new(label, Look::Outline).icon(icon).named(&name);
        let own = button.width(ui);
        if x > left && x + own > at.x + width {
            (x, y) = (left, y + BUTTON + 6.0);
        }
        let mut response = button.show(ui, Pos2::new(x, y), ui.id().with(id));
        x += own + 6.0;
        if let Some(tip) = tip {
            response = response.on_hover_text(tip);
        }
        if response.clicked() {
            *go = Some((notice.id.clone(), opens));
        }
    }
    if x > left {
        y += BUTTON;
    }
    y + 10.0 - at.y
}
