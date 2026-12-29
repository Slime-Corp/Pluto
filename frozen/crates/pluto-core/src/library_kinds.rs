//! The Library's kinds (docs/library.md): what an agent can be asked to draw, in the owner's order,
//! and what a client asks of the server that keeps them. `sheet` is the sentence that a design is
//! asked with, `drawers` those who can be asked for an image, and `draft` a kind of the owner's own.
//!
//! The server sends the whole state again at each change. A client names no kind itself: one that
//! this version never heard of shows as any other, and one drawn on a sheet that it does not know
//! is drawn on a screen.

pub mod draft;
pub mod drawers;
pub mod sheet;

use std::collections::HashSet;

use serde_json::{Value, json};

use crate::forge::{filled, one_line};
use drawers::Drawers;

/// The capability of a server that keeps the kinds.
pub const CAPABILITY: &str = "libraryKinds";
/// The stream of the whole state.
pub const SUBSCRIBE: &str = "libraryKinds.subscribe";

/// `LibraryKindsState`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// In the owner's order.
    pub row: Vec<Kind>,
    /// Those taken off the row, which can be put back.
    pub off: Vec<Kind>,
    /// The ids of the row in the order of a phone.
    phone: Vec<String>,
    pub shapes: Vec<Shape>,
    /// Who can be asked for a kind that is drawn.
    pub drawers: Drawers,
    /// Why the row cannot be changed, or is not the one it was, in the server's words.
    pub problem: Option<String>,
}

/// Something that can be asked for: "Website", "Slides".
#[derive(Clone, Debug, PartialEq)]
pub struct Kind {
    pub id: String,
    pub name: String,
    /// How the sheet's sentence begins: "A website".
    pub called: String,
    /// The id of one of the state's shapes.
    pub shape: String,
    /// An example of what to ask; empty when there is none.
    pub hint: String,
    /// What the agent must keep in mind each time; empty when there is nothing.
    pub rule: String,
    /// What it can be made for; the first is proposed.
    pub sizes: Vec<Size>,
    /// What it asks beside its size and its look.
    pub choices: Vec<Asks>,
    /// The sheet's sentence, when it is not "A website for every screen, with its own look".
    pub sentence: Vec<Said>,
    /// An agent's own tool draws it: one of the state's drawers is asked.
    pub is_drawn: bool,
    /// The owner made it.
    pub own: bool,
}

/// What a kind asks beside its size and its look: "one version" or "three versions".
#[derive(Clone, Debug, PartialEq)]
pub struct Asks {
    pub id: String,
    /// "How many versions".
    pub name: String,
    /// The first is proposed.
    pub options: Vec<Named>,
}

/// An option of [`Asks`].
#[derive(Clone, Debug, PartialEq)]
pub struct Named {
    pub id: String,
    pub name: String,
}

/// A piece of the sentence that a kind has of its own.
#[derive(Clone, Debug, PartialEq)]
pub enum Said {
    Text(String),
    /// `size`, `look`, or the id of one of the kind's choices.
    Choice(String),
}

/// "every screen", as in "A website for every screen".
#[derive(Clone, Debug, PartialEq)]
pub struct Size {
    pub id: String,
    pub name: String,
    /// The shape that the sheet takes with it, when it is not the kind's.
    pub shape: Option<String>,
    /// Engines offered for this use when local plugins apply; the first is the Settings default.
    pub engines: Vec<Named>,
    /// A voice reads in it, which may cost the owner money: the one that reads answers is sent.
    pub needs_voice: bool,
}

/// A sheet that a kind is drawn on: how it reads in "drawn on …", and its proportions.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub id: String,
    pub name: String,
    pub width: f32,
    pub height: f32,
}

/// Which way a kind moves in the row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Left,
    Right,
}

impl State {
    /// `None` for what is no state at all. In one, what cannot be read is left out, and the rest
    /// shows.
    pub fn read(value: &Value) -> Option<Self> {
        value["row"].as_array()?;
        let mut known = HashSet::new();
        let mut kinds = |list: &Value| {
            let mut kinds = read_each(list, Kind::read);
            kinds.retain(|kind| known.insert(kind.id.clone()));
            kinds
        };
        Some(Self {
            row: kinds(&value["row"]),
            off: kinds(&value["off"]),
            phone: read_each(&value["phone"], filled),
            shapes: read_each(&value["shapes"], Shape::read),
            drawers: Drawers::read(&value["drawers"]),
            problem: filled(&value["problem"]).map(|problem| one_line(&problem)),
        })
    }

    /// The kind `id`, on the row or taken off.
    pub fn kind(&self, id: &str) -> Option<&Kind> {
        self.row.iter().chain(&self.off).find(|kind| kind.id == id)
    }

