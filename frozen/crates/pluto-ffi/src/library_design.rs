//! What the Library does of a design beside showing it (`pluto_core::library_design`): the look of the
//! project that a design takes it from, and what there is of the one that is open: its directions,
//! the look that it gives a project, what was built from it.

use std::collections::HashMap;
use std::sync::Arc;

use chrono::Utc;
use pluto_core::library_design::{
    self as design, BuildAsked, CAPABILITY, Call, Look, LookAsked, Parts, Proposed,
};
use pluto_core::library_kinds::sheet::{self, CodeProject};
use pluto_core::model_options;
use pluto_core::protocol::Action;
use serde_json::Value;

use crate::compose::{self, Target};
use crate::library_made::UNREADABLE;
use crate::session::{Session, sentence};
use crate::times::relative_time;
use crate::{Core, Hub};

/// What the keys of its requests start with.
pub const PREFIX: &str = "library-design:";
const LOST: &str = "The connection dropped.";
/// Of the thread that reads a look, among the composers: it has no text to give back.
const READER: &str = "look";

/// What the phone knows of it.
#[derive(Default)]
pub struct Designs {
    calls: HashMap<u64, Call>,
    sent: u64,
    /// The look of the project that the design's page takes it from; none while it is asked.
    seen: Option<(String, Option<Result<Look, String>>)>,
    reading: Option<Reading>,
    beside: Beside,
    /// What to ask in a new thread of a project, once.
    built: Option<BuildAsked>,
}

/// An agent asked to read a look, until its thread started.
struct Reading {
    project: String,
    /// Asked again under this id, the server answers the same design.
    request: String,
    model: Value,
    access: String,
    waits: bool,
    /// Its thread, until the server took it or refused it.
    launch: Option<String>,
}

impl Reading {
    fn is_on_its_way(&self) -> bool {
        self.waits || self.launch.is_some()
    }
}

/// What each picture of a comparison is of, or why there is none.
type PictureNames = Result<Vec<String>, String>;

/// What there is of the one that is open.
#[derive(Default)]
struct Beside {
    id: String,
    parts: Parts,
    /// The request that `parts` answered: an older one that comes later says nothing new.
    parts_by: u64,
    failure: Option<String>,
    /// What is waited for.
    busy: Option<&'static str>,
    proposed: Option<Result<Proposed, String>>,
    /// The request that `proposed` answered.
    proposed_by: u64,
    /// The comparison that is open, and what its pictures are of.
    compared: Option<(String, Option<PictureNames>)>,
}

fn can(session: &Session) -> bool {
    session.state.config["environment"]["capabilities"][CAPABILITY] == true
}

fn projects(session: &Session) -> Vec<CodeProject> {
    sheet::code_projects(&session.state.projects, session.scratch_root())
}

fn ask(session: &mut Session, hub: &Arc<Hub>, call: Call) {
    session.design.sent += 1;
    let number = session.design.sent;
    let sent = session.send(Action::Request {
        key: format!("{PREFIX}{number}"),
        method: call.method(),
        payload: call.payload(),
    });
    if sent {
        session.design.calls.insert(number, call);
    } else {
        let why = session.not_sent().to_owned();
        told(session, Some(hub), number, call, &Err(why));
    }
}

/// Asks what there is of the one that is open, `id`: it opened, or may have changed.
pub fn read(session: &mut Session, hub: &Arc<Hub>, id: &str) {
    if !can(session) {
        return;
    }
    let beside = &mut session.design.beside;
    if beside.id != id {
        *beside = Beside {
            id: id.to_owned(),
            ..Beside::default()
        };
    }
    let gives_a_look = beside.parts.look.is_some();
    ask(session, hub, Call::Parts { id: id.into() });
    if gives_a_look {
        ask(session, hub, Call::ProposedLook { id: id.into() });
    }
    // A cut took the pictures that were on their way.
    if let Some((comparison, names)) = &session.design.beside.compared {
        let has = |place| session.ready_asset(&pair_key(comparison, place)).is_some();
        let is_whole = matches!(names, Some(Ok(names)) if (0..names.len()).all(has));
        if !is_whole {
            let comparison = comparison.clone();
            ask_comparison(session, hub, comparison);
        }
    }
}

