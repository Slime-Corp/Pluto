//! What a design is asked with: one sentence to complete ("A website for every screen, with its own
//! look"), then what to draw; for an image, who draws it too. The server makes the design's folder and its project from it
//! (`libraryKinds.prepare`), and the client starts the thread there.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde_json::{Value, json};

use super::drawers::{Drawer, Drawers, Limit, Model};
use super::{Asks, Kind, Named, Said, Shape, Size, State};
use crate::forge::{filled, one_line};
use crate::model::{ModelSelection, Project};
use crate::model_options;
use crate::spaces::{Space, space_of};

/// The request that prepares a design.
pub const PREPARE: &str = "libraryKinds.prepare";
/// The folder of the server's home that holds the designs.
const DESIGNS: &str = "Designs";
/// How much of what is asked goes with it: its first words name the folder.
const NAMING: usize = 400;

/// What is chosen for a design, kept from one kind to another.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sheet {
    kind: String,
    /// The size chosen for each kind, by their ids.
    sizes: BTreeMap<String, String>,
    /// The project whose look it takes; its own look for `None`.
    look: Option<String>,
    /// The option taken for each choice of a kind, by the ids of both.
    choices: BTreeMap<(String, String), String>,
    /// The engine taken for each `(kind_id, size_id)` when a use has two engines.
    engines: BTreeMap<(String, String), String>,
    /// Who draws, once somebody was chosen.
    drawer: Option<ModelSelection>,
    /// What was asked last, and the id it was asked under.
    asked: Option<(Value, String)>,
}

/// What can be chosen on the sheet of a kind.
#[derive(Clone, Copy, Debug)]
pub struct Offer<'a> {
    pub kind: &'a Kind,
    pub looks: &'a [Look],
    pub drawers: &'a Drawers,
}

/// A project whose look a design can take.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub project: String,
    /// "the look of Pluto".
    pub name: String,
}

/// A word that a menu changes.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Word {
    Size,
    Look,
    /// Engine chosen for this use when local plugins offer two or more engines.
    Engine,
    /// One of the kind's own choices, by its id.
    Choice(String),
    /// Who draws. It stands beside the sentence, with its settings.
    Drawer,
    /// A setting of the model that draws, by its id.
    Setting(String),
}

/// A piece of the sentence: plain text, or a word to choose.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub text: String,
    pub word: Option<Word>,
}

/// What a word's menu offers.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub name: String,
    /// What it is listed under, with those that say the same: "Codex, with GPT Image".
    pub group: Option<String>,
    pub chosen: bool,
}

/// Where a design works, when it is not in a new folder of the server's Designs.
#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    /// `design/…` in the folder of this thread.
    Thread(String),
    /// A folder of the owner's.
    Folder(String),
}

/// Where the server says to start the design's thread.
#[derive(Clone, Debug, PartialEq)]
pub struct Prepared {
    pub project: String,
    pub folder: String,
    is_project_root: bool,
}

const OWN_LOOK: &str = "its own look";

/// A project of code, by its id and its title.
#[derive(Clone, Debug, PartialEq)]
pub struct CodeProject {
    pub id: String,
    pub title: String,
}

/// The projects of code, by their titles: neither the owner's designs nor their chats.
pub fn code_projects<'a>(
    projects: impl IntoIterator<Item = &'a Project>,
    scratch_root: Option<&str>,
) -> Vec<CodeProject> {
    let scratch = scratch_root.map(|root| root.trim_end_matches('/'));
    let is_code = |project: &&Project| {
        let root = project.workspace_root.trim_end_matches('/');
        project.archived_at.is_none()
            && space_of(scratch_root, root) == Space::Code
            && Some(root) != scratch
            && root.rsplit('/').next() != Some(DESIGNS)
    };
    let projects = projects.into_iter().filter(is_code);
    let mut projects: Vec<CodeProject> = projects
        .map(|project| CodeProject {
            id: project.id.clone(),
            title: one_line(&project.title),
        })
        .collect();
    projects.sort_by_cached_key(|project| project.title.to_lowercase());
    projects
}

/// The projects whose look can be taken: those of code.
pub fn looks<'a>(
    projects: impl IntoIterator<Item = &'a Project>,
    scratch_root: Option<&str>,
) -> Vec<Look> {
    let projects = code_projects(projects, scratch_root).into_iter();
    projects
        .map(|project| Look {
            name: format!("the look of {}", project.title),
            project: project.id,
        })
        .collect()
}

/// A design that was asked for, under its own id.
pub struct Asked((Value, String));

impl Sheet {
    /// Turns to the kind `id`; the other choices stay.
    pub fn turn_to(&mut self, id: &str) {
        id.clone_into(&mut self.kind);
    }

