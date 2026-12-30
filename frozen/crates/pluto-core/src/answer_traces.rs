//! What a chat's answer did, for the line under it (docs/chat.md): the pages behind it, the memories
//! that it used and that were kept from it, the old chats and the documents that it read, its
//! calculations, the files that it made, what failed, and the tokens that it used where the owner asked to see them.
//!
//! All of it comes from what a client has already: nothing is asked of the server here, and nothing
//! is kept.

mod kept;
mod sources;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use chrono::{DateTime, Utc};
use serde_json::{Map, Value};

pub use kept::{Known, Traces};
pub use sources::Source;
pub(crate) use sources::outside_code;

use crate::chat_usage::Usage;
use crate::document_links::{self, Place, moments::is_recording};
use crate::forge::{capitalized, filled, one_line};
use crate::memory::{Change, Entry, Origin, State};
use crate::model::{Detail, TurnItem};
use crate::research::{Looked, Research};
use crate::timeline::parse_time;
use crate::tool_presentation::{T3Tool, read_input, read_result, t3_result_failed, t3_tool};
use crate::used_memories;

/// How many steps of a kind are told. One more line counts the others.
const OF_A_KIND: usize = 5;

/// What an answer did. Empty for one that only answered.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Trace {
    pub sources: Vec<Source>,
    /// What the steps come to: "Used your memory, kept one thing".
    pub summary: Option<String>,
    /// What the answer used, where the owner asked to see it: "13,230 tokens, about $0.04".
    pub used: Option<String>,
    /// In the order of [`Kind`].
    pub steps: Vec<Step>,
}

/// What a step is, in the order in which they are told.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// A memory that the answer rests on, as its agent says.
    Remembered,
    /// An older chat.
    Read,
    /// A document of the chat's or of its project's.
    Document,
    /// A passage that a search in the documents gave.
    Found,
    WorkedOut,
    Made,
    /// The report of a research.
    Wrote,
    Kept,
    Corrected,
    Forgot,
    Missed,
    /// The tokens, and what they would cost.
    Used,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub kind: Kind,
    /// On one line.
    pub text: String,
    /// What a press on it opens.
    pub opens: Option<Opens>,
    /// The memory that it shows, to be corrected or forgotten; none once it is gone.
    pub memory: Option<String>,
    /// The change to undo to turn round what it says.
    pub undo: Option<String>,
    /// What it says holds no more: it was undone, or forgotten since.
    pub undone: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Opens {
    /// The thread of this id.
    Chat(String),
    /// A file of the server's machine, by its path.
    File(String),
    /// A page of a PDF or a moment of a recording, with its passage.
    Place(Place),
    /// What the Library names so.
    Made(String),
    /// The addresses that wait in the research of this id.
    Pages(String),
    /// Nothing: the pages that the research of this id quotes are looked at again.
    LookAgain(String),
}

impl Kind {
    /// The word before a step.
    pub fn word(self) -> &'static str {
        match self {
            Self::Remembered => "Remembered",
            Self::Read | Self::Document => "Read",
            Self::Found => "Found",
            Self::WorkedOut => "Worked out",
            Self::Made => "Made",
            Self::Wrote => "Wrote",
            Self::Kept => "Kept",
            Self::Corrected => "Corrected",
            Self::Forgot => "Forgot",
            Self::Missed => "Missed",
            Self::Used => "Used",
        }
    }

    /// What the line says of `count` of them.
    fn counted(self, count: usize) -> String {
        let things = |did: &str, one: &str, many: &str| match count {
            1 => format!("{did} {one}"),
            _ => format!("{did} {count} {many}"),
        };
        match self {
            Self::Remembered => "used your memory".into(),
            Self::Read => things("read", "an older chat", "older chats"),
            Self::Document => things("read", "a document", "documents"),
            Self::Found => things("found", "a passage", "passages"),
            Self::WorkedOut => things("made", "a calculation", "calculations"),
            Self::Made => things("made", "a file", "files"),
            Self::Wrote => things("wrote", "a report", "reports"),
            Self::Kept => things("kept", "one thing", "things"),
            Self::Corrected => things("corrected", "a memory", "memories"),
            Self::Forgot => things("forgot", "one thing", "things"),
            Self::Missed => things("missed", "one thing", "things"),
            Self::Used => things("used", "one thing", "things"),
        }
    }
}

