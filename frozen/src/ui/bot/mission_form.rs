//! The dialog that has the Bot follow a list for the person, or changes what a mission asks.
//! `pluto_core::bot::mission_form` holds what is open and says what is to be sent; here it is drawn.
//!
//! The model is the Bot's: without one no mission starts, and the form leads to the Bot's settings, which
//! open over it.

use chrono::Local;
use eframe::egui::{Context, Id, Pos2, Rect, Ui, Vec2};
use pluto_core::bot::Call;
use pluto_core::bot::draft::{LONGEST_TITLE, duration};
use pluto_core::bot::mission::{Ask, ListRead, Mission, SENT};
use pluto_core::bot::mission_draft::{Draft, LONGEST_QUESTION, LONGEST_SENTENCE, MOST_SENTENCES};
pub(super) use pluto_core::bot::mission_form::NEW_MISSION;
use pluto_core::bot::mission_form::{
    Answered, Around, Does, Heard, Judged, MissionForm, NO_MODEL, Sends, Step,
};
use pluto_core::bot::wakes::{self, Wakes};
use serde_json::{Value, json};

use super::form::return_in;
use super::parts::{small, words};
use super::{PREFIX, READERS};
use crate::app::App;
use crate::theme::{self, Weight, font};
use crate::ui::forge::{Choice, Choices, Choosing, Chose};
use crate::ui::request_wait::takes_presses;
use crate::ui::scheduled_tasks::parts::{
    CONTROL, Dialog, Field, GAP, Said, label, labeled, line, note, pair, select, text_area,
    toggles, trigger, warning,
};

const ADDRESS: &str = "bot-mission-address";
const QUESTION: &str = "bot-mission-question";
const AMOUNT: &str = "bot-mission-amount";
const DAY: &str = "bot-mission-day";
const TITLE: &str = "bot-mission-title";
const SENTENCES: &str = "bot-mission-sentences";
const CURRENCY: &str = "bot-mission-currency";
const EVERY: &str = "bot-mission-every";
/// The lines that are typed in.
const LINES: [&str; 4] = [ADDRESS, AMOUNT, DAY, TITLE];

/// The form, and what the window shows over it.
pub(super) struct OpenForm {
    pub(super) form: MissionForm,
    /// The list of the currencies, while it is open: they are too many for a menu.
    currencies: Option<Choices>,
}

impl App {
    /// The form of a new mission.
    pub(super) fn open_new_mission(&mut self) {
        let now = self.now.with_timezone(&Local).naive_local();
        self.open_mission_form(MissionForm::new(Draft::new(now)));
    }

    pub(super) fn open_mission_form(&mut self, form: MissionForm) {
        self.open_menu = None;
        self.bot.judges.forget();
        self.bot.mission_form = Some(Box::new(OpenForm {
            form,
            currencies: None,
        }));
    }

    /// The model that the Bot may wake.
    fn bot_wakes(&self) -> Option<&Wakes> {
        let settings = self.bot.state.as_ref()?.settings.as_ref()?;
        settings.wakes.as_ref()
    }

    /// Asks which models can judge, when that is to be asked.
    pub(super) fn ask_for_judges(&mut self) {
        let wakes = self.bot_wakes().cloned();
        let listens = self.bot_listens();
        if self.bot.judges.ask(wakes.as_ref(), listens) {
            self.send_request(format!("{PREFIX}{READERS}"), wakes::READERS, json!({}));
        }
    }

    pub(super) fn judge(&self) -> Judged {
        self.bot.judges.judged(self.bot_wakes())
    }

    /// The answer to the request that the form waits for.
    pub(super) fn mission_form_answered(&mut self, ask: &Ask, result: &Result<Value, String>) {
        let Some(open) = &mut self.bot.mission_form else {
            return;
        };
        match open.form.answered(ask, result, self.now) {
            Answered::Stays => {}
            Answered::Refused => {
                if let Some(open) = &mut self.bot.mission {
                    open.page.retry();
                }
            }
            Answered::Closes => self.bot.mission_form = None,
            Answered::Made(id) => {
                self.bot.mission_form = None;
                self.open_mission(&id);
            }
        }
    }

    /// What is around the form, `judge` being who judges.
    fn around_mission<'a>(&'a self, judge: &'a Judged) -> Around<'a> {
        Around {
            state: self.bot.state.as_deref(),
            listens: self.bot_listens(),
            judge,
            page: self.bot.mission.as_ref().map(|open| &open.page),
        }
    }