fn ask_comparison(session: &mut Session, hub: &Arc<Hub>, comparison: String) {
    let found = session.design.beside.parts.compared(&comparison);
    if let Some(build) = found.map(|(build, _)| build.id.clone()) {
        ask(session, hub, Call::Comparison { build, comparison });
    }
}

/// Hears the answer to what this module asked by `key`.
pub fn answered(session: &mut Session, hub: &Arc<Hub>, key: &str, result: &Result<Value, String>) {
    let number = key.strip_prefix(PREFIX).map(str::parse);
    if let Some(Ok(number)) = number
        && let Some(call) = session.design.calls.remove(&number)
    {
        told(session, Some(hub), number, call, result);
    }
}

/// The connection is gone, and with it the answers to what was asked.
pub fn lost(session: &mut Session) {
    for (number, call) in std::mem::take(&mut session.design.calls) {
        told(session, None, number, call, &Err(LOST.into()));
    }
    // A thread that the link sends again is still on its way.
    let launch = session.design.reading.as_ref();
    let launch = launch.and_then(|reading| reading.launch.clone());
    if let Some(key) = launch.filter(|key| !session.is_sending(key)) {
        launched(session, &key, false);
    }
}

/// The server took the thread `key` (`launch:…`), or refused it. Returns the thread that read a look.
pub fn launched(session: &mut Session, key: &str, taken: bool) -> Option<String> {
    let ours = |reading: &mut Reading| reading.launch.as_deref() == Some(key);
    if !taken {
        // Asked again, it is the same design.
        let reading = session.design.reading.as_mut()?;
        reading.launch.take_if(|launch| launch == key);
        return None;
    }
    session.design.reading.take_if(ours)?;
    key.strip_prefix("launch:").map(str::to_owned)
}

/// `hub` is there while what is known of it can still be asked.
fn told(
    session: &mut Session,
    hub: Option<&Arc<Hub>>,
    number: u64,
    call: Call,
    result: &Result<Value, String>,
) {
    let result = result.as_ref().map_err(String::clone);
    let designs = &mut session.design;
    let beside = &mut designs.beside;
    let is_open = |id: &str| beside.id == id;
    match call {
        Call::Look { project } => {
            if let Some((of, look)) = &mut designs.seen
                && *of == project
            {
                *look = Some(result.and_then(|told| Look::read(told).ok_or(UNREADABLE.into())));
            }
        }
        Call::ReadLook { .. } => {
            let asked = result.and_then(|told| LookAsked::read(told).ok_or(UNREADABLE.into()));
            if let Err(why) = asked.and_then(|asked| start_reading(session, &asked)) {
                if let Some(reading) = &mut session.design.reading {
                    reading.waits = false;
                }
                session.show_toast(format!("Could not have the look read: {}", sentence(&why)));
            }
        }
        Call::Parts { id } if is_open(&id) && number >= beside.parts_by => {
            match result.and_then(|told| Parts::read(told).ok_or(UNREADABLE.into())) {
                Ok(parts) => {
                    let had_look = beside.parts.look.is_some();
                    beside.keep(number, parts);
                    if beside.parts.look.is_some()
                        && !had_look
                        && let Some(hub) = hub
                    {
                        ask(session, hub, Call::ProposedLook { id });
                    }
                }
                // What is known stays through a cut: it is asked again after it.
                Err(why) if beside.is_known() && why == LOST => {}
                Err(why) => beside.failure = Some(why),
            }
        }
        Call::KeepDirection { id, .. } => {
            let parts = result.and_then(|told| Parts::read(told).ok_or(UNREADABLE.into()));
            let is_open = is_open(&id);
            if is_open {
                beside.busy = None;
            }
            match parts {
                Ok(parts) if is_open => {
                    let shown = session.made.chosen_file();
                    if shown.is_some_and(|file| parts.direction(file).is_some()) {
                        session.made.show_first_file();
                    }
                    beside.keep(number, parts);
                }
                Ok(_) => {}
                Err(why) => {
                    let why = sentence(&why);
                    session.show_toast(format!("Could not keep this direction: {why}"));
                }
            }
        }
        Call::ProposedLook { id } if is_open(&id) && number >= beside.proposed_by => {
            let told = result.and_then(|told| Proposed::read(told).ok_or(UNREADABLE.into()));
            let is_lost = told.as_ref().is_err_and(|why| why == LOST);
            if !(is_lost && matches!(beside.proposed, Some(Ok(_)))) {
                (beside.proposed, beside.proposed_by) = (Some(told), number);
            }
        }
        Call::KeepLook { id, .. } => {
            let is_open = is_open(&id);
            if is_open {
                beside.busy = None;
            }
            designs.seen = None;
            let done = result.and_then(|told| design::kept_look(told).ok_or(UNREADABLE.into()));
            session.show_toast(match done {
                Ok(done) => done,
                Err(why) => format!("Could not write DESIGN.md: {}", sentence(&why)),
            });
            // Whatever came of it, both texts are shown as they are now.
            if is_open && let Some(hub) = hub {
                read(session, hub, &id);
            }
        }
        Call::Build { id, .. } => {
            let asked = result.and_then(|told| BuildAsked::read(told).ok_or(UNREADABLE.into()));
            // Its page was closed meanwhile: who left stays where they went.
            let waits = is_open(&id) && beside.busy == Some(HANDING);
            if waits {
                beside.busy = None;
            }
            let is_shown = session.made.is_one_shown();
            match asked {
                Ok(asked) if waits && is_shown => designs.built = Some(asked),
                Ok(_) => {}
                Err(why) => {
                    let why = sentence(&why);
                    session.show_toast(format!("Could not hand it over: {why}"));
                }
            }
        }
        Call::Comparison { comparison, .. } => {
            let Some((of, names)) = &mut beside.compared else {
                return;
            };
            if *of != comparison {
                return;
            }
            let pictures = result.and_then(|told| {
                let pictures = told["pictures"].as_array().ok_or(UNREADABLE)?;
                Ok(pictures.clone())
            });
            let name = |told: &Value| {
                let name = told["name"].as_str().unwrap_or_default();
                pluto_core::forge::one_line(name)
            };
            *names = Some(match &pictures {
                Ok(pictures) => Ok(pictures.iter().map(name).collect()),
                Err(why) => Err(why.clone()),
            });
            if let (Some(hub), Ok(pictures)) = (hub, pictures) {
                for (place, told) in pictures.iter().enumerate() {
                    session.fetch_asset(hub, &pair_key(&comparison, place), told);
                }
            }
        }
        _ => {}
    }
}