impl Step {
    /// What a press on [`Step::undo`] does. What undoing brings back depends on the step: undone,
    /// a memory forgotten is there again.
    pub fn undo_label(&self) -> &'static str {
        match (self.kind, self.undone) {
            (Kind::Forgot, true) => "Forget again",
            (Kind::Forgot, false) | (_, true) => "Bring back",
            (_, false) => "Undo",
        }
    }

    fn new(kind: Kind, text: String) -> Self {
        Self {
            kind,
            text,
            opens: None,
            memory: None,
            undo: None,
            undone: false,
        }
    }
}

impl Trace {
    pub fn is_empty(&self) -> bool {
        self.sources.is_empty() && self.steps.is_empty()
    }

    /// The line under the answer: "4 sources \u{b7} Used your memory, kept one thing".
    pub fn line(&self) -> Option<String> {
        let said = [
            self.sources_label(),
            self.summary.clone(),
            self.used.clone(),
        ];
        let said: Vec<String> = said.into_iter().flatten().collect();
        (!said.is_empty()).then(|| said.join(" \u{b7} "))
    }

    /// Adds what the answer used, after all that it did.
    fn tell_usage(&mut self, usage: &Usage) {
        self.used = Some(usage.label());
        self.steps.push(Step::new(Kind::Used, usage.told()));
    }

    /// "4 sources". Pages that the answer neither read nor links to were only found.
    pub fn sources_label(&self) -> Option<String> {
        let count = self.sources.len();
        let behind = self.sources.iter().any(|page| page.cited || page.read);
        let noun = match (behind, count) {
            (_, 0) => return None,
            (true, 1) => "source",
            (true, _) => "sources",
            (false, 1) => "page found",
            (false, _) => "pages found",
        };
        Some(format!("{count} {noun}"))
    }
}

/// What `steps` come to: "Used your memory, kept one thing". A calculation or a miss is named only
/// where there is nothing else: the answer speaks of it, and the steps say it.
fn summary(steps: &[Step]) -> Option<String> {
    if steps.is_empty() {
        return None;
    }
    // A memory forgotten since was used all the same.
    let holds = |step: &&Step| !step.undone || step.kind == Kind::Remembered;
    let kinds: Vec<Kind> = steps.iter().filter(holds).map(|step| step.kind).collect();
    let aside = |kind: Kind| matches!(kind, Kind::WorkedOut | Kind::Missed);
    let more = kinds.iter().any(|kind| !aside(*kind));
    let said: Vec<String> = kinds
        .chunk_by(|left, right| left == right)
        .filter(|of_a_kind| !(more && aside(of_a_kind[0])))
        .map(|of_a_kind| of_a_kind[0].counted(of_a_kind.len()))
        .collect();
    Some(match said.is_empty() {
        true => "What it changed in the memory was undone".into(),
        false => capitalized(&said.join(", ")),
    })
}

/// The items of each of a thread's runs, gathered in one pass.
#[derive(Default)]
pub struct Runs {
    items: HashMap<String, Vec<Arc<TurnItem>>>,
    /// The name that the owner knows each attached file by.
    attached: HashMap<String, String>,
    /// Each run with its thread, which is another for what a fork took over, and when it began, in
    /// the thread's order.
    began: Vec<(String, String, String)>,
}

