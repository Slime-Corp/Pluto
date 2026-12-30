//! What an empty chat begins with (Pluto, not upstream): the agents that can answer it, checked on
//! Settings → Personalization, and under the composer a few words to begin with, or the way to that
//! page while no agent can answer. Drawn plainly: its look is the next client's.

use eframe::egui::{Pos2, Ui};
use pluto_core::chat_setup::{Agent, FIRST_MESSAGE, State, agents, has_none};
use pluto_core::chat_templates::TEMPLATES;
use serde_json::json;

use crate::app::App;
use crate::model::ModelSelection;
use crate::theme::{self, Weight, font};
use crate::ui::action_editor::{Kind, footer_button, footer_rect};
use crate::ui::chat_tools::row;
use crate::ui::memory_settings::MEMORY_PAGE;
use crate::ui::settings::{Control, PROVIDERS_PAGE, RowAction, Section};
use crate::ui::widgets;

/// Before an agent's id.
const AGENT_ROW: &str = "chat-agent:";
const CHECK_ROW: &str = "chat-agents-check";
const NONE_ROW: &str = "chat-agents-none";
const GAP: f32 = 8.0;

/// A chat to open with words in its composer, and with an agent if one is named.
pub(crate) struct Begin {
    agent: Option<String>,
    text: &'static str,
}

fn control(agent: &Agent) -> Control {
    let (label, icon) = match agent.state {
        State::Checking => return Control::None,
        State::Ready => ("Try it", "message-square"),
        State::Missing => ("Set up", "download"),
        State::SignedOut => ("Sign in", "user-round"),
        State::Failing => ("Look into it", "wrench"),
    };
    Control::OutlineXs { label, icon }
}

impl App {
    /// "Your agents": what each one that is on lacks to answer a chat.
    pub(crate) fn chat_agents_section(&self) -> Section {
        let agents = agents(self.providers());
        let mut rows = Vec::new();
        if agents.is_empty() {
            let open = Control::OutlineXs {
                label: "Open providers",
                icon: "wrench",
            };
            let text =
                "Every agent is switched off. Turn on the one that you have an account with.";
            rows.push(row(NONE_ROW, "No agent", text, open));
        }
        rows.extend(agents.iter().map(|agent| {
            let id = format!("{AGENT_ROW}{}", agent.instance);
            row(&id, &agent.name, &agent.told, control(agent))
        }));
        let label = match self.providers_refreshing {
            true => "Checking\u{2026}",
            false => "Check again",
        };
        let again = Control::OutlineXs {
            label,
            icon: "refresh-cw",
        };
        rows.push(row(
            CHECK_ROW,
            "Did something change?",
            "Looks again at what is installed on this computer, and what is signed in.",
            again,
        ));
        Section {
            title: "Your agents".into(),
            project: None,
            unavailable: None,
            rows,
        }
    }

    /// Does `action` on a row of [`Self::chat_agents_section`]; false for another row.
    pub(crate) fn apply_chat_agents(&mut self, id: &str, action: &RowAction) -> bool {
        if !matches!(action, RowAction::Click) {
            return false;
        }
        match id {
            CHECK_ROW => self.check_providers_again(),
            NONE_ROW => self.open_settings_page(PROVIDERS_PAGE),
            _ => {
                let Some(instance) = id.strip_prefix(AGENT_ROW) else {
                    return false;
                };
                let found = agents(self.providers());
                let found = found.into_iter().find(|agent| agent.instance == instance);
                match found.map(|agent| agent.state) {
                    Some(State::Ready) => self.begin_chat(Begin {
                        agent: Some(instance.to_owned()),
                        text: FIRST_MESSAGE,
                    }),
                    _ => {
                        self.open_settings_page(PROVIDERS_PAGE);
                        self.providers_selected = Some(instance.to_owned());
                    }
                }
            }
        }
        true
    }

    pub(crate) fn check_providers_again(&mut self) {
        if self.providers_refreshing {
            return;
        }
        self.providers_refreshing = true;
        let everything = json!({});
        self.send_request(
            "providers-refresh".into(),
            "server.refreshProviders",
            everything,
        );
    }

    /// Opens a new chat with words in its composer, which wait there: nothing is sent.
    fn begin_chat(&mut self, begin: Begin) {
        if !self.chat_mode() {
            self.set_chat_mode(true);
        }
        self.uncover_thread();
        self.new_chat();
        self.chat_mode.begin = Some(begin);
        self.settle_begun_chat();
    }

    /// Every frame: writes what a chat begins with once its space is there. One left meanwhile
    /// begins with nothing.
    pub(crate) fn settle_begun_chat(&mut self) {
        if self.chat_mode.begin.is_none() || self.chats_project().is_none() {
            return;
        }
        let Some(begin) = self.chat_mode.begin.take() else {
            return;
        };
        let here = self.selected.is_none() && self.chat_context(true);
        if !here || !self.composer_is_empty() {
            return;
        }
        let provider = begin.agent.and_then(|id| {
            let mut providers = self.providers().iter();
            let provider = providers.find(|one| one["instanceId"] == id.as_str())?;
            let models = provider["models"].as_array()?;
            let default = models.iter().find(|model| model["isDefault"] == true);
            let model = default.or(models.first())?["slug"].as_str()?.to_owned();
            Some((id, model))
        });
        if let Some((instance_id, model)) = provider {
            let picked = ModelSelection {
                instance_id,
                model,
                options: None,
            };
            let key = self.composer_key(true);
            self.composer_selection.insert(key, picked);
        }
        self.offer_words(begin.text);
    }

    /// Words in the composer, to be completed from their end.
    fn offer_words(&mut self, text: &str) {
        self.composer = text.into();
        self.composer_focus.opened();
        self.set_composer_caret(text.len());
    }

    /// Under the composer of an empty chat, from its left at `min`: how to begin, or what is
    /// missing for that.
    pub(crate) fn chat_beginnings(&mut self, ui: &mut Ui, min: Pos2, width: f32) {
        if has_none(self.providers()) {
            let said = "No agent can answer yet.";
            let small = font(14.0, Weight::Regular);
            let label = "Set up an agent";
            let text = widgets::text_width(ui, said, small.clone());
            let button = footer_rect(ui, 0.0, min.y, label).width();
            let left = min.x + ((width - text - 12.0 - button) / 2.0).max(0.0);
            let at = Pos2::new(left, min.y + 6.0);
            widgets::text(ui, at, said, small, theme::muted_foreground(), 20.0);
            let rect = footer_rect(ui, left + text + 12.0 + button, min.y, label);
            if footer_button(ui, rect, label, Kind::Primary) {
                self.open_settings_page(MEMORY_PAGE);
            }
            return;
        }
        if !self.composer_is_empty() {
            return;
        }
        let sizes = TEMPLATES.map(|one| footer_rect(ui, 0.0, min.y, one.name).width());
        let gaps = GAP * (sizes.len() - 1) as f32;
        let mut x = min.x + ((width - sizes.iter().sum::<f32>() - gaps) / 2.0).max(0.0);
        let mut top = min.y;
        for (template, size) in TEMPLATES.iter().zip(sizes) {
            if x > min.x && x + size > min.x + width {
                (x, top) = (min.x, top + 32.0 + GAP);
            }
            let rect = footer_rect(ui, x + size, top, template.name);
            if footer_button(ui, rect, template.name, Kind::Outline) {
                self.offer_words(template.text);
            }
            x += size + GAP;
        }
    }
}

#[cfg(test)]
#[path = "chat_setup/tests.rs"]
mod tests;
