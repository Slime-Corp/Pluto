//! The Library: the kinds of things that an agent can be asked to draw, as the server keeps them,
//! and the page that one is asked for on (`pluto_core::library_kinds`). Its composer is
//! [`Target::Design`]: the server first makes the design's folder and its project, then the thread
//! starts there, or draws when the kind is an image. A kind is added, changed or moved on the computer.

use std::sync::Arc;

use pluto_core::library_kinds::sheet::{self, Look, Offer, PREPARE, Piece, Prepared, Sheet, Word};
use pluto_core::library_kinds::{CAPABILITY, Kind, SUBSCRIBE, State};
use pluto_core::model_options;
use pluto_core::protocol::Action;
use serde_json::{Value, json};

use crate::compose::Target;
use crate::library_design::{self, DesignLook};
use crate::session::{Session, sentence};
use crate::times::return_line;
use crate::{Core, Hub};

const LIVE: &str = "library-kinds:live";
const PREPARING: &str = "library-kinds:prepare";
const UNREADABLE: &str = "The server's answer is in a form that Pluto cannot read.";

/// What the phone knows of the Library of its server.
#[derive(Default)]
pub struct Library {
    /// As the server last said it.
    state: Option<State>,
    followed: bool,
    /// Why the state comes no more.
    failure: Option<String>,
    sheet: Sheet,
    asked: Option<Asked>,
    /// The thread of the design that was asked for last, until its page opens it.
    started: Option<String>,
}

/// A design on its way: the server makes it ready, then its thread starts. Its attachments stay
/// with its composer, which does not show meanwhile.
pub struct Asked {
    pub text: String,
    pub title: String,
    pub model: Value,
    pub access: String,
    pub interaction: &'static str,
    /// The `launch:` request of its thread, once the design is ready.
    launch: Option<String>,
}

impl Asked {
    pub fn new(
        text: &str,
        title: String,
        model: Value,
        access: String,
        interaction: &'static str,
    ) -> Self {
        Self {
            text: text.to_owned(),
            title,
            model,
            access,
            interaction,
            launch: None,
        }
    }
}

impl Library {
    pub fn is_busy(&self) -> bool {
        self.asked.is_some()
    }
}

/// Without it, nothing says a word of the Library.
pub fn is_kept(session: &Session) -> bool {
    session.state.config["environment"]["capabilities"][CAPABILITY] == true
}

fn looks(session: &Session) -> Vec<Look> {
    sheet::looks(&session.state.projects, session.scratch_root())
}

/// What the page of a design offers now.
fn offered<'a>(state: &'a State, sheet: &Sheet, looks: &'a [Look]) -> Option<Offer<'a>> {
    Some(Offer {
        kind: sheet.kind(state)?,
        looks,
        drawers: &state.drawers,
    })
}

/// Whether the design's page asks for something that an agent draws with a tool of its own: its
/// model is chosen on the page.
pub fn is_drawn(session: &Session) -> bool {
    let library = &session.library;
    let kind = library.state.as_ref();
    let kind = kind.and_then(|state| library.sheet.kind(state));
    kind.is_some_and(|kind| kind.is_drawn)
}

fn follow(session: &mut Session) {
    if !is_kept(session) {
        return;
    }
    session.library.followed = true;
    session.library.failure = None;
    session.send(Action::Stream {
        key: LIVE.into(),
        method: SUBSCRIBE,
        payload: json!({}),
    });
}

/// A new connection follows what the last one did, but for a server that keeps the Library no more.
pub fn connected(session: &mut Session) {
    if !is_kept(session) {
        session.library.state = None;
        session.library.followed = false;
    } else if session.library.followed {
        follow(session);
    }
}

