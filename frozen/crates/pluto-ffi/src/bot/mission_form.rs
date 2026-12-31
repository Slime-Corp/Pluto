//! The form that has the Bot follow a list for the owner, or changes what a mission asks, in two steps for a new
//! one. `pluto_core::bot::mission_form` holds what is open and says what is to be sent; here it is told to
//! the screens, which keep what is typed in a line: `turn` tells them when the core changed it itself.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use chrono::{Local, Utc};
use pluto_core::bot::draft::{LONGEST_TITLE, duration};
use pluto_core::bot::mission::Ask;
use pluto_core::bot::mission_draft::{Draft, LONGEST_QUESTION, LONGEST_SENTENCE, MOST_SENTENCES};
use pluto_core::bot::mission_form::{
    Answered, Around, Does, Heard, Judged, MissionForm, Sends, Step,
};
use pluto_core::bot::mission_page::Page;
use pluto_core::bot::{Call, State};
use serde_json::Value;

use super::form::BotKeys;
use super::mission::{
    BotJudge, BotListRead, has_page, judged, let_go, list_read, open, open_page, page_mut, tend,
    who_judges,
};
use super::{ask, listens};
use crate::Core;
use crate::session::Session;
use crate::sheets::Labeled;

pub(super) struct OpenForm {
    /// Tells it from the one before.
    serial: u64,
    pub(super) form: MissionForm,
    /// The keyboard is in the address, which may still become another.
    is_typing_the_address: bool,
    /// How many times the core itself changed what a line holds.
    turns: HashMap<BotMissionInput, u64>,
}

/// What a field of the form changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, uniffi::Enum)]
pub enum BotMissionInput {
    Address,
    Question,
    Amount,
    Currency,
    Every,
    Day,
    Readings,
    Title,
    Sentences,
}

/// A field of the form, from the top down. `hint` stands beside its label.
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum BotMissionField {
    Line {
        input: BotMissionInput,
        label: String,
        hint: String,
        example: String,
        value: String,
        /// Another one when `value` is no longer what was typed there.
        turn: u64,
        /// It holds several lines.
        tall: bool,
        keys: BotKeys,
    },
    /// Chosen on a sheet (`bot_mission_form_choices`).
    Pick {
        input: BotMissionInput,
        label: String,
        hint: String,
        value: String,
    },
    /// One of a few, `chosen` by its value.
    Choice {
        input: BotMissionInput,
        label: String,
        hint: String,
        options: Vec<Labeled>,
        chosen: String,
    },
    /// `2027-03-30`.
    Day { label: String, day: String },
    /// What is to know of the field over it.
    Note { text: String },
}

/// What a page shows, and who judges it: what the owner says yes to.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotAgreement {
    pub list: BotListRead,
    /// How many readings it takes.
    pub takes: Option<String>,
    pub judge: BotJudge,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotMissionFormView {
    /// Tells it from the one before: what the screen keeps of its fields goes with it.
    pub serial: u64,
    pub title: String,
    pub about: String,
    pub fields: Vec<BotMissionField>,
    pub agreement: Option<BotAgreement>,
    /// Tells what the button is pressed for from others: a press is taken for what was there to be read, and a
    /// yes counts once this stood still for a moment.
    pub asked: String,
    pub note: Option<String>,
    pub problem: Option<String>,
    pub button: String,
    pub can_press: bool,
    /// The button is a yes to `agreement`.
    pub is_yes: bool,
    /// The button leads to the Bot's settings, where its model is chosen.
    pub settings: bool,
    pub busy: bool,
}

/// One that can be chosen on a sheet.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotMissionChoice {
    pub value: String,
    pub label: String,
    pub chosen: bool,
}

/// The lines that a screen keeps as they are typed.
fn typed(draft: &Draft) -> [(BotMissionInput, &str); 5] {
    [
        (BotMissionInput::Address, &draft.address),
        (BotMissionInput::Question, &draft.question),
        (BotMissionInput::Amount, &draft.amount),
        (BotMissionInput::Title, &draft.title),
        (BotMissionInput::Sentences, &draft.sentences),
    ]
}

