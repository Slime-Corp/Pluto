//! The form of a mission while it is open, the same for every client: what its page showed, the yes on its
//! way or without an answer, what another client changed meanwhile, and what is said of all that. A new one
//! goes in two steps: what is asked, then what the page shows, who judges it and who pays; nothing is kept,
//! and no model asked, before the yes to the second. `mission_draft` holds what was typed and its limits.
//!
//! A client draws `Shows`, calls `follow` each time that something changed, and sends what `send` gives.

use chrono::{DateTime, TimeZone, Utc};
use serde_json::Value;

use super::mission::{Ask, Asked, Judge, ListRead, Mission, made};
use super::mission_draft::{Draft, MOST_MISSIONS};
use super::wakes::{Reader, Wakes};
use super::{LOST, State, UNREADABLE};

pub const NEW_MISSION: &str = "New mission";
const ABOUT: &str = "The Bot reads a public list for you, a model judges what is on it, and you are told of \
                     what suits.";
/// What a mission lacks when the Bot has no model.
pub const NO_MODEL: &str = "The Bot has no model, and nothing would judge what is found. Choose one in its \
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
const ANEW: &str = "What is still on the list will be judged again, which takes readings.";
const NOTHING_THERE: &str = "There is nothing to follow on this page. Give another address.";
const AWAY: &str = "Not connected: this can be sent once the connection is back.";

/// The models that can judge, as the server last said them.
#[derive(Clone, Debug, Default, PartialEq)]
enum Readers {
    #[default]
    Unasked,
    Asked,
    Known(Vec<Reader>),
    Failed(String),
}

/// Which model would judge, as far as it is known.
#[derive(Clone, Debug, PartialEq)]
pub enum Judged {
    /// The Bot has none.
    Nobody,
    Loading,
    Failed(String),
    By(Judge),
}

/// Who can judge for a mission, asked for when a form or a page has to say it.
#[derive(Clone, Debug, Default)]
pub struct Judges {
    readers: Readers,
    /// The agent of the Bot's model when they were asked for.
    asked_for: Option<String>,
}

impl Judges {
    /// Has them asked for again: an agent may have signed in or out since.
    pub fn forget(&mut self) {
        self.readers = Readers::Unasked;
    }

    /// Whether they are to be asked for now, which is then taken for done: once, and once more when the model
    /// of `wakes`, the Bot's, is of an agent that was not there.
    pub fn ask(&mut self, wakes: Option<&Wakes>) -> bool {
        let instance = wakes.map(|wakes| wakes.instance.clone());
        if let (Readers::Known(readers), Some(instance)) = (&self.readers, &instance)
            && !readers.iter().any(|reader| reader.instance == *instance)
            && self.asked_for.as_ref() != Some(instance)
        {
            self.readers = Readers::Unasked;
        }
        if self.readers != Readers::Unasked {
            return false;
        }
        self.readers = Readers::Asked;
        self.asked_for = instance;
        true
    }

    pub fn take(&mut self, result: &Result<Value, String>) {
        self.readers = match result.as_ref().map(Reader::list) {
            Ok(Some(readers)) => Readers::Known(readers),
            Ok(None) => Readers::Failed(UNREADABLE.into()),
            Err(why) if why == LOST => Readers::Unasked,
            Err(why) => Readers::Failed(why.clone()),
        };
    }

    pub fn judged(&self, wakes: Option<&Wakes>) -> Judged {
        let Some(wakes) = wakes else {
            return Judged::Nobody;
        };
        match &self.readers {
            Readers::Unasked | Readers::Asked => Judged::Loading,
            Readers::Failed(why) => Judged::Failed(why.clone()),
            Readers::Known(readers) => Judged::By(Judge::of(wakes, readers)),
        }
    }
}