    /// The kind that is asked: the first of the row when the one chosen is known no more.
    pub fn kind<'a>(&self, state: &'a State) -> Option<&'a Kind> {
        state.kind(&self.kind).or_else(|| state.row.first())
    }

    /// The size chosen for `kind`: the first when it is offered no more.
    fn size<'a>(&self, kind: &'a Kind) -> Option<&'a Size> {
        let chosen = self.sizes.get(&kind.id);
        let mut sizes = kind.sizes.iter();
        let chosen = sizes.find(|size| Some(&size.id) == chosen);
        chosen.or_else(|| kind.sizes.first())
    }

    fn look<'a>(&self, looks: &'a [Look]) -> Option<&'a Look> {
        let chosen = self.look.as_ref();
        looks.iter().find(|look| Some(&look.project) == chosen)
    }

    /// The id of the project whose look is chosen; none for a kind that has it not in its sentence.
    pub fn look_project<'a>(&self, offer: Offer<'a>) -> Option<&'a str> {
        let is_said = |piece: &Piece| piece.word == Some(Word::Look);
        let look = self.look(offer.looks)?;
        let said = self.sentence(offer).iter().any(is_said);
        said.then_some(look.project.as_str())
    }

    /// The option taken for `asks`: the first when it is offered no more.
    fn option<'a>(&self, kind: &Kind, asks: &'a Asks) -> Option<&'a Named> {
        let chosen = self.choices.get(&(kind.id.clone(), asks.id.clone()));
        let mut options = asks.options.iter();
        let chosen = options.find(|option| Some(&option.id) == chosen);
        chosen.or_else(|| asks.options.first())
    }

    /// The engine taken for the active size of `kind`: the first (Settings default) when unset.
    fn engine<'a>(&self, kind: &'a Kind) -> Option<&'a Named> {
        let size = self.size(kind)?;
        let chosen = self.engines.get(&(kind.id.clone(), size.id.clone()));
        size.engines
            .iter()
            .find(|engine| Some(&engine.id) == chosen)
            .or_else(|| size.engines.first())
    }

    /// The sheet that `kind` is drawn on, at the size chosen.
    pub fn shape(&self, state: &State, kind: &Kind) -> Shape {
        let size = self.size(kind).and_then(|size| size.shape.as_ref());
        state.shape_named(size.unwrap_or(&kind.shape))
    }

    /// Who draws: the one chosen while it can be asked, else the one that the server proposes.
    /// `None` for a kind that no agent's tool draws, and when nobody can.
    pub fn drawer(&self, offer: Offer) -> Option<ModelSelection> {
        let chosen = self.drawer.as_ref();
        let chosen = chosen.filter(|chosen| offer.drawers.find(chosen).is_some());
        let drawer = chosen.cloned().or_else(|| offer.drawers.proposed());
        drawer.filter(|_| offer.kind.is_drawn)
    }

    /// Why nothing can be asked: nobody draws a kind that is drawn.
    pub fn refusal<'a>(&self, offer: Offer<'a>) -> Option<&'a str> {
        let nobody = offer.drawers.nobody();
        nobody.filter(|_| offer.kind.is_drawn)
    }

    /// The limit at `now` of the one who draws. It can be asked all the same: the server may know
    /// late that the limit is over.
    pub fn limit<'a>(&self, offer: Offer<'a>, now: DateTime<Utc>) -> Option<&'a Limit> {
        let drawer = self.drawer(offer)?;
        offer.drawers.find(&drawer)?.0.limit_at(now)
    }

    /// "A website for ", "every screen", ", with ", "its own look"; or as the kind has it said. A
    /// choice of the kind that its sentence leaves out ends it.
    pub fn sentence(&self, offer: Offer) -> Vec<Piece> {
        let kind = offer.kind;
        let plain = |text: String| Piece { text, word: None };
        let own_way = |said: &Said| match said {
            Said::Text(text) => Some(plain(text.clone())),
            Said::Choice(id) => self.piece(
                offer,
                match id.as_str() {
                    "size" => Word::Size,
                    "look" => Word::Look,
                    other => Word::Choice(other.to_owned()),
                },
            ),
        };
        let mut pieces: Vec<Piece> = match (kind.sentence.is_empty(), self.piece(offer, Word::Size))
        {
            (false, _) => kind.sentence.iter().filter_map(own_way).collect(),
            (true, Some(size)) => {
                vec![
                    plain(format!("{} for ", kind.called)),
                    size,
                    plain(", with ".into()),
                ]
            }
            (true, None) => vec![plain(format!("{} with ", kind.called))],
        };
        if kind.sentence.is_empty() {
            pieces.extend(self.piece(offer, Word::Look));
        }
        for asks in &kind.choices {
            let word = Word::Choice(asks.id.clone());
            if !pieces
                .iter()
                .any(|piece| piece.word.as_ref() == Some(&word))
            {
                pieces.push(plain(", ".into()));
                pieces.extend(self.piece(offer, word));
            }
        }
        if self.size(kind).is_some_and(|size| size.engines.len() > 1)
            && !pieces.iter().any(|piece| piece.word == Some(Word::Engine))
            && let Some(engine) = self.piece(offer, Word::Engine)
        {
            pieces.push(plain(", using ".into()));
            pieces.push(engine);
        }
        pieces
    }

    /// Who draws, "GPT-6.3 Astra, with GPT Image", then each of its settings, "High". Empty for a
    /// kind that no agent's tool draws, and when nobody can.
    pub fn drawing(&self, offer: Offer) -> Vec<Piece> {
        let Some(drawer) = self.drawer(offer) else {
            return Vec::new();
        };
        let Some((_, model)) = offer.drawers.find(&drawer) else {
            return Vec::new();
        };
        let settings = model.settings.iter();
        let settings = settings.map(|setting| Word::Setting(setting.id.clone()));
        std::iter::once(Word::Drawer)
            .chain(settings)
            .filter_map(|word| self.piece(offer, word))
            .collect()
    }

    /// `word` with what is chosen for it; `None` when nothing can be.
    fn piece(&self, offer: Offer, word: Word) -> Option<Piece> {
        let kind = offer.kind;
        let text = match &word {
            Word::Size => self.size(kind)?.name.clone(),
            Word::Look => {
                let look = self.look(offer.looks);
                look.map_or(OWN_LOOK, |look| &look.name).to_owned()
            }
            Word::Engine => self.engine(kind)?.name.clone(),
            Word::Choice(id) => self.option(kind, kind.asks(id)?)?.name.clone(),
            Word::Drawer => {
                let drawer = self.drawer(offer)?;
                let (agent, model) = offer.drawers.find(&drawer)?;
                agent.with_tool(&model.name)
            }
            Word::Setting(id) => {
                let drawer = self.drawer(offer)?;
                let setting = offer.drawers.find(&drawer)?.1.setting(id)?;
                let value = setting.value(&drawer);
                let chosen = setting.values.iter().find(|(one, _)| *one == value);
                // Its own name where the server says no default, so that it can still be chosen.
                chosen.map_or(&setting.name, |(_, name)| name).clone()
            }
        };
        Some(Piece {
            text,
            word: Some(word),
        })
    }

    /// What the menu of `word` is about: "Its look".
    pub fn title(&self, offer: Offer, word: &Word) -> String {
        let kind = offer.kind;
        let own = match word {
            Word::Size if kind.sizes.iter().any(|size| size.shape.is_some()) => Some("Its form"),
            Word::Size => Some("What it is for"),
            Word::Look => Some("Its look"),
            Word::Engine => Some("Engine"),
            Word::Choice(id) => kind.asks(id).map(|asks| asks.name.as_str()),
            Word::Drawer => Some("Who draws it"),
            Word::Setting(id) => {
                let drawer = self.drawer(offer);
                let found = drawer.and_then(|drawer| offer.drawers.find(&drawer));
                let setting = found.and_then(|(_, model)| model.setting(id));
                setting.map(|setting| setting.name.as_str())
            }
        };
        own.unwrap_or_default().to_owned()
    }

    /// What the menu of `word` offers at `now`, in the order that [`Self::choose`] takes.
    pub fn choices(&self, offer: Offer, word: &Word, now: DateTime<Utc>) -> Vec<Choice> {
        let choice = |name: &str, chosen| Choice {
            name: name.to_owned(),
            group: None,
            chosen,
        };
        let kind = offer.kind;
        match word {
            Word::Size => {
                let chosen = self.size(kind);
                let sizes = kind.sizes.iter();
                sizes
                    .map(|size| choice(&size.name, Some(size) == chosen))
                    .collect()
            }
            Word::Look => {
                let chosen = self.look(offer.looks);
                let own = choice(OWN_LOOK, chosen.is_none());
                let others = offer.looks.iter();
                let others = others.map(|look| choice(&look.name, Some(look) == chosen));
                std::iter::once(own).chain(others).collect()
            }
            Word::Engine => {
                let Some(size) = self.size(kind) else {
                    return Vec::new();
                };
                let chosen = self.engine(kind);
                size.engines
                    .iter()
                    .map(|engine| choice(&engine.name, Some(engine) == chosen))
                    .collect()
            }
            Word::Choice(id) => {
                let Some(asks) = kind.asks(id) else {
                    return Vec::new();
                };
                let chosen = self.option(kind, asks);
                let options = asks.options.iter();
                options
                    .map(|option| choice(&option.name, Some(option) == chosen))
                    .collect()
            }
            Word::Drawer => {
                let drawer = self.drawer(offer);
                let chosen = drawer.and_then(|drawer| offer.drawers.find(&drawer));
                let is_chosen = |agent: &Drawer, model: &Model| {
                    chosen.is_some_and(|(by, with)| {
                        by.instance_id == agent.instance_id && with.slug == model.slug
                    })
                };
                let models = offer.drawers.models();
                models
                    .map(|(agent, model)| Choice {
                        group: Some(agent.heading(now)),
                        ..choice(&model.name, is_chosen(agent, model))
                    })
                    .collect()
            }
            Word::Setting(id) => {
                let drawer = self.drawer(offer);
                let Some(drawer) = drawer else {
                    return Vec::new();
                };
                let found = offer.drawers.find(&drawer);
                let Some(setting) = found.and_then(|(_, model)| model.setting(id)) else {
                    return Vec::new();
                };
                let chosen = setting.value(&drawer);
                let values = setting.values.iter();
                values
                    .map(|(value, name)| choice(name, *value == chosen))
                    .collect()
            }
        }
    }

    /// Takes the choice at `place` of the menu of `word`.
    pub fn choose(&mut self, offer: Offer, word: &Word, place: usize) {
        let kind = offer.kind;
        match word {
            Word::Size => {
                if let Some(size) = kind.sizes.get(place) {
                    self.sizes.insert(kind.id.clone(), size.id.clone());
                }
            }
            Word::Look => {
                let look = place.checked_sub(1);
                let look = look.and_then(|place| offer.looks.get(place));
                self.look = look.map(|look| look.project.clone());
            }
            Word::Engine => {
                if let Some(size) = self.size(kind)
                    && let Some(engine) = size.engines.get(place)
                {
                    self.engines
                        .insert((kind.id.clone(), size.id.clone()), engine.id.clone());
                }
            }
            Word::Choice(id) => {
                let option = kind.asks(id).and_then(|asks| asks.options.get(place));
                if let Some(option) = option {
                    let asked = (kind.id.clone(), id.clone());
                    self.choices.insert(asked, option.id.clone());
                }
            }
            Word::Drawer => {
                if let Some((agent, model)) = offer.drawers.models().nth(place) {
                    let before = self.drawer(offer);
                    self.drawer = Some(model.asked_of(agent, before.as_ref()));
                }
            }
            Word::Setting(id) => {
                let Some(drawer) = self.drawer(offer) else {
                    return;
                };
                let found = offer.drawers.find(&drawer);
                let setting = found.and_then(|(_, model)| model.setting(id));
                if let Some((value, _)) = setting.and_then(|setting| setting.values.get(place)) {
                    self.drawer = Some(model_options::with(&drawer, id, value));
                }
            }
        }
    }

    /// Whether a voice reads in what is asked, which [`Self::prepare`] is then given.
    pub fn needs_voice(&self, offer: Offer) -> bool {
        self.size(offer.kind).is_some_and(|size| size.needs_voice)
    }

    /// What [`PREPARE`] is asked with; `voice` is what reads aloud, sent only where one is needed: the
    /// server refuses in words without it. The same thing asked again, after an answer that was lost or
    /// a thread that did not start, is asked under the same id: the server answers with the same
    /// folder.
    pub fn prepare(
        &mut self,
        offer: Offer,
        brief: &str,
        place: Option<&Place>,
        voice: Option<Value>,
    ) -> Value {
        let kind = offer.kind;
        let mut wanted = json!({
            "kindId": kind.id,
            "brief": brief.trim().chars().take(NAMING).collect::<String>(),
        });
        if let Some(size) = self.size(kind) {
            wanted["sizeId"] = json!(size.id);
        }
        if let Some(engine) = self.engine(kind) {
            wanted["engine"] = json!(engine.id);
        }
        if let Some(project) = self.look_project(offer) {
            wanted["lookProjectId"] = json!(project);
        }
        for asks in &kind.choices {
            if let Some(option) = self.option(kind, asks) {
                wanted["choices"][&asks.id] = json!(option.id);
            }
        }
        if let Some(drawer) = self.drawer(offer) {
            wanted["drawer"] = model_options::wire(&drawer);
        }
        if let Some(voice) = voice.filter(|_| self.needs_voice(offer)) {
            wanted["voice"] = voice;
        }
        match place {
            Some(Place::Thread(id)) => wanted["place"] = json!({"type": "thread", "threadId": id}),
            Some(Place::Folder(path)) => wanted["place"] = json!({"type": "folder", "path": path}),
            None => {}
        }
        let id = match self.asked.take() {
            Some((before, id)) if before == wanted => id,
            _ => uuid::Uuid::new_v4().to_string(),
        };
        let mut payload = wanted.clone();
        payload["requestId"] = json!(id);
        self.asked = Some((wanted, id));
        payload
    }

    /// The design has its thread: the same words asked again are another design. What is returned
    /// has them ask for the same one, should the thread not start after all.
    pub fn started(&mut self) -> Option<Asked> {
        self.asked.take().map(Asked)
    }

    /// The thread of `asked` did not start.
    pub fn did_not_start(&mut self, asked: Asked) {
        self.asked = Some(asked.0);
    }
}