    /// The row in the order of a phone. One that the server left out of that order comes last.
    pub fn on_a_phone(&self) -> Vec<&Kind> {
        let place = |kind: &&Kind| self.phone.iter().position(|id| *id == kind.id);
        let mut row: Vec<&Kind> = self.row.iter().collect();
        row.sort_by_key(|kind| place(kind).unwrap_or(usize::MAX));
        row
    }

    /// The sheet of `kind`: a screen when the server names one that it does not describe.
    pub fn shape_of(&self, kind: &Kind) -> Shape {
        self.shape_named(&kind.shape)
    }

    fn shape_named(&self, id: &str) -> Shape {
        let shape = self.shapes.iter().find(|shape| shape.id == id);
        shape.cloned().unwrap_or_else(|| Shape {
            id: "wide".into(),
            name: "a screen".into(),
            width: 160.0,
            height: 100.0,
        })
    }

    /// The change that moves `id` by one place; `None` at the end of the row.
    pub fn step(&self, id: &str, way: Way) -> Option<Call> {
        let place = self.row.iter().position(|kind| kind.id == id)?;
        let before = match way {
            Way::Left => Some(self.row.get(place.checked_sub(1)?)?),
            Way::Right => {
                self.row.get(place + 1)?;
                self.row.get(place + 2)
            }
        };
        Some(Call::Move {
            id: id.to_owned(),
            before: before.map(|kind| kind.id.clone()),
        })
    }

    /// The change that puts `id` back where it is now, once it is taken off.
    pub fn back_in_place(&self, id: &str) -> Option<Call> {
        let place = self.row.iter().position(|kind| kind.id == id)?;
        Some(Call::PutBack {
            id: id.to_owned(),
            before: self.row.get(place + 1).map(|kind| kind.id.clone()),
        })
    }
}

/// What `read` makes of each thing of a list.
fn read_each<T>(list: &Value, read: impl Fn(&Value) -> Option<T>) -> Vec<T> {
    let list = list.as_array().into_iter().flatten();
    list.filter_map(read).collect()
}

/// The text of `value` on one line, empty when there is none.
fn line(value: &Value) -> String {
    one_line(value.as_str().unwrap_or_default())
}

impl Kind {
    fn read(value: &Value) -> Option<Self> {
        let id = filled(&value["id"])?;
        let or_else = |text: String, other: &str| match text.is_empty() {
            true => other.to_owned(),
            false => text,
        };
        let name = or_else(line(&value["name"]), &one_line(&id));
        Some(Self {
            called: or_else(line(&value["called"]), &name),
            shape: line(&value["shape"]),
            hint: line(&value["hint"]),
            rule: line(&value["rule"]),
            sizes: read_each(&value["sizes"], Size::read),
            choices: read_each(&value["choices"], Asks::read),
            sentence: read_each(&value["sentence"], Said::read),
            is_drawn: value["isDrawn"] == true,
            own: value["own"] == true,
            id,
            name,
        })
    }
}

impl Kind {
    fn asks(&self, id: &str) -> Option<&Asks> {
        self.choices.iter().find(|asks| asks.id == id)
    }
}

impl Size {
    fn read(value: &Value) -> Option<Self> {
        let id = filled(&value["id"])?;
        let name = one_line(&filled(&value["name"])?);
        let shape = filled(&value["shape"]);
        let engines = read_each(&value["engines"], |engine| {
            let id = filled(&engine["id"])?;
            let name = one_line(&filled(&engine["name"]).unwrap_or_else(|| id.clone()));
            Some(Named { id, name })
        });
        Some(Self {
            id,
            name,
            shape,
            engines,
            needs_voice: value["needsVoice"] == true,
        })
    }
}

impl Asks {
    /// One without an option asks nothing.
    fn read(value: &Value) -> Option<Self> {
        let id = filled(&value["id"])?;
        let named = |option: &Value| {
            let id = filled(&option["id"])?;
            let name = one_line(&filled(&option["name"]).unwrap_or_else(|| id.clone()));
            Some(Named { id, name })
        };
        let options = read_each(&value["options"], named);
        let name = filled(&value["name"]).unwrap_or_else(|| "What to make".into());
        (!options.is_empty()).then(|| Self {
            name: one_line(&name),
            options,
            id,
        })
    }
}

impl Said {
    fn read(value: &Value) -> Option<Self> {
        let choice = filled(&value["choice"]).map(Self::Choice);
        // The spaces at its ends part it from the words to choose.
        choice.or_else(|| {
            let text = value["text"].as_str()?;
            let plain = |c: char| if c.is_whitespace() { ' ' } else { c };
            Some(Self::Text(text.chars().map(plain).collect()))
        })
    }
}