/// The name of a picture of a comparison, among those of what was made.
fn pair_key(comparison: &str, place: usize) -> String {
    format!("made:compared:{comparison}:{place}")
}

const HANDING: &str = "Making it ready to be built\u{2026}";
const KEEPING: &str = "Keeping it\u{2026}";
const WRITING: &str = "Writing DESIGN.md\u{2026}";

impl Beside {
    /// The server said what there is, once.
    fn is_known(&self) -> bool {
        self.parts_by > 0
    }

    fn keep(&mut self, number: u64, parts: Parts) {
        if number >= self.parts_by {
            (self.parts, self.parts_by) = (parts, number);
            self.failure = None;
        }
    }
}

/// The design is ready: starts the thread that reads the look.
fn start_reading(session: &mut Session, asked: &LookAsked) -> Result<(), String> {
    let Some(reading) = &mut session.design.reading else {
        return Ok(());
    };
    let thread = uuid::Uuid::new_v4().to_string();
    reading.waits = false;
    reading.launch = Some(format!("launch:{thread}"));
    let mut input = pluto_core::commands::launch_input(
        &thread,
        &asked.place.project,
        &asked.title,
        &asked.brief,
        &reading.model,
        &reading.access,
        "default",
    );
    asked.place.lead(&mut input);
    match session.launch(&thread, input, READER.into(), String::new()) {
        true => Ok(()),
        false => {
            launched(session, &format!("launch:{thread}"), false);
            Err(session.not_sent().into())
        }
    }
}