impl Prepared {
    pub fn read(value: &Value) -> Option<Self> {
        Some(Self {
            project: filled(&value["projectId"])?,
            folder: filled(&value["folder"])?,
            is_project_root: value["isProjectRoot"] == true,
        })
    }

    /// Has the thread that `launch` starts work in the design's folder.
    pub fn lead(&self, launch: &mut Value) {
        launch["projectId"] = json!(self.project);
        launch["workspaceStrategy"] = match self.is_project_root {
            true => json!({"type": "root"}),
            false => json!({"type": "existing_worktree", "worktreePath": self.folder}),
        };
    }
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;

    use super::super::testing::{state, told, with_images};
    use super::*;
    use crate::timeline::parse_time;

    fn project(id: &str, title: &str, root: &str) -> Project {
        Project {
            id: id.into(),
            title: title.into(),
            workspace_root: root.into(),
            ..Project::default()
        }
    }

    fn two_looks() -> Vec<Look> {
        let mut archived = project("old", "Old", "/src/old");
        archived.archived_at = Some("2026-12-01T00:00:00Z".into());
        let projects = [
            project("u", "uwui", "/src/uwui"),
            project("p", "Pluto", "/src/pluto/"),
            project("d", "Designs", "/home/me/Designs/"),
            project("s", "Scratch", "/data/scratch"),
            project("c", "Chats", "/data/chats"),
            project("t", "Trip", "/data/chat-projects/trip"),
            archived,
        ];
        looks(&projects, Some("/data/scratch/"))
    }