impl Runs {
    pub fn of(detail: &Detail) -> Self {
        let mut runs = Self::default();
        // This is done again at each change of a thread that may be long: by runs, not by items.
        for rows in detail
            .visible
            .chunk_by(|a, b| a.item.run_id == b.item.run_id)
        {
            for row in rows.iter().filter(|row| row.item.kind == "user_message") {
                let files = row.item.get("attachments").as_array().into_iter().flatten();
                runs.attached.extend(
                    files.filter_map(|file| Some((filled(&file["id"])?, filled(&file["name"])?))),
                );
            }
            let first = &rows[0].item;
            let Some(run) = &first.run_id else {
                continue;
            };
            let items = runs.items.entry(run.clone()).or_insert_with(|| {
                let at = first.started_at.as_ref().unwrap_or(&first.updated_at);
                let began = (run.clone(), first.thread_id.clone(), at.clone());
                runs.began.push(began);
                Vec::new()
            });
            items.extend(rows.iter().map(|row| row.item.clone()));
        }
        runs
    }

    /// What the answer of `run` did. `memory` is none where the chat has no part in it, `title` that
    /// of a thread still there.
    pub fn trace(
        &self,
        run: &str,
        memory: Option<&State>,
        researches: &[Research],
        title: impl Fn(&str) -> Option<String>,
    ) -> Trace {
        let Some(items) = self.items.get(run) else {
            return Trace::default();
        };
        let mut found = sources::Found::default();
        let mut calls = Calls::default();
        let mut answer = String::new();
        let mut named = Vec::new();
        for item in items {
            match item.kind.as_str() {
                "assistant_message" => {
                    answer.push_str(item.text());
                    answer.push('\n');
                    named.extend(used_memories::named(item.str("text").unwrap_or_default()));
                }
                "web_search" | "dynamic_tool" if is_over(item) => {
                    found.take(item);
                    calls.take(item);
                }
                _ => {}
            }
        }
        let mut steps = calls.steps(&answer, title, |file| self.attached.get(file).cloned());
        if let Some(memory) = memory {
            self.memories(run, items, memory, &named, &mut steps);
        }
        steps.extend(researches.iter().flat_map(|research| report(research, run)));
        steps.sort_by_key(|step| step.kind);
        Trace {
            sources: found.behind(&answer),
            summary: summary(&steps),
            used: None,
            steps: shortened(steps),
        }
    }

    /// What was kept from `run`, and the memories that its answer names.
    fn memories(
        &self,
        run: &str,
        items: &[Arc<TurnItem>],
        memory: &State,
        named: &[&str],
        steps: &mut Vec<Step>,
    ) {
        let said: HashSet<&str> = items
            .iter()
            .filter(|item| item.kind == "user_message")
            .filter_map(|item| item.str("messageId"))
            .collect();
        let is_from = |origin: &Origin, at: Option<DateTime<Utc>>| match origin {
            Origin::Chat {
                message: Some(message),
                ..
            } => said.contains(message.as_str()),
            Origin::Chat {
                thread,
                message: None,
            } => self.at(thread, at) == Some(run),
            _ => false,
        };
        let mut told = HashSet::new();
        // The oldest first, as they were made.
        for change in memory.changes.iter().rev() {
            if is_from(&change.origin, change.at) {
                let ids = change.items.iter().filter_map(id_of);
                told.extend(ids);
                steps.extend(change.items.iter().filter_map(|item| {
                    let mut step = kept(memory, change, item)?;
                    step.memory = id_of(item)
                        .filter(|_| !step.undone)
                        .and_then(|id| memory.entry(id))
                        .map(|entry| entry.id.clone());
                    Some(step)
                }));
            }
        }
        // A change is told for 30 days; what it left, for as long as it is remembered.
        for entry in &memory.entries {
            if is_from(&entry.origin, entry.updated_at) && told.insert(&entry.id) {
                steps.push(Step {
                    memory: Some(entry.id.clone()),
                    ..Step::new(Kind::Kept, one_line(&entry.text))
                });
            }
        }
        for id in named {
            // One kept from this very answer is not one that it knew.
            if !told.insert(*id) {
                continue;
            }
            let entry = memory.entry(id);
            let gone = || {
                let items = memory.changes.iter().flat_map(|change| &change.items);
                let mut texts =
                    items.filter_map(|(before, after)| after.as_ref().or(before.as_ref()));
                texts.find(|entry| entry.id == *id)
            };
            if let Some(known) = entry.or_else(gone) {
                steps.push(Step {
                    memory: entry.map(|entry| entry.id.clone()),
                    undone: entry.is_none(),
                    ..Step::new(Kind::Remembered, one_line(&known.text))
                });
            }
        }
    }