impl Shape {
    fn read(value: &Value) -> Option<Self> {
        let side = |side: &Value| {
            let side = side.as_f64()? as f32;
            (side.is_finite() && side > 0.0).then_some(side)
        };
        Some(Self {
            id: filled(&value["id"])?,
            name: one_line(&filled(&value["name"])?),
            width: side(&value["width"])?,
            height: side(&value["height"])?,
        })
    }
}

/// A change to the row. Each is answered once; a refusal is said as the server wrote it.
#[derive(Clone, Debug, PartialEq)]
pub enum Call {
    Add {
        name: String,
        shape: String,
        rule: String,
    },
    /// Changes what is not `None`.
    Change {
        id: String,
        name: Option<String>,
        shape: Option<String>,
        rule: Option<String>,
    },
    /// Before the kind of that id, or at the end.
    Move {
        id: String,
        before: Option<String>,
    },
    TakeOff {
        id: String,
    },
    PutBack {
        id: String,
        before: Option<String>,
    },
}

impl Call {
    pub fn method(&self) -> &'static str {
        match self {
            Self::Add { .. } => "libraryKinds.add",
            Self::Change { .. } => "libraryKinds.change",
            Self::Move { .. } => "libraryKinds.move",
            Self::TakeOff { .. } => "libraryKinds.takeOff",
            Self::PutBack { .. } => "libraryKinds.putBack",
        }
    }

    pub fn payload(&self) -> Value {
        match self {
            Self::Add { name, shape, rule } => json!({"name": name, "shape": shape, "rule": rule}),
            Self::Change {
                id,
                name,
                shape,
                rule,
            } => {
                let mut payload = json!({"id": id});
                for (field, value) in [("name", name), ("shape", shape), ("rule", rule)] {
                    if let Some(value) = value {
                        payload[field] = json!(value);
                    }
                }
                payload
            }
            Self::Move { id, before } | Self::PutBack { id, before } => {
                json!({"id": id, "before": before})
            }
            Self::TakeOff { id } => json!({"id": id}),
        }
    }
}

#[cfg(test)]
pub(crate) mod testing {
    use serde_json::{Value, json};

    use super::State;

    /// Three kinds on the row and one taken off, as the contract writes them.
    pub(crate) fn told() -> Value {
        let screens = json!([{"id": "every-screen", "name": "every screen"},
            {"id": "desktop-alone", "name": "a desktop alone"}]);
        json!({
            "row": [
                {"id": "website", "name": "Website", "called": "A website", "shape": "wide",
                    "hint": "A page for the release", "rule": "", "sizes": screens, "own": false},
                {"id": "slides", "name": "Slides", "called": "Slides", "shape": "slide",
                    "hint": "The quarter in eight slides", "rule": "",
                    "sizes": [{"id": "slide-16-9", "name": "a 16:9 screen"}], "own": false},
                {"id": "mine", "name": "Menu", "called": "A menu", "shape": "page", "hint": "",
                    "rule": "Prices on the right.",
                    "sizes": [{"id": "a4", "name": "A4 paper"}], "own": true},
            ],
            "off": [{"id": "poster", "name": "Poster", "called": "A poster", "shape": "page",
                "hint": "An evening of short films", "rule": "It is printed.",
                "sizes": [{"id": "a4", "name": "A4 paper"}], "own": false}],
            "phone": ["slides", "website", "mine"],
            "shapes": [
                {"id": "wide", "name": "a screen", "width": 160, "height": 100},
                {"id": "slide", "name": "a slide", "width": 160, "height": 90},
                {"id": "page", "name": "a page", "width": 100, "height": 141},
            ],
        })
    }

    /// The same with an image, and those who draw it.
    pub(crate) fn with_images() -> State {
        let mut told = told();
        let row = told["row"].as_array_mut().expect("a row");
        row.push(
            json!({"id": "image", "name": "Image", "called": "An image", "shape": "wide",
            "hint": "A cover", "rule": "", "own": false, "isDrawn": true,
            "sizes": [{"id": "image-wide", "name": "wide", "shape": "wide"},
                {"id": "image-page", "name": "page", "shape": "page"}],
            "choices": [{"id": "versions", "name": "How many versions", "options": [
                {"id": "one", "name": "one version"}, {"id": "three", "name": "three versions"}]}],
            "sentence": [{"text": "A "}, {"choice": "size"}, {"text": " image, with "},
                {"choice": "look"}, {"text": ", in "}, {"choice": "versions"}]}),
        );
        let effort = json!({"id": "effort", "label": "Reasoning", "type": "select", "options": [
            {"id": "low", "label": "Low"}, {"id": "high", "label": "High", "isDefault": true}]});
        let fast = json!({"id": "fast", "label": "Fast mode", "type": "boolean"});
        told["drawers"] = json!({
            "agents": [
                {"instanceId": "codex", "name": "Codex", "tool": "GPT Image",
                    "account": "ChatGPT Pro",
                    "models": [{"slug": "gpt-6.3-astra", "name": "GPT-6.3 Astra"},
                        {"slug": "gpt-6.2-sol", "name": "GPT-6.2 Sol"}],
                    "limit": {"text": "The plan has no image left.",
                        "resetsAt": "2026-12-29T13:00:00.000Z"}},
                {"instanceId": "antigravity", "name": "Antigravity", "tool": "Nano Banana",
                    "models": [{"slug": "gemini-neon", "name": "Gemini Neon",
                        "capabilities": {"optionDescriptors": [effort, fast]}}]},
                {"instanceId": "bare", "name": "Without a model", "models": []},
            ],
            "proposed": {"instanceId": "antigravity", "model": "gemini-neon",
                "options": [{"id": "effort", "value": "high"}]},
        });
        State::read(&told).expect("a state")
    }

