//! The form of what the owner sets of the Bot: what is chosen there, who may be chosen, and what is
//! to be sent of it, which is what changed and nothing else. Each app draws it.
//!
//! The server says which models can be chosen, who pays for each and what the provider's terms say
//! of it (`wakes::READERS`); an app asks each time the form opens, since a sign-in may have come or
//! gone. No model is chosen for the owner.

use serde_json::Value;

use super::UNREADABLE;
use super::face::{self, Colour, Face, FaceChange};
use super::settings::{Change, Quiet, Settings};
use super::wakes::{FIRST_LIMIT, LIMITS, Level, Reader, Wakes};
use crate::forge::one_line;
use crate::model::Project;
use crate::protocol::UNKNOWN_REQUEST;

pub const NEVER: &str = "Never";
pub const TRUST: &str = "There the Bot writes to threads, those in Full access too, and starts some without \
                         asking you, 20 a day at most. It still asks for a command, and once it has read \
                         a text from outside. A project that is private for your chats stays hidden from \
                         it.";
pub const NO_PROJECT: &str = "There is no project of code yet.";
pub const AT_NIGHT: &str =
    "Then the Bot tells you reminders alone. The rest comes when they end, in one message.";
pub const NO_MODEL: &str = "Choose who pays for it. Until then, the Bot tells you what changed without a \
                            model, and never writes to you first.";
pub const SENT: &str = "To sum up what changed, it gets the lines that changed on a page, the notes of a \
                        release or the end of the log of tests that failed, and nothing of yours. It has \
                        no tool.";
const NEVER_FIRST: &str = "It sums up what changed. It writes to you only in answer.";
pub const FIRST: &str = "To write first, it works out of your sight with the rights that it has in your \
                         conversation. Its provider then gets your memory, its notebook, your last \
                         messages, and the names and texts of the threads that it looks at.";
pub const ONLY_READS: &str = "This model can only sum up what changed. To write first, the Bot needs \
                              Claude Code, Codex or OpenCode 2.";
/// What the first meeting says.
pub const WHO: &str = "It follows your threads, watches the pages, prices, releases and tests that you \
                       name, and reminds you.";
pub const NO_MODEL_YET: &str =
    "It wakes no model, and never writes to you first, until you choose one in its settings.";
/// How much of a project's name is shown, in characters.
const LONGEST: usize = 32;

/// What the server says of the models that can be chosen.
#[derive(Clone, Debug)]
pub enum Readers {
    Asked,
    /// Its version does not know the request.
    Unknown,
    Failed(String),
    Known(Vec<Reader>),
}

/// When the model chosen writes first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum First {
    /// Nothing is said of it: no model is chosen, or none of the server's can.
    Unsaid,
    /// This one cannot, and another could ([`ONLY_READS`]).
    OnlyReads,
    Chosen,
}

#[derive(Clone, Debug)]
pub struct SettingsForm {
    /// As it is typed.
    pub name: String,
    /// `None` for a server that gives the Bot no face.
    pub colour: Option<Colour>,
    face_before: Option<Face>,
    /// The hours to choose from: those that a client offers, and the owner's when they are others.
    pub offered: Vec<Quiet>,
    /// By its place among `offered`; none is never.
    pub chosen: Option<usize>,
    quiet_before: Option<usize>,
    /// The projects of code, by their ids and names; `None` for a server whose Bot does nothing by
    /// itself.
    pub projects: Option<Vec<(String, String)>>,
    pub entrusted: Vec<String>,
    entrusted_before: Vec<String>,
    pub readers: Readers,
    /// A model may be woken: the one of `model`, once there is one.
    pub wakes: bool,
    /// Its agent and its id.
    pub model: Option<(String, String)>,
    /// The limits to choose from, and the one chosen.
    pub limits: Vec<u64>,
    pub limit: u64,
    /// When it writes first; `None` is never.
    pub level: Option<Level>,
    wakes_before: Option<Wakes>,
}

