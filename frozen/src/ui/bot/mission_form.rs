//! The dialog that has the Bot follow a list for the person, or changes what a mission asks. A new one
//! goes in two steps: what is asked, then what the page shows, who judges it and who pays; nothing is
//! kept, and no model asked, before the yes to the second. What was typed stays until the server took it
//! (`pluto_core::bot::mission_draft` says the limits first, and the server has the last word).
//!
//! The model is the Bot's: without one no mission starts, and the form leads to the Bot's settings, which
//! open over it.

use chrono::Local;
use eframe::egui::{Context, Id, Pos2, Rect, Ui, Vec2};
use pluto_core::bot::draft::{LONGEST_TITLE, duration};
use pluto_core::bot::mission::{Ask, Judge, ListRead, Mission, SENT, made};
use pluto_core::bot::mission_draft::{
    Draft, LONGEST_QUESTION, LONGEST_SENTENCE, MOST_MISSIONS, MOST_SENTENCES,
};
use pluto_core::bot::wakes::{self, Reader};
use pluto_core::bot::{Call, LOST, UNREADABLE};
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

pub(super) const NEW_MISSION: &str = "New mission";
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
const ABOUT: &str = "The Bot reads a public list for you, a model judges what is on it, and you are told of \
                     what suits.";
const NO_MODEL: &str = "The Bot has no model, and nothing would judge what is found. Choose one in its \
                        settings, with who pays for it.";
const CHANGED: &str = "This mission was changed elsewhere meanwhile. What you wrote here replaces it, and the rest is \
                       as it is now.";
const MADE: &str = "The Bot follows this list since your yes, whose answer was lost. What you wrote after it is \
                    not saved yet.";
const OTHER_MADE: &str = "The Bot follows the first list since your yes, whose answer was lost. This address is \
                          for another mission.";
const SPOILT: &str = "The Bot made this mission, whose answer was lost, and cannot read it any more. To say yes \
                      again makes another one.";
const READ_AGAIN: &str = "It was read again: what its page showed was more than ten minutes old.";
const READ_IT_AGAIN: &str = "Read it again";
const ANEW: &str = "What is still on the list will be judged again, which takes readings.";

/// The models that can judge, as the server last said them.
#[derive(Clone, Debug, Default)]
pub(super) enum Readers {
    #[default]
    Unasked,
    Asked,
    Known(Vec<Reader>),
    Failed(String),
}

impl Readers {
    pub(super) fn take(&mut self, result: &Result<Value, String>) {
        *self = match result.as_ref().map(Reader::list) {
            Ok(Some(readers)) => Self::Known(readers),
            Ok(None) => Self::Failed(UNREADABLE.into()),
            Err(why) if why == LOST => Self::Unasked,
            Err(why) => Self::Failed(why.clone()),
        };
    }
}

/// Which model would judge, as far as it is known.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Judged {
    /// The Bot has none.
    Nobody,
    Loading,
    Failed(String),
    By(Judge),
}

pub(super) struct MissionForm {
    draft: Draft,
    /// What the page shows, once it was read: the person is asked whether that is the list.
    pub(super) read: Option<ListRead>,
    /// It was read again since the person agreed to what it showed long ago.
    was_old: bool,
    /// What became of its mission since the form opened, to be said: another client changed it, or a yes
    /// whose answer was lost made it.
    meanwhile: Option<&'static str>,
    /// What was there at the first yes, which may have been heard whatever the answer.
    said: Option<Draft>,
    /// The answer to a yes was lost: it may have been heard. One that is refused was not.
    is_unanswered: bool,
    problem: Option<String>,
    /// The list of the currencies, while it is open: they are too many for a menu.
    currencies: Option<Choices>,
    /// The number of its request on its way.
    sending: Option<u64>,
}

impl MissionForm {
    pub(super) fn waits_for(&self, number: u64) -> bool {
        self.sending == Some(number)
    }
}

/// Whether a new form was heard, though no answer came.
#[derive(Clone, Copy, PartialEq)]
enum Heard {
    Nothing,
    /// Its mission is there, and what was asked of it is not known yet.
    Unsure,
    /// Its mission is there, and there is nothing more to say of it than its page does.
    AsTyped,
    /// Its mission is there. The address may still become another: it is being typed.
    Typing,
    /// Its mission is there, and the form has the address of another.
    Another,
}

/// What the dialog shows, for its content to be read from its top as that changes.
fn step(form: &MissionForm) -> &'static str {
    match (&form.read, form.draft.editing()) {
        (Some(_), _) => "read",
        (None, Some(_)) => "edit",
        (None, None) => "new",
    }
}