    /// Of a kind that nobody has to draw.
    fn offer<'a>(kind: &'a Kind, looks: &'a [Look]) -> Offer<'a> {
        static NOBODY: LazyLock<Drawers> = LazyLock::new(Drawers::default);
        Offer {
            kind,
            looks,
            drawers: &NOBODY,
        }
    }

    fn said(sheet: &Sheet, kind: &Kind, looks: &[Look]) -> String {
        let pieces = sheet.sentence(offer(kind, looks));
        pieces.into_iter().map(|piece| piece.text).collect()
    }

    #[test]
    fn the_looks_are_those_of_the_code_projects() {
        let names: Vec<_> = two_looks().into_iter().map(|look| look.name).collect();
        assert_eq!(names, ["the look of Pluto", "the look of uwui"]);
    }

    #[test]
    fn the_sentence_says_what_is_chosen() {
        let (state, looks) = (state(), two_looks());
        let mut sheet = Sheet::default();
        let website = sheet.kind(&state).expect("the first of the row").clone();
        assert_eq!(
            said(&sheet, &website, &looks),
            "A website for every screen, with its own look"
        );
        sheet.choose(offer(&website, &looks), &Word::Size, 1);
        sheet.choose(offer(&website, &looks), &Word::Look, 1);
        assert_eq!(
            said(&sheet, &website, &looks),
            "A website for a desktop alone, with the look of Pluto"
        );
        let chosen = |word| {
            let choices = sheet.choices(offer(&website, &looks), &word, Utc::now());
            choices.iter().position(|choice| choice.chosen)
        };
        assert_eq!((chosen(Word::Size), chosen(Word::Look)), (Some(1), Some(1)));
        // Another kind keeps the look, and a kind turned back to keeps its size.
        sheet.turn_to("slides");
        let slides = sheet.kind(&state).expect("the slides");
        assert_eq!(
            said(&sheet, slides, &looks),
            "Slides for a 16:9 screen, with the look of Pluto"
        );
        sheet.turn_to("website");
        assert!(said(&sheet, &website, &looks).contains("a desktop alone"));
        // What is there no more is chosen no more.
        assert_eq!(
            said(&sheet, &website, &[]),
            "A website for a desktop alone, with its own look"
        );
        let mut later = website.clone();
        later.sizes.clear();
        assert_eq!(said(&sheet, &later, &[]), "A website with its own look");
        sheet.turn_to("gone");
        assert_eq!(sheet.kind(&state).map(|kind| &*kind.id), Some("website"));
        assert_eq!(sheet.kind(&State::default()), None);
    }

