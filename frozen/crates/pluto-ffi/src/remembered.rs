//! What the chats remember of the owner, on a server that keeps it itself (`pluto_core::memory`):
//! the memory's part of the Personalization page, and the sheet that writes one. A server that does
//! not has files instead (`memory.rs`).
//!
//! What was typed stays in the sheet until the server took it: `written` then rises, which closes
//! it.

use std::collections::BTreeMap;
use std::sync::Arc;

use pluto_core::memory::written::{AWAY, Brought, Writes};
use pluto_core::memory::{
    Addition, CAPABILITY, Call, Change, Entry, KEPT, Made, SUBSCRIBE, Setting, State, brought,
    taken,
};
use pluto_core::protocol::Action;
use pluto_core::spaces::Space;
use serde_json::{Value, json};

use crate::Core;
use crate::memory::relative;
use crate::session::{Session, sentence};

pub(crate) const LIVE: &str = "memory:live";
const CALL: &str = "memory:call:";
const LOST: &str =
    "The connection dropped before the server answered, which may have done it all the same.";

/// What the phone knows of the memory of its server.
#[derive(Default)]
pub struct Remembered {
    /// As the server last said it.
    state: Option<Arc<State>>,
    followed: bool,
    /// Why the state comes no more.
    failure: Option<String>,
    /// The id of what the sheet adds: the same while it is tried again.
    adds: String,
    /// The request of the sheet, and why its last one was refused.
    writing: Option<String>,
    refusal: Option<String>,
    /// How many times the sheet's text was taken.
    written: u64,
    brought: Vec<Brought>,
    keeping: Option<String>,
    calls: BTreeMap<String, Call>,
    sent: u64,
}

impl Remembered {
    /// The memory as the server last said it, once it is followed.
    pub fn state(&self) -> Option<&Arc<State>> {
        self.state.as_ref()
    }
}

pub fn is_kept(session: &Session) -> bool {
    session.state.config["environment"]["capabilities"][CAPABILITY] == true
}

fn follow(session: &mut Session) {
    if !is_kept(session) {
        return;
    }
    session.remembered.followed = true;
    session.remembered.failure = None;
    session.send(Action::Stream {
        key: LIVE.into(),
        method: SUBSCRIBE,
        payload: json!({}),
    });
}

/// A new connection follows what the last one did, but for a server that keeps the memory no more.
pub fn connected(session: &mut Session) {
    if !is_kept(session) {
        session.remembered = Remembered::default();
    } else if session.remembered.followed {
        follow(session);
    }
}

/// Hears what the server tells of the memory; true when `key` was asked for it.
pub fn answered(session: &mut Session, key: &str, result: &Result<Value, String>) -> bool {
    if key == LIVE {
        told(&mut session.remembered, result);
    } else if key.starts_with(CALL) {
        let made = result.as_ref().map(Made::read);
        let result = made.map_err(|why| sentence(why));
        done(session, key, result);
    } else {
        return false;
    }
    true
}

fn told(remembered: &mut Remembered, result: &Result<Value, String>) {
    let unreadable = "The server's answer is in a form that Pluto cannot read.";
    let state = result.as_ref().map_err(String::clone);
    match state.and_then(|value| State::read(value).ok_or_else(|| unreadable.into())) {
        Ok(state) => {
            remembered.state = Some(Arc::new(state));
            remembered.followed = true;
            remembered.failure = None;
        }
        Err(failure) => {
            // "Retry" asks for it anew.
            remembered.followed = false;
            remembered.failure = Some(failure);
        }
    }
}

/// Asks a change; returns the key of its request.
fn ask(session: &mut Session, call: Call) -> String {
    session.remembered.sent += 1;
    let key = format!("{CALL}{}", session.remembered.sent);
    let (method, payload) = (call.method(), call.payload());
    session.remembered.calls.insert(key.clone(), call);
    session.request(key.clone(), method, payload);
    key
}

/// What came of asking `key`. Without a connection, the answer is there already.
fn settle(session: &mut Session, key: &str) {
    if let Some(answer) = session.replies.remove(key) {
        answered(session, key, &answer);
    }
}

fn change(session: &mut Session, call: Call) {
    let key = ask(session, call);
    settle(session, &key);
}

