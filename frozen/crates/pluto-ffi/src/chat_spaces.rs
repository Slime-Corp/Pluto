//! The places of the chats that the phone makes: the chat space and the one of temporary chats,
//! which are hidden projects made the first time that they are needed, and the chat projects, with
//! what each holds (`pluto_core::spaces`; the desktop's `chat_mode.rs` and `chat_projects.rs`).
//! The instructions and the files of a chat project are on the computer.

use std::collections::{HashMap, HashSet};

use pluto_core::chat_files::Change;
use pluto_core::model::Project;
use pluto_core::spaces::{Space, beside_scratch};
use serde_json::{Value, json};

use crate::compose::Drafts;
use crate::projects::{ProjectThread, project_threads};
use crate::remembered::{RememberedEntry, project_entries};
use crate::session::Session;
use crate::session::older::OlderThreads;
use crate::{App, Core};

/// What the keys of the requests that make a place start with, then its folder.
const MAKES: &str = "chat-space:";
/// Those that say to the server that a folder holds chats.
const PROFILES: &str = "chat-profile:";
const PROFILE: &str = "{\n  \"version\": 1\n}\n";
const TEMPORARY: &str = "{\n  \"version\": 1,\n  \"temporary\": true\n}\n";
const NOT_READY: &str = "The chats are still being set up. Try again in a moment.";
const NO_ROOM: &str = "Chats need a server with a Scratch folder.";

#[derive(Default)]
pub struct ChatSpaces {
    /// The places on their way, by folder.
    making: HashMap<String, Making>,
    /// Those refused, or whose answer was lost with the connection: set up if they show all the same.
    unanswered: HashMap<String, Making>,
    /// The connection is a new one, whose list is not there yet: a place may be there already.
    is_list_old: bool,
    /// What links the versions of the chats was asked for over this connection.
    asked_versions: bool,
    /// The spaces asked for by themselves over this connection: refused, they are not again.
    prepared: HashSet<&'static str>,
    /// The folders told to hold chats over this connection.
    profiled: HashSet<String>,
}

#[derive(Clone, Debug)]
struct Making {
    /// The id of its project.
    id: String,
    space: Space,
    name: String,
}

impl Making {
    fn new(space: Space, name: &str) -> Self {
        let id = uuid::Uuid::new_v4().to_string();
        let name = name.into();
        Self { id, space, name }
    }
}

/// The folder of `space` beside the server's Scratch folder, and its name.
fn known(space: Space) -> (&'static str, &'static str) {
    match space {
        Space::Temporary => ("temporary-chats", "Temporary chats"),
        _ => ("chats", "Chats"),
    }
}

/// Asks the server for a place in the folder `root`; the key to follow, and the project's id.
fn make(session: &mut Session, root: String, making: Making) -> (String, String) {
    let chats = session.space_project(Space::Chats);
    let model = chats.and_then(|chats| chats.default_model_selection.clone());
    let id = making.id.clone();
    let key = format!("{MAKES}{root}");
    let command = json!({
        "type": "project.create",
        "commandId": uuid::Uuid::new_v4().to_string(),
        "projectId": id,
        "title": making.name,
        "workspaceRoot": root,
        "createWorkspaceRootIfMissing": true,
        "defaultModelSelection": model,
    });
    session.chat_spaces.unanswered.remove(&root);
    session.chat_spaces.making.insert(root, making);
    session.request(key.clone(), "projects.mutate", command);
    // Without a connection, the answer is there already.
    if let Some(answer) = session.replies.get(&key).cloned() {
        answered(session, &key, &answer);
    }
    (key, id)
}

/// Makes `space` when the server has none, unless it is on its way.
fn make_space(session: &mut Session, space: Space) {
    let (folder, name) = known(space);
    let root = session.scratch_root();
    let Some(root) = root.and_then(|scratch| beside_scratch(scratch, folder)) else {
        return;
    };
    let is_there = session.space_project(space).is_some();
    let spaces = &session.chat_spaces;
    if !is_there && !spaces.is_list_old && !spaces.making.contains_key(&root) {
        make(session, root, Making::new(space, name));
    }
}

/// A new chat is on screen: the space that it needs is made, once over a connection, so that its
/// first message can go.
pub fn prepare(session: &mut Session, drafts: &Drafts) {
    let is_new_chat = session.chat && session.selected.is_none();
    let is_listed = session.listed && !session.chat_spaces.is_list_old;
    if !is_new_chat || !is_listed || !session.net.online() {
        return;
    }
    let temporary = drafts.temporary.then_some(Space::Temporary);
    for space in [Some(Space::Chats), temporary].into_iter().flatten() {
        if session.space_project(space).is_none()
            && session.chat_spaces.prepared.insert(known(space).0)
        {
            make_space(session, space);
        }
    }
}