impl OpenForm {
    fn new(session: &mut Session, form: MissionForm) -> Self {
        session.bot.forms += 1;
        Self {
            serial: session.bot.forms,
            form,
            is_typing_the_address: false,
            turns: HashMap::new(),
        }
    }

    /// Does `change`, which is no typing: the lines that it leaves otherwise than they were are to be shown anew.
    fn change<R>(&mut self, change: impl FnOnce(&mut MissionForm) -> R) -> R {
        let before = self.form.draft.clone();
        let result = change(&mut self.form);
        let now = typed(&self.form.draft).into_iter();
        for ((input, now), (_, before)) in now.zip(typed(&before)) {
            if now != before {
                *self.turns.entry(input).or_default() += 1;
            }
        }
        result
    }

    /// Tells what the button is pressed for: the step; and for a yes, the list, who judges it and who pays.
    fn asked(&self, judge: &Judged) -> String {
        let step = self.form.step();
        let judge = (step == Step::Read).then_some(judge);
        let mut hasher = DefaultHasher::new();
        format!("{} {step:?} {:?} {judge:?}", self.serial, self.form.read).hash(&mut hasher);
        hasher.finish().to_string()
    }
}

/// What is around the form `open`, `judge` being who judges.
fn around<'a>(session: &'a Session, open: &OpenForm, judge: &'a Judged) -> Around<'a> {
    Around {
        state: session.bot.state.as_deref(),
        listens: listens(session),
        judge,
        page: open_page(session, open.form.draft.id()),
    }
}

/// Shows `form` in the place of the one that is open.
fn start(session: &mut Session, form: MissionForm) {
    session.bot.opens = None;
    session.bot.judges.forget();
    session.bot.mission_form = Some(OpenForm::new(session, form));
    tend(session);
}

/// Opens the mission of the form, once there is one: what is asked of it is known by its page.
pub(super) fn open_its_mission(session: &mut Session, state: &State) {
    let form = session.bot.mission_form.as_ref();
    let mission = form.and_then(|open| open.form.mission(state));
    if let Some(id) = mission.map(|mission| mission.id.clone()) {
        open(session, &id, false);
    }
}

/// Has the form take what became of its mission since. It closes once there is nothing more to say of it.
pub(super) fn follow(session: &mut Session, state: &State) {
    let Some(mut open) = session.bot.mission_form.take() else {
        return;
    };
    let mission = open.form.mission(state);
    let page = mission.and_then(|mission| open_page(session, &mission.id));
    let is_typing = open.is_typing_the_address;
    let heard = open.change(|form| form.follow(mission, page, is_typing, Utc::now(), &Local));
    if heard == Heard::AsTyped {
        leads_to(session, open.form.draft.id());
    } else {
        session.bot.mission_form = Some(open);
    }
    let_go(session);
}

/// The page of the mission `id` is to be opened, unless it is there under the form.
fn leads_to(session: &mut Session, id: &str) {
    if !has_page(session, id) {
        session.bot.opens = Some(id.to_owned());
    }
}

/// Takes what came of the request `number`, when it is the one that the form waits for.
pub(super) fn came(
    session: &mut Session,
    number: u64,
    ask: &Ask,
    result: &Result<Value, String>,
) -> bool {
    let open = session.bot.mission_form.as_mut();
    let Some(open) = open.filter(|open| open.form.sending == Some(number)) else {
        return false;
    };
    let id = open.form.draft.id().to_owned();
    match open.change(|form| form.answered(ask, result, Utc::now())) {
        Answered::Stays => return true,
        Answered::Refused => {
            if let Some(page) = page_mut(session, &id) {
                page.retry();
            }
            return true;
        }
        Answered::Closes => {}
        Answered::Made(id) => leads_to(session, &id),
    }
    session.bot.mission_form = None;
    let_go(session);
    true
}