    /// The run of `thread` that was the last to begin at a moment.
    fn at(&self, thread: &str, at: Option<DateTime<Utc>>) -> Option<&str> {
        let mut before = self.began.iter().rev().filter(|(_, of, _)| of == thread);
        let run = before.find(|(_, _, began)| {
            let began = parse_time(began);
            began <= at && began.is_some()
        })?;
        Some(&run.0)
    }
}

type Item = (Option<Entry>, Option<Entry>);

fn id_of(item: &Item) -> Option<&str> {
    let entry = item.1.as_ref().or(item.0.as_ref())?;
    Some(&entry.id)
}

/// What a change made of a memory.
fn kept(memory: &State, change: &Change, item: &Item) -> Option<Step> {
    let (stands, undo) = memory.stands(change);
    let (kind, entry) = match item {
        (None, Some(after)) => (Kind::Kept, after),
        (Some(_), Some(after)) => (Kind::Corrected, after),
        (Some(before), None) => (Kind::Forgot, before),
        (None, None) => return None,
    };
    let now = memory.entry(&entry.id);
    // Forgotten since by another change, it can be brought back where the memories are.
    let holds = stands && (kind == Kind::Forgot || now.is_some());
    // What was corrected since is said as it is remembered now.
    let shown = now.filter(|_| holds).unwrap_or(entry);
    // The server undoes nothing that another change came after.
    let is_last = kind == Kind::Forgot || now.is_some_and(|now| now.text == entry.text);
    let turns = !stands || holds && is_last;
    Some(Step {
        undone: !holds,
        undo: turns.then(|| undo.id.clone()),
        ..Step::new(kind, one_line(&shown.text))
    })
}

/// How many searches these runs of a thread made, and pages they read.
pub fn looked(detail: &Detail, runs: &[String]) -> Looked {
    let mut looked = Looked::default();
    let items = detail.visible.iter().map(|row| &row.item);
    let of_them = items.filter(|item| {
        let run = item.run_id.as_deref();
        run.is_some_and(|run| runs.iter().any(|of| of == run)) && is_over(item)
    });
    for item in of_them {
        match (item.kind.as_str(), item.str("toolName").and_then(t3_tool)) {
            ("web_search", _) if sources::opens(item) => looked.pages += 1,
            ("web_search", _) => looked.searches += 1,
            (_, Some(tool)) if tool.name == "web_search" => looked.searches += 1,
            (_, Some(tool)) if tool.name == "web_read" => looked.pages += 1,
            _ => {}
        }
    }
    looked
}

/// The report of `research`, under the answer of its last run, and what is left to do for its quotes.
fn report(research: &Research, run: &str) -> Vec<Step> {
    let is_last = research.runs.last().is_some_and(|last| last == run);
    let Some(report) = research.report.as_ref().filter(|_| is_last) else {
        return Vec::new();
    };
    let step = |kind, text: String, opens: Option<Opens>| Step {
        opens,
        ..Step::new(kind, text)
    };
    let mut said = vec![research.title.clone()];
    said.extend(research.found().filter(|_| !report.checking));
    let made = report.made.clone().map(Opens::Made);
    let mut steps = vec![step(Kind::Wrote, said.join(" \u{b7} "), made.clone())];
    if report.checking {
        return steps;
    }
    let quotes = |count: usize| {
        if count == 1 {
            "1 quote".into()
        } else {
            format!("{count} quotes")
        }
    };
    if report.unwritten {
        let text = "Its page could not be written on the server's disk. Try again".to_owned();
        let again = Opens::LookAgain(research.id.clone());
        steps.push(step(Kind::Missed, text, Some(again)));
    }
    let (missing, unreadable, waiting) = (
        research.missing(),
        research.unreadable(),
        research.waiting(),
    );
    if missing > 0 {
        let text = format!("{}: the words are not on the page", quotes(missing));
        steps.push(step(Kind::Missed, text, made));
    }
    if unreadable > 0 {
        let text = format!(
            "{}: the page could not be read. Look again",
            quotes(unreadable)
        );
        let again = Opens::LookAgain(research.id.clone());
        steps.push(step(Kind::Missed, text, Some(again)));
    }
    if waiting > 0 {
        let text = format!("{}: the page waits for you to open it", quotes(waiting));
        let pages = Opens::Pages(research.id.clone());
        steps.push(step(Kind::Missed, text, Some(pages)));
    }
    steps
}

