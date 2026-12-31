//! The page of one mission, in the place of what the Bot said: what was asked, what stops it, its items by
//! where they stand, and its journal. `pluto_core::bot::mission_page` holds what is open and asks for it
//! as the mission changes; nothing is asked while the page is not on the screen.
//!
//! What an item says and why it was judged so come from a page that anyone may write: they are texts,
//! and the only thing that they open is a web address, by a button.

use chrono::{DateTime, Local, Utc};
use eframe::egui::{Id, Pos2, Rect, Sense, Ui, Vec2, WidgetInfo, WidgetType};
use pluto_core::bot::mission::{
    Amount, Ask, Asked, Entry, Item, Mission, Standing, State as Going,
};
use pluto_core::bot::mission_page::{Page, Shelf, Shown};
use pluto_core::bot::{Call, State};

use super::mission_form::{Judged, Readers, flowing, shown, who_judges};
use super::parts::{Listing, moment, small, words};
use crate::app::App;
use crate::theme::{self, Weight, font};
use crate::ui::forge::Blank;
use crate::ui::in_view::Guess;
use crate::ui::request_wait::{self, takes_presses};
use crate::ui::settings_parts::{BUTTON, Button, Look, Said, confirm, icon_button, show_focus};
use crate::ui::widgets;

const WIDEST: f32 = 760.0;
/// From this width, the buttons of an item stand beside it.
const BESIDE: f32 = 560.0;
const ASIDE: f32 = 26.0;
const HEADING: f32 = 40.0;
const ICON_BUTTON: f32 = 28.0;
const BACK: &str = "Back to the Bot";
const TRY_AGAIN: &str = "Try again";
const KEEP: &str = "Yes, this is my list";
const OTHER: &str = "The page may have moved its list, or shows another one. Until you say so, nothing on it is \
                     read. This is what it shows now:";
const MODEL: &str =
    "The Bot has another model than the one that you agreed to. This one can take its place:";

const TOO_MANY: &str = "Only the newest 1,000 are shown.";
const READ_AGAIN: &str = "What its page showed was read more than ten minutes ago. It is read again: say yes to what it shows now.";

/// The mission that is open.
pub(super) struct OpenMission {
    pub(super) page: Page,
    /// The state named it: until then, it is one that was just made.
    known: bool,
    confirming: Option<Final>,
}

/// What cannot be taken back.
#[derive(Clone, Debug, PartialEq)]
enum Final {
    End,
    Erase,
    EraseItem(u64, String),
}

/// A part of the page that opens and closes.
#[derive(Clone, Copy, PartialEq)]
enum Part<'a> {
    Items(&'a Standing),
    Journal,
}