fn fields(open: &OpenForm) -> Vec<BotMissionField> {
    let draft = &open.form.draft;
    let line = |input: BotMissionInput, label: &str, hint: String, example: &str, value: &str| {
        BotMissionField::Line {
            input,
            label: label.into(),
            hint,
            example: example.into(),
            value: value.into(),
            turn: open.turns.get(&input).copied().unwrap_or_default(),
            tall: matches!(
                input,
                BotMissionInput::Question | BotMissionInput::Sentences
            ),
            keys: match input {
                BotMissionInput::Address => BotKeys::Address,
                BotMissionInput::Amount => BotKeys::Number,
                _ => BotKeys::Words,
            },
        }
    };
    let note = |text: &str| BotMissionField::Note { text: text.into() };
    let title = || {
        let hint = format!("{LONGEST_TITLE} characters at most");
        line(
            BotMissionInput::Title,
            "Name",
            hint,
            "Flat in Lyon",
            &draft.title,
        )
    };
    if open.form.step() == Step::Read {
        return vec![title()];
    }
    let first = match draft.editing() {
        Some(_) => title(),
        None => line(
            BotMissionInput::Address,
            "Address of the list",
            "with its search and its filters".into(),
            "https://example.org/flats?rooms=2",
            &draft.address,
        ),
    };
    let known = draft.currencies();
    let currency = known.iter().find(|(one, _)| *one == draft.currency);
    let readings = draft.limits().into_iter().map(|limit| Labeled {
        value: limit.to_string(),
        label: limit.to_string(),
    });
    vec![
        first,
        line(
            BotMissionInput::Question,
            "What you look for",
            format!("{LONGEST_QUESTION} characters at most"),
            "Two rooms or more, not on the ground floor",
            &draft.question,
        ),
        line(
            BotMissionInput::Amount,
            "Amount at most",
            "optional".into(),
            "900",
            &draft.amount,
        ),
        BotMissionField::Pick {
            input: BotMissionInput::Currency,
            label: "Its currency".into(),
            hint: "A price in another currency is never converted: the item is then to check."
                .into(),
            value: currency.map_or("", |(_, name)| name).into(),
        },
        BotMissionField::Pick {
            input: BotMissionInput::Every,
            label: "Look every".into(),
            hint: String::new(),
            value: duration(draft.minutes),
        },
        BotMissionField::Day {
            label: "Last day".into(),
            day: draft.day.clone(),
        },
        BotMissionField::Choice {
            input: BotMissionInput::Readings,
            label: "Readings by the model".into(),
            hint: "at most, in 24 hours".into(),
            options: readings.collect(),
            chosen: draft.readings.to_string(),
        },
        note(
            "One reading judges several items. They count among those that you allow the Bot in a day.",
        ),
        line(
            BotMissionInput::Sentences,
            "Sentences to keep in mind",
            format!("optional, one a line: {MOST_SENTENCES} of {LONGEST_SENTENCE} characters"),
            "A lift is needed from the third floor up",
            &draft.sentences,
        ),
    ]
}

fn view(session: &Session) -> Option<BotMissionFormView> {
    let open = session.bot.mission_form.as_ref()?;
    let judge = judged(session);
    let shows = open.form.shows(&around(session, open, &judge));
    let agreement = open.form.read.as_ref().map(|read| BotAgreement {
        list: list_read(read),
        takes: read.takes(open.form.draft.readings),
        judge: who_judges(&judge),
    });
    Some(BotMissionFormView {
        serial: open.serial,
        title: shows.title.into(),
        about: shows.about.into(),
        fields: fields(open),
        agreement,
        asked: open.asked(&judge),
        note: shows.notice,
        problem: shows.problem,
        button: shows.button.into(),
        can_press: shows.can_press,
        is_yes: shows.step == Step::Read && shows.does == Does::Send,
        settings: shows.does == Does::ChooseModel,
        busy: shows.is_sending,
    })
}

