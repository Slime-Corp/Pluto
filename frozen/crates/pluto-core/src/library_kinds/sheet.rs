//! What a design is asked with: one sentence to complete ("A website for every screen, with its own
//! look"), then what to draw. The server makes the design's folder and its project from it
//! (`libraryKinds.prepare`), and the client starts the thread there.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::{Kind, Size, State};
use crate::forge::{filled, one_line};
use crate::model::Project;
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
    /// What was asked last, and the id it was asked under.
    asked: Option<(Value, String)>,
}

/// A project whose look a design can take.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub project: String,
    /// "the look of Pluto".
    pub name: String,
}

/// A word of the sentence that a menu changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Size,
    Look,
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

/// The projects whose look can be taken: those of code, by their titles.
pub fn looks<'a>(
    projects: impl IntoIterator<Item = &'a Project>,
    scratch_root: Option<&str>,
) -> Vec<Look> {
    let scratch = scratch_root.map(|root| root.trim_end_matches('/'));
    let has_look = |project: &&Project| {
        let root = project.workspace_root.trim_end_matches('/');
        project.archived_at.is_none()
            && space_of(scratch_root, root) == Space::Code
            && Some(root) != scratch
            && root.rsplit('/').next() != Some(DESIGNS)
    };
    let projects = projects.into_iter().filter(has_look);
    let mut looks: Vec<Look> = projects
        .map(|project| Look {
            project: project.id.clone(),
            name: format!("the look of {}", one_line(&project.title)),
        })
        .collect();
    looks.sort_by_cached_key(|look| look.name.to_lowercase());
    looks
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

    /// "A website for ", "every screen", ", with ", "its own look".
    pub fn sentence(&self, kind: &Kind, looks: &[Look]) -> Vec<Piece> {
        let plain = |text: String| Piece { text, word: None };
        let word = |text: &str, word| Piece {
            text: text.to_owned(),
            word: Some(word),
        };
        let mut said = match self.size(kind) {
            Some(size) => vec![
                plain(format!("{} for ", kind.called)),
                word(&size.name, Word::Size),
                plain(", with ".into()),
            ],
            None => vec![plain(format!("{} with ", kind.called))],
        };
        let look = self.look(looks).map_or(OWN_LOOK, |look| &look.name);
        said.push(word(look, Word::Look));
        said
    }

    /// What the menu of `word` offers, in the order that [`Self::choose`] takes.
    pub fn choices(&self, kind: &Kind, looks: &[Look], word: Word) -> Vec<Choice> {
        let choice = |name: &str, chosen| Choice {
            name: name.to_owned(),
            chosen,
        };
        match word {
            Word::Size => {
                let now = self.size(kind);
                let sizes = kind.sizes.iter();
                sizes
                    .map(|size| choice(&size.name, Some(size) == now))
                    .collect()
            }
            Word::Look => {
                let now = self.look(looks);
                let own = choice(OWN_LOOK, now.is_none());
                let others = looks.iter();
                let others = others.map(|look| choice(&look.name, Some(look) == now));
                std::iter::once(own).chain(others).collect()
            }
        }
    }

    /// Takes the choice at `place` of the menu of `word`.
    pub fn choose(&mut self, kind: &Kind, looks: &[Look], word: Word, place: usize) {
        match word {
            Word::Size => {
                if let Some(size) = kind.sizes.get(place) {
                    self.sizes.insert(kind.id.clone(), size.id.clone());
                }
            }
            Word::Look => {
                let look = place.checked_sub(1).and_then(|place| looks.get(place));
                self.look = look.map(|look| look.project.clone());
            }
        }
    }

    /// What [`PREPARE`] is asked with. The same thing asked again, after an answer that was lost or
    /// a thread that did not start, is asked under the same id: the server answers with the same
    /// folder.
    pub fn prepare(
        &mut self,
        kind: &Kind,
        looks: &[Look],
        brief: &str,
        place: Option<&Place>,
    ) -> Value {
        let mut wanted = json!({
            "kindId": kind.id,
            "brief": brief.trim().chars().take(NAMING).collect::<String>(),
        });
        if let Some(size) = self.size(kind) {
            wanted["sizeId"] = json!(size.id);
        }
        if let Some(look) = self.look(looks) {
            wanted["lookProjectId"] = json!(look.project);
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
    use super::super::testing::state;
    use super::*;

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

    fn said(sheet: &Sheet, kind: &Kind, looks: &[Look]) -> String {
        let pieces = sheet.sentence(kind, looks);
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
        sheet.choose(&website, &looks, Word::Size, 1);
        sheet.choose(&website, &looks, Word::Look, 1);
        assert_eq!(
            said(&sheet, &website, &looks),
            "A website for a desktop alone, with the look of Pluto"
        );
        let chosen = |word| {
            let choices = sheet.choices(&website, &looks, word);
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
        sheet.choose(kind, &looks, Word::Look, 2);
        let ask = |sheet: &mut Sheet, brief: &str, place: Option<&Place>| {
            let mut payload = sheet.prepare(kind, &looks, brief, place);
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
}