/// Asks for the look of `project`, unless it is known; `again` even so, since its file may have
/// changed: what is known shows meanwhile.
pub fn look_at(session: &mut Session, hub: &Arc<Hub>, project: Option<String>, again: bool) {
    let seen = session.design.seen.as_ref().map(|(of, _)| of);
    let Some(project) = project.filter(|_| can(session)) else {
        session.design.seen = None;
        return;
    };
    let is_new = seen != Some(&project);
    if is_new {
        session.design.seen = Some((project.clone(), None));
    }
    if is_new || again {
        ask(session, hub, Call::Look { project });
    }
}

/// Where the look of a design's project comes from, on the page that the design is asked for on.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DesignLook {
    pub about: String,
    /// What its `DESIGN.md` says, or its start alone when `is_cut`.
    pub text: Option<String>,
    pub is_cut: bool,
    /// An agent can be asked to read it in the project's code.
    pub can_read: bool,
    /// It could not be asked: trying again may help.
    pub is_failure: bool,
    pub busy: bool,
}

pub fn look(session: &Session) -> Option<DesignLook> {
    let designs = &session.design;
    let (_, told) = designs.seen.as_ref()?;
    let busy = designs.reading.as_ref().is_some_and(Reading::is_on_its_way);
    Some(match told.as_ref()? {
        Err(why) => DesignLook {
            about: why.clone(),
            text: None,
            is_cut: false,
            can_read: false,
            is_failure: true,
            busy,
        },
        Ok(look) => DesignLook {
            about: match (&look.now, &look.problem) {
                (None, Some(problem)) => problem.clone(),
                _ => look.about(),
            },
            text: look.now.as_ref().map(|now| now.text.clone()),
            is_cut: look.now.as_ref().is_some_and(|now| now.is_cut),
            can_read: look.problem.is_none(),
            is_failure: false,
            busy,
        },
    })
}

/// One of the answers drawn for one request.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MadeDirection {
    pub name: String,
    pub about: Option<String>,
    /// Names its picture as it is now, for `direction_picture`.
    pub picture: Option<String>,
    pub kept: bool,
}

/// A design handed to a project of code.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MadeBuild {
    /// "Shop · 2d".
    pub title: String,
    pub thread: Option<String>,
    /// What to say in place of its comparisons.
    pub nothing: Option<String>,
    pub comparisons: Vec<MadeCompared>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MadeCompared {
    pub id: String,
    pub name: String,
    pub note: Option<String>,
}

/// What there is of the open one beside its page.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MadeParts {
    pub directions: Vec<MadeDirection>,
    /// "Quiet is kept. The others stay here."
    pub directions_about: String,
    /// The look that it gives a project, in words.
    pub look: Option<String>,
    pub builds: Vec<MadeBuild>,
    /// It can be handed to a project of code.
    pub can_build: bool,
    pub busy: Option<String>,
    pub failure: Option<String>,
}

/// The look that the open one would give its project, beside what is there now.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MadeLook {
    /// What keeping it does.
    pub about: String,
    pub now: Option<String>,
    pub proposed: Option<String>,
    /// Why it cannot be written, or could not be read.
    pub problem: Option<String>,
    /// What the button that keeps it says; none when there is nothing to write.
    pub verb: Option<String>,
    pub busy: bool,
}

/// The open comparison.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MadePair {
    pub id: String,
    pub title: String,
    pub note: Option<String>,
    /// In order; none while they are asked.
    pub pictures: Option<Vec<MadePairPicture>>,
    pub failure: Option<String>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MadePairPicture {
    /// What it is of.
    pub name: String,
    /// It could not be read, and will not come.
    pub is_missing: bool,
}

#[uniffi::export]
impl Core {
    /// Asks again for the look of the project that the design takes it from.
    pub fn look_again(&self) {
        self.update(|app, hub| {
            let session = &mut app.session;
            session.design.seen = None;
            crate::library::look_at(session, hub, false);
        });
    }

    /// Has an agent read that look in the project's code: it proposes, and writes nothing there.
    /// `take_design` gives its thread once it started.
    pub fn read_look(&self) {
        self.update(|app, hub| {
            let target = Target::Design;
            let model = compose::model(&app.session, &app.drafts, &target, None);
            let access = compose::access(&app.session, &app.drafts, &target, None);
            let session = &mut app.session;
            let Some((project, _)) = &session.design.seen else {
                return;
            };
            let project = project.clone();
            let before = session.design.reading.take();
            if before.as_ref().is_some_and(Reading::is_on_its_way) {
                session.design.reading = before;
                return;
            }
            let before = before.filter(|reading| reading.project == project);
            let new = || uuid::Uuid::new_v4().to_string();
            let request = before.map_or_else(new, |reading| reading.request);
            session.design.reading = Some(Reading {
                project: project.clone(),
                request: request.clone(),
                model: model_options::wire(&model),
                access,
                waits: true,
                launch: None,
            });
            ask(session, hub, Call::ReadLook { request, project });
        });
    }