fn done(session: &mut Session, key: &str, result: Result<Made, String>) {
    let remembered = &mut session.remembered;
    let Some(call) = remembered.calls.remove(key) else {
        return;
    };
    if remembered
        .keeping
        .take_if(|keeping| keeping == key)
        .is_some()
        && result.is_ok()
    {
        remembered.brought.clear();
    }
    let of_the_sheet = remembered.writing.take_if(|writing| writing == key);
    match result {
        Err(why) if of_the_sheet.is_some() => remembered.refusal = Some(why),
        Err(why) => session.show_toast(format!("The memory was not changed: {why}")),
        Ok(made) => {
            if of_the_sheet.is_some() {
                remembered.refusal = None;
                remembered.written += 1;
            }
            let Some(said) = call.said(&made) else {
                return;
            };
            session.show_toast(match made.left {
                0 => said.to_owned(),
                left => format!("{said}. {left} changed meanwhile, and stay as they are."),
            });
        }
    }
}

/// The connection is gone: nothing tells whether what was on its way arrived, until the state comes
/// again.
pub fn lost(session: &mut Session) {
    let keys: Vec<String> = session.remembered.calls.keys().cloned().collect();
    for key in keys {
        done(session, &key, Err(LOST.into()));
    }
}

/// Asks what the sheet holds, or says there why not.
fn write(session: &mut Session, writes: &Writes, text: &str) {
    let known = session.remembered.state.clone().unwrap_or_default();
    let refusal = session.remembered.refusal.as_deref();
    match writes.call(&known, text, refusal) {
        Err(why) => session.remembered.refusal = Some(why),
        Ok(_) if !session.link.synced() => session.remembered.refusal = Some(AWAY.into()),
        Ok(call) => {
            let key = ask(session, call);
            session.remembered.writing = Some(key.clone());
            settle(session, &key);
        }
    }
}

/// A subject, and what is remembered of it.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RememberedSubject {
    pub name: String,
    pub entries: Vec<RememberedEntry>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RememberedEntry {
    pub id: String,
    pub version: u64,
    pub text: String,
    /// "Guessed, from “A chat”, 3d ago".
    pub from: String,
}

/// A change that can be undone.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RememberedChange {
    pub id: String,
    pub text: String,
    pub from: String,
}

/// An agent or a project, and its switch.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RememberedSwitch {
    pub id: String,
    pub name: String,
    pub on: bool,
}

/// A line of what another assistant said.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BroughtLine {
    pub text: String,
    pub kept: bool,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MemoryFile {
    pub name: String,
    pub text: String,
}

/// The memory's part of the page.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RememberedView {
    /// The server did not tell it yet: nothing of the rest means anything.
    pub loading: bool,
    /// Why what shows may be old, or does not come: asking again may help.
    pub failure: Option<String>,
    /// What to know of the server's files.
    pub problem: Option<String>,
    pub enabled: bool,
    pub learn: bool,
    pub sensitive: bool,
    /// What reading the chats has cost.
    pub readings: Option<String>,
    pub subjects: Vec<RememberedSubject>,
    pub forgotten: Vec<RememberedChange>,
    /// How long that lasts.
    pub kept: String,
    /// The other changes, the newest first.
    pub changes: Vec<RememberedChange>,
    /// The agents: on, their chats receive the memory.
    pub agents: Vec<RememberedSwitch>,
    /// The projects, those that nothing leaves first: on.
    pub projects: Vec<RememberedSwitch>,
    /// What to ask another assistant.
    pub question: String,
    /// Its answer, to be kept or refused.
    pub brought: Vec<BroughtLine>,
    /// The sheet's text is on its way.
    pub writing: bool,
    pub refusal: Option<String>,
    /// Rises each time that the sheet's text was taken.
    pub written: u64,
}

/// A switch of the memory.
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum MemorySwitch {
    Enabled,
    Learn,
    Sensitive,
    Agent { id: String },
    Private { id: String },
}

/// What the sheet writes.
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum MemoryText {
    /// What every chat is to know, or the chats of `project` alone.
    Added {
        project: Option<String>,
    },
    /// The memory `id`, as it was read at `version`.
    Correction {
        id: String,
        version: u64,
    },
    Sentence,
}

fn thread_title(session: &Session, id: &str) -> Option<String> {
    let thread = session
        .state
        .threads
        .iter()
        .find(|thread| thread.id == id)?;
    Some(thread.title.clone())
}

fn project_title(session: &Session, id: &str) -> Option<String> {
    Some(session.state.project(id)?.title.clone())
}

