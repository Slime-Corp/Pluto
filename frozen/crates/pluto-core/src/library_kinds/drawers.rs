//! Who draws an image: the agents that are signed in and draw with a tool of their own, each with its
//! models and the options that count for an image, as the server tells them. The choice is the image's
//! alone: it changes nothing for the conversations.

use chrono::{DateTime, Utc};
use serde_json::{Value, json};

use super::{line, read_each};
use crate::forge::{filled, one_line};
use crate::model::ModelSelection;
use crate::model_options;
use crate::timeline::parse_time;

/// `LibraryDrawers`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawers {
    pub agents: Vec<Drawer>,
    /// The last choice, or the first that can be made.
    proposed: Option<ModelSelection>,
    /// Why nobody can draw.
    none: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Drawer {
    pub instance_id: String,
    pub name: String,
    /// "GPT Image".
    pub tool: String,
    /// What pays, as "ChatGPT Pro".
    account: Option<String>,
    pub models: Vec<Model>,
    limit: Option<Limit>,
}

/// An account with nothing left: why, in the server's words, and until when if that is known.
#[derive(Clone, Debug, PartialEq)]
pub struct Limit {
    pub text: String,
    pub resets_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub slug: String,
    pub name: String,
    pub settings: Vec<Setting>,
}

/// An option of a model that counts for an image: "Reasoning", with its levels.
#[derive(Clone, Debug, PartialEq)]
pub struct Setting {
    pub id: String,
    pub name: String,
    pub values: Vec<(Value, String)>,
    default: Value,
}

impl Drawers {
    pub(super) fn read(value: &Value) -> Self {
        let proposed = serde_json::from_value(value["proposed"].clone());
        Self {
            agents: read_each(&value["agents"], Drawer::read),
            proposed: proposed.ok(),
            none: filled(&value["none"]).map(|none| one_line(&none)),
        }
    }

    /// Why nobody can draw; `None` when somebody can.
    pub fn nobody(&self) -> Option<&str> {
        let why = "No agent that draws images is signed in.";
        let nobody = self.agents.is_empty();
        nobody.then(|| self.none.as_deref().unwrap_or(why))
    }

    pub fn find(&self, selection: &ModelSelection) -> Option<(&Drawer, &Model)> {
        let mut agents = self.agents.iter();
        let agent = agents.find(|agent| agent.instance_id == selection.instance_id)?;
        let mut models = agent.models.iter();
        Some((agent, models.find(|model| model.slug == selection.model)?))
    }

    /// Every model that draws, each with its agent.
    pub(super) fn models(&self) -> impl Iterator<Item = (&Drawer, &Model)> {
        let agents = self.agents.iter();
        agents.flat_map(|agent| agent.models.iter().map(move |model| (agent, model)))
    }

    /// What is asked when nobody chose, or when what was chosen is there no more.
    pub fn proposed(&self) -> Option<ModelSelection> {
        let proposed = self.proposed.clone();
        proposed
            .filter(|proposed| self.find(proposed).is_some())
            .or_else(|| {
                let agent = self.agents.first()?;
                Some(agent.models.first()?.asked_of(agent, None))
            })
    }
}

impl Drawer {
    /// One without a model cannot be asked.
    fn read(value: &Value) -> Option<Self> {
        let instance_id = filled(&value["instanceId"])?;
        let models = read_each(&value["models"], Model::read);
        let name = line(&value["name"]);
        let limit = &value["limit"];
        (!models.is_empty()).then(|| Self {
            name: if name.is_empty() {
                one_line(&instance_id)
            } else {
                name
            },
            tool: line(&value["tool"]),
            account: filled(&value["account"]).map(|account| one_line(&account)),
            limit: filled(&limit["text"]).map(|text| Limit {
                text: one_line(&text),
                resets_at: limit["resetsAt"].as_str().and_then(parse_time),
            }),
            models,
            instance_id,
        })
    }

    /// "GPT-6.3 Astra, with GPT Image": `who` draws with the tool of this agent.
    pub fn with_tool(&self, who: &str) -> String {
        match self.tool.is_empty() {
            true => who.to_owned(),
            false => format!("{who}, with {}", self.tool),
        }
    }

    /// The agent over its models: "Codex, with GPT Image · ChatGPT Pro".
    pub(super) fn heading(&self, now: DateTime<Utc>) -> String {
        let mut said = self.with_tool(&self.name);
        if let Some(account) = &self.account {
            said = format!("{said} · {account}");
        }
        if self.limit_at(now).is_some() {
            said.push_str(" · nothing left for now");
        }
        said
    }

    /// The limit that holds at `now`: one whose end has passed holds no more.
    pub fn limit_at(&self, now: DateTime<Utc>) -> Option<&Limit> {
        let holds = |limit: &&Limit| limit.resets_at.is_none_or(|end| end > now);
        self.limit.as_ref().filter(holds)
    }
}

impl Model {
    fn read(value: &Value) -> Option<Self> {
        let slug = filled(&value["slug"])?;
        let name = filled(&value["displayName"]).or_else(|| filled(&value["name"]));
        let settings = &value["capabilities"]["optionDescriptors"];
        Some(Self {
            name: one_line(name.as_deref().unwrap_or(&slug)),
            settings: read_each(settings, Setting::read),
            slug,
        })
    }

    pub(super) fn setting(&self, id: &str) -> Option<&Setting> {
        self.settings.iter().find(|setting| setting.id == id)
    }

    /// Asks `agent` for this model, with what was chosen of `before` that it offers too.
    pub(super) fn asked_of(
        &self,
        agent: &Drawer,
        before: Option<&ModelSelection>,
    ) -> ModelSelection {
        let kept = self.settings.iter().filter_map(|setting| {
            let value = model_options::chosen(before?, &setting.id)?;
            let mut values = setting.values.iter();
            let offered = values.any(|(offered, _)| *offered == value);
            offered.then(|| json!({"id": setting.id, "value": value}))
        });
        let kept: Vec<Value> = kept.collect();
        ModelSelection {
            instance_id: agent.instance_id.clone(),
            model: self.slug.clone(),
            options: (!kept.is_empty()).then_some(Value::Array(kept)),
        }
    }
}

impl Setting {
    fn read(value: &Value) -> Option<Self> {
        let id = filled(&value["id"])?;
        let values = match value["type"].as_str() {
            Some("boolean") => vec![(json!(true), "On".into()), (json!(false), "Off".into())],
            _ => read_each(&value["options"], |option| {
                let id = filled(&option["id"])?;
                let label = filled(&option["label"]).unwrap_or_else(|| id.clone());
                Some((json!(id), one_line(&label)))
            }),
        };
        let default = match model_options::default(value) {
            Value::Null if value["type"] == "boolean" => json!(false),
            default => default,
        };
        (!values.is_empty()).then(|| Self {
            name: one_line(&filled(&value["label"]).unwrap_or_else(|| id.clone())),
            id,
            values,
            default,
        })
    }

    pub(super) fn value(&self, selection: &ModelSelection) -> Value {
        model_options::chosen(selection, &self.id).unwrap_or_else(|| self.default.clone())
    }
}
