//! The model that the owner has the Bot wake to read what changed: which can be chosen, who pays
//! for it, how many times a day, and what each reading came to. The server alone holds the limit.

use serde_json::{Value, json};

use crate::forge::{filled, one_line};

/// What lists the models that can be chosen.
pub const READERS: &str = "bot.readers";
/// The limits that a client offers, in readings for any 24 hours, and the one offered first.
pub const LIMITS: [u64; 4] = [5, 20, 50, 100];
pub const FIRST_LIMIT: u64 = LIMITS[1];

/// `BotWakes`: the model chosen, and the most readings in any 24 hours.
#[derive(Clone, Debug, PartialEq)]
pub struct Wakes {
    pub instance: String,
    pub model: String,
    pub limit: u64,
}

impl Wakes {
    pub(super) fn read(value: &Value) -> Option<Self> {
        Some(Self {
            instance: filled(&value["instanceId"])?,
            model: filled(&value["model"])?,
            limit: value["limit"].as_u64()?,
        })
    }

    /// As the contract writes them.
    pub(super) fn written(&self) -> Value {
        json!({"instanceId": self.instance, "model": self.model, "limit": self.limit})
    }
}

/// `BotReader`: an agent or a key of the owner's that can read for the Bot.
#[derive(Clone, Debug, PartialEq)]
pub struct Reader {
    pub instance: String,
    pub name: String,
    /// Who pays for a reading, and what the provider's terms say of it.
    pub pays: String,
    pub terms: String,
    /// Why it cannot be chosen now.
    pub refusal: Option<String>,
    /// The id and the name of each.
    pub models: Vec<(String, String)>,
}

impl Reader {
    fn read(value: &Value) -> Option<Self> {
        let line = |key: &str| filled(&value[key]).map(|text| one_line(&text));
        let instance = filled(&value["instanceId"])?;
        let models = value["models"].as_array().into_iter().flatten();
        let models = models.filter_map(|one| {
            let model = filled(&one["model"])?;
            let name = filled(&one["name"]).unwrap_or_else(|| model.clone());
            Some((model, one_line(&name)))
        });
        Some(Self {
            name: line("name").unwrap_or_else(|| one_line(&instance)),
            // What it costs is never left unsaid.
            pays: line("pays").unwrap_or_else(|| "The server does not say who pays.".into()),
            terms: line("terms").unwrap_or_default(),
            refusal: line("refusal"),
            models: models.collect(),
            instance,
        })
    }

    /// The answer to [`READERS`]; `None` for what is no answer at all.
    pub fn list(value: &Value) -> Option<Vec<Self>> {
        let readers = value["readers"].as_array()?;
        Some(readers.iter().filter_map(Self::read).collect())
    }

    /// The name of `model`, or its id when it is not in the list any more.
    pub fn model_name<'a>(&'a self, model: &'a str) -> &'a str {
        let known = self.models.iter().find(|(id, _)| id == model);
        known.map_or(model, |(_, name)| name)
    }
}

/// The readings of the last 24 hours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Woken {
    pub count: u64,
    /// What is known of their cost, in dollars.
    pub cost: Option<f64>,
}

impl Woken {
    pub(super) fn read(value: &Value) -> Option<Self> {
        Some(Self {
            count: value["count"].as_u64()?,
            cost: cost(&value["costUsd"]),
        })
    }
}

/// "3 of 20 readings in the last 24 hours, about $0.01."
pub fn used(woken: Option<Woken>, limit: u64) -> String {
    let count = woken.map_or(0, |woken| woken.count);
    let cost = woken.and_then(|woken| woken.cost);
    let cost = cost.map(|cost| format!(", about {}", dollars(cost)));
    let readings = if limit == 1 { "reading" } else { "readings" };
    format!(
        "{count} of {limit} {readings} in the last 24 hours{}.",
        cost.unwrap_or_default()
    )
}

/// `BotReading`: what a model was asked for one line of the journal.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    model: String,
    /// It counts for the limit; when false, nothing was sent.
    called: bool,
    tokens: Option<u64>,
    cost: Option<f64>,
    /// Why there is no summary.
    failed: Option<String>,
}

impl Reading {
    pub(super) fn read(value: &Value) -> Option<Self> {
        let count = |key: &str| value[key].as_u64();
        let read = count("inputTokens");
        Some(Self {
            model: one_line(&filled(&value["model"])?),
            called: value["called"] == true,
            tokens: read.map(|read| read.saturating_add(count("outputTokens").unwrap_or(0))),
            cost: cost(&value["costUsd"]),
            failed: filled(&value["failed"]).map(|why| one_line(&why)),
        })
    }

    /// "Read by claude-haiku-5-5, 913 tokens, $0.001".
    pub fn said(&self) -> String {
        let model = &self.model;
        let mut said = match (self.called, &self.failed) {
            (true, _) => format!("Read by {model}"),
            (false, Some(why)) => return format!("Not read by {model}: {why}"),
            (false, None) => return format!("Not read by {model}"),
        };
        if let Some(tokens) = self.tokens {
            said += &format!(", {} tokens", crate::timeline::format_tokens(tokens));
        }
        if let Some(cost) = self.cost {
            said += &format!(", {}", dollars(cost));
        }
        if let Some(why) = &self.failed {
            said += &format!(". No summary: {why}");
        }
        said
    }
}