    #[test]
    fn the_same_thing_asked_again_is_the_same_design() {
        let (state, looks) = (state(), two_looks());
        let kind = state.kind("website").expect("a website");
        let mut sheet = Sheet::default();
        sheet.choose(offer(kind, &looks), &Word::Look, 2);
        let ask = |sheet: &mut Sheet, brief: &str, place: Option<&Place>| {
            let mut payload = sheet.prepare(offer(kind, &looks), brief, place, None);
            let id = payload["requestId"].take();
            (payload, id.as_str().expect("an id").to_owned())
        };
        let (payload, first) = ask(&mut sheet, " A page for the release\n", None);
        assert_eq!(
            payload,
            json!({"requestId": null, "kindId": "website", "sizeId": "every-screen",
                "lookProjectId": "u", "brief": "A page for the release"})
        );
        let (_, again) = ask(&mut sheet, "A page for the release", None);
        assert_eq!(first, again, "asked again");
        let folder = Place::Folder("~/page".into());
        let (payload, other) = ask(&mut sheet, "A page for the release", Some(&folder));
        assert_eq!(
            payload["place"],
            json!({"type": "folder", "path": "~/page"})
        );
        assert_ne!(first, other, "something else is asked");
        sheet.started();
        let (_, next) = ask(&mut sheet, "A page for the release", Some(&folder));
        assert_ne!(other, next, "the last one has its thread");
        let thread = Place::Thread("t1".into());
        let (payload, _) = ask(&mut sheet, &"long ".repeat(4000), Some(&thread));
        assert_eq!(
            payload["place"],
            json!({"type": "thread", "threadId": "t1"})
        );
        assert!(
            payload["brief"]
                .as_str()
                .is_some_and(|brief| brief.len() <= NAMING)
        );
    }

