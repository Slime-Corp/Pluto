//! The form of a mission while it is open, the same for every client: what its page showed, the yes on its
//! way or without an answer, what another client changed meanwhile, and what is said of all that. A new one
//! goes in two steps: what is asked, then what the page shows, who judges it and who pays; nothing is kept,
//! and no model asked, before the yes to the second. `mission_draft` holds what was typed and its limits.
//!
//! A client draws `Shows`, calls `follow` each time that something changed, and sends what `send` gives. What
//! was typed goes into `draft`, but not while a request is on its way, and only the name once the page was read.

use chrono::{DateTime, NaiveDateTime, TimeZone, Utc};
use serde_json::Value;

use super::asks::Proposal;
use super::mission::{Ask, Judge, ListRead, Mission, made};
use super::mission_draft::{Draft, MOST_MISSIONS};
use super::mission_page::Page;
use super::wakes::{Reader, Wakes};
use super::{LOST, State, UNREADABLE};
use crate::protocol::{NO_RECEIPT, UNNAMED_ERROR};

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
/// The same of a mission that the Bot proposed: every device has its form, and nothing tells whose yes was heard.
const MADE_OF_PROPOSAL: &str = "You said yes to this mission already, here or on another device. What you wrote in \
                                this form is not saved yet, and the rest is as the Bot has it.";
const OTHER_MADE_OF_PROPOSAL: &str = "You said yes already to the list that the Bot proposed, here or on another \
                                      device. This address is for another mission.";
const SPOILT_OF_PROPOSAL: &str = "You said yes to this mission already, here or on another device, and the Bot \
                                  cannot read it any more. To say yes again makes another one.";
