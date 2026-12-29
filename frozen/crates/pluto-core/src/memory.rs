//! What the chats remember of the owner (docs/rules/memory.md): as the server that keeps it says it,
//! and what a client asks of it. `brought` reads what another assistant knows, and `taken` writes
//! the whole as Markdown. `written` is what a form holds until the server took it.
//!
//! The server sends the whole state again at each change, and is the only one to write it. A change
//! names the version of what it replaces, so that nothing written meanwhile is lost. A server without
//! [`CAPABILITY`] has its clients write files instead (`chat_files`).

pub mod brought;
pub mod taken;
pub mod written;

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde_json::{Value, json};

use crate::forge::{filled, one_line, words};
use crate::timeline::parse_time;
use crate::undrawn::named;

/// The capability of a server that keeps the memories itself.
pub const CAPABILITY: &str = "memory";
/// The stream of the whole state.
pub const SUBSCRIBE: &str = "memory.subscribe";
/// The subject of what has none.
pub const ABOUT_YOU: &str = "About you";
/// How long what was forgotten can be brought back.
pub const KEPT: &str = "Kept 30 days, then erased for good.";

words! {
    /// What a change did.
    ChangeKind {
        Added = "added",
        Edited = "edited",
        Deleted = "deleted",
        Changed = "changed",
        Undone = "undone",
    }
}

/// `MemoryState`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// Off: no chat is given the memories, and none changes them.
    pub enabled: bool,
    /// Off: finished chats are not read.
    pub learn: bool,
    /// Off: health, beliefs and money are not noted.
    pub sensitive: bool,
    /// The oldest first.
    pub entries: Vec<Entry>,
    /// Of the last 30 days, the newest first.
    pub changes: Vec<Change>,
    /// The provider instances whose chats know nothing of the owner.
    pub withheld_from: Vec<String>,
    /// The projects of which nothing leaves.
    pub private_projects: Vec<String>,
    /// The finished chats read in the last 30 days, and about how many tokens it took.
    pub chats_read: u64,
    pub tokens_read: u64,
    /// What to know of the server's files, in its words.
    pub problem: Option<String>,
}

/// Something remembered.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: String,
    pub version: u64,
    /// As it is written: it goes back so in the field that corrects it.
    pub text: String,
    pub subject: Option<String>,
    /// The chat project it belongs to; none for what every chat knows.
    pub project: Option<String>,
    /// Deduced, not said.
    pub guessed: bool,
    pub origin: Origin,
    pub updated_at: Option<DateTime<Utc>>,
}

/// Where a memory, or a change, comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Origin {
    Owner,
    Import,
    /// During a chat, or by reading it afterwards.
    Chat {
        thread: String,
        /// The owner's message behind it.
        message: Option<String>,
    },
    /// The Bot, in its conversation.
    Bot,
    /// From before origins were kept, or of a kind that this version does not know.
    Unknown,
}

/// A change, undone in one gesture for 30 days.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub id: String,
    pub at: Option<DateTime<Utc>>,
    pub kind: ChangeKind,
    pub origin: Origin,
    /// Each entry as it was and as it became.
    pub items: Vec<(Option<Entry>, Option<Entry>)>,
    /// The change that undid it.
    pub undone_by: Option<String>,
}

fn list<T>(value: &Value, read: impl Fn(&Value) -> Option<T>) -> Vec<T> {
    let list = value.as_array().into_iter().flatten();
    list.filter_map(read).collect()
}

impl State {
    /// `None` for what is no state at all. In one, what cannot be read is left out.
    pub fn read(value: &Value) -> Option<Self> {
        value["entries"].as_array()?;
        Some(Self {
            enabled: value["enabled"] == true,
            learn: value["learn"] == true,
            sensitive: value["sensitive"] == true,
            entries: list(&value["entries"], Entry::read),
            changes: list(&value["changes"], Change::read),
            withheld_from: list(&value["withheldFrom"], filled),
            private_projects: list(&value["privateProjects"], filled),
            chats_read: value["readings"]["chats"].as_u64().unwrap_or_default(),
            tokens_read: value["readings"]["tokens"].as_u64().unwrap_or_default(),
            problem: filled(&value["problem"]).map(|problem| one_line(&problem)),
        })
    }