/// Whether a new form was heard, though no answer came.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Heard {
    #[default]
    Nothing,
    /// Its mission is there, and what was asked of it is not known yet.
    Unsure,
    /// Its mission is there, and there is nothing more to say of it than its page does: the form closes.
    AsTyped,
    /// Its mission is there. The address may still become another: it is being typed.
    Typing,
    /// Its mission is there, and the form has the address of another.
    Another,
}

/// What the form shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The fields of a new one.
    New,
    /// What its page shows, and who judges.
    Read,
    /// The fields of one that is there.
    Edit,
}

/// What its main button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Does {
    /// [`MissionForm::send`].
    Send,
    /// Leads to the settings of the Bot.
    ChooseModel,
    /// Has who can judge asked for again.
    AskJudges,
    /// Has what the mission asks read again.
    ReadMission,
}

/// What is around the form as it is drawn.
pub struct Around<'a> {
    /// `None` while nothing is known of the Bot.
    pub state: Option<&'a State>,
    /// Something can be asked of the Bot now.
    pub listens: bool,
    pub judge: &'a Judged,
    /// What [`MissionForm::follow`] last said.
    pub heard: Heard,
    /// Why what the mission asks could not be read (`mission_page::Page::failure`).
    pub failure: Option<&'a str>,
}

/// All that the form says beside its fields.
#[derive(Clone, Debug, PartialEq)]
pub struct Shows {
    pub step: Step,
    pub title: &'static str,
    pub about: &'static str,
    /// What is to know before it is sent.
    pub notice: Option<String>,
    /// Why it was not taken.
    pub problem: Option<String>,
    pub does: Does,
    pub button: &'static str,
    pub can_press: bool,
    /// Its request is on its way: what was typed now would go with the form once it is taken.
    pub is_sending: bool,
    /// It can go back from what the page shows to what is asked.
    pub can_go_back: bool,
    /// It can be left without losing sight of a yes: a page that is long to come is only read.
    pub can_close: bool,
}

/// What comes of [`MissionForm::send`].
#[derive(Clone, Debug, PartialEq)]
pub enum Sends {
    /// To be sent; its number goes to `sending`.
    Ask(Ask),
    /// Nothing was changed: the form closes.
    Nothing,
    /// What was typed is over a limit, which the form says.
    Refused,
}

/// What comes of the answer to its request.
#[derive(Clone, Debug, PartialEq)]
pub enum Answered {
    /// The form stays, with what came.
    Stays,
    /// The same, for a refusal: it may be for want of what the mission's page could not read, which is then
    /// to be tried again (`mission_page::Page::retry`).
    Refused,
    /// It was taken: the form closes.
    Closes,
    /// The same, and this mission is made.
    Made(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct MissionForm {
    pub draft: Draft,
    /// What the page shows, once it was read: the person is asked whether that is the list.
    pub read: Option<ListRead>,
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
    /// The number that the client gave to its request on its way.
    pub sending: Option<u64>,
}

impl MissionForm {
    pub fn new(draft: Draft) -> Self {
        Self {
            draft,
            read: None,
            was_old: false,
            meanwhile: None,
            said: None,
            is_unanswered: false,
            problem: None,
            sending: None,
        }
    }

    pub fn step(&self) -> Step {
        match (&self.read, self.draft.editing()) {
            (Some(_), _) => Step::Read,
            (None, Some(_)) => Step::Edit,
            (None, None) => Step::New,
        }
    }

    /// Its mission in `state`, whose page (`mission_page::Page`) is to be open for as long as the form is:
    /// what is asked of it now is known by that. While the yes of a new one is on its way, its answer is waited for.
    pub fn mission<'a>(&self, state: &'a State) -> Option<&'a Mission> {
        let is_waiting = self.draft.editing().is_none() && self.sending.is_some();
        state.mission(self.draft.id()).filter(|_| !is_waiting)
    }