/// `chosen` becomes the one of `known` that `value` names, if any.
fn choose(chosen: &mut u64, known: &[u64], value: &str) {
    if let Some(one) = value.parse().ok().filter(|one| known.contains(one)) {
        *chosen = one;
    }
}

fn set(form: &mut MissionForm, input: BotMissionInput, value: String) {
    // The yes is to what the page showed for the rest.
    if form.step() == Step::Read && input != BotMissionInput::Title {
        return;
    }
    let draft = &mut form.draft;
    match input {
        BotMissionInput::Address => draft.address = value,
        BotMissionInput::Question => draft.question = value,
        BotMissionInput::Amount => draft.amount = value,
        BotMissionInput::Currency => {
            if draft.currencies().iter().any(|(one, _)| *one == value) {
                draft.currency = value;
            }
        }
        BotMissionInput::Every => {
            let known = draft.times();
            choose(&mut draft.minutes, &known, &value);
        }
        BotMissionInput::Day => draft.day = value,
        BotMissionInput::Readings => {
            let known = draft.limits();
            choose(&mut draft.readings, &known, &value);
        }
        BotMissionInput::Title => draft.title = value,
        BotMissionInput::Sentences => draft.sentences = value,
    }
}

fn choices(draft: &Draft, input: BotMissionInput, query: &str) -> Vec<BotMissionChoice> {
    match input {
        BotMissionInput::Currency => {
            let query = query.trim().to_lowercase();
            let known = draft.currencies().into_iter();
            let known = known.filter(|(_, name)| name.to_lowercase().contains(&query));
            known
                .map(|(value, label)| BotMissionChoice {
                    value: value.into(),
                    label: label.into(),
                    chosen: value == draft.currency,
                })
                .collect()
        }
        BotMissionInput::Every => {
            let times = draft.times().into_iter();
            times
                .map(|minutes| BotMissionChoice {
                    value: minutes.to_string(),
                    label: duration(minutes),
                    chosen: minutes == draft.minutes,
                })
                .collect()
        }
        _ => Vec::new(),
    }
}

/// Does what the main button of the form says, the owner having read `read` (`BotMissionFormView::asked`).
fn press(session: &mut Session, read: &str) {
    let judge = judged(session);
    let Some(open) = session.bot.mission_form.as_ref() else {
        return;
    };
    let shows = open.form.shows(&around(session, open, &judge));
    // Another list may stand there by now, or another model; or the form that made a mission changes it, since
    // the keyboard left it as this very press came. None of these was seen.
    if !shows.can_press || (shows.does == Does::Send && open.asked(&judge) != read) {
        return;
    }
    let Some(mut open) = session.bot.mission_form.take() else {
        return;
    };
    let id = open.form.draft.id().to_owned();
    let mut sends = None;
    match shows.does {
        // The screen opens the settings.
        Does::ChooseModel => {}
        Does::AskJudges => session.bot.judges.forget(),
        Does::ReadMission => {
            if let Some(page) = page_mut(session, &id) {
                page.retry();
            }
        }
        Does::Send => {
            let around = around(session, &open, &judge);
            match open.form.send(&around, Utc::now(), &Local) {
                Sends::Nothing => {
                    let_go(session);
                    return;
                }
                Sends::Refused => {}
                // The press took the keyboard from it: the form takes what the mission is.
                Sends::LeavesTheAddress => open.is_typing_the_address = false,
                Sends::Ask(ask) => {
                    // Its answer may come at once, when it cannot be sent.
                    open.form.sending = Some(session.bot.sent + 1);
                    sends = Some(ask);
                }
            }
        }
    }
    session.bot.mission_form = Some(open);
    if let Some(wanted) = sends {
        ask(session, Call::Mission(wanted));
    }
}