    pub(super) fn mission_form_dialog(&mut self, ui: &mut Ui) {
        // The settings were opened from it.
        if self.bot.settings.is_some() {
            return;
        }
        let Some(mut open) = self.bot.mission_form.take() else {
            return;
        };
        let OpenForm { form, currencies } = &mut *open;
        let heard = self.follow_mission(ui.ctx(), form);
        if heard == Heard::AsTyped {
            return;
        }
        if let Some(currencies) = currencies {
            currencies.keys(ui);
        }
        self.ask_for_judges();
        let judge = self.judge();
        let shows = form.shows(&self.around_mission(&judge));
        // The yes is to what is there to be read, the model and its price too.
        let asked = (form.read.is_some(), format!("{:?}{judge:?}", form.read));
        let ready = takes_presses(ui.ctx(), "bot-mission-read", asked) || form.read.is_none();
        let is_yes = shows.step == Step::Read && shows.does == Does::Send;
        let mut menu = self.open_menu.take();
        let dialog = Dialog {
            id: "bot-mission-form",
            page: match shows.step {
                Step::Read => "read",
                Step::Edit => "edit",
                Step::New => "new",
            },
            title: shows.title,
            about: shows.about,
            width: 560.0,
            closes: shows.can_close,
            covered: menu.is_some() || currencies.is_some(),
            notice: shows.notice.as_deref(),
            problem: shows.problem.as_deref(),
            buttons: [
                match shows.step {
                    Step::Read if heard != Heard::Unsure => ("Back", shows.can_go_back),
                    _ => ("Cancel", shows.can_close),
                },
                (shows.button, shows.can_press && (ready || !is_yes)),
            ],
        };
        let screen = ui.ctx().content_rect();
        let sends = dialog.buttons[1].1 && !dialog.covered && return_in(ui, &LINES);
        let mut chooses = None;
        let said = dialog.show(ui, screen, |ui| {
            if shows.is_sending {
                ui.disable();
            }
            Some(match form.read.clone() {
                Some(read) => agreement(ui, &mut form.draft, &read, &judge),
                None => fields(ui, &mut form.draft, &mut menu, &mut chooses),
            })
        });
        self.open_menu = menu;
        if let Some(place) = chooses {
            *currencies = match currencies.take() {
                Some(_) => None,
                None => Some(Choices::onwards_from(place, Id::new(CURRENCY))),
            };
        }
        choose_currency(ui, &mut form.draft, currencies);
        match said.or(sends.then_some(Said::Button(1))) {
            Some(Said::Button(0)) if shows.can_go_back => form.go_back(),
            Some(Said::Close | Said::Button(0)) => return,
            Some(Said::Button(_)) => match shows.does {
                Does::ChooseModel => self.open_bot_settings(),
                Does::AskJudges => self.bot.judges.forget(),
                Does::ReadMission => {
                    if let Some(open) = &mut self.bot.mission {
                        open.page.retry();
                    }
                }
                Does::Send => match form.send(&self.around_mission(&judge), self.now, &Local) {
                    Sends::Nothing => return,
                    Sends::Refused => {}
                    // The form takes what the mission is in the next frame.
                    Sends::LeavesTheAddress => {
                        ui.memory_mut(|memory| memory.surrender_focus(Id::new(ADDRESS)));
                        ui.ctx().request_repaint();
                    }
                    Sends::Ask(ask) => {
                        self.ask_bot(Call::Mission(ask));
                        form.sending = Some(self.bot.sent);
                    }
                },
            },
            None => {}
        }
        self.bot.mission_form = Some(open);
    }

    /// Has the form follow its mission, whose page opens for that: what is asked of one is known by it.
    fn follow_mission(&mut self, ctx: &Context, form: &mut MissionForm) -> Heard {
        let state = self.bot.state.as_ref();
        let mission = state.and_then(|state| form.mission(state)).cloned();
        if let Some(mission) = &mission {
            let open = self.bot.mission.as_ref();
            if open.is_none_or(|open| open.page.id != mission.id) {
                self.open_mission(&mission.id);
            }
        }
        let page = self.bot.mission.as_ref().map(|open| &open.page);
        let is_typing = ctx.memory(|memory| memory.has_focus(Id::new(ADDRESS)));
        form.follow(mission.as_ref(), page, is_typing, self.now, &Local)
    }

    /// The form that changes `mission`, once what was asked of it is known.
    pub(super) fn change_mission(&mut self, mission: &Mission) {
        let open = self.bot.mission.as_ref();
        if let Some(asked) = open.and_then(|open| open.page.asked()) {
            let draft = Draft::of(mission, asked, &Local);
            self.open_mission_form(MissionForm::new(draft));
        }
    }
}