/// A line of the page.
enum Row<'a> {
    About(Option<&'a Asked>),
    /// The question whether its page is still its list.
    Page,
    /// The Bot's model of now may judge for it.
    Model,
    /// It ends soon: the end that is offered.
    Longer(DateTime<Utc>),
    Heading(Part<'a>, bool, Option<u64>),
    /// In the part of this standing: an item that has just moved is in two, until both are read again.
    Item(&'a Standing, &'a Item),
    Entry(&'a Entry),
    Says(Id, &'a str),
    Failed(Id, &'a str),
    More(Part<'a>, bool),
}

enum Act {
    Toggle(Option<Standing>),
    Further(Option<Standing>),
    Retry,
    LookAgain,
    Keep,
    Judges,
    Settings,
    Open(String),
    Ask(Ask),
    Confirm(Final),
}

impl App {
    /// Opens the page of the mission `id`.
    pub(super) fn open_mission(&mut self, id: &str) {
        self.close_mission();
        self.open_menu = None;
        self.bot.menu = None;
        // An agent may have signed in or out since they were asked for.
        self.bot.readers = Readers::Unasked;
        self.bot.mission = Some(Box::new(OpenMission {
            page: Page::new(id),
            known: false,
            confirming: None,
        }));
        // What it lacks is asked for as it is drawn.
        if let Some(ctx) = &self.egui_ctx {
            ctx.request_repaint();
        }
    }

    pub(super) fn close_mission(&mut self) {
        self.bot.mission = None;
        // An answer that comes late would be taken for that of the page opened next.
        let reads = |call: &Call| matches!(call, Call::Mission(ask) if ask.only_reads() && ask.mission().is_some());
        self.bot.calls.retain(|_, sent| !reads(&sent.call));
    }

    /// The mission on the page, as the state has it, once what it lacks is asked for. Leaves the page
    /// of one that is there no more.
    pub(super) fn mission_in_sight(&mut self, state: &State) -> Option<Mission> {
        let listens = self.bot_listens();
        let open = self.bot.mission.as_mut()?;
        let Some(mission) = state.mission(&open.page.id) else {
            if open.known {
                self.close_mission();
            }
            return None;
        };
        open.known = true;
        if listens {
            for ask in open.page.asks(mission) {
                self.ask_bot(Call::Mission(ask));
            }
            if mission.lacks_its_model() {
                self.ask_for_judges();
            }
        }
        Some(mission.clone())
    }

    /// The name of the mission, the way back, and what there is to do with it.
    pub(super) fn mission_header(
        &mut self,
        ui: &mut Ui,
        bar: Rect,
        narrow: bool,
        mission: Option<&Mission>,
    ) {
        let listens = self.bot_listens();
        let changing = self.bot.is_asking(
            |call| matches!(call, Call::Mission(ask) if !ask.only_reads() && ask.mission() == mission.map(|one| &*one.id)),
        );
        let may = listens && !changing;
        let mut buttons = Vec::new();
        if let Some(mission) = mission {
            if mission.can_be_read() && !mission.has_ended() {
                buttons.push(match mission.state {
                    Going::Paused => ("play", "Resume", may),
                    _ => ("pause", "Pause", may),
                });
                let open = self.bot.mission.as_ref();
                let asked = open.is_some_and(|open| open.page.asked().is_some());
                buttons.push(("pencil", "Change", may && asked));
                buttons.push(("square", "End", may));
            }
            buttons.push(("trash-2", "Erase the mission", may));
        }
        let gap = if narrow { 4.0 } else { 6.0 };
        let alone = |label: &str| narrow || label.starts_with("Erase");
        let width = |icon, label| match alone(label) {
            true => ICON_BUTTON,
            false => Button::new(label, Look::Outline).icon(icon).width(ui),
        };
        let widths: Vec<f32> = buttons
            .iter()
            .map(|(icon, label, _)| width(icon, label) + gap)
            .collect();
        let right = bar.right() - 13.0 - widths.iter().sum::<f32>() + gap;

        // Drawn in the order that Tab follows.
        let left = self.titlebar_left(bar);
        let at = Pos2::new(left, bar.center().y - ICON_BUTTON / 2.0);
        let back = Rect::from_min_size(at, Vec2::splat(ICON_BUTTON));
        let goes_back = icon_button(
            ui,
            back,
            ui.id().with("mission-back"),
            "arrow-left",
            BACK,
            true,
        )
        .clicked();
        let title = mission.map_or("Mission", |mission| &mission.title);
        let at = Pos2::new(back.right() + 8.0, bar.center().y - 10.0);
        let room = right - 12.0 - at.x;
        if room > 0.0 {
            let look = (font(14.0, Weight::Medium), theme::foreground());
            words(ui, "mission-title", at, title, look, room, 1);
        }
        let mut x = right;
        let mut clicked = None;
        for ((icon, label, enabled), width) in buttons.into_iter().zip(widths) {
            let id = ui.id().with(("mission", icon));
            let response = if alone(label) {
                let at = Pos2::new(x, bar.center().y - ICON_BUTTON / 2.0);
                let place = Rect::from_min_size(at, Vec2::splat(ICON_BUTTON));
                icon_button(ui, place, id, icon, label, enabled)
            } else {
                let button = Button::new(label, Look::Outline)
                    .icon(icon)
                    .enabled(enabled);
                button.show(ui, Pos2::new(x, bar.center().y - BUTTON / 2.0).round(), id)
            };
            if response.clicked() && enabled {
                clicked = Some(label);
            }
            x += width;
        }
        if goes_back {
            self.close_mission();
            return;
        }
        let (Some(label), Some(mission)) = (clicked, mission) else {
            return;
        };
        let set = |state| {
            let id = mission.id.clone();
            Call::Mission(Ask::Set { id, state })
        };
        match label {
            "Pause" => self.ask_bot(set(Going::Paused)),
            "Resume" => self.ask_bot(set(Going::Active)),
            "Change" => self.change_mission(mission),
            "End" => self.confirm_final(Final::End),
            _ => self.confirm_final(Final::Erase),
        }
    }

    fn confirm_final(&mut self, what: Final) {
        if let Some(open) = &mut self.bot.mission {
            open.confirming = Some(what);
        }
    }

    pub(super) fn mission_body(
        &mut self,
        ui: &mut Ui,
        body: Rect,
        state: &State,
        mission: Option<&Mission>,
    ) {
        let (Some(open), Some(mission)) = (&self.bot.mission, mission) else {
            let blank = Blank {
                icon: "target",
                title: "Loading\u{2026}",
                text: "",
                buttons: &[],
            };
            blank.show(ui, body);
            return;
        };
        let now = self.now;
        let page = &open.page;
        let rows = rows(page, mission, now);
        let judge = self.judge();
        let listens = self.bot_listens();
        // What it says yes to is what was there to be read.
        let read = (&mission.id, format!("{:?}{judge:?}", page.shown()));
        let ready = takes_presses(ui.ctx(), "bot-mission", read);
        let asks = |wanted: &dyn Fn(&Ask) -> bool| {
            let of = |call: &Call| matches!(call, Call::Mission(ask) if ask.mission() == Some(&mission.id) && wanted(ask));
            self.bot.is_asking(of)
        };
        let drawing = Drawing {
            mission,
            page,
            judge: &judge,
            most: page.asked().and_then(|asked| asked.most.as_ref()),
            paused: state.paused,
            may: listens
                && !asks(&|ask| {
                    !ask.only_reads() && !matches!(ask, Ask::Correct { .. } | Ask::EraseItem { .. })
                }),
            listens,
            ready,
            now,
        };
        let changing = |id: u64| {
            asks(
                &|ask| matches!(ask, Ask::Correct { item, .. } | Ask::EraseItem { item, .. } if *item == id),
            )
        };
        let keys: Vec<Id> = rows.iter().map(key).collect();
        let guess = |place: usize| match &rows[place] {
            Row::About(_) => Guess {
                height: 150.0,
                stops: true,
            },
            Row::Page | Row::Model | Row::Longer(_) => Guess {
                height: 180.0,
                stops: true,
            },
            Row::Heading(..) => Guess {
                height: HEADING,
                stops: true,
            },
            Row::Item(..) => Guess {
                height: 84.0,
                stops: true,
            },
            Row::Entry(_) => Guess {
                height: 28.0,
                stops: false,
            },
            Row::Says(..) => Guess {
                height: 28.0,
                stops: false,
            },
            Row::Failed(..) | Row::More(..) => Guess {
                height: 44.0,
                stops: true,
            },
        };
        let listing = Listing {
            name: "The mission",
            from_end: false,
            widest: WIDEST,
        };
        let mut act = None;
        ui.push_id(&mission.id, |ui| {
            listing.show(ui, body, &keys, guess, |ui, place, at, width| {
                match &rows[place] {
                    Row::About(asked) => drawing.about(ui, at, width, *asked, &mut act),
                    Row::Page => drawing.shows_now(ui, at, width, &mut act),
                    Row::Model => drawing.judges(ui, at, width, &mut act),
                    Row::Longer(end) => drawing.longer(ui, at, width, *end, &mut act),
                    Row::Heading(part, is_open, count) => {
                        heading(ui, at, width, *part, *is_open, *count, &mut act)
                    }
                    Row::Item(_, item) => {
                        let may = listens && !changing(item.id);
                        drawing.item(ui, at, width, item, may, &mut act)
                    }
                    Row::Entry(entry) => entry_row(ui, at, width, entry, now),
                    Row::Says(_, text) => {
                        let look = small(theme::muted_foreground());
                        8.0 + words(
                            ui,
                            "says",
                            at + Vec2::new(ASIDE, 0.0),
                            text,
                            look,
                            width - ASIDE,
                            4,
                        )
                    }
                    Row::Failed(_, why) => {
                        let text = format!("Could not read this. {why}");
                        failed(ui, at, width, &text, listens, &mut act, Act::Retry)
                    }
                    Row::More(part, goes_on) => {
                        let label = if *goes_on {
                            "Loading\u{2026}"
                        } else {
                            "Show 50 more"
                        };
                        let button = Button::new(label, Look::Outline).enabled(listens && !goes_on);
                        let at = at + Vec2::new(ASIDE, 4.0);
                        if button.show(ui, at, ui.id().with("more")).clicked() {
                            act = Some(Act::Further(part.standing()));
                        }
                        BUTTON + 16.0
                    }
                }
            });
        });
        if let Some(act) = act {
            self.mission_act(act);
        }
    }

    fn mission_act(&mut self, act: Act) {
        let Some(open) = &mut self.bot.mission else {
            return;
        };
        match act {
            Act::Toggle(Some(standing)) => open.page.toggle(&standing),
            Act::Toggle(None) => open.page.toggle_journal(),
            Act::Further(Some(standing)) => open.page.go_further(&standing),
            Act::Further(None) => open.page.go_further_in_the_journal(),
            Act::Retry => open.page.retry(),
            Act::LookAgain => open.page.look_again(),
            Act::Keep => match open.page.keep(self.now) {
                Some(ask) => self.ask_bot(Call::Mission(ask)),
                None => self.notify(crate::ui::toasts::Kind::Info, READ_AGAIN),
            },
            Act::Judges => self.bot.readers = Readers::Unasked,
            Act::Settings => self.open_bot_settings(),
            Act::Open(url) => self.browse(&url),
            Act::Ask(ask) => self.ask_bot(Call::Mission(ask)),
            Act::Confirm(what) => open.confirming = Some(what),
        }
        // What it opens is asked for by the next frame.
        if let Some(ctx) = &self.egui_ctx {
            ctx.request_repaint();
        }
    }

    /// Asks before what cannot be taken back.
    pub(super) fn mission_confirm(&mut self, ui: &mut Ui, mission: Option<&Mission>) {
        let listens = self.bot_listens();
        let open = self.bot.mission.as_mut().zip(mission);
        let Some((open, mission)) = open else {
            return;
        };
        let Some(what) = open.confirming.clone() else {
            return;
        };
        let (title, about, label) = match &what {
            Final::End => (
                "End this mission?".to_owned(),
                "It looks no more, for good. What it found stays here until you erase it.".to_owned(),
                "End it",
            ),
            Final::Erase => (
                format!("Erase \u{201c}{}\u{201d}?", mission.title),
                "What was asked, what it found and what it told you are erased from the server. This cannot \
                 be undone."
                    .to_owned(),
                "Erase it",
            ),
            Final::EraseItem(_, title) => (
                "Erase this item?".to_owned(),
                format!(
                    "\u{201c}{title}\u{201d} is erased, with what was read and said of it. It is not shown again, \
                     even while the list has it."
                ),
                "Erase it",
            ),
        };
        let screen = ui.ctx().content_rect();
        let Some(said) = confirm(ui, screen, &title, &about, label) else {
            return;
        };
        open.confirming = None;
        if said == Said::Close {
            return;
        }
        let id = mission.id.clone();
        let ask = match what {
            Final::End => Ask::Set {
                id,
                state: Going::Ended,
            },
            Final::Erase => Ask::Erase(id),
            Final::EraseItem(item, _) => Ask::EraseItem { id, item },
        };
        if listens {
            self.ask_bot(Call::Mission(ask));
        } else {
            let text = "Not connected: nothing was erased nor ended. Try again once the connection is back.";
            self.notify(crate::ui::toasts::Kind::Warning, text);
        }
    }
}

impl Part<'_> {
    fn standing(self) -> Option<Standing> {
        match self {
            Self::Items(standing) => Some(standing.clone()),
            Self::Journal => None,
        }
    }

    fn label(&self) -> &str {
        match self {
            Self::Items(standing) => standing.label(),
            Self::Journal => "Journal",
        }
    }
}

fn key(row: &Row) -> Id {
    match row {
        Row::About(_) => Id::new("mission-about"),
        Row::Page => Id::new("mission-page"),
        Row::Model => Id::new("mission-model"),
        Row::Longer(_) => Id::new("mission-longer"),
        Row::Heading(part, ..) => Id::new(("mission-part", part.label())),
        Row::Item(standing, item) => Id::new(("mission-item", standing.label(), item.id)),
        Row::Entry(entry) => Id::new(("mission-entry", entry.id)),
        Row::Says(id, _) => id.with("says"),
        Row::Failed(id, _) => id.with("failed"),
        Row::More(part, _) => Id::new(("mission-more", part.label())),
    }
}

/// All that the page tells, from the top down.
fn rows<'a>(page: &'a Page, mission: &Mission, now: DateTime<Utc>) -> Vec<Row<'a>> {
    let mut rows = vec![Row::About(page.asked())];
    if !mission.can_be_read() {
        return rows;
    }
    if let Some(why) = page.failure() {
        rows.push(Row::Failed(Id::new("mission-asked"), why));
    }
    if mission.asks_about_its_page() {
        rows.push(Row::Page);
    }
    if mission.lacks_its_model() {
        rows.push(Row::Model);
    }
    if let Some(end) = mission.longer(now) {
        rows.push(Row::Longer(end));
    }
    let counts = mission.counts.unwrap_or_default();
    for (standing, shelf) in page.sections() {
        let part = Part::Items(standing);
        let count = counts.of(standing);
        // The parts that are empty most of the time show once they hold something.
        if count == 0
            && shelf.rows.is_empty()
            && matches!(standing, Standing::Unjudged | Standing::Waiting)
        {
            continue;
        }
        rows.push(Row::Heading(part, shelf.is_open, Some(count)));
        let none = match standing {
            Standing::Suits => "Nothing yet.",
            _ => "Nothing.",
        };
        fill(&mut rows, part, shelf, none, |item| {
            Row::Item(standing, item)
        });
    }
    let journal = page.journal();
    rows.push(Row::Heading(Part::Journal, journal.is_open, None));
    fill(
        &mut rows,
        Part::Journal,
        journal,
        "Nothing yet.",
        Row::Entry,
    );
    rows
}

/// The lines of an open part, under its heading.
fn fill<'a, T: Clone>(
    rows: &mut Vec<Row<'a>>,
    part: Part<'a>,
    shelf: &'a Shelf<T>,
    none: &'static str,
    row: impl Fn(&'a T) -> Row<'a>,
) {
    if !shelf.is_open {
        return;
    }
    let id = Id::new(("mission-part", part.label()));
    if let Some(why) = &shelf.failure {
        rows.push(Row::Failed(id, why));
    } else if shelf.is_unread() {
        rows.push(Row::Says(id, "Loading\u{2026}"));
    } else if shelf.rows.is_empty() {
        rows.push(Row::Says(id, none));
    }
    rows.extend(shelf.rows.iter().map(row));
    if shelf.has_more {
        rows.push(Row::More(part, shelf.goes_on()));
    }
    if shelf.is_cut {
        rows.push(Row::Says(id.with("cut"), TOO_MANY));
    }
}

/// What the lines of the page are drawn from.
struct Drawing<'a> {
    mission: &'a Mission,
    page: &'a Page,
    judge: &'a Judged,
    most: Option<&'a Amount>,
    /// The whole Bot is.
    paused: bool,
    /// Something can be asked of the mission now.
    may: bool,
    listens: bool,
    /// What asks for a yes was there long enough to be read.
    ready: bool,
    now: DateTime<Utc>,
}

impl Drawing<'_> {
    /// What was asked of it, and how it stands.
    fn about(
        &self,
        ui: &mut Ui,
        at: Pos2,
        width: f32,
        asked: Option<&Asked>,
        act: &mut Option<Act>,
    ) -> f32 {
        let muted = theme::muted_foreground();
        let when = |time: DateTime<Utc>| moment(time, self.now);
        let mut y = at.y + 16.0;
        let stands = self.mission.stands(self.paused, &when);
        let color = match stands.is_wrong {
            true => theme::warning_foreground(),
            false => theme::foreground(),
        };
        let mut left = at.x;
        if stands.is_wrong {
            let sign = Rect::from_min_size(Pos2::new(left, y + 3.0), Vec2::splat(14.0));
            theme::paint_icon(ui, "triangle-alert", sign, 14.0, color);
            left += 20.0;
        }
        let look = (font(13.0, Weight::Medium), color);
        let room = at.x + width - left;
        y += words(
            ui,
            "stands",
            Pos2::new(left, y),
            &stands.says,
            look,
            room,
            6,
        ) + 4.0;
        let mut say = |ui: &Ui, id: &str, text: &str, look, rows| {
            y += words(ui, id, Pos2::new(at.x, y), text, look, width, rows) + 4.0;
        };
        if let Some(near) = &self.mission.near {
            say(ui, "near", near, small(theme::warning_foreground()), 4);
        }
        let Some(asked) = asked else {
            return y + 8.0 - at.y;
        };
        let counts = self.mission.counts.unwrap_or_default();
        say(ui, "pace", &asked.pace(counts), small(muted), 3);
        let look = (font(14.0, Weight::Regular), theme::foreground());
        say(ui, "question", &asked.question, look, 12);
        if !asked.keep_in_mind.is_empty() {
            let mind = format!("To keep in mind: {}", asked.keep_in_mind.join(" \u{b7} "));
            say(ui, "in-mind", &mind, small(muted), 8);
        }
        let ends = asked.ends_at.with_timezone(&Local).format("%-d %B %Y");
        let verb = if self.mission.has_ended() {
            "Was to end"
        } else {
            "Ends"
        };
        let most = match &asked.most {
            Some(most) => format!("{} at most \u{b7} ", most.said()),
            None => String::new(),
        };
        let terms = format!("{most}{verb} on {ends} \u{b7} Judged by {}", asked.model);
        say(ui, "terms", &terms, small(muted), 3);
        y += 4.0;
        let button = Button::new("Open the list", Look::Outline).icon("external-link");
        let response = button.show(ui, Pos2::new(at.x, y), ui.id().with("open-list"));
        if response.on_hover_text(&asked.url).clicked() {
            *act = Some(Act::Open(asked.url.clone()));
        }
        y + BUTTON + 12.0 - at.y
    }

    /// Buttons side by side from `at` on, under one another where they have no room.
    fn buttons(
        &self,
        ui: &mut Ui,
        at: Pos2,
        width: f32,
        buttons: Vec<(Button, Act)>,
        act: &mut Option<Act>,
    ) -> f32 {
        let (mut x, mut y) = (at.x, at.y);
        for (button, does) in buttons {
            let own = button.width(ui);
            if x > at.x && x + own > at.x + width {
                (x, y) = (at.x, y + BUTTON + 6.0);
            }
            let id = ui.id().with(("button", button.label));
            let enabled = button.enabled;
            let ready = self.ready || !enabled;
            if request_wait::button(ui, ready, |ui| button.show(ui, Pos2::new(x, y), id)) && enabled
            {
                *act = Some(does);
            }
            x += own + 6.0;
        }
        y + BUTTON - at.y
    }

    /// What its page shows now, for the person to say whether that is still its list.
    fn shows_now(&self, ui: &mut Ui, at: Pos2, width: f32, act: &mut Option<Act>) -> f32 {
        let muted = theme::muted_foreground();
        let mut height = 8.0;
        height += flowing(ui, at + Vec2::new(0.0, height), width, |ui| {
            crate::ui::scheduled_tasks::parts::note(ui, OTHER, 13.0, muted);
            ui.add_space(8.0);
            match self.page.shown() {
                Shown::Unasked | Shown::Asked => {
                    crate::ui::scheduled_tasks::parts::note(
                        ui,
                        "Reading the page\u{2026}",
                        13.0,
                        muted,
                    );
                }
                Shown::Read(read) => shown(ui, read),
                Shown::Failed(why) => {
                    let text = format!("The page could not be read. {why}");
                    crate::ui::scheduled_tasks::parts::warning(ui, &text);
                }
            }
        });
        height += 12.0;
        let is_a_list = matches!(self.page.shown(), Shown::Read(read) if read.is_a_list());
        let keep = Button::new(KEEP, Look::Primary).enabled(self.may && is_a_list);
        let end = Button::new("End the mission", Look::Outline).enabled(self.may);
        let mut buttons = vec![(keep, Act::Keep), (end, Act::Confirm(Final::End))];
        if matches!(self.page.shown(), Shown::Read(_) | Shown::Failed(_)) {
            let again = Button::new("Read it again", Look::Outline).enabled(self.listens);
            buttons.push((again, Act::LookAgain));
        }
        height += self.buttons(ui, at + Vec2::new(0.0, height), width, buttons, act);
        height + 16.0
    }

    /// The Bot's model of now, to say yes to.
    fn judges(&self, ui: &mut Ui, at: Pos2, width: f32, act: &mut Option<Act>) -> f32 {
        let muted = theme::muted_foreground();
        let mut height = 8.0;
        height += flowing(ui, at + Vec2::new(0.0, height), width, |ui| {
            if matches!(self.judge, Judged::By(_)) {
                crate::ui::scheduled_tasks::parts::note(ui, MODEL, 13.0, muted);
                ui.add_space(8.0);
            }
            who_judges(ui, self.judge);
        });
        height += 12.0;
        let mut buttons = Vec::new();
        let label;
        match self.judge {
            Judged::Loading => return height,
            Judged::By(judge) => {
                label = format!("Have {} judge", judge.says);
                let may = self.may && judge.refusal.is_none();
                let ask = Ask::with_model(&self.mission.id, &judge.instance, &judge.model);
                buttons.push((
                    Button::new(&label, Look::Primary).enabled(may),
                    Act::Ask(ask),
                ));
            }
            Judged::Failed(_) => {
                let again = Button::new(TRY_AGAIN, Look::Outline).enabled(self.listens);
                buttons.push((again, Act::Judges));
            }
            Judged::Nobody => {}
        }
        let settings = Button::new("Bot settings", Look::Outline).named("Choose the Bot's model");
        buttons.push((settings.enabled(self.listens), Act::Settings));
        height += self.buttons(ui, at + Vec2::new(0.0, height), width, buttons, act);
        height + 16.0
    }

    /// Its end is near, and can be put off.
    fn longer(
        &self,
        ui: &mut Ui,
        at: Pos2,
        width: f32,
        end: DateTime<Utc>,
        act: &mut Option<Act>,
    ) -> f32 {
        let day = |time: DateTime<Utc>| time.with_timezone(&Local).format("%-d %B %Y").to_string();
        let ends = self.mission.ends_at.map(day).unwrap_or_default();
        let text = format!(
            "This mission ends on {ends}. It can go on until {}.",
            day(end)
        );
        let look = (font(13.0, Weight::Regular), theme::foreground());
        let mut height = 8.0;
        height += words(
            ui,
            "ends",
            at + Vec2::new(0.0, height),
            &text,
            look,
            width,
            4,
        ) + 8.0;
        let button = Button::new("Three more months", Look::Outline).enabled(self.may);
        let ask = Ask::until(&self.mission.id, end);
        let buttons = vec![(button, Act::Ask(ask))];
        height += self.buttons(ui, at + Vec2::new(0.0, height), width, buttons, act);
        height + 12.0
    }

    /// One thing that the list showed, why it stands there, and what to say of it.
    fn item(
        &self,
        ui: &mut Ui,
        at: Pos2,
        width: f32,
        item: &Item,
        may: bool,
        act: &mut Option<Act>,
    ) -> f32 {
        let muted = theme::muted_foreground();
        let id = || self.mission.id.clone();
        let named = |label: &str| format!("{label}, {}", item.title);
        let (open, refuse, keep) = (
            named("Open"),
            named("Not this one"),
            named("This one suits"),
        );
        let mut buttons = Vec::new();
        if let Some(url) = &item.url {
            let button = Button::new("Open", Look::Outline)
                .icon("external-link")
                .named(&open);
            buttons.push((button, Act::Open(url.clone())));
        }
        let correct = |suits| {
            Act::Ask(Ask::Correct {
                id: id(),
                item: item.id,
                suits,
            })
        };
        if !item.suits() && item.corrected != Some(true) {
            let button = Button::new("This one suits", Look::Outline).named(&keep);
            buttons.push((button.enabled(may), correct(true)));
        }
        if item.standing != Standing::Others && item.corrected != Some(false) {
            let button = Button::new("Not this one", Look::Outline).named(&refuse);
            buttons.push((button.enabled(may), correct(false)));
        }
        let own: f32 = buttons
            .iter()
            .map(|(button, _)| button.width(ui) + 6.0)
            .sum();
        let own = own + BUTTON;
        let beside = width >= BESIDE;
        let left = at.x + ASIDE;
        let room = at.x + width - left - if beside { own + 12.0 } else { 0.0 };
        let faded = item.left_at.is_some();
        let strong = theme::alpha(theme::foreground(), if faded { 0.7 } else { 1.0 });
        let mut y = at.y + 8.0;
        let mut say = |ui: &Ui, id: &str, text: &str, look, rows| {
            y += words(ui, id, Pos2::new(left, y), text, look, room, rows) + 2.0;
        };
        say(
            ui,
            "title",
            &item.title,
            (font(14.0, Weight::Medium), strong),
            2,
        );
        if !item.about.is_empty() {
            say(
                ui,
                "about",
                &item.about,
                (font(13.0, Weight::Regular), strong),
                3,
            );
        }
        if let Some(why) = item.why(self.most) {
            say(
                ui,
                "why",
                &why,
                small(theme::alpha(theme::foreground(), 0.8)),
                5,
            );
        }
        let when = |time: DateTime<Utc>| moment(time, self.now);
        say(ui, "seen", &item.seen(&when), small(muted), 3);
        let (mut x, top) = match beside {
            true => (at.x + width - own, at.y + 6.0),
            false => (left, y + 4.0),
        };
        for (button, does) in buttons {
            let id = ui.id().with(("button", button.label));
            let (own, enabled) = (button.width(ui), button.enabled);
            if button.show(ui, Pos2::new(x, top), id).clicked() && enabled {
                *act = Some(does);
            }
            x += own + 6.0;
        }
        let place = Rect::from_min_size(Pos2::new(x, top), Vec2::splat(BUTTON));
        let erase = named("Erase");
        if icon_button(ui, place, ui.id().with("erase"), "trash-2", &erase, may).clicked() {
            *act = Some(Act::Confirm(Final::EraseItem(item.id, item.title.clone())));
        }
        let bottom = if beside {
            y.max(top + BUTTON)
        } else {
            top + BUTTON
        };
        bottom + 8.0 - at.y
    }
}