/// ", 3d ago".
fn since(at: Option<chrono::DateTime<chrono::Utc>>) -> String {
    let at = at.map(|at| relative(&at.to_rfc3339(), chrono::Utc::now()));
    at.map(|at| format!(", {at}")).unwrap_or_default()
}

fn row_of(session: &Session, entry: &Entry) -> RememberedEntry {
    let title = |id: &str| thread_title(session, id);
    RememberedEntry {
        id: entry.id.clone(),
        version: entry.version,
        text: entry.text.clone(),
        from: entry.told_by(title) + &since(entry.updated_at),
    }
}

/// What the chats of `project` alone know, once the server told it.
pub fn project_entries(session: &Session, project: &str) -> Option<Vec<RememberedEntry>> {
    let state = session.remembered.state()?;
    let entries = state.of(Some(project));
    Some(entries.map(|entry| row_of(session, entry)).collect())
}

fn view(session: &Session) -> RememberedView {
    let remembered = &session.remembered;
    let none = State::default();
    let state = remembered.state.as_deref().unwrap_or(&none);
    let title = |id: &str| thread_title(session, id);
    let subjects = state.subjects().into_iter().map(|(name, entries)| {
        let entries = entries.into_iter().map(|entry| row_of(session, entry));
        RememberedSubject {
            name,
            entries: entries.collect(),
        }
    });
    let row = |change: &Change, text: Vec<String>, from: String| {
        let project = change.project().map(|id| {
            let title = project_title(session, id);
            title.unwrap_or_else(|| "a project that is gone".into())
        });
        let project = project.map(|title| format!(", in {title}"));
        RememberedChange {
            id: change.id.clone(),
            text: text.join("\n"),
            from: from + &since(change.at) + &project.unwrap_or_default(),
        }
    };
    let forgotten = state.forgotten();
    let forgotten = forgotten.map(|change| row(change, change.gone(), "Forgotten".into()));
    let changes = state.undoable();
    let changes = changes.map(|change| row(change, change.lines(), change.told_by(title)));
    let agents = session.state.config["providers"].as_array();
    let agents = agents.into_iter().flatten();
    let agents = agents
        .filter(|agent| agent["enabled"] == true && agent["installed"] == true)
        .filter_map(|agent| {
            let id = agent["instanceId"].as_str()?.to_owned();
            Some(RememberedSwitch {
                name: agent["displayName"].as_str().unwrap_or(&id).to_owned(),
                on: !state.withheld_from.contains(&id),
                id,
            })
        });
    let private = state.private_projects.iter().map(|id| RememberedSwitch {
        id: id.clone(),
        name: project_title(session, id).unwrap_or_else(|| "A project that is gone".into()),
        on: true,
    });
    let mut open: Vec<RememberedSwitch> = session
        .state
        .projects
        .iter()
        .filter(|project| {
            let spaces = [Space::Chats, Space::Temporary];
            !spaces.contains(&session.project_space(project))
                && !state.private_projects.contains(&project.id)
        })
        .map(|project| RememberedSwitch {
            id: project.id.clone(),
            name: project.title.clone(),
            on: false,
        })
        .collect();
    open.sort_by_key(|project| project.name.to_lowercase());
    let brought = remembered.brought.iter().map(|line| BroughtLine {
        text: line.new.text.clone(),
        kept: line.kept,
    });
    RememberedView {
        loading: remembered.state.is_none(),
        failure: remembered.failure.clone(),
        problem: state.problem.clone(),
        enabled: state.enabled,
        learn: state.learn,
        sensitive: state.sensitive,
        readings: state.readings(),
        subjects: subjects.collect(),
        forgotten: forgotten.collect(),
        kept: KEPT.into(),
        changes: changes.collect(),
        agents: agents.collect(),
        projects: private.chain(open).collect(),
        question: brought::QUESTION.into(),
        brought: brought.collect(),
        writing: remembered.writing.is_some(),
        refusal: remembered.refusal.clone(),
        written: remembered.written,
    }
}

#[uniffi::export]
impl Core {
    /// None on a server that has its clients write files: `personalization` tells the memories.
    pub fn remembered(&self) -> Option<RememberedView> {
        self.read(|app| is_kept(&app.session).then(|| view(&app.session)))
    }

    /// The memory `id`, of every chat or of one project; none once it is forgotten.
    pub fn remembered_entry(&self, id: String) -> Option<RememberedEntry> {
        self.read(|app| {
            let entry = app.session.remembered.state()?.entry(&id)?;
            Some(row_of(&app.session, entry))
        })
    }