impl App {
    pub(super) fn open_mission_form(&mut self, draft: Option<Draft>) {
        let new = || Draft::new(self.now.with_timezone(&Local).naive_local());
        let draft = draft.unwrap_or_else(new);
        self.open_menu = None;
        // An agent may have signed out since they were asked for.
        self.bot.readers = Readers::Unasked;
        self.bot.mission_form = Some(Box::new(MissionForm {
            draft,
            read: None,
            was_old: false,
            meanwhile: None,
            said: None,
            is_unanswered: false,
            problem: None,
            currencies: None,
            sending: None,
        }));
    }

    /// The agent of the Bot's model.
    fn bots_instance(&self) -> Option<String> {
        let settings = self.bot.state.as_ref()?.settings.as_ref()?;
        Some(settings.wakes.as_ref()?.instance.clone())
    }

    /// Asks once which models can judge, and once more when the Bot's is of an agent that was not there.
    pub(super) fn ask_for_judges(&mut self) {
        let instance = self.bots_instance();
        if let (Readers::Known(readers), Some(instance)) = (&self.bot.readers, &instance)
            && !readers.iter().any(|reader| reader.instance == *instance)
            && self.bot.readers_for.as_ref() != Some(instance)
        {
            self.bot.readers = Readers::Unasked;
        }
        if matches!(self.bot.readers, Readers::Unasked) && self.bot_listens() {
            self.bot.readers = Readers::Asked;
            self.bot.readers_for = instance;
            self.send_request(format!("{PREFIX}{READERS}"), wakes::READERS, json!({}));
        }
    }

    pub(super) fn judge(&self) -> Judged {
        let state = self.bot.state.as_ref();
        let settings = state.and_then(|state| state.settings.as_ref());
        let Some(wakes) = settings.and_then(|settings| settings.wakes.as_ref()) else {
            return Judged::Nobody;
        };
        match &self.bot.readers {
            Readers::Unasked | Readers::Asked => Judged::Loading,
            Readers::Failed(why) => Judged::Failed(why.clone()),
            Readers::Known(readers) => Judged::By(Judge::of(wakes, readers)),
        }
    }

    /// The answer to the request that the form waits for.
    pub(super) fn mission_form_answered(&mut self, ask: &Ask, result: &Result<Value, String>) {
        let Some(mut form) = self.bot.mission_form.take() else {
            return;
        };
        form.sending = None;
        match (ask, result) {
            (Ask::ReadList { .. }, Ok(answer)) => match ListRead::read(answer, self.now) {
                Some(read) => {
                    form.draft.take(&read);
                    form.read = Some(read);
                }
                None => form.problem = Some(UNREADABLE.into()),
            },
            (Ask::Make(_), Ok(answer)) => {
                if let Some(id) = made(answer) {
                    self.open_mission(&id);
                }
                return;
            }
            (_, Ok(_)) => return,
            (_, Err(why)) => {
                form.problem = Some(why.clone());
                if matches!(ask, Ask::Make(_)) {
                    form.is_unanswered |= why == LOST;
                    if !form.is_unanswered {
                        form.said = None;
                    }
                }
                // It may be refused for want of what the page could not read.
                if let Some(open) = &mut self.bot.mission {
                    open.page.retry();
                }
            }
        }
        self.bot.mission_form = Some(form);
    }