    /// None on a server that does nothing of this.
    pub fn made_parts(&self) -> Option<MadeParts> {
        self.read(|app| {
            let session = &app.session;
            if !can(session) {
                return None;
            }
            let beside = &session.design.beside;
            let parts = &beside.parts;
            let directions = parts.directions.iter().map(|one| MadeDirection {
                name: one.name.clone(),
                about: one.about.clone(),
                picture: one.picture.clone(),
                kept: parts.is_kept(one),
            });
            let builds = parts.builds.iter().map(|build| {
                let when = build
                    .at
                    .map(|at| relative_time(&at.to_rfc3339(), Utc::now()));
                let title = [Some(build.project_name.clone()), when];
                let title: Vec<_> = title.into_iter().flatten().collect();
                let nothing = build
                    .comparisons
                    .is_empty()
                    .then(|| build.nothing().to_owned());
                let comparisons = build.comparisons.iter().map(|one| MadeCompared {
                    id: one.id.clone(),
                    name: one.name.clone(),
                    note: one.note.clone(),
                });
                MadeBuild {
                    title: title.join(" \u{b7} "),
                    thread: build.thread.clone(),
                    nothing,
                    comparisons: comparisons.collect(),
                }
            });
            Some(MadeParts {
                directions: directions.collect(),
                directions_about: parts.about_directions(),
                look: parts.look.as_ref().map(|look| look.about()),
                builds: builds.collect(),
                can_build: beside.is_known()
                    && beside.failure.is_none()
                    && parts.look.is_none()
                    && !parts.awaits_choice()
                    && !projects(session).is_empty(),
                busy: beside.busy.map(str::to_owned),
                failure: beside.failure.clone(),
            })
        })
    }

    /// The picture of the direction at `place`, which the server draws the first time.
    pub fn direction_picture(&self, place: u32) -> Option<Vec<u8>> {
        // Nothing changes for the other screens: no notification.
        let mut app = self.hub.lock();
        let session = &mut app.session;
        let beside = &session.design.beside;
        let one = beside.parts.directions.get(place as usize)?;
        let picture = one.picture.as_ref()?;
        let key = format!("made:still:{}:{}:{picture}", beside.id, one.file);
        let call = Call::Still {
            id: beside.id.clone(),
            file: one.file.clone(),
        };
        let bytes = session.served(&key, call.method(), call.payload());
        bytes.map(|bytes| bytes.to_vec())
    }

    /// Keeps the direction at `place`, or keeps it no more.
    pub fn keep_direction(&self, place: u32) {
        self.change_design(KEEPING, |beside| {
            let one = beside.parts.directions.get(place as usize)?;
            let file = (!beside.parts.is_kept(one)).then(|| one.file.clone());
            let id = beside.id.clone();
            Some(Call::KeepDirection { id, file })
        });
    }

    /// Asks for the page of the direction at `place`; `take_made_page` gives it.
    pub fn show_direction(&self, place: u32) {
        let file = self.read(|app| {
            let directions = &app.session.design.beside.parts.directions;
            directions.get(place as usize).map(|one| one.file.clone())
        });
        if let Some(file) = file {
            self.show_made_file(file);
        }
    }

    pub fn made_look(&self) -> Option<MadeLook> {
        self.read(|app| {
            let beside = &app.session.design.beside;
            let look = beside.parts.look.as_ref()?;
            Some(match &beside.proposed {
                None => MadeLook {
                    about: look.about(),
                    now: None,
                    proposed: None,
                    problem: None,
                    verb: None,
                    busy: true,
                },
                Some(Err(why)) => MadeLook {
                    about: look.about(),
                    now: None,
                    proposed: None,
                    problem: Some(why.clone()),
                    verb: None,
                    busy: false,
                },
                Some(Ok(proposed)) => {
                    let now = proposed.of.now.as_ref().filter(|_| !proposed.is_kept());
                    let can = proposed.keep(&beside.id).is_some();
                    MadeLook {
                        about: proposed.about(),
                        now: now.map(|now| now.text.clone()),
                        proposed: Some(proposed.text.text.clone()),
                        problem: proposed.problem(),
                        verb: can.then(|| proposed.verb().to_owned()),
                        busy: beside.busy == Some(WRITING),
                    }
                }
            })
        })
    }