    #[test]
    fn the_thread_starts_where_the_server_says() {
        let mut launch = json!({"projectId": "", "workspaceStrategy": {"type": "root"}});
        let answer = json!({"projectId": "d", "folder": "/d/a-page", "isProjectRoot": false});
        let prepared = Prepared::read(&answer).expect("an answer");
        prepared.lead(&mut launch);
        assert_eq!(
            launch,
            json!({"projectId": "d", "workspaceStrategy":
                {"type": "existing_worktree", "worktreePath": "/d/a-page"}})
        );
        let root = json!({"projectId": "x", "folder": "/d/x", "isProjectRoot": true});
        Prepared::read(&root).expect("an answer").lead(&mut launch);
        assert_eq!(launch["workspaceStrategy"], json!({"type": "root"}));
        assert_eq!(Prepared::read(&json!({"projectId": "d"})), None);
    }

    /// Of the image of `state`, whose looks do not matter.
    fn image(state: &State) -> Offer<'_> {
        Offer {
            kind: state.kind("image").expect("the image"),
            looks: &[],
            drawers: &state.drawers,
        }
    }

    fn texts(pieces: Vec<Piece>) -> Vec<String> {
        pieces.into_iter().map(|piece| piece.text).collect()
    }

    fn names(choices: Vec<Choice>) -> Vec<(String, bool)> {
        let named = |choice: Choice| (choice.name, choice.chosen);
        choices.into_iter().map(named).collect()
    }

    #[test]
    fn an_image_is_asked_in_a_form_and_in_versions() {
        let state = with_images();
        let offer = image(&state);
        let mut sheet = Sheet::default();
        assert_eq!(
            texts(sheet.sentence(offer)).concat(),
            "A wide image, with its own look, in one version"
        );
        assert_eq!(sheet.shape(&state, offer.kind).id, "wide");
        sheet.choose(offer, &Word::Size, 1);
        let versions = Word::Choice("versions".into());
        sheet.choose(offer, &versions, 1);
        assert_eq!(
            texts(sheet.sentence(offer)).concat(),
            "A page image, with its own look, in three versions"
        );
        assert_eq!(sheet.shape(&state, offer.kind).id, "page");
        assert_eq!(sheet.title(offer, &Word::Size), "Its form");
        assert_eq!(sheet.title(offer, &versions), "How many versions");
        // The versions of an image are not those of another kind.
        let mut other = offer.kind.clone();
        other.id = "motion".into();
        let other = Offer {
            kind: &other,
            ..offer
        };
        assert!(
            texts(sheet.sentence(other))
                .concat()
                .ends_with("in one version")
        );
    }

    #[test]
    fn a_choice_that_the_sentence_leaves_out_ends_it() {
        let state = with_images();
        let mut kind = state.kind("website").expect("a website").clone();
        kind.choices = image(&state).kind.choices.clone();
        assert_eq!(
            said(&Sheet::default(), &kind, &[]),
            "A website for every screen, with its own look, one version"
        );
        kind.sentence = vec![
            Said::Text("One, ".into()),
            Said::Choice("mood".into()),
            Said::Choice("look".into()),
        ];
        assert_eq!(
            said(&Sheet::default(), &kind, &[]),
            "One, its own look, one version",
            "what the kind does not describe is not said"
        );
    }

    #[test]
    fn an_image_is_asked_of_a_model_with_its_settings() {
        let state = with_images();
        let offer = image(&state);
        let now = parse_time("2026-12-29T12:00:00Z").expect("a time");
        let mut sheet = Sheet::default();
        // The one that the server proposes, with what it proposes of it.
        assert_eq!(
            texts(sheet.drawing(offer)),
            ["Gemini Neon, with Nano Banana", "High", "Off"]
        );
        let menu = sheet.choices(offer, &Word::Drawer, now);
        let groups: Vec<_> = menu.iter().map(|choice| choice.group.as_deref()).collect();
        let codex = Some("Codex, with GPT Image · ChatGPT Pro · nothing left for now");
        let antigravity = Some("Antigravity, with Nano Banana");
        assert_eq!(groups, [codex, codex, antigravity]);
        let chosen = menu.iter().position(|choice| choice.chosen);
        assert_eq!(chosen, Some(2));
        assert_eq!(sheet.limit(offer, now), None);

        let effort = Word::Setting("effort".into());
        assert_eq!(sheet.title(offer, &effort), "Reasoning");
        sheet.choose(offer, &effort, 0);
        sheet.choose(offer, &Word::Setting("fast".into()), 0);
        assert_eq!(
            texts(sheet.drawing(offer)),
            ["Gemini Neon, with Nano Banana", "Low", "On"]
        );
        let effort = names(sheet.choices(offer, &effort, now));
        assert_eq!(effort, [("Low".into(), true), ("High".into(), false)]);

        // Another agent keeps of it only what it offers too.
        sheet.choose(offer, &Word::Drawer, 0);
        assert_eq!(
            texts(sheet.drawing(offer)),
            ["GPT-6.3 Astra, with GPT Image"]
        );
        let payload = sheet.prepare(offer, "A cover", None, None);
        assert_eq!(
            payload["drawer"],
            json!({"instanceId": "codex", "model": "gpt-6.3-astra"})
        );
        assert_eq!(payload["choices"], json!({"versions": "one"}));
        let limit = sheet.limit(offer, now).expect("a limit");
        assert_eq!(limit.text, "The plan has no image left.");
        let later = parse_time("2026-12-29T14:00:00Z").expect("a time");
        assert_eq!(sheet.limit(offer, later), None, "it is over");
    }

    #[test]
    fn who_draws_no_more_is_asked_no_more() {
        let state = with_images();
        let mut sheet = Sheet::default();
        sheet.choose(image(&state), &Word::Drawer, 1);
        assert_eq!(
            texts(sheet.drawing(image(&state))),
            ["GPT-6.2 Sol, with GPT Image"]
        );
        let mut without = state.clone();
        without.drawers.agents.remove(0);
        assert_eq!(
            sheet.drawer(image(&without)).map(|drawer| drawer.model),
            Some("gemini-neon".into())
        );
        assert_eq!(sheet.refusal(image(&without)), None);
        without.drawers = Drawers::read(&json!({"agents": [], "none": "Sign in to Codex."}));
        let nobody = image(&without);
        assert_eq!(sheet.refusal(nobody), Some("Sign in to Codex."));
        assert_eq!(sheet.drawing(nobody), []);
        assert_eq!(sheet.choices(nobody, &Word::Drawer, Utc::now()), []);
        assert!(
            sheet
                .prepare(nobody, "", None, None)
                .get("drawer")
                .is_none()
        );
        // Nobody has to draw a website.
        let website = Offer {
            kind: state.kind("website").expect("a website"),
            ..nobody
        };
        assert_eq!(sheet.refusal(website), None);
        let website = Offer {
            drawers: &state.drawers,
            ..website
        };
        assert_eq!(sheet.drawing(website), []);
        assert!(
            sheet
                .prepare(website, "", None, None)
                .get("drawer")
                .is_none()
        );
    }

    #[test]
    fn a_use_with_two_engines_shows_inline_engine_choice_and_prepares_it() {
        let mut raw = told();
        raw["row"].as_array_mut().expect("row").push(json!({
            "id": "three",
            "name": "3D",
            "called": "A 3D object",
            "shape": "wide",
            "hint": "A lamp",
            "rule": "",
            "own": false,
            "sizes": [
                {"id": "on-a-page", "name": "a page"},
                {"id": "a-game", "name": "a game", "engines": [
                    {"id": "threejs", "name": "three.js"},
                    {"id": "blender", "name": "Blender"}
                ]},
                {"id": "a-render", "name": "a 3D render", "engines": [
                    {"id": "blender", "name": "Blender"}
                ]}
            ]
        }));
        let state = State::read(&raw).expect("state");
        let three = state.kind("three").expect("three");
        let mut sheet = Sheet::default();
        sheet.turn_to("three");

        // 0 engines ("a page") -> no engine word.
        assert_eq!(
            said(&sheet, three, &[]),
            "A 3D object for a page, with its own look"
        );
        assert!(
            sheet
                .prepare(offer(three, &[]), "Lamp", None, None)
                .get("engine")
                .is_none()
        );

        // 2 engines ("a game") -> inline choice pre-filled from server's default (first).
        sheet.choose(offer(three, &[]), &Word::Size, 1);
        assert_eq!(
            said(&sheet, three, &[]),
            "A 3D object for a game, with its own look, using three.js"
        );
        sheet.choose(offer(three, &[]), &Word::Engine, 1);
        assert_eq!(
            said(&sheet, three, &[]),
            "A 3D object for a game, with its own look, using Blender"
        );
        assert_eq!(
            sheet.prepare(offer(three, &[]), "Lamp", None, None)["engine"],
            json!("blender")
        );

        // 1 engine ("a 3D render") -> no picker clutter, still sends engine="blender".
        sheet.choose(offer(three, &[]), &Word::Size, 2);
        assert_eq!(
            said(&sheet, three, &[]),
            "A 3D object for a 3D render, with its own look"
        );
        assert_eq!(
            sheet.prepare(offer(three, &[]), "Lamp", None, None)["engine"],
            json!("blender")
        );
    }

    /// Audio as the server says it: no look, and a use that a voice reads in.
    fn audio() -> State {
        let mut raw = told();
        raw["row"].as_array_mut().expect("row").push(json!({
            "id": "audio",
            "name": "Audio",
            "called": "Audio",
            "shape": "wide",
            "hint": "The sounds of a chat",
            "rule": "",
            "own": false,
            "sizes": [
                {"id": "an-interface", "name": "an interface"},
                {"id": "a-voice-over", "name": "a voice-over", "needsVoice": true},
            ],
            "choices": [{"id": "takes", "name": "How many takes",
                "options": [{"id": "one", "name": "one take"}, {"id": "three", "name": "three takes"}]}],
            "sentence": [{"text": "Audio for "}, {"choice": "size"}, {"text": ", in "}, {"choice": "takes"}],
        }));
        State::read(&raw).expect("state")
    }

    #[test]
    fn a_sound_is_asked_without_the_look_chosen_for_another_kind() {
        let (state, looks) = (audio(), two_looks());
        let mut sheet = Sheet::default();
        let website = state.kind("website").expect("a website");
        sheet.choose(offer(website, &looks), &Word::Look, 1);
        sheet.turn_to("audio");
        let audio = state.kind("audio").expect("audio");
        assert_eq!(
            said(&sheet, audio, &looks),
            "Audio for an interface, in one take"
        );
        let payload = sheet.prepare(offer(audio, &looks), "Sent, received", None, None);
        assert_eq!(payload.get("lookProjectId"), None);
        assert_eq!(payload["choices"], json!({"takes": "one"}));
        let payload = sheet.prepare(offer(website, &looks), "A page", None, None);
        assert_eq!(payload["lookProjectId"], "p");
    }

    #[test]
    fn the_voice_goes_only_where_one_reads() {
        let state = audio();
        let audio = state.kind("audio").expect("audio");
        let mut sheet = Sheet::default();
        let voice = json!({"provider": "local", "model": "", "voice": "", "language": "auto"});
        let ask = |sheet: &mut Sheet, voice: Option<&Value>| {
            sheet.prepare(offer(audio, &[]), "Welcome", None, voice.cloned())
        };
        assert_eq!(ask(&mut sheet, Some(&voice)).get("voice"), None);
        sheet.choose(offer(audio, &[]), &Word::Size, 1);
        let with = ask(&mut sheet, Some(&voice));
        assert_eq!(with["voice"], voice);
        // Nothing to read with: the server says what to choose, and the next request is another one.
        let without = ask(&mut sheet, None);
        assert_eq!(without.get("voice"), None);
        assert_ne!(without["requestId"], with["requestId"]);
    }
}
