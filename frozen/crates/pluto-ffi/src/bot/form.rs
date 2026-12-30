//! The form that has the Bot follow something, or changes what it follows (`pluto_core::bot::draft`
//! says the limits first, and the server has the last word). What was typed stays until the server
//! took it. A page that another app shares opens it too, filled.

use std::sync::Arc;

use chrono::{Local, Utc};
use pluto_core::bot::Kind;
use pluto_core::bot::draft::{
    Draft, LONGEST_SOUGHT, LONGEST_TITLE, MOST, REPEATS, When, duration, full,
};
use pluto_core::forge::{one_line, too_long};
use pluto_core::model::Thread;
use url::Url;

use super::{ask, is_there, listens, on_this_phone, says, within};
use crate::session::{Session, last_activity};
use crate::sheets::Labeled;
use crate::{App, Core};

const PHONE_AWAY: &str = "Not connected: this can be sent once the connection is back.";

pub(super) struct Form {
    /// Tells it from the one before.
    serial: u64,
    draft: Draft,
    /// Why it was not taken: the server's own words, or what the form saw first.
    problem: Option<String>,
    /// The number of its request on its way.
    pub(super) sending: Option<u64>,
}

impl Form {
    fn new(session: &mut Session, draft: Draft) -> Self {
        session.bot.forms += 1;
        Self {
            serial: session.bot.forms,
            draft,
            problem: None,
            sending: None,
        }
    }

    /// The server did not take it: it is there to be sent again.
    pub(super) fn refused(&mut self, error: &str) {
        self.sending = None;
        self.problem = Some(error.to_owned());
    }
}

/// A page that another app shared.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Shared {
    address: String,
    title: String,
}

impl Shared {
    /// What is shared as text is an address alone, or among words that name the page; its subject
    /// is its title. `None` without a web address.
    pub(super) fn read(subject: Option<&str>, text: &str) -> Option<Self> {
        let is_page = |word: &&str| {
            let address = Url::parse(word).ok();
            address.is_some_and(|url| matches!(url.scheme(), "http" | "https") && url.has_host())
        };
        let words: Vec<&str> = text.split_whitespace().collect();
        let place = words.iter().position(|word| is_page(&bare(word)))?;
        let address = bare(words[place]);
        let subject = subject.map(one_line).filter(|subject| !subject.is_empty());
        let named = subject.unwrap_or_else(|| {
            let rest = one_line(&[&words[..place], &words[place + 1..]].concat().join(" "));
            let ends = |c: char| {
                c.is_whitespace() || "-\u{2013}\u{2014}:|\"\u{201c}\u{201d}()<>".contains(c)
            };
            rest.trim_matches(ends).to_owned()
        });
        Some(Self {
            address: address.to_owned(),
            title: shortened(&named),
        })
    }
}

#[cfg(test)]
impl Shared {
    pub(super) fn told(self) -> (String, String) {
        (self.address, self.title)
    }
}

/// An address in a sentence, without what the sentence puts around it.
fn bare(word: &str) -> &str {
    let word = word.trim_start_matches(['(', '<', '"', '\u{201c}', '[']);
    let word = word.trim_end_matches([
        '>', '"', '\u{201d}', ']', ',', '.', ';', ':', '!', '?', '\u{2026}',
    ]);
    // One that opens a bracket closes it.
    match word.strip_suffix(')') {
        Some(rest) if !word.contains('(') => rest.trim_end_matches(['.', ',']),
        _ => word,
    }
}

/// `title` at the most that the server takes.
fn shortened(title: &str) -> String {
    let mut title = title.to_owned();
    while too_long(&title, LONGEST_TITLE) {
        title.pop();
    }
    title.trim_end().to_owned()
}

/// What a field of the form changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, uniffi::Enum)]
pub enum BotInput {
    Kind,
    Thread,
    Address,
    When,
    Sought,
    Below,
    Previews,
    Repository,
    Branch,
    Reminder,
    Day,
    Hour,
    Repeat,
    Every,
    Title,
}

/// What is typed in a line, for the phone's keyboard.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Enum)]
pub enum BotKeys {
    Words,
    Address,
    Number,
}