/// The project where the next chat goes, which knows that it holds chats; or why there is none yet.
pub fn ready(session: &mut Session, drafts: &Drafts) -> Result<Project, String> {
    if let Some(project) = draft_project(session, drafts).cloned() {
        tell(session, &project.workspace_root);
        return Ok(project);
    }
    if !session.net.online() {
        return Err(crate::session::NOT_CONNECTED.into());
    }
    if session.scratch_root().is_none() {
        return Err(NO_ROOM.into());
    }
    make_space(
        session,
        match drafts.temporary {
            true => Space::Temporary,
            false => Space::Chats,
        },
    );
    Err(NOT_READY.into())
}

/// The project where a new chat goes: the one chosen for it, else the space.
pub fn draft_project<'a>(session: &'a Session, drafts: &Drafts) -> Option<&'a Project> {
    if drafts.temporary {
        return session.space_project(Space::Temporary);
    }
    chosen(session, drafts).or_else(|| session.space_project(Space::Chats))
}

/// The chat project chosen for a new chat.
pub fn chosen<'a>(session: &'a Session, drafts: &Drafts) -> Option<&'a Project> {
    let id = drafts.chat_project.as_deref()?;
    chat_project(session, id)
}

fn chat_project<'a>(session: &'a Session, id: &str) -> Option<&'a Project> {
    let project = session.state.project(id)?;
    (session.project_space(project) == Space::ChatProject).then_some(project)
}

/// Says to the server that the folder `root` holds chats, once over a connection.
fn tell(session: &mut Session, root: &str) {
    if !session.chat_spaces.profiled.insert(root.to_owned()) {
        return;
    }
    let space = pluto_core::spaces::space_of(session.scratch_root(), root);
    let contents = match space {
        Space::Temporary => TEMPORARY,
        _ => PROFILE,
    };
    session.request(
        format!("{PROFILES}{root}"),
        "projects.writeFile",
        json!({"cwd": root, "relativePath": ".pluto/chat.json", "contents": contents}),
    );
}

/// The place in `root` is made: it is told to hold chats, its name, and how to answer.
fn set_up(session: &mut Session, root: &str, making: &Making) {
    tell(session, root);
    if making.space == Space::ChatProject {
        let name = Change::Project {
            name: Some(making.name.clone()),
            instructions: None,
            title: making.name.clone(),
        };
        crate::memory::change(session, root, name);
    }
    if making.space != Space::Chats {
        crate::memory::share_instructions(session, root);
    }
}

/// Hears the answer to a request of this module. True when nothing else waits for it.
pub fn answered(session: &mut Session, key: &str, result: &Result<Value, String>) -> bool {
    if let Some(root) = key.strip_prefix(PROFILES) {
        if let Err(why) = result {
            session.chat_spaces.profiled.remove(root);
            session.show_toast(format!("Could not prepare the chats: {why}"));
        }
        return true;
    }
    let Some(root) = key.strip_prefix(MAKES) else {
        return false;
    };
    let Some(making) = session.chat_spaces.making.remove(root) else {
        return false;
    };
    // The sheet that made a project says why it failed.
    let is_asked = making.space == Space::ChatProject;
    match result {
        Ok(_) => set_up(session, root, &making),
        Err(why) => {
            if !is_asked {
                session.show_toast(format!("Could not make the place of the chats: {why}"));
            }
            // An earlier try, whose answer was lost, may have made it.
            let unanswered = &mut session.chat_spaces.unanswered;
            unanswered.insert(root.to_owned(), making);
        }
    }
    !is_asked
}

/// The connection is gone, with the answers to come.
pub fn lost(session: &mut Session) {
    let spaces = &mut session.chat_spaces;
    let making = std::mem::take(&mut spaces.making);
    spaces.unanswered.extend(making);
    spaces.prepared.clear();
    spaces.profiled.clear();
    spaces.is_list_old = true;
    spaces.asked_versions = false;
}

/// The list of this connection is there: what the server made shows.
pub fn listed(session: &mut Session) {
    session.chat_spaces.is_list_old = false;
}