/// The name of a part, which opens and closes it, and how much it holds.
fn heading(
    ui: &mut Ui,
    at: Pos2,
    width: f32,
    part: Part,
    is_open: bool,
    count: Option<u64>,
    act: &mut Option<Act>,
) -> f32 {
    let label = match count {
        Some(count) => format!("{} ({count})", part.label()),
        None => part.label().to_owned(),
    };
    let place = Rect::from_min_size(at + Vec2::new(0.0, 8.0), Vec2::new(width, 28.0));
    let response = ui.interact(place, ui.id().with("heading"), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::CollapsingHeader, true, &label));
    ui.ctx()
        .accesskit_node_builder(response.id, |node| node.set_expanded(is_open));
    if response.hovered() {
        let radius = theme::CONTROL_RADIUS;
        ui.painter()
            .rect_filled(place, radius, theme::overlay(0.04));
    }
    let icon = if is_open {
        "chevron-down"
    } else {
        "chevron-right"
    };
    let sign = Rect::from_min_size(place.min + Vec2::new(4.0, 7.0), Vec2::splat(14.0));
    theme::paint_icon(ui, icon, sign, 14.0, theme::muted_foreground());
    let words = Rect::from_min_max(place.min + Vec2::new(ASIDE, 0.0), place.max);
    widgets::text_in(
        ui,
        words,
        &label,
        font(13.0, Weight::SemiBold),
        theme::foreground(),
    );
    show_focus(ui, &response, place, theme::CONTROL_RADIUS);
    if response.clicked() {
        *act = Some(Act::Toggle(part.standing()));
    }
    HEADING
}

