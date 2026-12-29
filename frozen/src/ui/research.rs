//! The researches of the chats in sight (docs/rules/research.md): the notice above the composer that
//! says where the last one is, and the dialog where the owner corrects its plan or lets pages be
//! opened. What its answer keeps of it is a step under it (`answer_traces`).
//!
//! The server tells all the researches of a chat at each change (`followed`), only while the chat is
//! in sight. `pluto_core::research` reads them and holds what is said. Drawn plainly: its look is
//! the next client's.

use std::collections::BTreeMap;
use std::sync::Arc;

use eframe::egui::{self, Rect, Ui};
use pluto_core::answer_traces::looked;
use pluto_core::research::{self, CAPABILITY, Call, Looked, Place, Press, Research, SUBSCRIBE};
use serde_json::{Value, json};

use crate::app::App;
use crate::model::Thread;
use crate::ui::composer_notices::{Notice, NoticeAction, Priority, Variant};
use crate::ui::followed::Followed;
use crate::ui::memory_settings::{Pressed, TextDialog, text_dialog};
use crate::ui::toasts::{Kind, Toast};

const PREFIX: &str = "research:";
const LOST: &str = "The connection dropped before the server answered. Try again once it is back.";
const AWAY: &str = "The server does not answer for now. Try again once it does.";
/// The room of a plan, or of whole addresses.
const TALL: f32 = 280.0;

#[derive(Default)]
pub(crate) struct Researches {
    /// Those of each chat in sight, by its id.
    chats: BTreeMap<String, Chat>,
    form: Option<Form>,
    calls: BTreeMap<u64, Call>,
    /// How many requests were sent, for each to have a number of its own.
    sent: u64,
}

struct Chat {
    live: Followed,
    /// As the server last said them.
    known: Option<Arc<Vec<Research>>>,
    /// What the one under way looked at, as the chat's content was at that revision.
    looked: Option<(u64, Looked)>,
}

/// What the owner writes of a research, as it was when the dialog opened: the server refuses a plan
/// that changed since.
struct Form {
    research: Research,
    /// Its plan, or the pages to open.
    writes: Press,
    text: String,
    /// The field takes the keyboard.
    focus: bool,
    /// The request that carries it.
    waits: Option<u64>,
    refusal: Option<String>,
}

impl Form {
    /// What was typed stays, to be changed or tried again.
    fn refuse(&mut self, why: String) {
        self.waits = None;
        self.refusal = Some(why);
        self.focus = true;
    }
}

impl Chat {
    fn of(thread: &str) -> Self {
        let key = format!("{PREFIX}live:{thread}");
        Self {
            live: Followed::of(key, SUBSCRIBE, json!({"threadId": thread})),
            known: None,
            looked: None,
        }
    }

    /// The runs of the research that is under way.
    fn working(&self) -> Option<&[String]> {
        let last = self.known.as_ref()?.last()?;
        (last.started && last.report.is_none()).then_some(&last.runs)
    }
}

impl Researches {
    /// Another server: nothing of the last one's stays, nor the answers to come from it.
    pub(crate) fn forget_server(&mut self) {
        *self = Self {
            sent: self.sent,
            ..Self::default()
        };
    }

    pub(crate) fn of(&self, thread: &str) -> Option<Arc<Vec<Research>>> {
        self.chats.get(thread)?.known.clone()
    }

    fn find(&self, id: &str) -> Option<&Research> {
        let known = self.chats.values().filter_map(|chat| chat.known.as_deref());
        known.flatten().find(|one| one.id == id)
    }
}

impl App {
    /// Every frame: follows the researches of the chats in sight.
    pub(crate) fn watch_researches(&mut self, ctx: &egui::Context) {
        let in_sight: Vec<String> = match self.capability(CAPABILITY) {
            true => {
                let threads = self.threads_in_sight().into_iter().flatten();
                let chats = threads.filter(|thread| self.is_chat_thread(thread));
                chats.map(|thread| thread.id.clone()).collect()
            }
            false => Vec::new(),
        };
        let gone = |id: &String| !in_sight.contains(id);
        let gone: Vec<String> = self
            .researches
            .chats
            .keys()
            .filter(|id| gone(id))
            .cloned()
            .collect();
        for id in gone {
            if let Some(mut chat) = self.researches.chats.remove(&id)
                && chat.live.is_followed()
            {
                self.send(chat.live.forget());
            }
        }
        let connected = self.connected();
        for id in in_sight {
            let detail = self.open_detail(&id);
            let revision = self.detail_revision(&id);
            let chats = &mut self.researches.chats;
            let chat = chats.entry(id).or_insert_with_key(|id| Chat::of(id));
            match (chat.working(), detail) {
                (Some(runs), Some(detail)) => {
                    if chat.looked.is_none_or(|(at, _)| at != revision) {
                        chat.looked = Some((revision, looked(&detail, runs)));
                    }
                }
                _ => chat.looked = None,
            }
            if connected && let Some(ask) = chat.live.watch(ctx) {
                self.send(ask);
            }
        }
    }

    /// The answers to all that this module asks.
    pub(crate) fn research_result(&mut self, key: &str, result: &Result<Value, String>) -> bool {
        let Some(rest) = key.strip_prefix(PREFIX) else {
            return false;
        };
        if let Some(Ok(number)) = rest.strip_prefix("call:").map(str::parse) {
            self.research_answered(number, result);
        } else if let Some(thread) = rest.strip_prefix("live:")
            && let Some(chat) = self.researches.chats.get_mut(thread)
        {
            if let Some(known) = chat.live.hear(result, research::read) {
                chat.known = Some(Arc::new(known));
                chat.looked = None;
            }
            if chat.live.is_over() {
                // A new connection would open it twice.
                self.streams.retain(|(open, ..)| open != key);
            }
        }
        true
    }