fn field<'a>(id: &str, name: &'a str, example: &'a str) -> Field<'a> {
    Field {
        id: Id::new(id),
        name,
        example,
        secret: false,
    }
}

fn name(ui: &mut Ui, draft: &mut Draft) -> Id {
    let title = field(TITLE, "Name", "Flat in Lyon");
    let hint = format!("{LONGEST_TITLE} characters at most");
    labeled(ui, title.name, &hint, &title, &mut draft.title);
    title.id
}

/// The list of the currencies, over the form.
fn choose_currency(ui: &mut Ui, draft: &mut Draft, open: &mut Option<Choices>) {
    let Some(mut choices) = open.take() else {
        return;
    };
    let sought = choices.query().trim().to_lowercase();
    let known = draft.currencies().into_iter();
    let known = known.filter(|(_, name)| name.to_lowercase().contains(&sought));
    let (currencies, rows): (Vec<String>, Vec<Choice>) = known
        .map(|(currency, name)| {
            let choice = Choice {
                name: name.to_owned(),
                ..Choice::default()
            };
            (currency.to_owned(), choice)
        })
        .unzip();
    let offer = Choosing {
        title: "Its currency",
        hint: Some("Search currencies\u{2026}"),
        nested: false,
        rows: &rows,
        note: rows.is_empty().then_some("No currency is named so."),
    };
    match choices.show(ui, &offer) {
        Chose::Closed => return,
        Chose::Row(row) => {
            if let Some(currency) = currencies.get(row) {
                draft.currency = currency.clone();
            }
            choices.release(ui);
            return;
        }
        Chose::Typed => ui.ctx().request_repaint(),
        Chose::Nothing | Chose::Back => {}
    }
    *open = Some(choices);
}

/// What is asked, from the top down. Returns the first field, where the keyboard begins; `chooses` is
/// where the list of the currencies opens, once it is asked for.
fn fields(
    ui: &mut Ui,
    draft: &mut Draft,
    open: &mut Option<String>,
    chooses: &mut Option<Rect>,
) -> Id {
    let muted = theme::muted_foreground();
    let first = match draft.editing() {
        Some(_) => name(ui, draft),
        None => {
            let address = field(
                ADDRESS,
                "Address of the list",
                "https://example.org/flats?rooms=2",
            );
            let hint = "with its search and its filters";
            labeled(ui, address.name, hint, &address, &mut draft.address);
            // One that is there already is not being typed.
            match draft.address.trim() {
                "" => address.id,
                _ => Id::new(QUESTION),
            }
        }
    };
    ui.add_space(GAP);
    let asked = "What you look for";
    label(ui, asked, &format!("{LONGEST_QUESTION} characters at most"));
    let example = "Two rooms or more, not on the ground floor";
    text_area(
        ui,
        Id::new(QUESTION),
        asked,
        example,
        84.0,
        &mut draft.question,
    );
    ui.add_space(GAP);
    pair(ui, |ui, index| match index {
        0 => {
            let amount = field(AMOUNT, "Amount at most", "900");
            labeled(ui, amount.name, "optional", &amount, &mut draft.amount);
        }
        _ => {
            label(ui, "Its currency", "");
            let place = line(ui, CONTROL);
            let known = draft.currencies();
            let now = known.iter().find(|(one, _)| *one == draft.currency);
            let now = now.map_or("", |(_, name)| name);
            if trigger(ui, place, Id::new(CURRENCY), "Its currency", now, None) {
                *chooses = Some(place);
            }
        }
    });
    ui.add_space(6.0);
    let about = "A price in another currency is never converted: the item is then to check.";
    note(ui, about, 12.0, muted);
    ui.add_space(GAP);
    pair(ui, |ui, index| match index {
        0 => {
            label(ui, "Look every", "15 minutes to a week");
            let place = line(ui, CONTROL);
            let times = draft.times();
            let names: Vec<String> = times.iter().map(|time| duration(*time)).collect();
            let choices: Vec<_> = names
                .iter()
                .zip(&times)
                .map(|(name, time)| (name.as_str(), *time == draft.minutes))
                .collect();
            let now = duration(draft.minutes);
            if let Some(picked) = select(ui, place, open, EVERY, "Look every", &now, &choices) {
                draft.minutes = times[picked];
            }
        }
        _ => {
            let day = field(DAY, "Last day", "2027-03-30");
            labeled(ui, day.name, "year-month-day", &day, &mut draft.day);
        }
    });
    ui.add_space(GAP);
    label(ui, "Readings by the model", "at most, in 24 hours");
    let limits = draft.limits();
    let names: Vec<String> = limits.iter().map(u64::to_string).collect();
    let choices: Vec<_> = names
        .iter()
        .zip(&limits)
        .map(|(name, limit)| (name.as_str(), *limit == draft.readings, true))
        .collect();
    if let Some(clicked) = toggles(ui, "bot-mission-readings", 14.0, &choices) {
        draft.readings = limits[clicked];
    }
    ui.add_space(6.0);
    let about =
        "One reading judges several items. They count among those that you allow the Bot in a day.";
    note(ui, about, 12.0, muted);
    ui.add_space(GAP);
    let called = "Sentences to keep in mind";
    let hint = format!("optional, one a line: {MOST_SENTENCES} of {LONGEST_SENTENCE} characters");
    label(ui, called, &hint);
    let example = "A lift is needed from the third floor up";
    text_area(
        ui,
        Id::new(SENTENCES),
        called,
        example,
        64.0,
        &mut draft.sentences,
    );
    first
}