const ERASED: &str =
    "This mission was erased meanwhile. What you wrote here cannot be saved in it any more.";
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
    /// of `wakes`, the Bot's, is of an agent that was not there. Nothing is while the Bot does not listen.
    pub fn ask(&mut self, wakes: Option<&Wakes>, listens: bool) -> bool {
        let instance = wakes.map(|wakes| wakes.instance.clone());
        if let (Readers::Known(readers), Some(instance)) = (&self.readers, &instance)
            && !readers.iter().any(|reader| reader.instance == *instance)
            && self.asked_for.as_ref() != Some(instance)
        {
            self.readers = Readers::Unasked;
        }
        if self.readers != Readers::Unasked || !listens {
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
    /// Who judges, as the person is shown it: a yes is to that one.
    pub judge: &'a Judged,
    /// The page that is open, of the form's mission or of another.
    pub page: Option<&'a Page>,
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
    /// It cannot be sent now, or what was typed is over a limit: the form says which.
    Refused,
    /// The address was being typed: the keyboard is to leave it, then the form to follow its mission, which
    /// may be of that address.
    LeavesTheAddress,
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
    /// What was there at each yes, one of which may have been heard whatever the answer.
    said: Vec<Draft>,
    /// What the Bot proposed, when it filled the form: another device may have said yes to it.
    proposed: Option<Draft>,
    /// What [`Self::follow`] last said.
    heard: Heard,
    /// The answer to a yes was lost, never came or gave no reason: it may have been heard. One that is refused was not.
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
            said: Vec::new(),
            proposed: None,
            heard: Heard::Nothing,
            is_unanswered: false,
            problem: None,
            sending: None,
        }
    }

    /// The form that a proposal of the Bot fills, opened at `now` on this computer.
    pub fn proposed(proposal: &Proposal, now: NaiveDateTime) -> Self {
        let draft = Draft::proposed(proposal, now);
        Self {
            proposed: Some(draft.clone()),
            ..Self::new(draft)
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
    /// `mission` is that of [`Self::mission`], and `page` the one that is open. Once it is as typed, it stays so.
    pub fn follow<Z: TimeZone>(
        &mut self,
        mission: Option<&Mission>,
        page: Option<&Page>,
        is_typing_the_address: bool,
        now: DateTime<Utc>,
        zone: &Z,
    ) -> Heard {
        if self.heard != Heard::AsTyped {
            self.heard = self.hears(mission, page, is_typing_the_address, now, zone);
        }
        self.heard
    }

    pub fn heard(&self) -> Heard {
        self.heard
    }

    fn hears<Z: TimeZone>(
        &mut self,
        mission: Option<&Mission>,
        page: Option<&Page>,
        is_typing_the_address: bool,
        now: DateTime<Utc>,
        zone: &Z,
    ) -> Heard {
        let Some(mission) = mission else {
            return Heard::Nothing;
        };
        let editing = self.draft.editing().is_some();
        // All that the mission may have been made of, as far as it is known here.
        let made_of: Vec<&Draft> = self.proposed.iter().chain(&self.said).collect();
        let page = page.filter(|page| page.id == mission.id);
        let Some(asked) = page.and_then(Page::asked) else {
            return match () {
                () if editing => Heard::Nothing,
                () if mission.can_be_read() => Heard::Unsure,
                // Its page says why, and there is nothing to change in it.
                () if !made_of.is_empty() && made_of.iter().all(|one| **one == self.draft) => {
                    Heard::AsTyped
                }
                () => {
                    self.is_for_another(self.since(SPOILT, SPOILT_OF_PROPOSAL));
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
        // The address that was proposed was not typed here, unless a yes was to another one since: another
        // device may have corrected it.
        let is_as_proposed =
            self.proposed.is_some() && made_of.iter().all(|one| self.draft.has_address_of(one));
        if !self.draft.is_of(asked) && !is_as_proposed {
            return Heard::Another;
        }
        if is_typing_the_address {
            return Heard::Typing;
        }
        let (made, changed) = (
            self.since(MADE, MADE_OF_PROPOSAL),
            self.since(CHANGED, MADE_OF_PROPOSAL),
        );
        let untouched = self.draft.untouched(&made_of);
        self.said.clear();
        let differs = self.draft.was_made(&untouched, mission, asked, zone);
        (self.read, self.problem) = (None, None);
        if self.draft.change(now, zone) == Ok(None) {
            return Heard::AsTyped;
        }
        self.meanwhile = Some(if differs { changed } else { made });
        Heard::Nothing
    }

    /// What to say of a mission that is there: `lost` after a yes of this form, the only one that has its id,
    /// or `proposed` when the Bot's proposal has it.
    fn since(&self, lost: &'static str, proposed: &'static str) -> &'static str {
        match self.proposed {
            Some(_) => proposed,
            None => lost,
        }
    }

    fn is_for_another(&mut self, why: &'static str) {
        self.draft.is_for_another();
        self.said.clear();
        (self.proposed, self.is_unanswered) = (None, false);
        self.heard = Heard::Nothing;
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
            page,
        } = *around;
        let heard = self.heard;
        let page = page.filter(|page| page.id == self.draft.id());
        let failure = page.and_then(Page::failure);
        let step = self.step();
        let sending = self.sending.is_some();
        let unsure = heard == Heard::Unsure;
        let editing = self.draft.editing().is_some();
        let is_reading = sending && step == Step::New;
        let missions = state.map_or(&[][..], State::missions);
        let is_full = missions.iter().filter(|one| !one.has_ended()).count() >= MOST_MISSIONS;
        let is_a_list = self.read.as_ref().is_none_or(ListRead::is_a_list);
        let failure = failure.filter(|_| unsure);
        let is_erased =
            editing && state.is_some_and(|state| state.mission(self.draft.id()).is_none());
        let may = listens && !sending && !unsure && !is_erased;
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
            () if is_erased => own(ERASED),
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
            () if heard == Heard::Another => own(self.since(OTHER_MADE, OTHER_MADE_OF_PROPOSAL)),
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

    /// What [`Does::Send`] asks of the server, `around` being what the person was shown.
    pub fn send<Z: TimeZone>(&mut self, around: &Around, now: DateTime<Utc>, zone: &Z) -> Sends {
        let shows = self.shows(around);
        if shows.does != Does::Send || !shows.can_press {
            return Sends::Refused;
        }
        if self.heard == Heard::Typing {
            return Sends::LeavesTheAddress;
        }
        if self.heard == Heard::Another {
            self.is_for_another(self.since(OTHER_MADE, OTHER_MADE_OF_PROPOSAL));
        }
        // The page may show something else by now: the yes is to what was just read.
        let is_old = self.read.as_ref().is_some_and(|read| read.is_old(now));
        if is_old {
            self.read = None;
        }
        let draft = &self.draft;
        let ask = match (self.step(), around.judge) {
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
                if matches!(ask, Ask::Make(_)) && !self.said.contains(&self.draft) {
                    self.said.push(self.draft.clone());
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

    /// The answer to `ask`, which came at `now` for the request `sending`: that of a form that was left is not
    /// this one's.
    pub fn answered(
        &mut self,
        ask: &Ask,
        result: &Result<Value, String>,
        now: DateTime<Utc>,
    ) -> Answered {
        self.sending = None;
        match (ask, result) {
            (Ask::ReadList { url, .. }, Ok(answer)) => {
                match ListRead::read(answer, now) {
                    // The yes would be to a page that was not shown.
                    Some(_) if !self.draft.is_at(url) => {}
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
                    self.is_unanswered |= matches!(&**why, LOST | NO_RECEIPT | UNNAMED_ERROR);
                    if !self.is_unanswered {
                        self.said.clear();
                    }
                }
                Answered::Refused
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::Duration;
    use serde_json::json;

    use super::super::mission::Judge;
    use super::*;

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 30, 10, 0, 0).unwrap()
    }

    /// A form with all that a new mission needs.
    fn typed() -> MissionForm {
        let mut draft = Draft::new(now().naive_utc());
        draft.address = "flats.example/lyon".into();
        draft.question = "Two rooms".into();
        MissionForm::new(draft)
    }

    fn judge() -> Judged {
        Judged::By(Judge {
            instance: "claude".into(),
            model: "haiku".into(),
            says: "Haiku, Claude".into(),
            pays: String::new(),
            terms: String::new(),
            refusal: None,
        })
    }

    /// The Bot with the missions of `ids`.
    fn holding(ids: &[&str]) -> State {
        let line = |id: &&str| {
            json!({"id": id, "title": "Flats in Lyon", "state": "active", "version": 1,
            "counts": {}})
        };
        let missions: Vec<Value> = ids.iter().map(line).collect();
        State::read(&json!({ "missions": missions })).expect("a state")
    }

    /// The page of the mission `id`, which asks `question` about the list `url`.
    fn page(id: &str, url: &str, question: &str) -> Page {
        let mut page = Page::new(id);
        let state = holding(&[id]);
        let asked = json!({"version": 1, "url": url, "question": question, "keepInMind": [],
            "everyMinutes": 60, "readings": 20, "read": 0,
            "model": {"instanceId": "claude", "model": "haiku"}, "endsAt": "2027-03-30T23:59:59.000Z"});
        for ask in page.asks(state.mission(id).expect("it")) {
            if let Ask::Asked(_) = ask {
                page.take(&ask, &Ok(asked.clone()), now());
            }
        }
        page
    }

    struct Client {
        form: MissionForm,
        state: State,
        judge: Judged,
        page: Option<Page>,
        listens: bool,
    }

    impl Client {
        fn new(form: MissionForm) -> Self {
            Self {
                form,
                state: holding(&[]),
                judge: judge(),
                page: None,
                listens: true,
            }
        }

        fn around(&self) -> Around<'_> {
            Around {
                state: Some(&self.state),
                listens: self.listens,
                judge: &self.judge,
                page: self.page.as_ref(),
            }
        }

        fn shows(&self) -> Shows {
            self.form.shows(&self.around())
        }

        fn follow(&mut self, is_typing: bool) -> Heard {
            let mission = self.form.mission(&self.state).cloned();
            let page = self.page.as_ref();
            (self.form).follow(mission.as_ref(), page, is_typing, now(), &Utc)
        }

        fn send(&mut self) -> Sends {
            let mut form = self.form.clone();
            let sends = form.send(&self.around(), now(), &Utc);
            self.form = form;
            sends
        }

        /// Sends what the button asks, and takes what came of it.
        fn sends(&mut self, result: Result<Value, String>) -> Ask {
            let sends = self.send();
            let Sends::Ask(ask) = sends else {
                panic!("nothing is sent: {sends:?}, {:?}", self.shows());
            };
            self.form.sending = Some(1);
            self.form.answered(&ask, &result, now());
            ask
        }

        /// The page was read, and the yes to it lost.
        fn loses_a_yes(&mut self) -> Ask {
            self.sends(list());
            self.sends(Err(LOST.into()))
        }
    }

    fn list() -> Result<Value, String> {
        Ok(json!({"url": "https://flats.example/lyon", "title": "Flats in Lyon", "count": 3}))
    }

    #[test]
    fn nothing_is_sent_that_the_form_does_not_offer() {
        let mut client = Client::new(typed());
        client.listens = false;
        assert_eq!(client.send(), Sends::Refused);
        client.listens = true;
        client.sends(list());
        client.judge = Judged::Loading;
        assert_eq!(client.send(), Sends::Refused, "nobody was shown");
        client.judge = judge();
        assert!(matches!(client.send(), Sends::Ask(Ask::Make(_))));
        client.form.sending = Some(2);
        assert_eq!(
            client.send(),
            Sends::Refused,
            "a second press makes no other"
        );
    }

    /// A yes is to what the page showed: neither of nothing, nor of another address.
    #[test]
    fn a_yes_is_to_the_page_that_was_shown() {
        let mut client = Client::new(typed());
        client.sends(Ok(json!({"url": "https://flats.example/", "count": 0})));
        assert_eq!(client.send(), Sends::Refused, "there is no list");
        let mut client = Client::new(typed());
        let Sends::Ask(ask) = client.send() else {
            panic!("the page is not read");
        };
        client.form.sending = Some(1);
        client.form.draft.address = "else.example".into();
        client.form.answered(&ask, &list(), now());
        assert_eq!(client.form.step(), Step::New);
        // Long after it was shown, it is read again first.
        let mut client = Client::new(typed());
        client.sends(list());
        let mut form = client.form.clone();
        let later = now() + Duration::minutes(11);
        let again = form.send(&client.around(), later, &Utc);
        assert!(matches!(again, Sends::Ask(Ask::ReadList { .. })));
    }

    /// Read by a client twice in a row, the form still closes.
    #[test]
    fn a_yes_that_was_heard_is_said_until_the_form_closes() {
        let mut client = Client::new(typed());
        client.loses_a_yes();
        let id = client.form.draft.id().to_owned();
        client.state = holding(&[&id]);
        assert_eq!(client.follow(false), Heard::Unsure);
        assert_eq!(
            client.send(),
            Sends::Refused,
            "what it is now is not known yet"
        );
        client.page = Some(page(&id, "https://flats.example/lyon", "Two rooms"));
        assert_eq!(client.follow(false), Heard::AsTyped);
        assert_eq!(client.follow(false), Heard::AsTyped);
    }

    #[test]
    fn what_was_typed_since_a_yes_that_no_answer_came_to_is_kept() {
        for why in [LOST, NO_RECEIPT, UNNAMED_ERROR] {
            let mut client = Client::new(typed());
            client.sends(list());
            client.sends(Err(why.into()));
            let id = client.form.draft.id().to_owned();
            client.form.go_back();
            client.form.draft.question = "Three rooms".into();
            client.state = holding(&[&id]);
            client.page = Some(page(&id, "https://flats.example/lyon", "Two rooms"));
            assert_eq!(client.follow(false), Heard::Nothing, "{why}");
            assert_eq!(client.shows().step, Step::Edit);
            assert_eq!(client.form.draft.question, "Three rooms");
        }
    }

    #[test]
    fn the_page_of_another_mission_says_nothing_of_this_one() {
        let mut client = Client::new(typed());
        client.loses_a_yes();
        let id = client.form.draft.id().to_owned();
        client.state = holding(&[&id, "other"]);
        client.page = Some(page("other", "https://bikes.example/", "A cargo bike"));
        assert_eq!(client.follow(false), Heard::Unsure);
        client.form.draft.title = "Mine".into();
        client.page = Some(page(&id, "https://flats.example/lyon", "Two rooms"));
        assert_eq!(client.follow(false), Heard::Nothing);
        assert_eq!(client.shows().step, Step::Edit);
        client.page = Some(page("other", "https://bikes.example/", "A cargo bike"));
        client.follow(false);
        assert_eq!(client.form.draft.question, "Two rooms");
    }

    /// The first list is followed since a yes whose answer was lost, and the address is now of another.
    #[test]
    fn another_address_makes_one_other_mission() {
        let mut client = Client::new(typed());
        client.loses_a_yes();
        let first = client.form.draft.id().to_owned();
        client.form.go_back();
        client.form.draft.address = "bikes.example".into();
        client.state = holding(&[&first]);
        client.page = Some(page(&first, "https://flats.example/lyon", "Two rooms"));
        assert_eq!(client.follow(true), Heard::Another);
        client.form.draft.address = "flats.example/lyon".into();
        assert_eq!(client.follow(true), Heard::Typing);
        assert_eq!(client.send(), Sends::LeavesTheAddress);
        client.form.draft.address = "bikes.example".into();
        client.follow(false);
        assert!(matches!(client.send(), Sends::Ask(Ask::ReadList { .. })));
        client.form.sending = Some(2);
        let second = client.form.draft.id().to_owned();
        assert_ne!(second, first);
        assert_eq!(client.send(), Sends::Refused);
        assert_eq!(client.form.draft.id(), second);
    }

    fn proposal() -> Proposal {
        Proposal {
            id: "p1".into(),
            title: "Flats in Lyon".into(),
            address: "https://flats.example/lyon".into(),
            question: "Two rooms".into(),
            most: None,
            minutes: 60,
        }
    }

    /// What another device made of a proposal, no yes having been said here.
    #[test]
    fn a_proposal_made_elsewhere_is_no_yes_that_was_lost() {
        let proposal = proposal();
        let filled = || Client::new(MissionForm::proposed(&proposal, now().naive_utc()));
        let made = |client: &mut Client| {
            client.state = holding(&["p1"]);
            client.page = Some(page("p1", &proposal.address, &proposal.question));
        };
        let notice = |client: &Client| client.shows().notice.unwrap_or_default();
        // Nothing was typed: its page says it all.
        let mut client = filled();
        client.sends(list());
        made(&mut client);
        assert_eq!(client.follow(false), Heard::AsTyped);
        // What was typed is a change of it, also after a yes that was refused.
        for refused in [false, true] {
            let mut client = filled();
            client.form.draft.question = "Three rooms".into();
            if refused {
                client.sends(list());
                client.sends(Err("This mission was made already.".into()));
            }
            made(&mut client);
            assert_eq!(client.follow(false), Heard::Nothing);
            assert_eq!(client.shows().step, Step::Edit);
            let said = notice(&client);
            assert!(said.contains("another device") && !said.contains("lost"));
            let Sends::Ask(Ask::Change { id, changes }) = client.send() else {
                panic!("what was typed is not sent");
            };
            assert_eq!((&*id, &changes["question"]), ("p1", &json!("Three rooms")));
        }
        // An address of another list is of another mission.
        let mut client = filled();
        client.form.draft.address = "bikes.example".into();
        made(&mut client);
        assert_eq!(client.follow(false), Heard::Another);
        assert!(!notice(&client).contains("lost"));
        assert!(matches!(client.send(), Sends::Ask(Ask::ReadList { .. })));
        assert!(!notice(&client).contains("lost"));
        assert_ne!(client.form.draft.id(), "p1");
        // One that cannot be read any more says why on its page, but keeps what was typed here.
        let spoilt = json!({"id": "p1", "title": "Flats in Lyon", "state": "unreadable"});
        let spoilt = State::read(&json!({ "missions": [spoilt] })).expect("a state");
        let mut client = filled();
        client.state = spoilt.clone();
        assert_eq!(client.follow(false), Heard::AsTyped);
        let mut client = filled();
        client.form.draft.question = "Three rooms".into();
        client.state = spoilt;
        assert_eq!(client.follow(false), Heard::Nothing);
        let said = notice(&client);
        assert!(said.contains("another device") && !said.contains("lost"));
        assert_ne!(client.form.draft.id(), "p1");
    }

    /// An address that nobody typed here is no other list's.
    #[test]
    fn an_address_corrected_elsewhere_is_of_the_same_mission() {
        for typed in [None, Some("Three rooms")] {
            let mut client = Client::new(MissionForm::proposed(&proposal(), now().naive_utc()));
            client.sends(list());
            if let Some(question) = typed {
                client.form.draft.question = question.into();
            }
            client.state = holding(&["p1"]);
            client.page = Some(page("p1", "https://flats.example/lyon?lift=1", "Two rooms"));
            let expected = match typed {
                None => Heard::AsTyped,
                Some(_) => Heard::Nothing,
            };
            assert_eq!(client.follow(false), expected);
            if typed.is_some() {
                let sends = client.send();
                assert!(matches!(&sends, Sends::Ask(Ask::Change { id, .. }) if id == "p1"));
            }
        }
    }

    /// The yes was to another list, then the address that was proposed was typed again.
    #[test]
    fn the_proposed_address_typed_after_a_yes_to_another_is_of_another_mission() {
        let mut form = MissionForm::proposed(&proposal(), now().naive_utc());
        form.draft.address = "bikes.example".into();
        let mut client = Client::new(form);
        client.loses_a_yes();
        client.form.draft.address = proposal().address;
        client.state = holding(&["p1"]);
        client.page = Some(page("p1", "https://bikes.example", "Two rooms"));
        assert_eq!(client.follow(false), Heard::Another);
    }

    /// Nothing tells whose yes was heard: what was typed here is kept, whatever the mission was made of.
    #[test]
    fn what_a_lost_yes_said_stays_when_another_device_said_another() {
        let after = |typed: fn(&mut Draft), asks: &str| {
            let mut form = MissionForm::proposed(&proposal(), now().naive_utc());
            form.draft.question = "Two rooms with a lift".into();
            form.draft.sentences = "No car\nNo stairs".into();
            let mut client = Client::new(form);
            client.loses_a_yes();
            typed(&mut client.form.draft);
            client.state = holding(&["p1"]);
            client.page = Some(page("p1", "https://flats.example/lyon", asks));
            client.follow(false);
            let Sends::Ask(Ask::Change { changes, .. }) = client.send() else {
                panic!("what was typed is not sent");
            };
            changes
        };
        // The other device's was heard.
        let changes = after(|_| (), "Two rooms");
        assert_eq!(changes["question"], "Two rooms with a lift");
        assert_eq!(changes["keepInMind"], json!(["No car", "No stairs"]));
        // The one said here was, and what was typed since goes back to what was proposed.
        let back = |draft: &mut Draft| draft.question = "Two rooms".into();
        let changes = after(back, "Two rooms with a lift");
        assert_eq!(changes["question"], "Two rooms");
        // A blank more or less is nothing typed, but the rest of what was typed back is.
        let back = |draft: &mut Draft| draft.question = "Two rooms ".into();
        let changes = after(back, "Two rooms with a lift");
        assert_eq!(changes["question"], "Two rooms");
        // So does a sentence that was taken away since, which the mission may have, and an amount of which the
        // currency alone is left.
        let proposed = Draft::proposed(&proposal(), now().naive_utc());
        let (mut said, mut typed) = (proposed.clone(), proposed.clone());
        said.sentences = "No car\nNo stairs".into();
        typed.sentences = "No car".into();
        (said.amount, said.currency) = ("900".into(), "CHF".into());
        typed.currency = "CHF".into();
        let untouched = typed.untouched(&[&proposed, &said]);
        assert_eq!(untouched.sentences, "No stairs");
        assert_eq!(untouched.amount, "900");
    }

    /// One of two yeses was heard, and what was typed goes back to the other.
    #[test]
    fn what_is_typed_after_two_lost_yeses_is_kept_whichever_was_heard() {
        for (first, second) in [("Two rooms", "Three rooms"), ("Three rooms", "Two rooms")] {
            let mut form = typed();
            form.draft.question = first.into();
            let mut client = Client::new(form);
            client.loses_a_yes();
            client.form.draft.question = second.into();
            client.sends(Err(LOST.into()));
            client.form.draft.question = "Two rooms".into();
            let id = client.form.draft.id().to_owned();
            client.state = holding(&[&id]);
            client.page = Some(page(&id, "https://flats.example/lyon", "Three rooms"));
            client.follow(false);
            let Sends::Ask(Ask::Change { changes, .. }) = client.send() else {
                panic!("what was typed is not sent");
            };
            assert_eq!(changes["question"], "Two rooms");
        }
    }

    /// Its address too: a blank after it is no other one.
    #[test]
    fn a_blank_after_the_proposed_address_makes_no_other_mission() {
        let mut client = Client::new(MissionForm::proposed(&proposal(), now().naive_utc()));
        client.form.draft.address.push(' ');
        client.state = holding(&["p1"]);
        client.page = Some(page("p1", "https://flats.example/lyon?lift=1", "Two rooms"));
        assert_eq!(client.follow(false), Heard::AsTyped);
    }

    #[test]
    fn a_mission_that_was_erased_takes_no_change() {
        let mut client = Client::new(MissionForm::proposed(&proposal(), now().naive_utc()));
        client.form.draft.question = "Three rooms".into();
        client.state = holding(&["p1"]);
        client.page = Some(page("p1", "https://flats.example/lyon", "Two rooms"));
        client.follow(false);
        assert!(client.shows().can_press);
        client.state = holding(&[]);
        client.follow(false);
        assert_eq!(client.shows().notice.as_deref(), Some(ERASED));
        assert_eq!(client.send(), Sends::Refused);
        assert_eq!(client.form.draft.question, "Three rooms");
    }

    #[test]
    fn a_yes_to_a_proposal_can_be_lost_too() {
        let proposal = Proposal {
            most: Some(("900".into(), "CHF".into())),
            minutes: 120,
            ..proposal()
        };
        let mut form = MissionForm::proposed(&proposal, now().naive_utc());
        form.draft.question = "Three rooms".into();
        let mut client = Client::new(form);
        let Ask::Make(making) = client.loses_a_yes() else {
            panic!("no yes was said");
        };
        assert_eq!(making["most"], json!({"amount": 900, "currency": "CHF"}));
        assert_eq!(
            (&making["id"], &making["everyMinutes"]),
            (&json!("p1"), &json!(120))
        );
        client.state = holding(&["p1"]);
        client.page = Some(page("p1", &proposal.address, "Three rooms"));
        client.form.draft.title = "Mine".into();
        client.follow(false);
        assert_eq!(client.shows().step, Step::Edit);
        assert!(client.shows().notice.is_some());
        let Sends::Ask(Ask::Change { changes, .. }) = client.send() else {
            panic!("what was typed is not sent");
        };
        assert_eq!(changes["title"], "Mine");
        assert!(changes.get("question").is_none(), "{changes}");
    }

    #[test]
    fn who_can_judge_is_asked_for_once_and_again_for_an_agent_that_was_not_there() {
        let wakes = |instance: &str| {
            let set = json!({"settings": {"wakes": {"instanceId": instance, "model": "haiku", "limit": 20}}});
            let state = State::read(&set).expect("a state");
            state.settings.and_then(|set| set.wakes).expect("a model")
        };
        let (claude, other) = (wakes("claude"), wakes("other"));
        let mut judges = Judges::default();
        assert!(!judges.ask(Some(&claude), false), "nothing would hear it");
        assert!(judges.ask(Some(&claude), true));
        assert!(!judges.ask(Some(&claude), true));
        judges.take(&Ok(json!({"readers": [{"instanceId": "claude"}]})));
        assert!(matches!(judges.judged(Some(&claude)), Judged::By(_)));
        // It is not said to be gone before that is known, connected or not.
        assert!(!judges.ask(Some(&other), false));
        assert_eq!(judges.judged(Some(&other)), Judged::Loading);
        assert!(judges.ask(Some(&other), true));
    }
}