    /// Takes what is asked now of the mission that it changes, for what was not touched here. A new one whose
    /// mission is there all the same, the answer to its yes being lost, becomes the form that changes it.
    /// `mission` is that of [`Self::mission`], and `asked` what its page knows of it.
    pub fn follow<Z: TimeZone>(
        &mut self,
        mission: Option<&Mission>,
        asked: Option<&Asked>,
        is_typing_the_address: bool,
        now: DateTime<Utc>,
        zone: &Z,
    ) -> Heard {
        let Some(mission) = mission else {
            return Heard::Nothing;
        };
        let editing = self.draft.editing().is_some();
        let Some(asked) = asked else {
            return match () {
                () if editing => Heard::Nothing,
                () if mission.can_be_read() => Heard::Unsure,
                // Its page says why, and there is nothing to change in it.
                () if self.said.as_ref() == Some(&self.draft) => Heard::AsTyped,
                () => {
                    self.is_for_another(SPOILT);
                    Heard::Nothing
                }
            };
        };
        if editing {
            if self.draft.follow(mission, asked, zone) {
                self.meanwhile = Some(CHANGED);
            }
            return Heard::Nothing;
        }
        if !self.draft.is_of(asked) {
            return Heard::Another;
        }
        if is_typing_the_address {
            return Heard::Typing;
        }
        let said = self.said.take().unwrap_or_else(|| self.draft.clone());
        let differs = self.draft.was_made(&said, mission, asked, zone);
        (self.read, self.problem) = (None, None);
        if self.draft.change(now, zone) == Ok(None) {
            return Heard::AsTyped;
        }
        self.meanwhile = Some(if differs { CHANGED } else { MADE });
        Heard::Nothing
    }

    fn is_for_another(&mut self, why: &'static str) {
        self.draft.is_for_another();
        (self.said, self.is_unanswered) = (None, false);
        self.meanwhile = Some(why);
    }

    /// What was typed changed: what was wrong with it may be no more.
    pub fn was_changed(&mut self) {
        self.problem = None;
    }

    /// Back to what is asked, from what the page shows.
    pub fn go_back(&mut self) {
        (self.read, self.problem) = (None, None);
    }

    pub fn shows(&self, around: &Around) -> Shows {
        let Around {
            state,
            listens,
            judge,
            heard,
            failure,
        } = *around;
        let step = self.step();
        let sending = self.sending.is_some();
        let unsure = heard == Heard::Unsure;
        let editing = self.draft.editing().is_some();
        let is_reading = sending && step == Step::New;
        let missions = state.map_or(&[][..], State::missions);
        let is_full = missions.iter().filter(|one| !one.has_ended()).count() >= MOST_MISSIONS;
        let is_a_list = self.read.as_ref().is_none_or(ListRead::is_a_list);
        let failure = failure.filter(|_| unsure);
        let may = listens && !sending && !unsure;
        let can_judge = matches!(judge, Judged::By(judge) if judge.refusal.is_none());
        let (does, button, can_press) = match step {
            _ if failure.is_some() => (Does::ReadMission, "Read it again", listens),
            _ if unsure => (Does::Send, "Loading\u{2026}", false),
            Step::Edit if sending => (Does::Send, "Saving\u{2026}", false),
            Step::Edit => (Does::Send, "Save", may),
            _ if *judge == Judged::Nobody => (Does::ChooseModel, "Choose a model", may),
            Step::New if sending => (Does::Send, "Reading the page\u{2026}", false),
            Step::New => (Does::Send, "Read the page", may && !is_full),
            Step::Read if sending => (Does::Send, "Sending\u{2026}", false),
            Step::Read if matches!(judge, Judged::Failed(_)) => (Does::AskJudges, "Try again", may),
            Step::Read => (
                Does::Send,
                "Follow this list",
                may && is_a_list && can_judge,
            ),
        };
        let own = |text: &str| Some(text.to_owned());
        let notice = match () {
            () if sending => None,
            () if !listens => own(AWAY),
            () if unsure => None,
            () if editing => match (self.meanwhile, self.draft.asks_anew()) {
                (Some(meanwhile), true) => Some(format!("{meanwhile} {ANEW}")),
                (None, true) => own(ANEW),
                (meanwhile, false) => meanwhile.map(str::to_owned),
            },
            () if *judge == Judged::Nobody => own(NO_MODEL),
            () if is_full => Some(format!(
                "The Bot has {MOST_MISSIONS} missions at most. End one to make another."
            )),
            () if !is_a_list => own(NOTHING_THERE),
            () if self.read.is_some() && self.was_old => own(READ_AGAIN),
            () if heard == Heard::Another => own(OTHER_MADE),
            () => self.meanwhile.map(str::to_owned),
        };
        let unread =
            failure.map(|why| format!("The mission is made, but could not be read. {why}"));
        Shows {
            step,
            title: match step {
                Step::Read => "Is this your list?",
                Step::Edit => "Change the mission",
                Step::New => NEW_MISSION,
            },
            about: match step {
                Step::Read => {
                    "This is what its page shows now. Nothing is followed before you say yes."
                }
                Step::Edit => "What you leave as it is stays.",
                Step::New => ABOUT,
            },
            notice,
            problem: unread.or_else(|| self.problem.clone()),
            does,
            button,
            can_press,
            is_sending: sending,
            can_go_back: step == Step::Read && !unsure && !sending,
            can_close: !sending || is_reading,
        }
    }