/// A field of the form, from the top down. `hint` stands beside its label.
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum BotField {
    Line {
        input: BotInput,
        label: String,
        hint: String,
        example: String,
        value: String,
        keys: BotKeys,
    },
    /// One of a few, `chosen` by its value.
    Choice {
        input: BotInput,
        label: String,
        hint: String,
        options: Vec<Labeled>,
        chosen: String,
    },
    Switch {
        input: BotInput,
        label: String,
        about: String,
        on: bool,
    },
    /// Chosen on a sheet: a thread, how often.
    Pick {
        input: BotInput,
        label: String,
        hint: String,
        value: String,
    },
    /// `2026-12-31`, and `14:30`.
    Moment { day: String, hour: String },
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotFormView {
    /// Tells it from the one before: what the screen keeps of its fields goes with it.
    pub serial: u64,
    pub title: String,
    pub about: String,
    pub fields: Vec<BotField>,
    /// What is to know before it is sent, and why it was not taken.
    pub note: Option<String>,
    pub problem: Option<String>,
    /// "Follow", "Save", "Sending…".
    pub button: String,
    pub can_send: bool,
    pub busy: bool,
}

/// A thread that can be followed.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BotThreadChoice {
    pub id: String,
    pub title: String,
    /// Its project, or that it is followed already.
    pub about: String,
    pub enabled: bool,
    pub chosen: bool,
}

fn title_of(thread: &Thread) -> String {
    let title = one_line(&thread.title);
    match title.is_empty() {
        true => "Untitled thread".into(),
        false => title,
    }
}

fn line(input: BotInput, label: &str, hint: &str, example: &str, value: &str) -> BotField {
    BotField::Line {
        input,
        label: label.into(),
        hint: hint.into(),
        example: example.into(),
        value: value.into(),
        keys: match input {
            BotInput::Address | BotInput::Repository | BotInput::Branch => BotKeys::Address,
            BotInput::Below => BotKeys::Number,
            _ => BotKeys::Words,
        },
    }
}

fn choice<'a>(
    input: BotInput,
    label: &str,
    options: impl Iterator<Item = (&'a str, &'a str)>,
    chosen: &str,
) -> BotField {
    let options = options.map(|(value, label)| Labeled {
        value: value.into(),
        label: label.into(),
    });
    BotField::Choice {
        input,
        label: label.into(),
        hint: String::new(),
        options: options.collect(),
        chosen: chosen.into(),
    }
}

/// The word of a choice of `When::ALL`.
fn when_word(when: When) -> &'static str {
    let mut all = When::ALL.iter();
    let known = all.find(|(one, _)| *one == when);
    known.map_or("", |(_, words)| words)
}

fn fields(session: &Session, draft: &Draft) -> Vec<BotField> {
    let mut fields = Vec::new();
    if draft.editing().is_none() {
        let kinds = Kind::FOLLOWED
            .iter()
            .map(|kind| (kind.word(), kind.label()));
        fields.push(choice(
            BotInput::Kind,
            "What to follow",
            kinds,
            draft.kind.word(),
        ));
    }
    let address = |example: &str| line(BotInput::Address, "Address", "", example, &draft.address);
    match draft.kind {
        Kind::Thread => {
            let chosen = draft.thread.as_deref().map(|id| match session.thread(id) {
                Some(thread) => title_of(&thread),
                None => "A thread that is no longer in the list".into(),
            });
            fields.push(BotField::Pick {
                input: BotInput::Thread,
                label: "Thread".into(),
                hint: String::new(),
                value: chosen.unwrap_or_else(|| "Choose a thread".into()),
            });
        }
        Kind::Page => {
            fields.push(address("https://example.org/releases"));
            let whens = When::ALL.iter().map(|(_, words)| (*words, *words));
            fields.push(choice(
                BotInput::When,
                "Tell me when",
                whens,
                when_word(draft.when),
            ));
            if draft.when != When::Changes {
                let hint = format!("{LONGEST_SOUGHT} characters at most");
                let label = "The text to look for";
                fields.push(line(
                    BotInput::Sought,
                    label,
                    &hint,
                    "In stock",
                    &draft.sought,
                ));
            }
        }
        Kind::Price => {
            fields.push(address("https://shop.example/a-thing"));
            let hint = "optional: else any change";
            fields.push(line(
                BotInput::Below,
                "Tell me under",
                hint,
                "600",
                &draft.below,
            ));
        }
        Kind::Release => {
            fields.push(address("https://github.com/owner/name"));
            fields.push(BotField::Switch {
                input: BotInput::Previews,
                label: "Previews too".into(),
                about: "Betas and release candidates, not only the finished versions.".into(),
                on: draft.previews,
            });
        }
        Kind::Tests => {
            let name = "owner/name";
            fields.push(line(
                BotInput::Repository,
                "Repository",
                "",
                name,
                &draft.repository,
            ));
            let hint = "optional: the default one";
            fields.push(line(
                BotInput::Branch,
                "Branch",
                hint,
                "main",
                &draft.branch,
            ));
        }
        Kind::Reminder => {
            let example = "To call the garage";
            fields.push(line(
                BotInput::Reminder,
                "Remind me",
                "",
                example,
                &draft.text,
            ));
            fields.push(BotField::Moment {
                day: draft.day.clone(),
                hour: draft.hour.clone(),
            });
            let repeats = REPEATS.into_iter();
            fields.push(choice(BotInput::Repeat, "Again", repeats, &draft.repeat));
        }
        Kind::Summary | Kind::Asks | Kind::Idea | Kind::Unknown(_) => {}
    }
    if draft.looks() {
        fields.push(BotField::Pick {
            input: BotInput::Every,
            label: "Look every".into(),
            hint: draft.limits().into(),
            value: duration(draft.minutes()),
        });
    }
    let example = match draft.kind {
        Kind::Thread => "The thread's own title",
        _ => "It finds one",
    };
    let hint = format!("optional, {LONGEST_TITLE} characters at most");
    fields.push(line(BotInput::Title, "Name", &hint, example, &draft.title));
    fields
}

