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
        let mut form = Self {
            name: String::new(),
            colour: None,
            face_before: None,
            offered: Vec::from(Quiet::OFFERED.map(|hours| Quiet::new(hours, time_zone))),
            chosen: None,
            quiet_before: None,
            projects,
            entrusted: Vec::new(),
            entrusted_before: Vec::new(),
            readers: Readers::Asked,
            wakes: false,
            model: None,
            limits: Vec::from(LIMITS),
            limit: limit_of(None),
            level: level_of(None),
            wakes_before: None,
        };
        form.follow(known);
        form
    }

    /// Takes what is set now, perhaps from another client since the form opened, for all that was
    /// not touched here: to save must not bring back a trust or a model that was taken away.
    pub fn follow(&mut self, known: &Settings) {
        self.follow_face(known.face.clone());
        let place = known.quiet.as_ref().map(|quiet| {
            let same = |one: &Quiet| one.hours() == quiet.hours();
            self.offered.iter().position(same).unwrap_or_else(|| {
                self.offered.push(quiet.clone());
                self.offered.len() - 1
            })
        });
        follow(&mut self.chosen, &self.quiet_before, place);
        self.quiet_before = place;
        let was = std::mem::replace(&mut self.entrusted_before, known.entrusted.clone());
        let chosen = std::mem::replace(&mut self.entrusted, known.entrusted.clone());
        self.entrusted
            .retain(|id| !was.contains(id) || chosen.contains(id));
        let added = chosen.into_iter().filter(|id| !was.contains(id));
        for id in added {
            if !self.entrusted.contains(&id) {
                self.entrusted.push(id);
            }
        }
        self.follow_wakes(known.wakes.clone());
    }

    fn follow_face(&mut self, known: Option<Face>) {
        let name = |face: &Option<Face>| {
            let name = face.as_ref().and_then(|face| face.name.clone());
            name.unwrap_or_default()
        };
        let colour = |face: &Option<Face>| face.as_ref().map(|face| face.colour.clone());
        let before = std::mem::replace(&mut self.face_before, known);
        let now = &self.face_before;
        follow(&mut self.name, &name(&before), name(now));
        follow(&mut self.colour, &colour(&before), colour(now));
    }

    fn follow_wakes(&mut self, known: Option<Wakes>) {
        let before = std::mem::replace(&mut self.wakes_before, known);
        let (was, is) = (before.as_ref(), self.wakes_before.as_ref());
        follow(&mut self.wakes, &was.is_some(), is.is_some());
        follow(&mut self.model, &model_of(was), model_of(is));
        follow(&mut self.limit, &limit_of(was), limit_of(is));
        follow(&mut self.level, &level_of(was), level_of(is));
        for limit in [self.limit, limit_of(is)] {
            if !self.limits.contains(&limit) {
                self.limits.push(limit);
                self.limits.sort_unstable();
            }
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
    pub fn entrust(&mut self, id: &str, entrusts: bool) {
        self.entrusted.retain(|one| one != id);
        if entrusts {
            self.entrusted.push(id.to_owned());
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
        // Chosen elsewhere, the server took it: the models read when the form opened may be older.
        let before = self.wakes_before.as_ref();
        let is_same = model_of(before).as_ref() == Some(&(instance.clone(), model.clone()))
            && level_of(before) == self.level;
        Ok(Some(Wakes {
            instance,
            model,
            limit: self.limit,
            level: match is_same {
                true => self.level.clone(),
                false => self.level.clone().filter(|_| self.may_write_first()),
            },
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

/// `chosen` becomes `now`, unless it was made another than `before`.
fn follow<T: PartialEq>(chosen: &mut T, before: &T, now: T) {
    if chosen == before {
        *chosen = now;
    }
}

fn model_of(wakes: Option<&Wakes>) -> Option<(String, String)> {
    wakes.map(|wakes| (wakes.instance.clone(), wakes.model.clone()))
}

/// The limit of `wakes`, or the one offered with a first model.
fn limit_of(wakes: Option<&Wakes>) -> u64 {
    wakes.map_or(FIRST_LIMIT, |wakes| wakes.limit)
}

/// When the model of `wakes` writes first, or what is offered with a first one.
fn level_of(wakes: Option<&Wakes>) -> Option<Level> {
    match wakes {
        Some(wakes) => wakes.level.clone(),
        None => Some(Level::ALL[0].clone()),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn wakes(model: &str, limit: u64) -> Option<Wakes> {
        Some(Wakes {
            instance: "claude".into(),
            model: model.into(),
            limit,
            level: Some(Level::ALL[1].clone()),
        })
    }

    fn set(entrusted: &[&str], wakes: Option<Wakes>) -> Settings {
        Settings {
            entrusted: entrusted.iter().map(|&id| id.to_owned()).collect(),
            wakes,
            face: Some(Face::default()),
            quiet: None,
        }
    }

    #[test]
    fn what_was_taken_away_elsewhere_is_not_given_back() {
        let mut form =
            SettingsForm::new(&set(&["a", "b"], wakes("opus", 20)), None, "Europe/Paris");
        form.entrust("b", false);
        form.entrust("c", true);
        form.limit = LIMITS[0];
        // Meanwhile the owner no longer trusts it with "a", trusts it with "d", and takes the model back.
        form.follow(&set(&["b", "d"], None));
        assert_eq!(form.entrusted, ["d", "c"]);
        assert!(!form.wakes);
        let change = form.change().unwrap();
        assert_eq!(
            change.entrusted.as_deref(),
            Some(&["d".to_owned(), "c".to_owned()][..])
        );
        assert_eq!(change.wakes, None);
    }

    #[test]
    fn what_was_touched_stays_and_the_rest_follows() {
        let mut form = SettingsForm::new(&set(&[], wakes("opus", 20)), None, "Europe/Paris");
        form.limit = LIMITS[0];
        form.name = "Nova".into();
        let mut now = set(&[], wakes("sonnet", 7));
        now.quiet = Some(Quiet::new(("01:00", "02:00"), "Europe/Paris"));
        now.face.as_mut().unwrap().colour = Colour::ALL[2].clone();
        form.follow(&now);
        let change = form.change().unwrap();
        assert_eq!(change.wakes, Some(wakes("sonnet", LIMITS[0])));
        assert_eq!((&change.quiet, &change.entrusted), (&None, &None));
        let face = change.face.unwrap();
        assert_eq!((face.name, face.colour), (Some(Some("Nova".into())), None));
        assert!(form.limits.contains(&7) && form.limits.is_sorted());
        // Said again as it is, nothing moves.
        let chosen = form.chosen;
        form.follow(&now);
        assert_eq!((form.chosen, form.name.as_str()), (chosen, "Nova"));
    }

    #[test]
    fn what_was_chosen_elsewhere_is_judged_by_no_older_list() {
        let mut form = SettingsForm::new(&set(&[], None), None, "Europe/Paris");
        form.take_readers(&Ok(serde_json::json!({"readers": [{"instanceId": "claude",
            "name": "Claude", "models": [{"model": "opus", "name": "Opus"}]}]})));
        form.follow(&set(&[], wakes("opus", 20)));
        assert!(
            !form.may_write_first(),
            "it could not when the list was read"
        );
        assert!(form.change().unwrap().is_none());
        form.limit = LIMITS[0];
        assert_eq!(form.change().unwrap().wakes, Some(wakes("opus", LIMITS[0])));
    }
}
