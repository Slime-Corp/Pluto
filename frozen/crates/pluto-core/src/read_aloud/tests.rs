//! T3's own cases (`readAloud.test.ts`), and what a server or an older setting can say.

use serde_json::{Value, json};

use super::*;
use crate::voice::{Failure, Reason};

mod answers;
mod spoken;
mod timed;

fn chars(text: &str) -> Vec<char> {
    text.chars().collect()
}

/// Where `word` is in `text`, in characters.
fn find(text: &str, word: &str) -> usize {
    text[..text.find(word).expect(word)].chars().count()
}

fn text(text: &str) -> Part {
    Part::Text(text.into())
}

/// A paragraph drawn as the text `id`.
fn paragraph(id: u64, parts: Vec<Part>) -> Block {
    row(vec![Piece { id, parts }])
}

fn row(pieces: Vec<Piece>) -> Block {
    Block {
        pieces,
        silent: false,
    }
}

fn read(blocks: &[Block]) -> Speech {
    Speech::new(blocks, |_, _| None)
}

fn said(speech: &Speech) -> String {
    speech.text(0..speech.len())
}

#[test]
fn a_design_is_read_by_the_voice_of_the_server_that_reads() {
    let setting = json!({"provider": "elevenlabs", "environmentId": "home", "model": "m",
        "voice": "Ada", "speed": 1.5, "language": "fr"});
    let voice = |setting: &Value| Settings::read(setting).voice_of_a_design("home");
    assert_eq!(
        voice(&setting),
        Some(json!({"provider": "elevenlabs", "model": "m", "voice": "Ada", "language": "fr"}))
    );
    for other in [
        json!({"provider": "system"}),
        json!({"provider": "off"}),
        json!({"provider": "of-a-later-client"}),
        json!({"environmentId": "work"}),
    ] {
        assert_eq!(voice(&Settings::changed(&setting, &other)), None, "{other}");
    }
}