/// Asks the server to make a design ready.
pub fn ask(session: &mut Session, mut asked: Asked) -> Result<(), String> {
    if session.library.is_busy() {
        return Err("The server still makes the last one ready.".into());
    }
    let looks = looks(session);
    let library = &mut session.library;
    let state = library.state.as_ref();
    let offer = state.and_then(|state| offered(state, &library.sheet, &looks));
    let offer = offer.ok_or("The server has not told its Library yet.")?;
    if let Some(why) = library.sheet.refusal(offer) {
        return Err(why.to_owned());
    }
    if let Some(drawer) = library.sheet.drawer(offer) {
        asked.model = model_options::wire(&drawer);
        // An agent that draws does nothing else: the server holds it to that.
        asked.access = "approval-required".into();
        asked.interaction = "default";
    }
    let payload = library.sheet.prepare(offer, &asked.text, None, None);
    session.request(PREPARING, PREPARE, payload);
    if let Some(Err(error)) = session.replies.remove(PREPARING) {
        return Err(error);
    }
    session.library.asked = Some(asked);
    Ok(())
}

/// Hears what the server tells of the Library; true when `key` was asked for it.
pub fn answered(session: &mut Session, key: &str, result: &Result<Value, String>) -> bool {
    match key {
        LIVE => told(&mut session.library, result),
        PREPARING => prepared(session, result),
        _ => return false,
    }
    true
}

fn told(library: &mut Library, result: &Result<Value, String>) {
    let state = result.as_ref().map_err(String::clone);
    let state = state.and_then(|value| State::read(value).ok_or_else(|| UNREADABLE.into()));
    match state {
        Ok(state) => {
            library.state = Some(state);
            library.followed = true;
            library.failure = None;
        }
        Err(failure) => {
            // "Try again" asks for it anew.
            library.followed = false;
            library.failure = Some(failure);
        }
    }
}

/// The design is ready, or refused.
fn prepared(session: &mut Session, result: &Result<Value, String>) {
    let Some(mut asked) = session.library.asked.take() else {
        return;
    };
    let place = result.as_ref().map_err(String::clone);
    let place = place.and_then(|value| Prepared::read(value).ok_or_else(|| UNREADABLE.into()));
    match place.and_then(|place| start(session, &asked, &place)) {
        Ok(launch) => {
            asked.launch = Some(launch);
            session.library.asked = Some(asked);
        }
        Err(error) => give_back(session, asked, &error),
    }
}

/// Starts the design's thread; returns the key of its request.
fn start(session: &mut Session, asked: &Asked, place: &Prepared) -> Result<String, String> {
    let composer = Target::Design.key();
    let thread = uuid::Uuid::new_v4().to_string();
    let mut input = pluto_core::commands::launch_input(
        &thread,
        &place.project,
        &asked.title,
        &asked.text,
        &asked.model,
        &asked.access,
        asked.interaction,
    );
    input["initialMessage"]["attachments"] = json!(session.wire_attachments(&composer)?);
    place.lead(&mut input);
    if !session.launch(&thread, input, composer, asked.text.clone()) {
        return Err(session.not_sent().into());
    }
    Ok(format!("launch:{thread}"))
}

fn give_back(session: &mut Session, asked: Asked, error: &str) {
    if !asked.text.is_empty() {
        let unsent = session.unsent.entry(Target::Design.key()).or_default();
        unsent.push(asked.text);
    }
    session.show_toast(format!(
        "Could not start the design: {} Your text is back in the composer.",
        sentence(error)
    ));
}

/// The server took the thread `key` (`launch:…`), or refused it: the session gives back what was
/// typed for the one it refused.
pub fn launched(session: &mut Session, key: &str, taken: bool) {
    if let Some(thread) = library_design::launched(session, key, taken) {
        session.library.started = Some(thread);
    }
    let library = &mut session.library;
    let ours = |asked: &mut Asked| asked.launch.as_deref() == Some(key);
    if library.asked.take_if(ours).is_some() && taken {
        library.sheet.started();
        library.started = key.strip_prefix("launch:").map(str::to_owned);
    }
}