/// The pages of a document that an answer's agent asked for, whatever the number of its calls.
struct Document {
    path: String,
    pages: BTreeMap<u64, Page>,
}

/// How the text of a page was read; the best of several readings is the last of these.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Page {
    Missed,
    Text,
    Picture,
}

/// What a search in the documents gave.
struct Passage {
    /// The document, as the server names it.
    document: String,
    /// Of a PDF or a recording.
    place: Option<Place>,
    extract: String,
}

impl Passage {
    fn read(found: &Value) -> Option<Self> {
        Some(Self {
            document: filled(&found["document"])?,
            place: found["link"].as_str().and_then(document_links::place_link),
            extract: filled(&found["extract"])?,
        })
    }

    /// "Lease.pdf, page 3: “The notice is…”", or "Talk.mp3, 12:34: “The notice is…”"
    fn told(&self, attached: impl Fn(&str) -> Option<String>) -> String {
        let name = document_name(&self.document, attached);
        let page = match &self.place {
            Some(Place::Page(link)) => format!(", page {}", link.page),
            Some(Place::Moment(link)) => format!(", {}", document_links::moments::clock(link.from)),
            None => String::new(),
        };
        let extract = one_line(&self.extract);
        format!("{name}{page}: \u{201c}{extract}\u{201d}")
    }
}

/// The passages whose places `answer` links to, or all of them when it links to none.
fn behind(passages: Vec<Passage>, answer: &str) -> Vec<Passage> {
    if passages.is_empty() {
        return passages;
    }
    let cited = document_links::cited(answer);
    let is_cited = |passage: &Passage| {
        let place = passage.place.as_ref();
        place.is_some_and(|place| {
            let same =
                |link: &&Place| Document::place(link.path()) == Document::place(place.path());
            cited.iter().filter(same).any(|link| match (link, place) {
                // The agent may leave the lines out.
                (Place::Page(link), Place::Page(page)) => {
                    link.page == page.page && (link.lines.is_none() || link.lines == page.lines)
                }
                // Or name one sentence of the passage.
                (Place::Moment(link), Place::Moment(moment)) => moment.holds(link),
                _ => false,
            })
        })
    };
    if passages.iter().any(is_cited) {
        passages.into_iter().filter(is_cited).collect()
    } else {
        passages
    }
}

/// What a document is called: by the message that brought it, or by its place in the project.
pub(crate) fn document_name(path: &str, attached: impl Fn(&str) -> Option<String>) -> String {
    let file = path.rsplit('/').next().unwrap_or_default();
    let id = file.split('.').next().unwrap_or_default();
    let given = path.starts_with("files/") || path.contains("/files/");
    attached(id)
        .or_else(|| given.then(|| file.to_owned()))
        .map_or_else(|| "a document".into(), |name| one_line(&name))
}

const DOCUMENT_MISSED: &str = "A document could not be read";

/// More than a call ever gives: a stranger range is not one of ours.
const MOST_PAGES_OF_A_CALL: u64 = 1_000;

impl Document {
    fn count(&self, how: Page) -> usize {
        self.pages.values().filter(|page| **page == how).count()
    }