fn entry_row(ui: &Ui, at: Pos2, width: f32, entry: &Entry, now: DateTime<Utc>) -> f32 {
    let look = small(theme::muted_foreground());
    let when = entry.at.map(|at| moment(at, now)).unwrap_or_default();
    let own = widgets::text_width(ui, &when, look.0.clone()).ceil() + 1.0;
    let hour = Pos2::new(at.x + width - own, at.y + 4.0);
    words(ui, "when", hour, &when, look.clone(), own, 1);
    let room = width - ASIDE - own - 12.0;
    let look = (look.0, theme::foreground());
    words(
        ui,
        "says",
        at + Vec2::new(ASIDE, 4.0),
        &entry.says,
        look,
        room,
        6,
    ) + 8.0
}

fn failed(
    ui: &mut Ui,
    at: Pos2,
    width: f32,
    text: &str,
    may: bool,
    act: &mut Option<Act>,
    does: Act,
) -> f32 {
    let look = small(theme::warning_foreground());
    let height = words(
        ui,
        "failed",
        at + Vec2::new(ASIDE, 6.0),
        text,
        look,
        width - ASIDE,
        5,
    ) + 12.0;
    let button = Button::new(TRY_AGAIN, Look::Outline).enabled(may);
    if button
        .show(ui, at + Vec2::new(ASIDE, height), ui.id().with("again"))
        .clicked()
        && may
    {
        *act = Some(does);
    }
    height + BUTTON + 8.0
}