/// What the page shows, and what the person agrees to. Returns where the keyboard begins.
fn agreement(ui: &mut Ui, draft: &mut Draft, read: &ListRead, judge: &Judged) -> Id {
    let muted = theme::muted_foreground();
    let first = name(ui, draft);
    ui.add_space(GAP);
    label(ui, "What its page shows", "");
    shown(ui, read);
    if let Some(takes) = read.takes(draft.readings) {
        ui.add_space(6.0);
        note(ui, &takes, 12.0, muted);
    }
    ui.add_space(GAP);
    label(ui, "The model that judges", "");
    who_judges(ui, judge);
    first
}

/// What a page shows of its list: how much, and its first items.
pub(super) fn shown(ui: &mut Ui, read: &ListRead) {
    let (plain, muted) = (theme::foreground(), theme::muted_foreground());
    if let Some(title) = &read.title {
        one_line(ui, "title", title, 13.0, Weight::Medium, 2);
    }
    note(ui, &read.found(), 13.0, plain);
    for (place, (title, about)) in read.first.iter().enumerate() {
        ui.add_space(8.0);
        one_line(
            ui,
            &format!("item-{place}"),
            title,
            13.0,
            Weight::Regular,
            2,
        );
        if !about.is_empty() {
            let at = ui.cursor().min;
            let id = format!("about-{place}");
            let height = words(ui, &id, at, about, small(muted), ui.available_width(), 2);
            line(ui, height);
        }
    }
}

fn one_line(ui: &mut Ui, id: &str, text: &str, size: f32, weight: Weight, rows: usize) {
    let (at, width) = (ui.cursor().min, ui.available_width());
    let look = (font(size, weight), theme::foreground());
    let height = words(ui, id, at, text, look, width, rows);
    line(ui, height + 2.0);
}

/// Who judges, who pays for it, and what goes to it.
pub(super) fn who_judges(ui: &mut Ui, judge: &Judged) {
    let muted = theme::muted_foreground();
    match judge {
        Judged::Nobody => warning(ui, NO_MODEL),
        Judged::Loading => note(ui, "Loading\u{2026}", 12.0, muted),
        Judged::Failed(why) => {
            warning(
                ui,
                &format!("Who pays for it could not be read, so nothing can start. {why}"),
            );
        }
        Judged::By(judge) => {
            one_line(ui, "judge", &judge.says, 13.0, Weight::Regular, 1);
            for text in [&*judge.pays, &*judge.terms, SENT] {
                if !text.is_empty() {
                    note(ui, text, 12.0, muted);
                    ui.add_space(4.0);
                }
            }
            if let Some(refusal) = &judge.refusal {
                warning(ui, refusal);
            }
        }
    }
}

/// Draws `add` from `at` on, `width` wide, as a part of a list whose lines say their height.
pub(super) fn flowing(ui: &mut Ui, at: Pos2, width: f32, add: impl FnOnce(&mut Ui)) -> f32 {
    let room = Rect::from_min_size(at, Vec2::new(width, f32::INFINITY));
    let mut child = ui.new_child(
        eframe::egui::UiBuilder::new()
            .max_rect(room)
            .id_salt("flowing"),
    );
    child.spacing_mut().item_spacing = Vec2::ZERO;
    add(&mut child);
    child.min_rect().bottom() - at.y
}