    /// Where it is in its project, or its name among the attached files, however the agent wrote its path.
    fn place(path: &str) -> &str {
        let path = path.strip_prefix("./").unwrap_or(path);
        path.strip_prefix("files/")
            .or_else(|| path.rsplit_once("/files/").map(|(_, place)| place))
            .unwrap_or_else(|| path.rsplit('/').next().unwrap_or_default())
    }

    /// Its pages that were read, as "4, 9–10"; none when all of them were missed.
    fn told(&self, attached: impl Fn(&str) -> Option<String>) -> Option<String> {
        let read: Vec<u64> = self
            .pages
            .iter()
            .filter(|(_, how)| **how != Page::Missed)
            .map(|(page, _)| *page)
            .collect();
        let ranges: Vec<String> = read
            .chunk_by(|page, next| page + 1 == *next)
            .map(|range| match range {
                [page] => page.to_string(),
                _ => format!("{}\u{2013}{}", range[0], range[range.len() - 1]),
            })
            .collect();
        let more = ranges.len().saturating_sub(OF_A_KIND);
        let mut ranges = ranges[..ranges.len() - more].join(", ");
        if more > 0 {
            ranges.push_str(" and others");
        }
        // A recording is read by its minutes.
        let page = if is_recording(&self.path) {
            "minute"
        } else {
            "page"
        };
        let pages = match read.len() {
            0 => return None,
            1 => page.to_owned(),
            _ => format!("{page}s"),
        };
        let pictures = match self.count(Page::Picture) {
            0 => String::new(),
            1 if read.len() == 1 => ", from its picture".into(),
            1 => ", 1 of them from its picture".into(),
            count if count == read.len() => ", from their pictures".into(),
            count => format!(", {count} of them from their pictures"),
        };
        let missed = match self.count(Page::Missed) {
            0 => String::new(),
            1 => format!("; 1 {page} could not be read"),
            count => format!("; {count} {page}s could not be read"),
        };
        let name = document_name(&self.path, attached);
        Some(format!("{name}, {pages} {ranges}{pictures}{missed}"))
    }
}

/// What an answer's tools did.
#[derive(Default)]
struct Calls {
    /// Each chat read, and the title that it had.
    chats: Vec<(String, Option<String>)>,
    /// What was looked for in the older chats.
    looked: Vec<String>,
    documents: Vec<Document>,
    passages: Vec<Passage>,
    worked_out: Vec<String>,
    files: Vec<String>,
    /// What failed, and what a later success makes up for.
    missed: Vec<(String, String)>,
}

impl Calls {
    fn take(&mut self, item: &TurnItem) {
        let tool = item.str("toolName").and_then(t3_tool);
        let (about, miss) = subject(item, tool);
        // The same thing tried again: only the last attempt counts.
        self.missed.retain(|(of, _)| *of != about);
        let output = read_result(item.get("output")).0.unwrap_or_default();
        let trace = output.get("chatTool").unwrap_or(&Value::Null);
        let ran = tool.is_none_or(|tool| tool.name != "code_run") || trace["ran"] != false;
        if failed(item) || !ran {
            self.missed.push((about, miss));
            return;
        }
        let input = read_input(item.get("input")).unwrap_or_default();
        match tool.map(|tool| tool.name) {
            Some("t3_thread_read") => self.read(item, &input, &output),
            Some("t3_thread_search") => {
                self.looked.extend(input.get("query").and_then(filled));
            }
            Some("document_read") => self.read_document(&input, &trace["read"]),
            Some("document_search") => {
                let found = trace["found"].as_array().into_iter().flatten();
                for passage in found.filter_map(Passage::read) {
                    // Two searches often find the same.
                    let same = |known: &Passage| {
                        known.document == passage.document
                            && known.place == passage.place
                            && known.extract == passage.extract
                    };
                    if !self.passages.iter().any(same) {
                        self.passages.push(passage);
                    }
                }
            }
            Some("code_run") => {
                let printed = filled(&trace["printed"]).map(|line| one_line(&line));
                let files = trace["files"].as_array().into_iter().flatten();
                let files: Vec<String> = files.filter_map(filled).collect();
                if printed.is_some() || files.is_empty() {
                    let result = printed.unwrap_or_else(|| "A calculation in Python".into());
                    self.worked_out.push(result);
                }
                for file in files {
                    if !self.files.contains(&file) {
                        self.files.push(file);
                    }
                }
            }
            _ => {}
        }
    }