    pub(super) fn mission_form_dialog(&mut self, ui: &mut Ui) {
        // The settings were opened from it.
        if self.bot.settings.is_some() {
            return;
        }
        let Some(mut form) = self.bot.mission_form.take() else {
            return;
        };
        let heard = match self.follow_mission(ui.ctx(), &mut form) {
            Heard::AsTyped => return,
            heard => heard,
        };
        if let Some(currencies) = &mut form.currencies {
            currencies.keys(ui);
        }
        self.ask_for_judges();
        let judge = self.judge();
        let unsure = heard == Heard::Unsure;
        let (listens, sending) = (self.bot_listens(), form.sending.is_some());
        let busy = sending || unsure;
        let editing = form.draft.editing().is_some();
        let missions = self.bot.state.as_ref();
        let missions = missions.map_or(&[][..], |state| state.missions());
        let going_on = missions.iter().filter(|one| !one.has_ended()).count();
        let full =
            format!("The Bot has {MOST_MISSIONS} missions at most. End one to make another.");
        let both = format!("{} {ANEW}", form.meanwhile.unwrap_or_default());
        // The yes is to what is there to be read, the model and its price too.
        let asked = (form.read.is_some(), format!("{:?}{judge:?}", form.read));
        let ready = takes_presses(ui.ctx(), "bot-mission-read", asked) || form.read.is_none();
        let away = "Not connected: this can be sent once the connection is back.";
        let is_a_list = form.read.as_ref().is_none_or(ListRead::is_a_list);
        let can_judge = matches!(&judge, Judged::By(judge) if judge.refusal.is_none());
        let notice = match () {
            _ if sending => None,
            _ if !listens => Some(away),
            _ if unsure => None,
            _ if editing => match (form.meanwhile, form.draft.asks_anew()) {
                (Some(_), true) => Some(both.as_str()),
                (None, true) => Some(ANEW),
                (meanwhile, false) => meanwhile,
            },
            _ if judge == Judged::Nobody => Some(NO_MODEL),
            _ if going_on >= MOST_MISSIONS => Some(full.as_str()),
            _ if !is_a_list => {
                Some("There is nothing to follow on this page. Give another address.")
            }
            _ if form.read.is_some() && form.was_old => Some(READ_AGAIN),
            _ if heard == Heard::Another => Some(OTHER_MADE),
            _ => form.meanwhile,
        };
        let failure = self.bot.mission.as_ref().filter(|_| unsure);
        let failure = failure.and_then(|open| open.page.failure());
        let failure =
            failure.map(|why| format!("The mission is made, but could not be read. {why}"));
        let may = listens && !busy;
        let last = match (editing, &form.read) {
            _ if failure.is_some() => (READ_IT_AGAIN, listens),
            _ if unsure => ("Loading\u{2026}", false),
            (true, _) if busy => ("Saving\u{2026}", false),
            (true, _) => ("Save", may),
            (false, _) if judge == Judged::Nobody => ("Choose a model", may),
            (false, None) if busy => ("Reading the page\u{2026}", false),
            (false, None) => ("Read the page", may && going_on < MOST_MISSIONS),
            (false, Some(_)) if busy => ("Sending\u{2026}", false),
            (false, Some(_)) if matches!(judge, Judged::Failed(_)) => ("Try again", may),
            (false, Some(_)) => ("Follow this list", may && ready && is_a_list && can_judge),
        };
        let reading = busy && !editing && form.read.is_none();
        let problem = failure.or_else(|| form.problem.clone());
        let mut open = self.open_menu.take();
        let dialog = Dialog {
            id: "bot-mission-form",
            page: step(&form),
            title: match step(&form) {
                "read" => "Is this your list?",
                "edit" => "Change the mission",
                _ => NEW_MISSION,
            },
            about: match step(&form) {
                "read" => {
                    "This is what its page shows now. Nothing is followed before you say yes."
                }
                "edit" => "What you leave as it is stays.",
                _ => ABOUT,
            },
            width: 560.0,
            // A page may be long to come: it is only read.
            closes: !sending || reading,
            covered: open.is_some() || form.currencies.is_some(),
            notice,
            problem: problem.as_deref(),
            buttons: [
                match form.read {
                    Some(_) if !unsure => ("Back", !busy),
                    _ => ("Cancel", !sending || reading),
                },
                last,
            ],
        };
        let screen = ui.ctx().content_rect();
        let sends = last.1 && !dialog.covered && return_in(ui, &LINES);
        let mut chooses = None;
        let said = dialog.show(ui, screen, |ui| {
            if sending {
                // What was typed now would go with the form once it is taken.
                ui.disable();
            }
            Some(match form.read.clone() {
                Some(read) => agreement(ui, &mut form.draft, &read, &judge),
                None => fields(ui, &mut form.draft, &mut open, &mut chooses),
            })
        });
        self.open_menu = open;
        if let Some(place) = chooses {
            form.currencies = match form.currencies.take() {
                Some(_) => None,
                None => Some(Choices::onwards_from(place, Id::new(CURRENCY))),
            };
        }
        choose_currency(ui, &mut form);
        match said.or(sends.then_some(Said::Button(1))) {
            Some(Said::Close) => return,
            Some(Said::Button(0)) if form.read.is_some() && !unsure => {
                form.read = None;
                form.problem = None;
            }
            Some(Said::Button(0)) => return,
            Some(Said::Button(_)) => match (last.0, &judge) {
                ("Choose a model", _) => self.open_bot_settings(),
                (READ_IT_AGAIN, _) => {
                    if let Some(open) = &mut self.bot.mission {
                        open.page.retry();
                    }
                }
                // The press took the keyboard from the address: the form takes what the mission is.
                _ if heard == Heard::Typing => {
                    ui.memory_mut(|memory| memory.surrender_focus(Id::new(ADDRESS)));
                    ui.ctx().request_repaint();
                }
                ("Try again", _) => self.bot.readers = Readers::Unasked,
                (_, judge) => {
                    let now = self.now;
                    if heard == Heard::Another {
                        form.draft.is_for_another();
                        (form.said, form.is_unanswered) = (None, false);
                        form.meanwhile = Some(OTHER_MADE);
                    }
                    let is_old = form.read.as_ref().is_some_and(|read| read.is_old(now));
                    if is_old {
                        form.read = None;
                    }
                    let draft = &form.draft;
                    let ask = match (editing, &form.read, judge) {
                        (true, ..) => draft.change(now, &Local),
                        (false, Some(_), Judged::By(judge)) => {
                            let model = (&*judge.instance, &*judge.model);
                            draft.make(model, now, &Local).map(Some)
                        }
                        _ => draft.read(now, &Local).map(Some),
                    };
                    match ask {
                        // Nothing was changed.
                        Ok(None) => return,
                        Ok(Some(ask)) => {
                            if matches!(ask, Ask::Make(_)) && form.said.is_none() {
                                form.said = Some(form.draft.clone());
                            }
                            self.ask_bot(Call::Mission(ask));
                            form.sending = Some(self.bot.sent);
                            form.problem = None;
                            form.was_old = is_old;
                        }
                        Err(problem) => form.problem = Some(problem),
                    }
                }
            },
            None => {}
        }
        self.bot.mission_form = Some(form);
    }

