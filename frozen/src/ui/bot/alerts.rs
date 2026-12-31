//! The Bot's alerts: a toast or a notification of the desktop, as the threads' are and in the same
//! mode (`thread_notifications`). `pluto_core::bot::teller` says what is still to tell.

use std::sync::Arc;
use std::time::Duration;

use eframe::egui;
use pluto_core::bot::Notice;
use pluto_core::bot::teller::{Opens, Telling};
use serde_json::Value;

use crate::app::App;
use crate::ui::thread_notifications::{Alert, COMPLETION_SOUND, INPUT_SOUND, News, OPEN_THREAD};
use crate::ui::toasts::Kind;
use crate::ui::widgets::draw_again_in;

/// egui's clock, as the teller counts.
fn clock(now: f64) -> Duration {
    Duration::try_from_secs_f64(now).unwrap_or_default()
}

impl App {
    /// This client told what the thread `id` did, or shows it: the Bot does not say it again.
    pub(in crate::ui) fn thread_was_told(&mut self, id: &str) {
        if self.has_bot() {
            self.bot.teller.told(id, self.now);
        }
    }

    /// The threads whose conversation is on the screen, the one beside the main view too.
    pub(crate) fn ids_in_sight(&self) -> Vec<String> {
        let shown = self.threads_in_sight().into_iter().flatten();
        shown.map(|thread| thread.id.clone()).collect()
    }

    /// What the desktop is asked to tell of what the Bot said since the last call, if anything. A
    /// toast is shown here.
    pub(in crate::ui) fn bot_alert(&mut self, ctx: &egui::Context) -> Option<(News, Alert)> {
        // What an older connection said waits for the new one: it may have been read since.
        let mut state = self.bot.state.clone().filter(|_| self.bot.fresh)?;
        let server = self.environment_id();
        if self.bot.told_of.as_ref() != Some(&server) {
            let kept = self.bot.kept.get(&server).unwrap_or(&Value::Null);
            self.bot.teller.restore(kept);
            self.bot.told_of = Some(server);
        }
        let (focused, now) = ctx.input(|i| (i.viewport().focused.unwrap_or(true), i.time));
        if focused && self.news_in_sight() {
            self.bot.teller.seen(&state);
            return None;
        }
        // What it wrote there is read there.
        let is_new_there = |notice: &Notice| notice.message.is_some() && !notice.read;
        if state.notices.iter().any(is_new_there) && focused && self.bot_conversation_in_sight() {
            let read = |notice: &mut Notice| notice.read |= notice.message.is_some();
            Arc::make_mut(&mut state).notices.iter_mut().for_each(read);
        }
        if let Some(id) = self.open_mission_in_sight().filter(|_| focused) {
            let read = |notice: &mut Notice| notice.read |= notice.is_of_mission(&id);
            Arc::make_mut(&mut state).notices.iter_mut().for_each(read);
        }
        let in_sight = match focused {
            true => self.ids_in_sight(),
            false => Vec::new(),
        };
        let mut tell = || self.bot.teller.tell(&state, clock(now), &in_sight);
        let (alert, left) = match tell() {
            Telling::Now(alert) => (Some(alert), tell()),
            left => (None, left),
        };
        if let Telling::Later(wait) = left {
            draw_again_in(ctx, wait.as_secs_f32());
        }
        let alert = alert?;
        let (kind, sound) = match alert.bad {
            true => (Kind::Warning, INPUT_SOUND),
            false => (Kind::Info, COMPLETION_SOUND),
        };
        let news = News {
            title: alert.title,
            body: alert.body,
            action: match alert.opens {
                Opens::Thread(_) => OPEN_THREAD.to_owned(),
                Opens::Mission(_) => "Open the mission".to_owned(),
                Opens::Bot => format!("Open {}", state.within()),
            },
            opens: alert.opens,
            kind,
            sound,
        };
        let asked = self.tell(&news, focused, now)?;
        Some((news, asked))
    }

    /// Writes what was told of this server's notices for the next run, when it changed.
    pub(in crate::ui) fn keep_what_was_told(&mut self) {
        let bot = &mut self.bot;
        let (Some(server), Some(state)) = (&bot.told_of, &bot.state) else {
            return;
        };
        let told = bot.teller.saved(state);
        if !told.is_null() && bot.kept.get(server) != Some(&told) {
            bot.kept.insert(server.clone(), told);
            crate::app::save_ui_state(self);
        }
    }
}