#[uniffi::export]
impl Core {
    /// Opens the form for a new mission, or to change the mission `id`. False while what that one asks is
    /// not known.
    pub fn bot_mission_form_open(&self, id: Option<String>) -> bool {
        self.update(|app, _| {
            let session = &mut app.session;
            let draft = match id {
                None => Some(Draft::new(Local::now().naive_local())),
                Some(id) => {
                    let state = session.bot.state.as_ref();
                    let mission = state.and_then(|state| state.mission(&id));
                    let asked = open_page(session, &id).and_then(Page::asked);
                    let both = mission.zip(asked);
                    both.map(|(mission, asked)| Draft::of(mission, asked, &Local))
                }
            };
            let Some(draft) = draft else {
                return false;
            };
            start(session, MissionForm::new(draft));
            true
        })
    }

    /// Opens the form of the mission that the Bot proposes by its ask `id`, filled. False once it waits no more.
    pub fn bot_mission_form_open_proposed(&self, id: String) -> bool {
        self.update(|app, _| {
            let session = &mut app.session;
            let state = session.bot.state.as_ref();
            let ask = state.and_then(|state| state.asks().iter().find(|ask| ask.id == id));
            let Some(proposal) = ask
                .filter(|ask| ask.whole)
                .and_then(|ask| ask.proposal.as_ref())
            else {
                return false;
            };
            let form = MissionForm::proposed(proposal, Local::now().naive_local());
            start(session, form);
            true
        })
    }

    /// None once the server took it: its page closes.
    pub fn bot_mission_form(&self) -> Option<BotMissionFormView> {
        self.read(|app| view(&app.session))
    }

    pub fn bot_mission_form_set(&self, input: BotMissionInput, value: String) {
        self.update(|app, _| {
            let session = &mut app.session;
            let open = session.bot.mission_form.as_mut();
            // What was typed now would go with the form once it is taken.
            if let Some(open) = open.filter(|open| open.form.sending.is_none()) {
                set(&mut open.form, input, value);
                open.form.was_changed();
            }
            tend(session);
        });
    }

    /// The keyboard came to the address, or left it.
    pub fn bot_mission_form_address(&self, is_typing: bool) {
        self.update(|app, _| {
            if let Some(open) = &mut app.session.bot.mission_form {
                open.is_typing_the_address = is_typing;
            }
            tend(&mut app.session);
        });
    }

    /// What can be chosen for `input`, by the words of `query`.
    pub fn bot_mission_form_choices(
        &self,
        input: BotMissionInput,
        query: String,
    ) -> Vec<BotMissionChoice> {
        self.read(|app| {
            let open = app.session.bot.mission_form.as_ref();
            open.map(|open| choices(&open.form.draft, input, &query))
                .unwrap_or_default()
        })
    }

    /// The main button of the form, pressed by the owner who read `read`.
    pub fn bot_mission_form_press(&self, read: String) {
        self.update(|app, _| {
            press(&mut app.session, &read);
            tend(&mut app.session);
        });
    }

    /// "Back": to what is asked, from what the page shows. False when the form is to be left; it is not while a yes
    /// is on its way, whose loss would then go unseen.
    pub fn bot_mission_form_back(&self) -> bool {
        self.update(|app, _| {
            let session = &mut app.session;
            let judge = judged(session);
            let open = session.bot.mission_form.as_ref();
            let shows = open.map(|open| open.form.shows(&around(session, open, &judge)));
            let (goes, leaves) = shows.map_or((false, true), |it| (it.can_go_back, it.can_close));
            if let Some(open) = session.bot.mission_form.as_mut().filter(|_| goes) {
                open.form.go_back();
            }
            tend(session);
            goes || !leaves
        })
    }

    /// Its page was left: what was typed goes with it.
    pub fn bot_mission_form_close(&self) {
        let session = &mut self.hub.lock().session;
        session.bot.mission_form = None;
        let_go(session);
    }
}