    pub(crate) fn state() -> State {
        State::read(&told()).expect("a state")
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{state, told};
    use super::*;

    fn ids<'a>(kinds: impl IntoIterator<Item = &'a Kind>) -> Vec<&'a str> {
        kinds.into_iter().map(|kind| kind.id.as_str()).collect()
    }

    #[test]
    fn the_state_is_read_as_the_contract_writes_it() {
        let state = state();
        assert_eq!(ids(&state.row), ["website", "slides", "mine"]);
        assert_eq!(ids(&state.off), ["poster"]);
        assert_eq!(ids(state.on_a_phone()), ["slides", "website", "mine"]);
        let slides = state.kind("slides").expect("the slides");
        assert_eq!(slides.called, "Slides");
        assert_eq!(state.shape_of(slides).name, "a slide");
        assert!(state.kind("mine").is_some_and(|kind| kind.own));
        assert!(state.kind("poster").is_some(), "one taken off is known");
        assert_eq!(state.problem, None);
    }

    #[test]
    fn what_a_later_server_adds_shows_all_the_same() {
        let mut told = told();
        let row = told["row"].as_array_mut().expect("a row");
        row.push(json!({"id": "hologram", "name": "Hologram", "shape": "cube", "new": 1}));
        row.push(json!({"id": "bare"}));
        row.push(json!({"name": "Without an id"}));
        row.push(json!("no kind at all"));
        row.push(json!({"id": "slides", "name": "Twice"}));
        told["problem"] = json!("It was\nset aside.");
        let state = State::read(&told).expect("a state");
        let shown = ["website", "slides", "mine", "hologram", "bare"];
        assert_eq!(ids(&state.row), shown);
        assert_eq!(
            ids(state.on_a_phone()),
            ["slides", "website", "mine", "hologram", "bare"],
            "what the phone's order leaves out comes last"
        );
        let hologram = state.kind("hologram").expect("shown");
        assert_eq!(hologram.called, "Hologram");
        assert_eq!(state.shape_of(hologram).name, "a screen");
        assert_eq!(state.kind("bare").expect("shown").name, "bare");
        assert_eq!(state.problem.as_deref(), Some("It was set aside."));
        for none in [json!(null), json!([]), json!({}), json!({"row": "x"})] {
            assert_eq!(State::read(&none), None, "{none}");
        }
    }

    #[test]
    fn a_kind_moves_by_one_place_and_stops_at_the_ends() {
        let state = state();
        let before = |id: &str, way| {
            state.step(id, way).map(|call| match call {
                Call::Move { before, .. } => before,
                other => panic!("{other:?}"),
            })
        };
        assert_eq!(before("website", Way::Left), None);
        assert_eq!(before("slides", Way::Left), Some(Some("website".into())));
        assert_eq!(before("website", Way::Right), Some(Some("mine".into())));
        assert_eq!(before("slides", Way::Right), Some(None), "to the end");
        assert_eq!(before("mine", Way::Right), None);
        assert_eq!(before("poster", Way::Left), None, "it is off the row");
    }

    #[test]
    fn what_is_taken_off_goes_back_where_it_was() {
        let state = state();
        let back = |id: &str| state.back_in_place(id).map(|call| call.payload());
        assert_eq!(
            back("website"),
            Some(json!({"id": "website", "before": "slides"}))
        );
        assert_eq!(back("mine"), Some(json!({"id": "mine", "before": null})));
        assert_eq!(back("poster"), None);
    }

    #[test]
    fn a_change_says_only_what_changes() {
        let change = Call::Change {
            id: "mine".into(),
            name: Some("Card".into()),
            shape: None,
            rule: Some(String::new()),
        };
        assert_eq!(change.method(), "libraryKinds.change");
        assert_eq!(
            change.payload(),
            json!({"id": "mine", "name": "Card", "rule": ""})
        );
    }
}