fn view(session: &Session) -> Option<BotFormView> {
    let form = session.bot.form.as_ref()?;
    let draft = &form.draft;
    let listens = listens(session);
    let busy = form.sending.is_some();
    let editing = draft.editing().is_some();
    let followed = session
        .bot
        .state
        .as_ref()
        .map_or(0, |state| state.followed());
    let note = match () {
        () if busy => None,
        () if !listens => Some(PHONE_AWAY.to_owned()),
        () if !editing && followed >= MOST => Some(full(&says(session))),
        () => None,
    };
    Some(BotFormView {
        serial: form.serial,
        title: match editing {
            true => format!("Edit what {} follows", within(session)),
            false => "Follow something".into(),
        },
        about: on_this_phone(draft.kind.about()),
        fields: fields(session, draft),
        note,
        problem: form.problem.clone(),
        button: match (busy, editing) {
            (true, _) => "Sending\u{2026}",
            (false, true) => "Save",
            (false, false) => "Follow",
        }
        .into(),
        can_send: listens && !busy,
        busy,
    })
}

fn set(draft: &mut Draft, input: BotInput, value: String) {
    match input {
        BotInput::Kind => {
            let mut kinds = Kind::FOLLOWED.into_iter();
            if let Some(kind) = kinds.find(|kind| kind.word() == value) {
                draft.kind = kind;
            }
        }
        BotInput::Thread => draft.thread = Some(value),
        BotInput::Address => draft.address = value,
        BotInput::When => {
            let mut whens = When::ALL.into_iter();
            if let Some((when, _)) = whens.find(|(_, words)| *words == value) {
                draft.when = when;
            }
        }
        BotInput::Sought => draft.sought = value,
        BotInput::Below => draft.below = value,
        BotInput::Previews => draft.previews = value == "true",
        BotInput::Repository => draft.repository = value,
        BotInput::Branch => draft.branch = value,
        BotInput::Reminder => draft.text = value,
        BotInput::Day => draft.day = value,
        BotInput::Hour => draft.hour = value,
        BotInput::Repeat => draft.repeat = value,
        BotInput::Every => {
            if let Ok(minutes) = value.parse() {
                draft.look_every(minutes);
            }
        }
        BotInput::Title => draft.title = value,
    }
}

/// The threads named by all the words of `query`, the latest first.
fn threads(app: &App, query: &str) -> Vec<BotThreadChoice> {
    let session = &app.session;
    let query = query.to_lowercase();
    let own = session.bot.form.as_ref();
    let own = own.and_then(|form| form.draft.thread.as_deref());
    let state = session.bot.state.as_ref();
    let mut threads: Vec<Arc<Thread>> = session.listed(true);
    threads.extend(session.listed(false));
    threads.sort_by(|a, b| last_activity(b).cmp(last_activity(a)));
    let offered = threads.iter().filter_map(|thread| {
        let project = session.state.project(&thread.project_id);
        let project = project.map_or("", |project| &project.title);
        let whole = format!("{} {project}", thread.title).to_lowercase();
        if !query.split_whitespace().all(|word| whole.contains(word)) {
            return None;
        }
        let chosen = own == Some(&*thread.id);
        let follow = state.and_then(|state| state.follow_of_thread(&thread.id));
        let followed = follow.is_some() && !chosen;
        Some(BotThreadChoice {
            id: thread.id.clone(),
            title: title_of(thread),
            about: if followed { "Followed" } else { project }.into(),
            enabled: !followed,
            chosen,
        })
    });
    offered.collect()
}