impl SettingsForm {
    pub fn new(known: &Settings, projects: Option<Vec<(String, String)>>, time_zone: &str) -> Self {
        let offered = Quiet::OFFERED.map(|hours| Quiet::new(hours, time_zone));
        let mut offered = Vec::from(offered);
        let chosen = known.quiet.as_ref().map(|quiet| {
            let same = |one: &Quiet| one.hours() == quiet.hours();
            offered.iter().position(same).unwrap_or_else(|| {
                offered.push(quiet.clone());
                offered.len() - 1
            })
        });
        let wakes = known.wakes.clone();
        let limit = wakes.as_ref().map_or(FIRST_LIMIT, |wakes| wakes.limit);
        let mut limits = Vec::from(LIMITS);
        if !limits.contains(&limit) {
            limits.push(limit);
            limits.sort_unstable();
        }
        let face = known.face.clone();
        Self {
            name: (face.as_ref())
                .and_then(|face| face.name.clone())
                .unwrap_or_default(),
            colour: face.as_ref().map(|face| face.colour.clone()),
            face_before: face,
            offered,
            chosen,
            quiet_before: chosen,
            projects,
            entrusted: known.entrusted.clone(),
            entrusted_before: known.entrusted.clone(),
            readers: Readers::Asked,
            wakes: wakes.is_some(),
            model: wakes.clone().map(|wakes| (wakes.instance, wakes.model)),
            limits,
            limit,
            level: match &wakes {
                Some(wakes) => wakes.level.clone(),
                None => Some(Level::ALL[0].clone()),
            },
            wakes_before: wakes,
        }
    }

    pub fn take_readers(&mut self, result: &Result<Value, String>) {
        self.readers = match result {
            Ok(answer) => Reader::list(answer)
                .map_or_else(|| Readers::Failed(UNREADABLE.to_owned()), Readers::Known),
            Err(error) if error == UNKNOWN_REQUEST => Readers::Unknown,
            Err(error) => Readers::Failed(error.clone()),
        };
    }

    /// The connection dropped before they came: opening the form again asks for them.
    pub fn lose_readers(&mut self) {
        if matches!(self.readers, Readers::Asked) {
            self.readers = Readers::Failed("The connection dropped before they came.".into());
        }
    }

    pub fn known(&self) -> &[Reader] {
        match &self.readers {
            Readers::Known(readers) => readers,
            _ => &[],
        }
    }

    /// Who reads, and by which model, as chosen now; the agent is `None` when it is gone.
    pub fn reader(&self) -> Option<(Option<&Reader>, &str)> {
        let (instance, model) = self.model.as_ref()?;
        let reader = self.known().iter().find(|one| one.instance == *instance);
        Some((reader, model))
    }

    /// The model chosen as it is called, or what stands in its place.
    pub fn model_said(&self) -> String {
        match (&self.readers, self.reader()) {
            (_, Some((Some(reader), model))) => {
                format!("{}, {}", reader.model_name(model), reader.name)
            }
            (_, Some((None, model))) => model.to_owned(),
            (Readers::Asked, None) => "Loading\u{2026}".into(),
            (_, None) => "Choose a model".into(),
        }
    }

    /// Why the model chosen, or any, cannot be asked now.
    pub fn model_problem(&self) -> Option<String> {
        match (&self.readers, self.reader()) {
            (Readers::Failed(why), _) => Some(format!("The models could not be listed: {why}")),
            (Readers::Known(readers), _) if readers.is_empty() => Some(
                "None of your agents can be kept from its tools. Claude Code, Codex, OpenCode 2 \
                 or a key can."
                    .into(),
            ),
            (Readers::Known(_), Some((None, _))) => {
                Some("This model is no longer there. Nothing is asked of another one.".into())
            }
            (_, Some((Some(reader), _))) => reader.refusal.clone(),
            (_, None) | (Readers::Asked | Readers::Unknown, _) => None,
        }
    }

    /// What is said of when the model chosen writes first.
    pub fn first(&self) -> First {
        // Its agent alone says whether it can: a server that says so of none has no such thing.
        match self.reader() {
            Some((Some(reader), _)) if reader.acts => First::Chosen,
            Some((Some(_), _)) if self.known().iter().any(|reader| reader.acts) => First::OnlyReads,
            _ => First::Unsaid,
        }
    }

    /// The levels to choose from, with the one chosen, whoever chose it.
    pub fn levels(&self) -> Vec<Level> {
        let mut levels = Vec::from(Level::ALL);
        levels.extend(self.level.clone().filter(|level| !levels.contains(level)));
        levels
    }