    /// Follows the memory, for its page; again after a failure.
    pub fn watch_memory(&self) {
        self.update(|app, _| {
            if !app.session.remembered.followed {
                follow(&mut app.session);
            }
        });
    }

    /// The sheet opens on something else: the last refusal is not its own.
    pub fn open_memory_text(&self) {
        self.update(|app, _| {
            let remembered = &mut app.session.remembered;
            remembered.refusal = None;
            remembered.writing = None;
            remembered.adds = Addition::new("").id;
        });
    }

    /// Asks what the sheet holds; `written` rises once the server took it, else `refusal` says why.
    pub fn write_memory(&self, kind: MemoryText, text: String) {
        self.update(|app, _| {
            let session = &mut app.session;
            if session.remembered.writing.is_some() {
                return;
            }
            let writes = match kind {
                MemoryText::Added { project } => Writes::New {
                    id: session.remembered.adds.clone(),
                    project,
                },
                MemoryText::Correction { id, version } => Writes::Correction { id, version },
                MemoryText::Sentence => Writes::Sentence,
            };
            write(session, &writes, &text);
        });
    }

    pub fn forget_memory(&self, id: String) {
        self.update(|app, _| {
            let state = app.session.remembered.state.as_ref();
            let call = state.and_then(|state| Some(state.entry(&id)?.forget()));
            if let Some(call) = call {
                change(&mut app.session, call);
            }
        });
    }

    /// Forgets all that every chat knows; the memories of the chat projects stay.
    pub fn forget_every_memory(&self) {
        self.update(|app, _| {
            let state = app.session.remembered.state.as_ref();
            if let Some(call) = state.and_then(|state| state.forget_all(None)) {
                change(&mut app.session, call);
            }
        });
    }

    /// Undoes a change of `forgotten` or of `changes`.
    pub fn undo_memory(&self, change_id: String) {
        self.update(|app, _| change(&mut app.session, Call::Undo { change: change_id }));
    }

    pub fn set_memory(&self, switch: MemorySwitch, on: bool) {
        self.update(|app, _| {
            let setting = match switch {
                MemorySwitch::Enabled => Setting::Enabled(on),
                MemorySwitch::Learn => Setting::Learn(on),
                MemorySwitch::Sensitive => Setting::Sensitive(on),
                MemorySwitch::Agent { id } => Setting::Agent(id, on),
                MemorySwitch::Private { id } => Setting::Private(id, on),
            };
            change(&mut app.session, Call::Set(setting));
        });
    }

    /// Cuts what another assistant answered into lines to be kept or refused; false when it says
    /// nothing, with `refusal` that tells so.
    pub fn bring_memories(&self, answer: String) -> bool {
        self.update(|app, _| {
            let remembered = &mut app.session.remembered;
            match Brought::read(&answer) {
                Ok(lines) => {
                    remembered.brought = lines;
                    true
                }
                Err(why) => {
                    remembered.refusal = Some(why);
                    false
                }
            }
        })
    }

    pub fn keep_brought_line(&self, place: u32, kept: bool) {
        self.update(|app, _| {
            if let Some(line) = app.session.remembered.brought.get_mut(place as usize) {
                line.kept = kept;
            }
        });
    }

    /// Keeps the lines that were not refused, which show until the server took them; or none.
    pub fn end_bringing(&self, keep: bool) {
        self.update(|app, _| {
            let session = &mut app.session;
            if session.remembered.keeping.is_some() {
                return;
            }
            match Brought::keep(&session.remembered.brought).filter(|_| keep) {
                None => session.remembered.brought.clear(),
                Some(call) => {
                    let key = ask(session, call);
                    session.remembered.keeping = Some(key.clone());
                    settle(session, &key);
                }
            }
        });
    }

    /// The whole, a Markdown file for each subject and each project.
    pub fn memory_files(&self) -> Vec<MemoryFile> {
        self.read(|app| {
            let session = &app.session;
            let state = session.remembered.state.as_ref();
            let files = state.map(|state| taken::files(state, |id| project_title(session, id)));
            let files = files.into_iter().flatten();
            let files = files.map(|file| MemoryFile {
                name: file.name,
                text: file.text,
            });
            files.collect()
        })
    }
}

#[cfg(test)]
#[path = "remembered/tests.rs"]
mod tests;