/// Asks where the look of the project that the design takes it from is told, when it takes one;
/// `again` when it is known already too.
pub fn look_at(session: &mut Session, hub: &Arc<Hub>, again: bool) {
    let looks = looks(session);
    let library = &session.library;
    let state = library.state.as_ref();
    let offer = state.and_then(|state| offered(state, &library.sheet, &looks));
    let project = offer.and_then(|offer| library.sheet.look_project(offer));
    let project = project.map(str::to_owned);
    library_design::look_at(session, hub, project, again);
}

/// The connection is gone: what was asked is there to be asked again, and the server knows it for
/// the same design. A thread that the link sends again is still on its way.
pub fn lost(session: &mut Session) {
    let waits = |asked: &Asked| {
        let launch = asked.launch.as_deref();
        launch.is_some_and(|key| session.is_sending(key))
    };
    if session.library.asked.as_ref().is_none_or(waits) {
        return;
    }
    let asked = session.library.asked.take();
    // The session gave back what a lost thread was to start with.
    if let Some(asked) = asked.filter(|asked| asked.launch.is_none()) {
        give_back(session, asked, "the connection dropped");
    }
}

/// A kind on the Library's page.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct KindRow {
    pub id: String,
    pub name: String,
    pub icon: String,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct LibraryView {
    /// None until the server told them.
    pub kinds: Option<Vec<KindRow>>,
    /// Why what shows may be old, or does not come: asking again may help.
    pub failure: Option<String>,
    /// What the server has to say of its kinds.
    pub problem: Option<String>,
}

/// What can be chosen for a design.
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum DesignChoice {
    Size,
    Look,
    /// Engine chosen for this use when local plugins offer two or more engines.
    Engine,
    /// One of the kind's own choices.
    Own {
        id: String,
    },
    /// Who draws an image.
    Drawer,
    /// A setting of the model that draws.
    Setting {
        id: String,
    },
}

impl From<DesignChoice> for Word {
    fn from(choice: DesignChoice) -> Self {
        match choice {
            DesignChoice::Size => Self::Size,
            DesignChoice::Look => Self::Look,
            DesignChoice::Engine => Self::Engine,
            DesignChoice::Own { id } => Self::Choice(id),
            DesignChoice::Drawer => Self::Drawer,
            DesignChoice::Setting { id } => Self::Setting(id),
        }
    }
}