    fn read(&mut self, item: &TurnItem, input: &Map<String, Value>, output: &Map<String, Value>) {
        let Some(thread) = input.get("threadId").and_then(filled) else {
            return;
        };
        // An agent reads its own chat again once its beginning was summed up.
        if thread == item.thread_id || self.chats.iter().any(|(chat, _)| *chat == thread) {
            return;
        }
        let title = output.get("thread").and_then(|read| filled(&read["title"]));
        self.chats.push((thread, title));
    }

    fn read_document(&mut self, input: &Map<String, Value>, read: &Value) {
        let (Some(path), Some(first), Some(last)) = (
            input.get("path").and_then(filled),
            read["first"].as_u64(),
            read["last"].as_u64(),
        ) else {
            return;
        };
        if last < first || last - first >= MOST_PAGES_OF_A_CALL {
            return;
        }
        let among = |field: &str| -> BTreeSet<u64> {
            let pages = read[field].as_array().into_iter().flatten();
            pages.filter_map(Value::as_u64).collect()
        };
        let (pictures, missed) = (among("fromPictures"), among("missed"));
        let at = self
            .documents
            .iter()
            .position(|known| Document::place(&known.path) == Document::place(&path));
        let at = at.unwrap_or_else(|| {
            let pages = BTreeMap::new();
            self.documents.push(Document { path, pages });
            self.documents.len() - 1
        });
        for page in first..=last {
            let how = match page {
                _ if missed.contains(&page) => Page::Missed,
                _ if pictures.contains(&page) => Page::Picture,
                _ => Page::Text,
            };
            let known = self.documents[at].pages.entry(page).or_insert(how);
            *known = how.max(*known);
        }
    }

    fn steps(
        self,
        answer: &str,
        title: impl Fn(&str) -> Option<String>,
        attached: impl Fn(&str) -> Option<String>,
    ) -> Vec<Step> {
        let mut steps = Vec::new();
        if self.chats.is_empty()
            && let Some(query) = self.looked.last()
        {
            let text = format!("your older chats, for \u{201c}{}\u{201d}", one_line(query));
            steps.push(Step::new(Kind::Read, text));
        }
        steps.extend(self.chats.into_iter().map(|(thread, read)| {
            let name = title(&thread).or(read);
            let name = name.map_or_else(|| "a chat that is gone".into(), |name| one_line(&name));
            Step {
                opens: Some(Opens::Chat(thread)),
                ..Step::new(Kind::Read, name)
            }
        }));
        for document in &self.documents {
            steps.push(match document.told(&attached) {
                Some(told) => Step::new(Kind::Document, told),
                None => Step::new(Kind::Missed, DOCUMENT_MISSED.into()),
            });
        }
        for passage in behind(self.passages, answer) {
            let text = passage.told(&attached);
            steps.push(Step {
                opens: passage.place.map(Opens::Place),
                ..Step::new(Kind::Found, text)
            });
        }
        let worked_out = self.worked_out.into_iter();
        steps.extend(worked_out.map(|line| Step::new(Kind::WorkedOut, line)));
        steps.extend(self.files.into_iter().map(|path| {
            let name = path.rsplit('/').next().unwrap_or_default();
            let name = one_line(name);
            Step {
                opens: Some(Opens::File(path)),
                ..Step::new(Kind::Made, name)
            }
        }));
        let missed = self.missed.into_iter();
        steps.extend(missed.map(|(_, miss)| Step::new(Kind::Missed, miss)));
        steps
    }
}