    pub fn level_about(&self) -> &'static str {
        self.level.as_ref().map_or(NEVER_FIRST, Level::about)
    }

    /// Entrusts the project `id`, or no longer.
    pub fn entrust(&mut self, id: &str) {
        match self.entrusted.iter().position(|one| one == id) {
            Some(place) => _ = self.entrusted.remove(place),
            None => self.entrusted.push(id.to_owned()),
        }
    }

    /// Whether the model chosen can be the Bot's agent. While nothing says, what was chosen stays.
    fn may_write_first(&self) -> bool {
        let reader = self.reader().and_then(|(reader, _)| reader);
        reader.is_none_or(|reader| reader.acts)
    }

    /// What the owner chose for the wakes; an error is what is left to choose.
    fn wanted_wakes(&self) -> Result<Option<Wakes>, &'static str> {
        if !self.wakes {
            return Ok(None);
        }
        let (instance, model) = self
            .model
            .clone()
            .ok_or("Choose the model that it may wake.")?;
        Ok(Some(Wakes {
            instance,
            model,
            limit: self.limit,
            level: self.level.clone().filter(|_| self.may_write_first()),
        }))
    }

    /// What the owner chose of its face, when it is another than before.
    fn wanted_face(&self) -> Result<Option<FaceChange>, &'static str> {
        let (Some(before), Some(colour)) = (&self.face_before, &self.colour) else {
            return Ok(None);
        };
        // One that was not touched is not judged: a later server may allow more.
        let name = match self.name == before.name.as_deref().unwrap_or_default() {
            true => before.name.clone(),
            false => face::name_of(&self.name)?,
        };
        // Another client may have changed the rest meanwhile.
        let change = FaceChange {
            name: (name != before.name).then_some(name),
            colour: (*colour != before.colour).then(|| colour.clone()),
        };
        Ok((!change.is_none()).then_some(change))
    }

    /// What is to be sent; an error is what is left to choose.
    pub fn change(&self) -> Result<Change, &'static str> {
        let wakes = self.wanted_wakes()?;
        let quiet = self.chosen.map(|place| self.offered[place].clone());
        Ok(Change {
            face: self.wanted_face()?,
            quiet: (self.chosen != self.quiet_before).then_some(quiet),
            wakes: (wakes != self.wakes_before).then_some(wakes),
            entrusted: (self.entrusted != self.entrusted_before).then(|| self.entrusted.clone()),
        })
    }
}

/// `name` on a line that a button has room for.
fn short(name: &str) -> String {
    let mut name = one_line(name);
    if let Some((end, _)) = name.char_indices().nth(LONGEST) {
        name.truncate(end);
        name.push('\u{2026}');
    }
    name
}

/// The folder that tells the project at `root` from those at `others`, which look the same: the last
/// one of its path that none of them has in the same place, from the end.
fn folder_apart<'a>(root: &'a str, others: &[&str]) -> Option<&'a str> {
    let from_end = |path: &'a str| path.rsplit(['/', '\\']).filter(|part| !part.is_empty());
    let same = |other: &&str| {
        let other = other.rsplit(['/', '\\']).filter(|part| !part.is_empty());
        from_end(root)
            .zip(other)
            .take_while(|(a, b)| a == b)
            .count()
    };
    let shared = others.iter().map(same).max()?;
    from_end(root).nth(shared).or(Some(root))
}

/// The ids and the names of the projects that can be entrusted, `code`, in the order of their names.
/// Two that look the same are told apart by a folder.
pub fn named_projects<'a>(code: impl Iterator<Item = &'a Project>) -> Vec<(String, String)> {
    let code: Vec<_> = code
        .map(|project| (project, short(&project.title)))
        .collect();
    let mut named: Vec<_> = (code.iter())
        .map(|(project, name)| {
            let alike =
                |(other, named): &&(&Project, String)| named == name && other.id != project.id;
            let others = code.iter().filter(alike);
            let others: Vec<_> = others.map(|(other, _)| &*other.workspace_root).collect();
            let name = match folder_apart(&project.workspace_root, &others) {
                Some(folder) => format!("{name}, in {}", short(folder)),
                None => name.clone(),
            };
            (project.id.clone(), name)
        })
        .collect();
    named.sort_by_key(|(_, name)| name.to_lowercase());
    named
}
