//! The Bot's face: the name and the colour that the owner gave it, and what its eyes say of how it
//! is. Drawn in `docs/design/desktop/parts/bot.js`; each app paints it with these.

use serde_json::{Value, json};

use super::State;
use crate::forge::{filled, one_line, words};
use crate::notifications::Status;
use crate::undrawn::parts;

/// What it is called until the owner names it.
pub const NAME: &str = "Bot";
/// The longest name that the server takes, in characters.
pub const LONGEST_NAME: usize = 24;

words! {
    /// Of its face. One that this version does not know is drawn white, and kept.
    Colour {
        White = "white",
        Black = "black",
        Yellow = "yellow",
        Orange = "orange",
        Pink = "pink",
        Violet = "violet",
        Blue = "blue",
        Green = "green",
    }
}

impl Colour {
    /// In the order that they are offered.
    pub const ALL: [Self; 8] = [
        Self::White,
        Self::Black,
        Self::Yellow,
        Self::Orange,
        Self::Pink,
        Self::Violet,
        Self::Blue,
        Self::Green,
    ];

    pub fn label(&self) -> &str {
        match self {
            Self::White => "White",
            Self::Black => "Black",
            Self::Yellow => "Yellow",
            Self::Orange => "Orange",
            Self::Pink => "Pink",
            Self::Violet => "Violet",
            Self::Blue => "Blue",
            Self::Green => "Green",
            Self::Unknown(word) => word,
        }
    }

    /// Of the moon, in sRGB.
    pub fn ball(&self) -> [u8; 3] {
        match self {
            Self::White | Self::Unknown(_) => [0xf2, 0xf4, 0xf8],
            Self::Black => [0x45, 0x47, 0x4c],
            Self::Yellow => [0xff, 0xd2, 0x1f],
            Self::Orange => [0xfc, 0x98, 0x4c],
            Self::Pink => [0xf8, 0x93, 0xbc],
            Self::Violet => [0xb9, 0x95, 0xf6],
            Self::Blue => [0x67, 0xb0, 0xf9],
            Self::Green => [0x67, 0xd2, 0x83],
        }
    }

    /// Of its eyes, in sRGB.
    pub fn eyes(&self) -> [u8; 3] {
        match self {
            Self::Black => [0xff; 3],
            _ => [0x16; 3],
        }
    }
}

/// `BotFace`: what the owner chose of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    /// None: it is called [`NAME`].
    pub name: Option<String>,
    pub colour: Colour,
}

impl Default for Face {
    fn default() -> Self {
        Self {
            name: None,
            colour: Colour::White,
        }
    }
}

/// What to change of it: what is `None` stays as it is.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FaceChange {
    /// `Some(None)` takes the owner's away.
    pub name: Option<Option<String>>,
    pub colour: Option<Colour>,
}

impl FaceChange {
    pub fn is_none(&self) -> bool {
        *self == Self::default()
    }

    /// As the contract writes it.
    pub(super) fn written(&self) -> Value {
        let mut face = json!({});
        if let Some(name) = &self.name {
            face["name"] = json!(name.as_deref().unwrap_or_default());
        }
        if let Some(colour) = &self.colour {
            face["colour"] = json!(colour.word());
        }
        face
    }
}

/// `typed` as the server keeps it: on one line, without what a screen does not draw. `None` is the
/// name that it has by itself; an error says why the server would refuse it.
pub fn name_of(typed: &str) -> Result<Option<String>, &'static str> {
    let is_blank = |c: char| match c {
        '\n' | '\r' | '\t' => true,
        // The server takes the other separators away.
        '\u{2028}' | '\u{2029}' => false,
        c => c.is_whitespace() && !c.is_control(),
    };
    let blank = |c: char| if is_blank(c) { ' ' } else { c };
    let line: String = typed.chars().map(blank).collect();
    let drawn = parts(&line).into_iter().filter(|(_, hidden)| !hidden);
    let drawn: String = drawn.map(|(part, _)| part).collect();
    let name = drawn.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.chars().count() > LONGEST_NAME {
        return Err("A name has 24 characters at most.");
    }
    Ok((!name.is_empty() && name != NAME).then_some(name))
}

impl Face {
    /// `None` when the server says nothing of it: its Bot has none.
    pub(super) fn read(value: &Value) -> Option<Self> {
        value.as_object()?;
        Some(Self {
            name: filled(&value["name"])
                .map(|name| one_line(&name))
                .filter(|name| !name.is_empty() && name != NAME),
            colour: filled(&value["colour"]).map_or(Colour::White, |word| Colour::of(&word)),
        })
    }
}

/// How it is, which its eyes say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    /// Nothing asks for the owner.
    Watch,
    /// Something waits to be read or answered.
    Tell,
    /// It is paused, or not met yet.
    Sleep,
    /// It answers.
    Think,
    /// For a moment, after what the owner did.
    Joy,
}

impl State {
    fn own_name(&self) -> Option<&str> {
        self.settings.as_ref()?.face.as_ref()?.name.as_deref()
    }

    /// "Bot", or the name that the owner gave it.
    pub fn name(&self) -> &str {
        self.own_name().unwrap_or(NAME)
    }