    /// The connection dropped: nothing tells whether what was on its way arrived. Asked again, it is
    /// done once.
    pub(crate) fn researches_lost(&mut self) {
        for chat in self.researches.chats.values_mut() {
            chat.live.lose();
        }
        let calls: Vec<u64> = self.researches.calls.keys().copied().collect();
        for number in calls {
            self.research_answered(number, &Err(LOST.into()));
        }
    }

    /// Sends a change. Returns its number.
    fn ask_research(&mut self, call: Call) -> u64 {
        self.researches.sent += 1;
        let number = self.researches.sent;
        let key = format!("{PREFIX}call:{number}");
        self.send_request(key, call.method(), call.payload());
        self.researches.calls.insert(number, call);
        number
    }

    fn research_answered(&mut self, number: u64, result: &Result<Value, String>) {
        let Some(call) = self.researches.calls.remove(&number) else {
            return;
        };
        let form = self.researches.form.as_mut();
        if let Some(form) = form.filter(|form| form.waits == Some(number)) {
            match result {
                Ok(_) => self.researches.form = None,
                Err(why) => form.refuse(why.clone()),
            }
        } else if let Err(why) = result {
            self.research_failed(&call, why);
        }
    }

    fn research_failed(&mut self, call: &Call, why: &str) {
        let toast = Toast::new(Kind::Error, call.failed());
        self.toasts.add(toast.description(why));
    }

    /// Looks again for the quotes whose page could not be read.
    pub(crate) fn look_for_quotes_again(&mut self, id: &str) {
        let Some(call) = self.researches.find(id).map(Research::look_again) else {
            return;
        };
        if self.connected() {
            self.ask_research(call);
        } else {
            self.research_failed(&call, AWAY);
        }
    }

    /// Opens the plan of a research, or the addresses that it waits for.
    pub(crate) fn write_research(&mut self, id: &str, writes: Press) {
        let Some(research) = self.researches.find(id).cloned() else {
            return;
        };
        let text = match writes {
            Press::Plan => research.plan(),
            Press::Pages => research.pages(),
            Press::GoOn => return,
        };
        self.researches.form = Some(Form {
            research,
            writes,
            text,
            focus: true,
            waits: None,
            refusal: None,
        });
    }

    /// Where the last research of `thread` is.
    pub(crate) fn research_notice(&self, thread: &Thread) -> Option<Notice> {
        let chat = self.researches.chats.get(&thread.id)?;
        let runtime = thread.runtime.as_ref();
        let place = Place {
            thread: &thread.id,
            active_run: runtime.and_then(|runtime| runtime.active_run_id.as_deref()),
            latest_run: thread.latest_run.as_ref().map(|run| run.run_id.as_str()),
        };
        let looked = |_: &[String]| chat.looked.map_or(Looked::default(), |(_, looked)| looked);
        let said = research::notice(chat.known.as_ref()?, place, looked)?;
        let mut notice = Notice::new(
            format!("research:{}:{:?}", said.research, said.press),
            Variant::Info,
            Priority::Activity,
            "file-search",
            said.title,
        );
        notice.tooltip.clone_from(&said.about);
        notice.description = said.about;
        if let Some(press) = said.press {
            let action = match press {
                Press::GoOn => NoticeAction::SendCommand(research::GO_ON),
                press => NoticeAction::Research(said.research, press),
            };
            notice.actions.push((press.label().into(), action));
            notice.dismissable = true;
            notice.dismiss_label = "Hide";
        }
        Some(notice)
    }

    /// The dialog, over the chat.
    pub(crate) fn research_dialog(&mut self, ui: &mut Ui, screen: Rect) {
        let left = || {
            let provider = self.composer_provider(false).unwrap_or(&Value::Null);
            research::left_of_the_plan(provider)
        };
        let Some(form) = &self.researches.form else {
            return;
        };
        let (title, hint, save, about) = match form.writes {
            Press::Pages => (
                research::PAGES_TITLE,
                research::PAGES_HINT,
                research::PAGES_SAVE,
                research::PAGES_ABOUT.to_owned(),
            ),
            _ => (
                research::PLAN_TITLE,
                research::PLAN_HINT,
                research::PLAN_SAVE,
                format!("{}.\n{}", research::PLAN_HINT, left()),
            ),
        };
        let note = match (&form.refusal, form.waits) {
            (_, Some(_)) => "Asking the server\u{2026}".to_owned(),
            (Some(refusal), None) => refusal.clone(),
            (None, None) => about,
        };
        let Some(form) = &mut self.researches.form else {
            return;
        };
        let shown = TextDialog {
            title,
            hint,
            save,
            tall: TALL,
            forget: false,
            note: Some(&note),
            waits: form.waits.is_some(),
        };
        let focus = std::mem::take(&mut form.focus);
        match text_dialog(ui, screen, &shown, &mut form.text, focus) {
            Some(Pressed::Close) => self.researches.form = None,
            Some(Pressed::Save) => self.send_research(),
            Some(Pressed::Forget) | None => {}
        }
    }

    /// Sends what the dialog holds, which stays there until the server took it.
    fn send_research(&mut self) {
        let connected = self.connected();
        let Some(form) = &mut self.researches.form else {
            return;
        };
        let call = match form.writes {
            Press::Pages => form.research.open(&form.text),
            _ => form.research.start(&form.text),
        };
        let call = match call {
            Ok(_) if !connected => return form.refuse(AWAY.into()),
            Ok(call) => call,
            Err(why) => return form.refuse(why),
        };
        let number = self.ask_research(call);
        if let Some(form) = &mut self.researches.form {
            form.waits = Some(number);
            form.refusal = None;
        }
    }
}