    pub fn entry(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    fn change(&self, id: &str) -> Option<&Change> {
        self.changes.iter().find(|change| change.id == id)
    }

    /// Whether what `change` did still holds, and the change to undo to turn that round: itself, or
    /// the last undoing of it.
    pub fn stands<'a>(&'a self, change: &'a Change) -> (bool, &'a Change) {
        let (mut stands, mut last) = (true, change);
        // Each is undone by a later one; the count is there for a state that says otherwise.
        for _ in 0..self.changes.len() {
            let Some(next) = last.undone_by.as_deref().and_then(|id| self.change(id)) else {
                break;
            };
            (stands, last) = (!stands, next);
        }
        (stands, last)
    }

    /// The memories of a chat project, or those that every chat knows; the newest first.
    pub fn of<'a>(&'a self, project: Option<&'a str>) -> impl Iterator<Item = &'a Entry> {
        let entries = self.entries.iter().rev();
        entries.filter(move |entry| entry.project.as_deref() == project)
    }

    /// What every chat knows, by subject in the order of the alphabet; in each, the newest first.
    pub fn subjects(&self) -> Vec<(String, Vec<&Entry>)> {
        let mut subjects: BTreeMap<String, (String, Vec<&Entry>)> = BTreeMap::new();
        for entry in self.of(None) {
            let name = entry.subject();
            let subject = subjects.entry(name.to_lowercase());
            let (_, entries) = subject.or_insert_with(|| (name.to_owned(), Vec::new()));
            entries.push(entry);
        }
        subjects.into_values().collect()
    }

    /// What was forgotten and can be brought back, the newest first; by an undoing too.
    pub fn forgotten(&self) -> impl Iterator<Item = &Change> {
        let standing = self
            .changes
            .iter()
            .filter(|change| change.undone_by.is_none());
        standing.filter(|change| change.forgets())
    }

    /// The other changes that can be undone, the newest first. An undoing is one: it may be a
    /// press made by mistake.
    pub fn undoable(&self) -> impl Iterator<Item = &Change> {
        let standing = self
            .changes
            .iter()
            .filter(|change| change.undone_by.is_none());
        standing.filter(|change| !change.forgets())
    }

    /// Forgets the memories of a chat project, or all that every chat knows; `None` when there are
    /// none.
    pub fn forget_all(&self, project: Option<&str>) -> Option<Call> {
        let entries: Vec<_> = self.of(project).map(Entry::replaced).collect();
        (!entries.is_empty()).then_some(Call::Forget { entries })
    }

    /// What reading finished chats has cost; `None` when none was read.
    pub fn readings(&self) -> Option<String> {
        let chats = match self.chats_read {
            0 => return None,
            1 => "1 chat".to_owned(),
            chats => format!("{chats} chats"),
        };
        let tokens = match self.tokens_read {
            tokens @ ..1000 => tokens.to_string(),
            tokens => format!("{},000", grouped(tokens.saturating_add(500) / 1000)),
        };
        Some(format!(
            "{chats} read in the last 30 days, for about {tokens} tokens."
        ))
    }
}