    /// The same at the head of a sentence: "The Bot".
    pub fn says(&self) -> &str {
        self.own_name().unwrap_or("The Bot")
    }

    /// The same within a sentence: "the Bot".
    pub fn within(&self) -> &str {
        self.own_name().unwrap_or("the Bot")
    }

    pub fn colour(&self) -> Colour {
        let face = self.settings.as_ref().and_then(|own| own.face.as_ref());
        face.map_or(Colour::White, |face| face.colour.clone())
    }

    /// `talk`: how its conversation is.
    pub fn mood(&self, talk: Status) -> Mood {
        let waits = self.asks().iter().any(|ask| !ask.doing);
        match () {
            () if self.paused || self.unmet => Mood::Sleep,
            () if matches!(talk, Status::Approval | Status::Input) => Mood::Tell,
            () if talk == Status::Working => Mood::Think,
            () if waits || self.unread() > 0 => Mood::Tell,
            () => Mood::Watch,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bot::Call;
    use crate::bot::settings::Change;

    fn state(value: Value) -> State {
        State::read(&value).expect("a state")
    }

    fn with_face(face: Value) -> State {
        state(json!({"settings": {"face": face}}))
    }

    #[test]
    fn the_name_and_the_colour_are_read_and_said() {
        let named = with_face(json!({"name": "Nova", "colour": "violet"}));
        assert_eq!(
            (named.name(), named.says(), named.within(), named.colour()),
            ("Nova", "Nova", "Nova", Colour::Violet)
        );
        for face in [json!({}), json!({"name": " "}), json!({"name": "Bot"})] {
            let first = with_face(face);
            assert_eq!(
                (first.name(), first.says(), first.within(), first.colour()),
                ("Bot", "The Bot", "the Bot", Colour::White)
            );
        }
    }

    #[test]
    fn a_server_that_gives_it_no_face_is_told_from_one_that_does() {
        let face = |value: Value| state(value).settings.and_then(|own| own.face);
        assert_eq!(face(json!({"settings": {}})), None);
        assert_eq!(
            face(json!({"settings": {"face": {}}})),
            Some(Face::default())
        );
        assert_eq!(state(json!({})).name(), "Bot");
    }

    #[test]
    fn a_colour_of_a_later_server_is_kept_and_drawn_white() {
        let later = with_face(json!({"colour": "teal"}));
        assert_eq!(later.colour().ball(), Colour::White.ball());
        assert_eq!(later.colour().word(), "teal");
    }

    #[test]
    fn only_what_changes_is_sent() {
        let sent = |name: Option<Option<&str>>, colour| {
            let name = name.map(|name| name.map(str::to_owned));
            let change = Change {
                face: Some(FaceChange { name, colour }),
                ..Change::default()
            };
            Call::ChangeSettings(change).payload()
        };
        assert_eq!(
            sent(Some(Some("Nova")), None),
            json!({"face": {"name": "Nova"}})
        );
        assert_eq!(sent(Some(None), None), json!({"face": {"name": ""}}));
        assert_eq!(
            sent(None, Some(Colour::Pink)),
            json!({"face": {"colour": "pink"}})
        );
    }

    /// The server counts what it keeps, not what was typed.
    #[test]
    fn a_name_is_counted_as_it_is_kept() {
        let kept = |typed| name_of(typed).map(|name| name.unwrap_or_default());
        assert_eq!(
            kept("Ada   Lovelace\n the   First\u{202e}"),
            Ok("Ada Lovelace the First".into())
        );
        assert_eq!(
            kept("Ada\u{2028}Love\u{85}lace\u{a0}I"),
            Ok("AdaLovelace I".into())
        );
        for first in ["", "  \u{200b} ", " Bot "] {
            assert_eq!(name_of(first), Ok(None), "{first:?}");
        }
        let longest = "é".repeat(LONGEST_NAME);
        assert_eq!(kept(&longest), Ok(longest.clone()));
        assert!(name_of(&format!("{longest}é")).is_err());
    }

    #[test]
    fn every_colour_offered_is_one_of_the_contract() {
        for colour in Colour::ALL {
            assert_eq!(Colour::of(colour.word()), colour);
        }
    }

    #[test]
    fn its_eyes_say_how_it_is() {
        let notice = json!({"id": "n", "seq": 1, "kind": "page", "title": "A page"});
        let ask = json!({"id": "a", "act": {"type": "note", "text": "x"}, "why": "w"});
        let (rests, answers) = (Status::Ready, Status::Working);
        for (value, talk, mood) in [
            (json!({}), rests, Mood::Watch),
            (json!({}), answers, Mood::Think),
            (json!({}), Status::Input, Mood::Tell),
            (json!({"notices": [notice]}), rests, Mood::Tell),
            (
                json!({"notices": [notice], "readThrough": 1}),
                rests,
                Mood::Watch,
            ),
            (json!({"asks": [ask]}), rests, Mood::Tell),
            (json!({"notices": [notice]}), answers, Mood::Think),
            (
                json!({"notices": [notice], "paused": true}),
                answers,
                Mood::Sleep,
            ),
            (json!({"unmet": true}), rests, Mood::Sleep),
        ] {
            assert_eq!(state(value.clone()).mood(talk), mood, "{value}");
        }
    }
}