/// Reads, once over a connection, what links the versions of the chats: a chat is deleted with them.
fn read_versions(session: &mut Session) {
    let is_listed = session.listed && !session.chat_spaces.is_list_old;
    let waits = is_listed && session.net.online() && !session.chat_spaces.asked_versions;
    if waits && session.space_project(Space::Chats).is_some() {
        session.chat_spaces.asked_versions = true;
        crate::memory::read_versions(session);
    }
}

/// Sets up the places that the server made though its answer was lost, and reads the versions.
pub fn go_on(session: &mut Session) {
    read_versions(session);
    if session.chat_spaces.unanswered.is_empty() || !session.net.online() {
        return;
    }
    let projects = &session.state.projects;
    let made = |root: &str| {
        let mut projects = projects.iter();
        projects.any(|project| project.workspace_root == root)
    };
    let unanswered = &mut session.chat_spaces.unanswered;
    let made: Vec<_> = unanswered.extract_if(|root, _| made(root)).collect();
    for (root, making) in made {
        set_up(session, &root, &making);
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ChatProjectRow {
    pub id: String,
    pub name: String,
    /// "3 chats".
    pub chats: String,
}

/// A chat project: its chats, and what they alone remember.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ChatProjectView {
    pub name: String,
    pub chats: Vec<ProjectThread>,
    /// Those below, when the list lacks some.
    pub older: Option<OlderThreads>,
    /// None until the server tells them, or when it keeps none itself.
    pub memories: Option<Vec<RememberedEntry>>,
}

/// A project on its way: the key to follow, and the id that it has once it is made.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct NewProject {
    pub key: String,
    pub id: String,
}

pub fn projects(session: &Session) -> impl Iterator<Item = &Project> {
    let projects = session.state.projects.iter();
    projects.filter(|project| {
        project.archived_at.is_none() && session.project_space(project) == Space::ChatProject
    })
}

fn rows(session: &Session) -> Vec<ChatProjectRow> {
    let mut projects: Vec<&Project> = projects(session).collect();
    projects.sort_by_key(|p| (p.pinned_at.is_none(), p.title.to_lowercase()));
    let rows = projects.into_iter().map(|project| {
        let listed = project_threads(session, &project.id, true).len() as u64;
        let count = listed + session.state.count_unlisted(|id| id == project.id);
        ChatProjectRow {
            id: project.id.clone(),
            name: project.title.clone(),
            chats: format!("{count} chat{}", if count == 1 { "" } else { "s" }),
        }
    });
    rows.collect()
}

fn view(app: &App, id: &str) -> Option<ChatProjectView> {
    let session = &app.session;
    let project = chat_project(session, id)?;
    Some(ChatProjectView {
        name: project.title.clone(),
        chats: project_threads(session, id, true),
        older: session.older_threads(Some(id)),
        memories: project_entries(session, id),
    })
}

#[uniffi::export]
impl Core {
    pub fn chat_projects(&self) -> Vec<ChatProjectRow> {
        self.read(|app| rows(&app.session))
    }

    /// None once it was deleted, or until the list has it.
    pub fn chat_project(&self, id: String) -> Option<ChatProjectView> {
        self.read(|app| view(app, &id))
    }

    /// Makes a chat project; none on a server without a Scratch folder.
    pub fn new_chat_project(&self, name: String) -> Option<NewProject> {
        self.update(|app, _| {
            let session = &mut app.session;
            let name = name.trim();
            // Tried again, it is the same project: the server may have made it already.
            let tried = session
                .chat_spaces
                .unanswered
                .iter()
                .find(|(_, making)| making.space == Space::ChatProject && making.name == name);
            let (root, making) = match tried {
                Some((root, making)) => (root.clone(), making.clone()),
                None => {
                    let folder = format!("chat-projects/{}", uuid::Uuid::new_v4());
                    let root = beside_scratch(session.scratch_root()?, &folder)?;
                    (root, Making::new(Space::ChatProject, name))
                }
            };
            let (key, id) = make(session, root, making);
            Some(NewProject { key, id })
        })
    }

    /// A new chat in the chat project `project`, or out of any.
    pub fn new_chat_in(&self, project: Option<String>) {
        self.update(|app, _| {
            app.drafts.chat_project = project;
            app.drafts.temporary = false;
            app.session.chat = true;
            app.session.select(None);
            app.session.keep_place(None);
            prepare(&mut app.session, &app.drafts);
        });
    }
}

#[cfg(test)]
#[path = "chat_spaces/tests.rs"]
mod tests;