impl From<Word> for DesignChoice {
    fn from(word: Word) -> Self {
        match word {
            Word::Size => Self::Size,
            Word::Look => Self::Look,
            Word::Engine => Self::Engine,
            Word::Choice(id) => Self::Own { id },
            Word::Drawer => Self::Drawer,
            Word::Setting(id) => Self::Setting { id },
        }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DesignWord {
    pub choice: DesignChoice,
    /// What it is about: "Its look".
    pub title: String,
    pub text: String,
}

/// The page that a design is asked for on.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DesignView {
    pub name: String,
    pub icon: String,
    /// "A website for every screen, with its own look".
    pub sentence: String,
    /// Its words that have more than one choice.
    pub words: Vec<DesignWord>,
    /// Who draws it, then its settings; empty for what is not an image.
    pub drawing: Vec<DesignWord>,
    /// Why nothing can be drawn, or what to know first.
    pub notice: Option<String>,
    /// An example of what to ask.
    pub hint: String,
    /// The server makes it ready.
    pub busy: bool,
    /// Where the look of the project that it takes is told; none for its own look.
    pub look: Option<DesignLook>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DesignOption {
    pub name: String,
    /// What it is listed under, with those that say the same.
    pub group: Option<String>,
    pub chosen: bool,
}

fn icon(state: &State, kind: &Kind) -> String {
    let icon = match state.shape_of(kind).id.as_str() {
        _ if kind.is_drawn => "image",
        "phone" => "smartphone",
        "slide" => "layers",
        "page" => "file-text",
        "square" => "square",
        _ => "monitor",
    };
    icon.to_owned()
}

#[uniffi::export]
impl Core {
    /// Follows the Library, for its page; again after a failure.
    pub fn watch_library(&self) {
        self.update(|app, _| {
            if !app.session.library.followed {
                follow(&mut app.session);
            }
        });
    }

    pub fn library(&self) -> LibraryView {
        self.read(|app| {
            let library = &app.session.library;
            let state = library.state.as_ref();
            let row = |state: &State| {
                let kinds = state.on_a_phone().into_iter();
                let row = kinds.map(|kind| KindRow {
                    id: kind.id.clone(),
                    name: kind.name.clone(),
                    icon: icon(state, kind),
                });
                row.collect()
            };
            LibraryView {
                kinds: state.map(row),
                failure: library.failure.clone(),
                problem: state.and_then(|state| state.problem.clone()),
            }
        })
    }

    /// Turns the page of a design to the kind `id`.
    pub fn open_design(&self, id: String) {
        self.update(|app, hub| {
            app.session.library.sheet.turn_to(&id);
            app.session.library.started = None;
            look_at(&mut app.session, hub, true);
        });
    }

    /// None until the server told its kinds, and when it has none.
    pub fn design(&self) -> Option<DesignView> {
        self.read(|app| {
            let library = &app.session.library;
            let state = library.state.as_ref()?;
            let looks = looks(&app.session);
            let (sheet, now) = (&library.sheet, chrono::Utc::now());
            let offer = offered(state, sheet, &looks)?;
            let kind = offer.kind;
            let sentence = sheet.sentence(offer);
            let word = |piece: Piece| {
                let word = piece.word?;
                Some(DesignWord {
                    title: sheet.title(offer, &word),
                    text: piece.text,
                    choice: word.into(),
                })
            };
            let has_others = |word: &DesignWord| {
                let word = Word::from(word.choice.clone());
                sheet.choices(offer, &word, now).len() > 1
            };
            let words = sentence.iter().cloned().filter_map(word);
            let limit = || {
                let limit = sheet.limit(offer, now)?;
                let format = app.session.prefs.get("timestampFormat");
                let format = format.as_str().unwrap_or("locale");
                let back = return_line(limit.resets_at, now, format, app.clock_24h);
                let said = [Some(limit.text.clone()), back].into_iter().flatten();
                Some(said.collect::<Vec<_>>().join(" "))
            };
            Some(DesignView {
                name: kind.name.clone(),
                icon: icon(state, kind),
                words: words.filter(has_others).collect(),
                sentence: sentence.into_iter().map(|piece| piece.text).collect(),
                drawing: sheet.drawing(offer).into_iter().filter_map(word).collect(),
                notice: sheet.refusal(offer).map(str::to_owned).or_else(limit),
                hint: kind.hint.clone(),
                busy: library.is_busy(),
                look: library_design::look(&app.session),
            })
        })
    }

    pub fn design_options(&self, choice: DesignChoice) -> Vec<DesignOption> {
        self.read(|app| {
            let library = &app.session.library;
            let looks = looks(&app.session);
            let state = library.state.as_ref();
            let offer = state.and_then(|state| offered(state, &library.sheet, &looks));
            let Some(offer) = offer else {
                return Vec::new();
            };
            let choices = library
                .sheet
                .choices(offer, &choice.into(), chrono::Utc::now());
            let options = choices.into_iter().map(|one| DesignOption {
                name: one.name,
                group: one.group,
                chosen: one.chosen,
            });
            options.collect()
        })
    }

    /// Takes the option at `place` of [`Self::design_options`].
    pub fn choose_design(&self, choice: DesignChoice, place: u32) {
        self.update(|app, hub| {
            let looks = looks(&app.session);
            let library = &mut app.session.library;
            let state = library.state.as_ref();
            if let Some(offer) = state.and_then(|state| offered(state, &library.sheet, &looks)) {
                library.sheet.choose(offer, &choice.into(), place as usize);
            }
            look_at(&mut app.session, hub, false);
        });
    }

    /// The thread of the design asked for on this page, once it started.
    pub fn take_design(&self) -> Option<String> {
        // Nothing changes for the other screens: no notification.
        self.hub.lock().session.library.started.take()
    }
}

#[cfg(test)]
#[path = "library/tests.rs"]
mod tests;
