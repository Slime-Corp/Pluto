//! The conversation with the Bot: an ordinary thread in the server's folder `bot-space`, which no
//! list shows (`App::is_bot_thread`). The Bot's page leads to it, and its header back to the page.
//! The server makes it, says which one it is, and starts a new session of its agent when one is due:
//! the client shows one history, whatever sessions are behind it.

use eframe::egui::{Pos2, Rect, Ui, UiBuilder, Vec2};
use pluto_core::bot::{Call, thread_to_open};
use serde_json::Value;

use super::UNREADABLE;
use crate::app::{App, Page};
use crate::theme;
use crate::ui::forge::Blank;
use crate::ui::toasts::Kind;
use crate::ui::widgets::icon_button;

pub(super) const TALK: &str = "Write to it";
const PAGE: &str = "What it follows and says";
/// Of a button of the header.
const SIDE: f32 = 28.0;

impl App {
    /// The server said which thread it is: it opens, unless the owner went elsewhere meanwhile.
    pub(super) fn bot_conversation_came(&mut self, answer: &Value) {
        match thread_to_open(answer) {
            Some(_) if self.page != Some(Page::Bot) => {}
            Some(thread) => self.open_thread_route(thread),
            None => self.notify(Kind::Error, UNREADABLE),
        }
    }

    /// Whether the conversation is on the screen, the one beside the main view too.
    pub(super) fn bot_conversation_in_sight(&self) -> bool {
        let mut shown = self.threads_in_sight().into_iter().flatten();
        shown.any(|thread| self.is_bot_thread(&thread))
    }

    fn bot_is_paused(&self) -> bool {
        self.bot.state.as_ref().is_some_and(|state| state.paused)
    }

    /// What the empty composer of the conversation says.
    pub(crate) fn bot_prompt(&self) -> String {
        match self.bot_is_paused() {
            true => format!("{} is paused: resume it to write to it", self.bot_says()),
            false => format!("Write to {}", self.bot_within()),
        }
    }

    /// The controls of the conversation's header, from `right` to the left: its page and its
    /// pause. Returns where what is before them ends.
    pub(crate) fn bot_conversation_controls(&mut self, ui: &mut Ui, bar: Rect, right: f32) -> f32 {
        let place = |right: f32| {
            let at = Pos2::new(right - SIDE - 4.0, bar.center().y - SIDE / 2.0);
            Rect::from_min_size(at, Vec2::splat(SIDE))
        };
        let page = place(right);
        let pause = place(page.left());
        let paused = self.bot_is_paused();
        let (icon, label) = match paused {
            true => ("play", format!("Resume {}", self.bot_within())),
            false => ("pause", format!("Pause {}", self.bot_within())),
        };
        let asked = self
            .bot
            .is_asking(|call| matches!(call, Call::SetPaused(_)));
        let may = self.bot_listens() && !asked;
        let muted = theme::muted_foreground();
        // Drawn in the order that Tab follows.
        let mut held = ui.new_child(UiBuilder::new().max_rect(pause).id_salt("bot-pause"));
        if !may {
            held.disable();
        }
        if icon_button(&mut held, pause, "pause", icon, 16.0, muted, &label).clicked() {
            self.ask_bot(Call::SetPaused(!paused));
        }
        if icon_button(ui, page, "bot-page", "bot", 16.0, muted, PAGE).clicked() {
            self.open_bot();
        }
        pause.left()
    }

    /// What the conversation shows before the first message.
    pub(crate) fn bot_conversation_blank(&self, ui: &mut Ui, area: Rect) {
        let blank = Blank {
            icon: "bot",
            title: "One conversation, that never closes",
            text: "Ask it to watch a page, to follow a thread or to remind you of something. It \
                   knows what Pluto remembers of you, and asks before it acts where you have not \
                   let it.",
            buttons: &[],
        };
        blank.show(ui, area);
    }
}