fn blank() -> Draft {
    Draft::new(Local::now().naive_local())
}

/// Says that a page was shared for nothing, once the server is known to have no Bot.
pub(super) fn refuse_shared(session: &mut Session) {
    if session.net.online() && !is_there(session) && session.bot.shared.take().is_some() {
        session.show_toast("This server has no Bot to watch a page.");
    }
}

#[uniffi::export]
impl Core {
    /// Opens the form for something new, or to change what `follow` names. False for what this
    /// version cannot change.
    pub fn bot_form_open(&self, follow: Option<String>) -> bool {
        self.update(|app, _| {
            let session = &mut app.session;
            let draft = match follow {
                None => Some(blank()),
                Some(id) => {
                    let state = session.bot.state.as_ref();
                    let follow = state.and_then(|state| state.follow(&id));
                    let now = Local::now().naive_local();
                    follow.and_then(|follow| Draft::of(follow, now, &Local))
                }
            };
            let opens = draft.is_some();
            if let Some(draft) = draft {
                session.bot.form = Some(Form::new(session, draft));
            }
            opens
        })
    }

    /// None once the server took it: its page closes.
    pub fn bot_form(&self) -> Option<BotFormView> {
        self.read(|app| view(&app.session))
    }

    pub fn bot_form_set(&self, input: BotInput, value: String) {
        self.update(|app, _| {
            let form = app.session.bot.form.as_mut();
            // What was typed now would go with the form once it is taken.
            if let Some(form) = form.filter(|form| form.sending.is_none()) {
                set(&mut form.draft, input, value);
                form.problem = None;
            }
        });
    }

    /// How often it may look: each time in minutes, and its words.
    pub fn bot_form_times(&self) -> Vec<Labeled> {
        self.read(|app| {
            let form = app.session.bot.form.as_ref();
            let times = form.map(|form| form.draft.times()).unwrap_or_default();
            let labeled = times.into_iter().map(|minutes| Labeled {
                value: minutes.to_string(),
                label: duration(minutes),
            });
            labeled.collect()
        })
    }

    /// The threads to choose from.
    pub fn bot_form_threads(&self, query: String) -> Vec<BotThreadChoice> {
        self.read(|app| threads(app, &query))
    }

    /// Sends it, its hours told on the wall of the time zone `zone`.
    pub fn bot_form_send(&self, zone: String) {
        self.update(|app, _| {
            let session = &mut app.session;
            if !listens(session) {
                return;
            }
            let form = session.bot.form.as_mut();
            let Some(form) = form.filter(|form| form.sending.is_none()) else {
                return;
            };
            match form.draft.call(Utc::now(), &Local, Some(&zone)) {
                // Nothing was changed.
                Ok(None) => session.bot.form = None,
                Ok(Some(call)) => {
                    form.problem = None;
                    // Its answer may come at once, when it cannot be sent.
                    form.sending = Some(session.bot.sent + 1);
                    ask(session, call);
                }
                Err(problem) => form.problem = Some(on_this_phone(&problem)),
            }
        });
    }

    /// Its page was left: what was typed goes with it.
    pub fn bot_form_close(&self) {
        self.hub.lock().session.bot.form = None;
    }

    /// Another app shared `text`, for the Bot to watch a page: the form opens on it once the Bot is
    /// heard (`bot_form_shared`).
    pub fn bot_share(&self, subject: Option<String>, text: String) {
        self.update(|app, _| {
            let shared = Shared::read(subject.as_deref(), &text);
            let session = &mut app.session;
            if shared.is_none() {
                let why = "What was shared holds no web address for the Bot to watch.";
                session.show_toast(why);
            }
            session.bot.shared = shared;
            refuse_shared(session);
        });
    }

    /// True, once, when the form was opened on the page that another app shared.
    pub fn bot_form_shared(&self) -> bool {
        let shared = {
            let session = &mut self.hub.lock().session;
            let form = session.bot.form.as_ref();
            let sending = form.is_some_and(|form| form.sending.is_some());
            match listens(session) && !sending {
                true => session.bot.shared.take(),
                false => None,
            }
        };
        // The screens are asked at each change: only a page that was shared makes one.
        let Some(shared) = shared else {
            return false;
        };
        self.update(|app, _| {
            let mut draft = blank();
            draft.kind = Kind::Page;
            draft.address = shared.address;
            draft.title = shared.title;
            app.session.bot.form = Some(Form::new(&mut app.session, draft));
        });
        true
    }
}