/// `12345` as "12,345".
fn grouped(number: u64) -> String {
    let digits = number.to_string();
    let mut out = String::new();
    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && (digits.len() - place).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

impl Entry {
    fn read(value: &Value) -> Option<Self> {
        Some(Self {
            id: filled(&value["id"])?,
            version: value["version"].as_u64()?,
            text: filled(&value["text"])?,
            subject: filled(&value["subject"]).map(|subject| one_line(&subject)),
            project: filled(&value["projectId"]),
            guessed: value["guessed"] == true,
            origin: Origin::read(&value["origin"]),
            updated_at: value["updatedAt"].as_str().and_then(parse_time),
        })
    }

    pub fn subject(&self) -> &str {
        self.subject.as_deref().unwrap_or(ABOUT_YOU)
    }

    /// Its text to be read: what would not show is named.
    pub fn shown(&self) -> String {
        named(&self.text)
    }

    /// Where it comes from: "Guessed, from “A chat”". `title` is that of a thread still there.
    pub fn told_by(&self, title: impl Fn(&str) -> Option<String>) -> String {
        let from = self.origin.words(title);
        if self.guessed {
            format!("Guessed, {from}")
        } else {
            crate::forge::capitalized(&from)
        }
    }

    fn replaced(&self) -> Replaced {
        Replaced {
            id: self.id.clone(),
            version: self.version,
        }
    }

    pub fn edit(&self, text: &str) -> Call {
        Call::Edit {
            entry: self.replaced(),
            text: text.trim().to_owned(),
        }
    }

    pub fn forget(&self) -> Call {
        Call::Forget {
            entries: vec![self.replaced()],
        }
    }
}

impl Origin {
    fn read(value: &Value) -> Self {
        let thread = filled(&value["threadId"]);
        match (value["type"].as_str(), thread) {
            (Some("owner"), _) => Self::Owner,
            (Some("import"), _) => Self::Import,
            (Some("chat" | "learned"), Some(thread)) => Self::Chat {
                thread,
                message: filled(&value["messageId"]),
            },
            (Some("bot"), _) => Self::Bot,
            _ => Self::Unknown,
        }
    }

    fn words(&self, title: impl Fn(&str) -> Option<String>) -> String {
        match self {
            Self::Owner => "told by you".into(),
            Self::Import => "from another assistant".into(),
            Self::Chat { thread, .. } => match title(thread) {
                Some(title) => format!("from \u{201c}{}\u{201d}", one_line(&title)),
                None => "from a chat that is gone".into(),
            },
            Self::Bot => "by the Bot".into(),
            Self::Unknown => "from before origins were kept".into(),
        }
    }
}

impl Change {
    fn read(value: &Value) -> Option<Self> {
        Some(Self {
            id: filled(&value["id"])?,
            at: value["at"].as_str().and_then(parse_time),
            kind: ChangeKind::of(value["kind"].as_str().unwrap_or_default()),
            origin: Origin::read(&value["origin"]),
            items: list(&value["items"], |item| {
                let item = (Entry::read(&item["before"]), Entry::read(&item["after"]));
                (item != (None, None)).then_some(item)
            }),
            undone_by: filled(&value["undoneBy"]),
        })
    }

    /// Whether nothing is left of what it changed.
    fn forgets(&self) -> bool {
        !self.items.is_empty() && self.items.iter().all(|(_, after)| after.is_none())
    }

    /// What it did, a line for each memory: "Corrected: Lives in Paris → Lives in Lyon".
    pub fn lines(&self) -> Vec<String> {
        let (added, corrected) = match self.kind {
            ChangeKind::Undone => ("Brought back", "Put back"),
            _ => ("Added", "Corrected"),
        };
        let line = |item: &(Option<Entry>, Option<Entry>)| match item {
            (None, Some(after)) => format!("{added}: {}", after.shown()),
            (Some(before), None) => format!("Forgotten: {}", before.shown()),
            (Some(before), Some(after)) => {
                format!("{corrected}: {} \u{2192} {}", before.shown(), after.shown())
            }
            (None, None) => String::new(),
        };
        self.items.iter().map(line).collect()
    }

    /// The texts that it forgot.
    pub fn gone(&self) -> Vec<String> {
        let before = self.items.iter().filter_map(|(before, _)| before.as_ref());
        before.map(Entry::shown).collect()
    }

    /// The chat project of what it changed, when there is one.
    pub fn project(&self) -> Option<&str> {
        let (before, after) = self.items.first()?;
        after.as_ref().or(before.as_ref())?.project.as_deref()
    }

    /// Who made it: "Told by you", "From “A chat”".
    pub fn told_by(&self, title: impl Fn(&str) -> Option<String>) -> String {
        crate::forge::capitalized(&self.origin.words(title))
    }

    pub fn undo(&self) -> Call {
        Call::Undo {
            change: self.id.clone(),
        }
    }
}

/// An entry as the client saw it: one that changed since stays as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replaced {
    pub id: String,
    pub version: u64,
}

/// Something to add. The id is the client's: asked twice, it is added once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Addition {
    pub id: String,
    pub text: String,
}

impl Addition {
    pub fn new(text: &str) -> Self {
        Self {
            id: uuid::Uuid::new_v4().simple().to_string(),
            text: text.trim().to_owned(),
        }
    }
}