/// What a call is about, the same for two attempts at one thing, and how its failure is said.
fn subject(item: &TurnItem, tool: Option<&T3Tool>) -> (String, String) {
    let input = read_input(item.get("input")).unwrap_or_default();
    let asked = |key: &str| input.get(key).and_then(filled);
    let page = |address: &str| {
        let host = sources::address(address).map(|url| sources::host(&url).to_owned());
        let miss = match &host {
            Some(host) => format!("A page of {} could not be read", one_line(host)),
            None => "A page could not be read".into(),
        };
        (format!("page {address}"), miss)
    };
    if item.kind == "web_search" {
        return match item.get("patterns")[0].as_str() {
            Some(address) if sources::address(address).is_some() => page(address),
            _ => ("search".into(), "A search of the web failed".into()),
        };
    }
    match tool.map(|tool| tool.name) {
        Some("web_search") => ("search".into(), "A search of the web failed".into()),
        Some("web_read") => page(&asked("url").unwrap_or_default()),
        Some("document_read") => (
            format!(
                "document {}",
                Document::place(&asked("path").unwrap_or_default())
            ),
            DOCUMENT_MISSED.into(),
        ),
        Some("document_search") => (
            "documents".into(),
            "The documents could not be searched".into(),
        ),
        Some("code_run") => ("calculation".into(), "A calculation failed".into()),
        Some("t3_thread_read") => (
            format!("chat {}", asked("threadId").unwrap_or_default()),
            "An older chat could not be read".into(),
        ),
        Some("t3_thread_search") => (
            "chats".into(),
            "Your older chats could not be searched".into(),
        ),
        Some(name @ ("memory_save" | "memory_update" | "memory_delete")) => {
            (name.into(), "The memory could not be changed".into())
        }
        Some("memory_search") => (
            "memory_search".into(),
            "The memory could not be searched".into(),
        ),
        Some("research_plan" | "research_step" | "research_report") => (
            "research".into(),
            "The research's report could not be handed in".into(),
        ),
        Some("html_render" | "html_preview") => {
            ("drawing".into(), "A page could not be drawn".into())
        }
        _ => {
            let name = item.title.as_deref().or(item.str("toolName"));
            let name = one_line(name.unwrap_or("a tool"));
            (format!("tool {name}"), format!("{name} failed"))
        }
    }
}

/// Whether a call ended. One that the owner declined, or stopped, is no failure either.
fn is_over(item: &TurnItem) -> bool {
    matches!(item.status.as_str(), "completed" | "failed")
}

fn failed(item: &TurnItem) -> bool {
    item.status == "failed" || t3_result_failed(item.get("output"))
}

/// At most [`OF_A_KIND`] steps of each kind, and a line for the others.
fn shortened(steps: Vec<Step>) -> Vec<Step> {
    let mut kept: Vec<Step> = Vec::new();
    for of_a_kind in steps.chunk_by(|left, right| left.kind == right.kind) {
        // A line for one step would take the place of that step.
        let shown = match of_a_kind.len() {
            count if count > OF_A_KIND + 1 => OF_A_KIND,
            count => count,
        };
        kept.extend_from_slice(&of_a_kind[..shown]);
        let others = of_a_kind.len() - shown;
        if others > 0 {
            kept.push(Step::new(of_a_kind[0].kind, format!("{others} more")));
        }
    }
    kept
}

/// An answer that links to what a search gave, for [`crate::fuzzing`].
#[cfg(any(test, feature = "fuzzing"))]
pub(crate) fn fuzz(answer: &str, page: &str) {
    let search = TurnItem {
        kind: "web_search".into(),
        data: Map::from_iter([(
            "results".into(),
            serde_json::json!([{"url": page, "title": answer, "snippet": answer}]),
        )]),
        ..TurnItem::default()
    };
    let mut found = sources::Found::default();
    found.take(&search);
    for source in found.behind(answer) {
        assert!(sources::address(&source.url).is_some(), "{source:?}");
    }
}

#[cfg(test)]
mod tests;