    /// What [`Does::Send`] asks of the server, by the model that `judge` says.
    pub fn send<Z: TimeZone>(
        &mut self,
        heard: Heard,
        judge: &Judged,
        now: DateTime<Utc>,
        zone: &Z,
    ) -> Sends {
        if heard == Heard::Another {
            self.is_for_another(OTHER_MADE);
        }
        // The page may show something else by now: the yes is to what was just read.
        let is_old = self.read.as_ref().is_some_and(|read| read.is_old(now));
        if is_old {
            self.read = None;
        }
        let draft = &self.draft;
        let ask = match (self.step(), judge) {
            (Step::Edit, _) => draft.change(now, zone),
            (Step::Read, Judged::By(judge)) => {
                let model = (&*judge.instance, &*judge.model);
                draft.make(model, now, zone).map(Some)
            }
            // Nobody was shown who judges.
            (Step::Read, _) => return Sends::Refused,
            (Step::New, _) => draft.read(now, zone).map(Some),
        };
        match ask {
            Ok(None) => Sends::Nothing,
            Ok(Some(ask)) => {
                if matches!(ask, Ask::Make(_)) && self.said.is_none() {
                    self.said = Some(self.draft.clone());
                }
                self.problem = None;
                self.was_old = is_old;
                Sends::Ask(ask)
            }
            Err(problem) => {
                self.problem = Some(problem);
                Sends::Refused
            }
        }
    }

    /// The answer to its request `ask`, which came at `now`.
    pub fn answered(
        &mut self,
        ask: &Ask,
        result: &Result<Value, String>,
        now: DateTime<Utc>,
    ) -> Answered {
        self.sending = None;
        match (ask, result) {
            (Ask::ReadList { .. }, Ok(answer)) => {
                match ListRead::read(answer, now) {
                    Some(read) => {
                        self.draft.take(&read);
                        self.read = Some(read);
                    }
                    None => self.problem = Some(UNREADABLE.into()),
                }
                Answered::Stays
            }
            (Ask::Make(_), Ok(answer)) => match made(answer) {
                Some(id) => Answered::Made(id),
                None => Answered::Closes,
            },
            (_, Ok(_)) => Answered::Closes,
            (_, Err(why)) => {
                self.problem = Some(why.clone());
                if matches!(ask, Ask::Make(_)) {
                    self.is_unanswered |= why == LOST;
                    if !self.is_unanswered {
                        self.said = None;
                    }
                }
                Answered::Refused
            }
        }
    }
}