    /// Writes the look of the open one in its project, as it was shown.
    pub fn keep_made_look(&self) {
        self.change_design(WRITING, |beside| {
            let proposed = beside.proposed.as_ref()?.as_ref().ok()?;
            proposed.keep(&beside.id)
        });
    }

    /// The projects that the open one can be built in, by their names.
    pub fn build_projects(&self) -> Vec<String> {
        self.read(|app| {
            let projects = projects(&app.session).into_iter();
            projects.map(|project| project.title).collect()
        })
    }

    /// Hands the open one to the project at `place` of `build_projects`; `take_build` says when.
    pub fn build_made(&self, place: u32) {
        let shown = self.shown_made();
        let project = self.read(|app| projects(&app.session).into_iter().nth(place as usize));
        self.change_design(HANDING, |beside| {
            let (id, version, file) = shown.filter(|(id, ..)| *id == beside.id)?;
            let file = beside.parts.to_build(file);
            Some(Call::Build {
                id,
                version,
                file,
                project: project?.id,
            })
        });
    }

    /// The project of a new thread that is to build the open one, once: the composer of new threads
    /// then has what to ask.
    /// It is dropped when the page of the design is no longer the one on the screen: who left stays
    /// where they went.
    pub fn take_build(&self, is_here: bool) -> Option<String> {
        // Nothing changes for the other screens: no notification.
        let mut app = self.hub.lock();
        let asked = app.session.design.built.take().filter(|_| is_here)?;
        let unsent = app.session.unsent.entry(Target::Code.key());
        unsent.or_default().push(asked.brief);
        Some(asked.project)
    }

    pub fn open_comparison(&self, id: String) {
        self.update(|app, hub| {
            let session = &mut app.session;
            let beside = &mut session.design.beside;
            if beside.parts.compared(&id).is_some() {
                beside.compared = Some((id.clone(), None));
                ask_comparison(session, hub, id);
            }
        });
    }

    pub fn comparison(&self) -> Option<MadePair> {
        self.read(|app| {
            let beside = &app.session.design.beside;
            let (id, names) = beside.compared.as_ref()?;
            let (build, one) = beside.parts.compared(id)?;
            let picture = |(place, name): (usize, &String)| MadePairPicture {
                name: name.clone(),
                is_missing: app.session.missed_asset(&pair_key(id, place)),
            };
            Some(MadePair {
                id: one.id.clone(),
                title: format!("{} in {}", one.name, build.project_name),
                note: one.note.clone(),
                pictures: names
                    .as_ref()
                    .and_then(|names| names.as_ref().ok())
                    .map(|names| names.iter().enumerate().map(picture).collect()),
                failure: names
                    .as_ref()
                    .and_then(|names| names.as_ref().err())
                    .cloned(),
            })
        })
    }

    /// The picture at `place` of the open comparison.
    pub fn comparison_picture(&self, place: u32) -> Option<Vec<u8>> {
        self.read(|app| {
            let (id, _) = app.session.design.beside.compared.as_ref()?;
            let picture = app.session.ready_asset(&pair_key(id, place as usize));
            picture.map(|bytes| bytes.to_vec())
        })
    }
}

impl Core {
    /// Asks one change at a time of the open one.
    fn change_design(&self, busy: &'static str, call: impl FnOnce(&Beside) -> Option<Call>) {
        self.update(|app, hub| {
            let beside = &mut app.session.design.beside;
            if beside.busy.is_none()
                && let Some(call) = call(beside)
            {
                beside.busy = Some(busy);
                ask(&mut app.session, hub, call);
            }
        });
    }
}

#[cfg(test)]
#[path = "library_design/tests.rs"]
mod tests;
