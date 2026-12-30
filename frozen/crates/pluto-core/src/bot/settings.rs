//! What the owner sets of the Bot, and what its quiet hours keep for their end. The model that it
//! may wake is in `wakes`.

use chrono::{DateTime, Utc};
use serde_json::{Value, json};

use super::face::{Face, FaceChange};
use super::wakes::Wakes;
use crate::forge::filled;
use crate::timeline::parse_time;

/// `BotSettings`, as far as this version knows them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    /// None for a server whose Bot has none.
    pub face: Option<Face>,
    pub quiet: Option<Quiet>,
    /// None: no model is ever called.
    pub wakes: Option<Wakes>,
    /// The projects where it writes to threads and starts some without asking, by their ids.
    pub entrusted: Vec<String>,
}

/// What to change of them: what is `None` stays as it is, `Some(None)` turns it off.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Change {
    pub face: Option<FaceChange>,
    pub quiet: Option<Option<Quiet>>,
    pub wakes: Option<Option<Wakes>>,
    /// All of them, in place of those before.
    pub entrusted: Option<Vec<String>>,
}

impl Change {
    pub fn is_none(&self) -> bool {
        *self == Self::default()
    }

    /// As the contract writes it.
    pub(super) fn written(&self) -> Value {
        let mut change = json!({});
        if let Some(face) = &self.face {
            change["face"] = face.written();
        }
        if let Some(quiet) = &self.quiet {
            change["quiet"] = quiet.as_ref().map_or(Value::Null, Quiet::written);
        }
        if let Some(wakes) = &self.wakes {
            change["wakes"] = wakes.as_ref().map_or(Value::Null, Wakes::written);
        }
        if let Some(entrusted) = &self.entrusted {
            change["entrusted"] = json!(entrusted);
        }
        change
    }
}

/// The hours when only reminders are told, on the wall of a time zone.
#[derive(Clone, Debug, PartialEq)]
pub struct Quiet {
    /// "23:00".
    pub from: String,
    pub to: String,
    pub time_zone: String,
}

/// What waits for the end of the quiet hours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Waits {
    pub count: u64,
    pub until: DateTime<Utc>,
}

impl Settings {
    /// `None` when the server says nothing of them: it knows none.
    pub(super) fn read(value: &Value) -> Option<Self> {
        value.as_object()?;
        let entrusted = value["entrusted"].as_array().into_iter().flatten();
        Some(Self {
            face: Face::read(&value["face"]),
            quiet: Quiet::read(&value["quiet"]),
            wakes: Wakes::read(&value["wakes"]),
            entrusted: entrusted.filter_map(filled).collect(),
        })
    }
}

impl Quiet {
    /// The hours that a client offers, from and to.
    pub const OFFERED: [(&str, &str); 2] = [("23:00", "08:00"), ("22:00", "09:00")];

    pub fn new((from, to): (&str, &str), time_zone: &str) -> Self {
        Self {
            from: from.to_owned(),
            to: to.to_owned(),
            time_zone: time_zone.to_owned(),
        }
    }

    fn read(value: &Value) -> Option<Self> {
        Some(Self {
            from: filled(&value["from"]).filter(|hour| is_hour(hour))?,
            to: filled(&value["to"]).filter(|hour| is_hour(hour))?,
            time_zone: filled(&value["timeZone"])?,
        })
    }

    /// As the contract writes them.
    fn written(&self) -> Value {
        json!({"from": self.from, "to": self.to, "timeZone": self.time_zone})
    }

    /// "23:00 to 08:00".
    pub fn label(&self) -> String {
        format!("{} to {}", self.from, self.to)
    }

    pub fn hours(&self) -> (&str, &str) {
        (&self.from, &self.to)
    }
}

fn is_hour(text: &str) -> bool {
    text.len() == 5 && chrono::NaiveTime::parse_from_str(text, "%H:%M").is_ok()
}

impl Waits {
    /// `None` when nothing waits, or when it is not said until when.
    pub(super) fn read(value: &Value) -> Option<Self> {
        Some(Self {
            count: value["count"].as_u64().filter(|count| *count > 0)?,
            until: parse_time(value["until"].as_str()?)?,
        })
    }

    /// What is said of it, `hour` being the one of this computer: "One thing waits until 08:00."
    pub fn said(&self, hour: &str) -> String {
        match self.count {
            1 => format!("Quiet hours: one thing waits until {hour}."),
            count => format!("Quiet hours: {count} things wait until {hour}."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bot::{Call, State};

    #[test]
    fn the_settings_and_what_waits_are_read_as_the_contract_writes_them() {
        let quiet = json!({"from": "23:00", "to": "08:00", "timeZone": "Europe/Paris"});
        let state = State::read(&json!({"settings": {"quiet": quiet},
            "waits": {"count": 2, "until": "2026-12-27T07:00:00.000Z"}}));
        let state = state.expect("a state");
        let read = state.settings.and_then(|settings| settings.quiet);
        let night = Quiet::new(Quiet::OFFERED[0], "Europe/Paris");
        assert_eq!(read.as_ref(), Some(&night));
        assert_eq!(night.label(), "23:00 to 08:00");
        let waits = state.waits.expect("something waits");
        assert_eq!(
            waits.said("08:00"),
            "Quiet hours: 2 things wait until 08:00."
        );

        let set = |quiet| {
            Call::ChangeSettings(Change {
                quiet,
                ..Change::default()
            })
        };
        let call = set(Some(Some(night)));
        assert_eq!(call.method(), "bot.changeSettings");
        assert_eq!(call.payload(), json!({ "quiet": quiet }));
        assert_eq!(set(Some(None)).payload(), json!({"quiet": null}));
    }

    #[test]
    fn the_entrusted_projects_are_sent_whole() {
        let state = State::read(&json!({"settings": {"entrusted": ["p1", 3, "", "p2"]}}));
        let read = state.and_then(|state| state.settings).expect("settings");
        assert_eq!(read.entrusted, ["p1", "p2"]);
        for entrusted in [vec!["p2".to_owned()], Vec::new()] {
            let payload = json!({ "entrusted": entrusted });
            let change = Change {
                entrusted: Some(entrusted),
                ..Change::default()
            };
            assert!(!change.is_none());
            assert_eq!(Call::ChangeSettings(change).payload(), payload);
        }
    }

    #[test]
    fn a_server_without_settings_is_told_from_one_whose_hours_are_off() {
        let read = |value: Value| State::read(&value).expect("a state").settings;
        assert_eq!(read(json!({})), None);
        assert_eq!(read(json!({"settings": {}})), Some(Settings::default()));
    }

    #[test]
    fn what_is_malformed_is_left_out() {
        for quiet in [
            json!("night"),
            json!({"from": "23:00", "to": "08:00"}),
            json!({"from": "23:00", "to": "25:00", "timeZone": "UTC"}),
            json!({"from": "23:00\u{202e}", "to": "08:00", "timeZone": "UTC"}),
        ] {
            let state = State::read(&json!({"settings": {"quiet": quiet}}));
            let settings = state.expect("a state").settings;
            assert_eq!(settings, Some(Settings::default()), "{quiet}");
        }
        for waits in [
            json!(3),
            json!({"count": 0, "until": "2026-12-27T07:00:00Z"}),
            json!({"count": -1, "until": "2026-12-27T07:00:00Z"}),
            json!({"count": 2, "until": "soon"}),
        ] {
            let state = State::read(&json!({ "waits": waits }));
            assert_eq!(state.expect("a state").waits, None, "{waits}");
        }
    }
}