/// What a client asks. Each is answered once; a refusal is said as the server wrote it.
#[derive(Clone, Debug, PartialEq)]
pub enum Call {
    Add {
        project: Option<String>,
        entries: Vec<Addition>,
        /// From another assistant.
        imported: bool,
    },
    Edit {
        entry: Replaced,
        text: String,
    },
    Forget {
        entries: Vec<Replaced>,
    },
    Undo {
        change: String,
    },
    /// A change said in a sentence: "I moved to Lyon".
    Say {
        sentence: String,
    },
    Set(Setting),
}

/// A switch, and which way it goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Setting {
    Enabled(bool),
    Learn(bool),
    Sensitive(bool),
    /// Whether the chats of a provider instance receive the memories.
    Agent(String, bool),
    /// Whether nothing leaves a project.
    Private(String, bool),
}

/// What came of a change.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Made {
    /// `None` when nothing had to change.
    pub change: Option<String>,
    /// How many were left as they are, since another change came first.
    pub left: usize,
}

impl Made {
    pub fn read(value: &Value) -> Self {
        Self {
            change: filled(&value["changeId"]),
            left: value["left"].as_array().map_or(0, Vec::len),
        }
    }
}

impl Replaced {
    fn wire(&self) -> Value {
        json!({"id": self.id, "version": self.version})
    }
}

impl Call {
    /// Adds what the owner typed.
    pub fn add(project: Option<&str>, entry: Addition) -> Self {
        Self::Add {
            project: project.map(str::to_owned),
            entries: vec![entry],
            imported: false,
        }
    }

    /// What to say once it was done; `None` when what shows says it already. It can then be undone,
    /// when it changed something.
    pub fn said(&self, made: &Made) -> Option<&'static str> {
        match self {
            Self::Forget { .. } => Some("Forgotten"),
            Self::Add { .. } if made.change.is_none() => Some("It was remembered already"),
            Self::Add { imported: true, .. } => Some("Kept"),
            Self::Say { .. } if made.change.is_none() => {
                Some("Nothing had to change in the memory")
            }
            Self::Say { .. } => Some("The memory changed"),
            Self::Undo { .. } if made.left > 0 => Some("Undone in part"),
            Self::Add { .. } | Self::Edit { .. } | Self::Undo { .. } | Self::Set(_) => None,
        }
    }

    pub fn method(&self) -> &'static str {
        match self {
            Self::Say { .. } => "memory.say",
            Self::Set(_) => "memory.set",
            _ => "memory.change",
        }
    }

    pub fn payload(&self) -> Value {
        match self {
            Self::Add {
                project,
                entries,
                imported,
            } => {
                let entries = entries.iter();
                let entries = entries.map(|new| json!({"id": new.id, "text": new.text}));
                let mut payload = json!({"type": "add", "entries": entries.collect::<Vec<_>>()});
                if let Some(project) = project {
                    payload["projectId"] = json!(project);
                }
                if *imported {
                    payload["imported"] = json!(true);
                }
                payload
            }
            Self::Edit { entry, text } => {
                let mut payload = entry.wire();
                payload["type"] = json!("edit");
                payload["text"] = json!(text);
                payload
            }
            Self::Forget { entries } => {
                let entries: Vec<_> = entries.iter().map(Replaced::wire).collect();
                json!({"type": "delete", "entries": entries})
            }
            Self::Undo { change } => json!({"type": "undo", "changeId": change}),
            Self::Say { sentence } => json!({"sentence": sentence}),
            Self::Set(setting) => setting.payload(),
        }
    }
}

impl Setting {
    fn payload(&self) -> Value {
        match self {
            Self::Enabled(on) => json!({"type": "enabled", "on": on}),
            Self::Learn(on) => json!({"type": "learn", "on": on}),
            Self::Sensitive(on) => json!({"type": "sensitive", "on": on}),
            Self::Agent(instance, on) => json!({"type": "agent", "instanceId": instance, "on": on}),
            Self::Private(project, on) => {
                json!({"type": "private", "projectId": project, "on": on})
            }
        }
    }
}

#[cfg(test)]
mod tests;
