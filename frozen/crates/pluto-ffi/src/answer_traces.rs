//! What a chat's answer did (`pluto_core::answer_traces`): the line under it, the sheet that it
//! opens, and the files that it made, brought to the phone.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use pluto_core::answer_traces::{Known, Opens, Trace, Traces};
use pluto_core::library_made::Given;
use pluto_core::model::Detail;
use pluto_core::protocol::Action;
use serde_json::{Value, json};

use crate::library_made::{bring, hand_over};
use crate::session::{Session, sentence};
use crate::{Core, Hub};

/// What the keys of its requests start with.
pub const PREFIX: &str = "answer-file:";

#[derive(Default)]
pub struct AnswerTraces {
    /// Of the open thread. Reading the screen fills it.
    traces: RefCell<Traces>,
    /// The files asked for: the name of each, and the folder that it goes to.
    files: HashMap<String, (String, PathBuf)>,
    sent: u64,
}

/// The line under an answer.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct AnswerLine {
    /// The run that `answer_trace` tells of.
    pub run: String,
    /// "4 sources · Used your memory, kept one thing".
    pub text: String,
}

/// What the line opens.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct AnswerTrace {
    pub steps: Vec<AnswerStep>,
    pub sources: Vec<AnswerSource>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct AnswerStep {
    /// "Remembered", "Kept", "Made".
    pub word: String,
    pub text: String,
    pub opens: Option<AnswerOpens>,
    /// The memory that it shows, to be corrected or forgotten.
    pub memory: Option<String>,
    /// The change to undo to turn round what it says.
    pub undo: Option<String>,
    /// What the press that does so says.
    pub undo_label: String,
    /// It holds no more.
    pub undone: bool,
}

/// What a press on a step opens.
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum AnswerOpens {
    Chat {
        id: String,
    },
    /// A file of the server.
    File {
        path: String,
    },
    /// A page of a document or a moment of a recording, by its link, for `open_document_place`.
    Place {
        link: String,
    },
    /// What the Library names so.
    Made {
        id: String,
    },
    /// The addresses that wait in this research.
    Pages {
        research: String,
    },
    /// Nothing: the pages that this research quotes are looked at again.
    LookAgain {
        research: String,
    },
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct AnswerSource {
    pub url: String,
    pub title: String,
    /// "guide.example · 3 May 2026".
    pub about: String,
    pub extract: Option<String>,
}

/// What the traces of the chat `thread` come from besides what it holds.
fn known(session: &Session, thread: &str) -> Known {
    Known {
        memory: session.remembered.state().cloned(),
        researches: session.research.of(thread).cloned(),
        usages: session.setup.used(thread),
    }
}

fn trace(session: &Session, detail: &Detail, run: &str) -> Arc<Trace> {
    let mut traces = session.answer_traces.traces.borrow_mut();
    let known = known(session, detail.id());
    if !traces.follows(detail.id(), &known) {
        traces.follow(detail, &known);
    }
    traces.of(run, |id| Some(session.thread(id)?.title.clone()))
}

/// What says the line under the answer of each run of `detail`, in a chat; none elsewhere.
pub fn lines<'a>(
    session: &'a Session,
    detail: &'a Detail,
) -> impl Fn(&str) -> Option<AnswerLine> + 'a {
    let thread = session.thread(detail.id());
    let is_chat = thread.is_some_and(|thread| session.space(&thread).is_chat());
    if is_chat {
        let mut traces = session.answer_traces.traces.borrow_mut();
        traces.follow(detail, &known(session, detail.id()));
    }
    move |run| {
        let text = is_chat.then(|| trace(session, detail, run).line())??;
        Some(AnswerLine {
            run: run.to_owned(),
            text,
        })
    }
}

fn view(trace: &Trace) -> AnswerTrace {
    let steps = trace.steps.iter().map(|step| AnswerStep {
        word: step.kind.word().into(),
        text: step.text.clone(),
        opens: step.opens.clone().map(|opens| match opens {
            Opens::Chat(id) => AnswerOpens::Chat { id },
            Opens::File(path) => AnswerOpens::File { path },
            Opens::Place(place) => AnswerOpens::Place {
                link: place.address(),
            },
            Opens::Made(id) => AnswerOpens::Made { id },
            Opens::Pages(research) => AnswerOpens::Pages { research },
            Opens::LookAgain(research) => AnswerOpens::LookAgain { research },
        }),
        memory: step.memory.clone(),
        undo: step.undo.clone(),
        undo_label: step.undo_label().into(),
        undone: step.undone,
    });
    let sources = trace.sources.iter().map(|source| AnswerSource {
        url: source.url.clone(),
        title: source.title.clone(),
        about: source.about(),
        extract: source.extract.clone(),
    });
    AnswerTrace {
        steps: steps.collect(),
        sources: sources.collect(),
    }
}

/// Hears where the file asked by `key` is, and brings it to the phone.
pub fn answered(session: &mut Session, hub: &Arc<Hub>, key: &str, result: &Result<Value, String>) {
    let Some((name, folder)) = session.answer_traces.files.remove(key) else {
        return;
    };
    let server = url::Url::parse(session.link.address().trim()).ok();
    let given = result.as_ref().map_err(|why| sentence(why));
    let given = given.and_then(|value| {
        let mut value = value.clone();
        value["fileName"] = name.into();
        let given = server.and_then(|server| Given::read(&value, &server));
        given.ok_or_else(|| "The server's answer cannot be read.".into())
    });
    let given = match given {
        Ok(given) => given,
        Err(why) => return session.show_toast(format!("Could not open the file: {why}")),
    };
    let hub = Arc::downgrade(hub);
    std::thread::spawn(move || {
        let brought = bring(&given, &folder);
        let Some(hub) = hub.upgrade() else {
            return;
        };
        hub.update(|app, _| match brought {
            Ok(path) => hand_over(&mut app.session, &path, given.name),
            Err(why) => {
                let toast = format!("Could not save {}: {why}", given.name);
                app.session.show_toast(toast);
            }
        });
    });
}

/// The connection is gone, and with it the answers to what was asked.
pub fn lost(session: &mut Session) {
    if !std::mem::take(&mut session.answer_traces.files).is_empty() {
        session.show_toast("Could not open the file: the connection dropped.");
    }
}

#[uniffi::export]
impl Core {
    /// What the answer of `run` did, in the open chat `thread`; none once it is closed.
    pub fn answer_trace(&self, thread: String, run: String) -> Option<AnswerTrace> {
        self.read(|app| {
            let detail = app.session.state.detail.as_deref()?;
            (detail.id() == thread).then(|| view(&trace(&app.session, detail, &run)))
        })
    }

    /// Brings a file that an answer of `thread` made to `folder`, for `take_made_file`.
    pub fn save_answer_file(&self, thread: String, path: String, folder: String) {
        self.update(|app, _| {
            let session = &mut app.session;
            session.answer_traces.sent += 1;
            let key = format!("{PREFIX}{}", session.answer_traces.sent);
            let resource = json!({"_tag": "media-file", "threadId": thread, "path": path,
                "disposition": "attachment"});
            let sent = session.send(Action::Request {
                key: key.clone(),
                method: "assets.createUrl",
                payload: json!({"resource": resource}),
            });
            if sent {
                let files = &mut session.answer_traces.files;
                files.insert(key, (path, folder.into()));
            } else {
                session.show_toast(session.not_sent());
            }
        });
    }
}

#[cfg(test)]
#[path = "answer_traces/tests.rs"]
mod tests;