    /// The form takes what is asked now of the mission that it changes, for what was not touched there. A new
    /// one whose mission is there all the same, the answer to its yes being lost, becomes the form that
    /// changes it. What is asked of a mission is known by its page, which opens for that.
    fn follow_mission(&mut self, ctx: &Context, form: &mut MissionForm) -> Heard {
        let editing = form.draft.editing().is_some();
        let state = self.bot.state.as_ref();
        let mission = state.and_then(|state| state.mission(form.draft.id()));
        let Some(mission) = mission.filter(|_| editing || form.sending.is_none()) else {
            return Heard::Nothing;
        };
        let mission = mission.clone();
        let open = self.bot.mission.as_ref();
        if open.is_none_or(|open| open.page.id != mission.id) {
            self.open_mission(&mission.id);
        }
        let page = self.bot.mission.as_ref().map(|open| &open.page);
        let Some(asked) = page.and_then(|page| page.asked()) else {
            return match () {
                _ if editing => Heard::Nothing,
                _ if mission.can_be_read() => Heard::Unsure,
                // Its page says why, and there is nothing to change in it.
                _ if form.said.as_ref() == Some(&form.draft) => Heard::AsTyped,
                _ => {
                    form.draft.is_for_another();
                    (form.said, form.is_unanswered) = (None, false);
                    form.meanwhile = Some(SPOILT);
                    Heard::Nothing
                }
            };
        };
        if editing {
            if form.draft.follow(&mission, asked, &Local) {
                form.meanwhile = Some(CHANGED);
            }
            return Heard::Nothing;
        }
        if !form.draft.is_of(asked) {
            return Heard::Another;
        }
        if ctx.memory(|memory| memory.has_focus(Id::new(ADDRESS))) {
            return Heard::Typing;
        }
        let said = form.said.take().unwrap_or_else(|| form.draft.clone());
        let differs = form.draft.was_made(&said, &mission, asked, &Local);
        (form.read, form.problem) = (None, None);
        if form.draft.change(self.now, &Local) == Ok(None) {
            return Heard::AsTyped;
        }
        form.meanwhile = Some(if differs { CHANGED } else { MADE });
        Heard::Nothing
    }

    /// The form that changes `mission`, once what was asked of it is known.
    pub(super) fn change_mission(&mut self, mission: &Mission) {
        let open = self.bot.mission.as_ref();
        if let Some(asked) = open.and_then(|open| open.page.asked()) {
            let draft = Draft::of(mission, asked, &Local);
            self.open_mission_form(Some(draft));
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
fn choose_currency(ui: &mut Ui, form: &mut MissionForm) {
    let Some(mut choices) = form.currencies.take() else {
        return;
    };
    let sought = choices.query().trim().to_lowercase();
    let known = form.draft.currencies().into_iter();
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
                form.draft.currency = currency.clone();
            }
            choices.release(ui);
            return;
        }
        Chose::Typed => ui.ctx().request_repaint(),
        Chose::Nothing | Chose::Back => {}
    }
    form.currencies = Some(choices);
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
            address.id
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