fn cost(value: &Value) -> Option<f64> {
    value
        .as_f64()
        .filter(|cost| cost.is_finite() && *cost >= 0.0)
}

/// A reading costs a fraction of a cent: two figures are kept of what is under ten cents.
fn dollars(cost: f64) -> String {
    match cost {
        _ if cost == 0.0 => "$0".into(),
        _ if cost < 0.0001 => "under $0.0001".into(),
        _ if cost < 0.001 => format!("${cost:.5}"),
        _ if cost < 0.01 => format!("${cost:.4}"),
        _ if cost < 0.1 => format!("${cost:.3}"),
        _ => format!("${cost:.2}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bot::settings::Change;
    use crate::bot::{Call, State};

    fn chosen() -> Value {
        json!({"instanceId": "claude", "model": "claude-haiku-5-5", "limit": 20})
    }

    #[test]
    fn the_model_and_its_readings_are_read_as_the_contract_writes_them() {
        let read = |called: bool, more: Value| {
            let mut read = json!({"model": "haiku", "called": called});
            let more = more.as_object().expect("an object").clone();
            read.as_object_mut().expect("an object").extend(more);
            json!({"at": "2026-12-29T10:00:00Z", "title": "Shop", "outcome": "changed",
                "detail": "12 euros", "read": read})
        };
        let state = State::read(&json!({
            "settings": {"wakes": chosen()},
            "woken": {"count": 3, "costUsd": 0.0123},
            "journal": [
                read(true, json!({"milliseconds": 900, "inputTokens": 1200, "outputTokens": 34,
                    "costUsd": 0.00196})),
                read(true, json!({"failed": "it took too long to answer"})),
                read(false, json!({"failed": "the limit of 20 readings in 24 hours is reached"})),
                {"at": "2026-12-29T10:00:00Z", "title": "Shop", "outcome": "same"},
            ],
        }))
        .expect("a state");
        let wakes = state.settings.and_then(|settings| settings.wakes);
        assert_eq!(wakes.as_ref().map(Wakes::written), Some(chosen()));
        assert_eq!(
            used(state.woken, 20),
            "3 of 20 readings in the last 24 hours, about $0.012."
        );
        assert_eq!(used(None, 1), "0 of 1 reading in the last 24 hours.");
        let said = state.journal.iter().map(|entry| {
            let read = entry.read.as_ref();
            read.map(Reading::said)
        });
        let expected = [
            Some("Read by haiku, 1.23K tokens, $0.0020".to_owned()),
            Some("Read by haiku. No summary: it took too long to answer".into()),
            Some("Not read by haiku: the limit of 20 readings in 24 hours is reached".into()),
            None,
        ];
        assert_eq!(said.collect::<Vec<_>>(), expected);
    }

    #[test]
    fn only_what_changed_is_asked() {
        let wakes = Wakes::read(&chosen()).expect("wakes");
        let asked = |quiet, wakes| {
            Call::ChangeSettings(Change {
                quiet,
                wakes,
                entrusted: None,
            })
            .payload()
        };
        assert_eq!(asked(None, Some(Some(wakes))), json!({"wakes": chosen()}));
        assert_eq!(asked(None, Some(None)), json!({"wakes": null}));
        assert_eq!(
            asked(Some(None), Some(None)),
            json!({"quiet": null, "wakes": null})
        );
    }

    #[test]
    fn who_pays_is_always_said() {
        let readers = Reader::list(&json!({"readers": [
            {"instanceId": "claude", "name": "Claude\u{202e}", "pays": "Your plan.",
                "terms": "For a person.", "refusal": "Claude is not signed in.",
                "models": [{"model": "haiku", "name": "Haiku 5.5"}, {"model": "bare"}, {}, 3]},
            {"instanceId": "key"},
            {"name": "nobody"},
        ]}))
        .expect("readers");
        let [claude, key] = &readers[..] else {
            panic!("{readers:?}");
        };
        assert_eq!(claude.pays, "Your plan.");
        assert_eq!(claude.refusal.as_deref(), Some("Claude is not signed in."));
        assert!(!claude.name.contains('\u{202e}'));
        assert_eq!(claude.model_name("haiku"), "Haiku 5.5");
        assert_eq!(claude.model_name("bare"), "bare");
        assert_eq!(claude.model_name("gone"), "gone");
        assert_eq!(key.pays, "The server does not say who pays.");
        for other in [json!(null), json!({}), json!({"readers": 3})] {
            assert_eq!(Reader::list(&other), None);
        }
    }

    #[test]
    fn what_is_malformed_is_left_out() {
        for wakes in [
            json!("haiku"),
            json!({"instanceId": "claude", "limit": 5}),
            json!({"instanceId": "claude", "model": "haiku", "limit": -1}),
        ] {
            assert_eq!(Wakes::read(&wakes), None, "{wakes}");
        }
        let read = json!({"model": "haiku", "called": true, "inputTokens": -4, "costUsd": -1});
        let read = Reading::read(&read).map(|read| read.said());
        assert_eq!(read.as_deref(), Some("Read by haiku"));
        assert_eq!(Reading::read(&json!({"called": true})), None);
        assert_eq!(dollars(0.000_02), "under $0.0001");
        assert_eq!(dollars(1.5), "$1.50");
    }
}
