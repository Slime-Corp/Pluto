//! A moment of a sound or a video, as the W3C writes one (Media Fragments): `talk.mp3#t=12:34,12:50`.

use serde_json::{Value, json};

use super::{name_in, written};
use crate::model::Detail;

pub const READ: &str = "chats.recordingMoment";
/// A server without it gives no moment.
pub const CAPABILITY: &str = "chatsRecordingMoment";

/// The same as in the server's `documents/kinds.ts`.
const RECORDINGS: [&str; 25] = [
    "mp3", "m4a", "m4b", "aac", "ogg", "oga", "opus", "flac", "wav", "wma", "aif", "aiff", "amr",
    "mka", "weba", "mp4", "m4v", "mov", "mkv", "webm", "avi", "ogv", "mpg", "mpeg", "3gp",
];
/// In seconds: the server reads no longer recording.
const LONGEST: u32 = 24 * 3600;

/// Whether a file is a sound or a video, by its name.
pub fn is_recording(path: &str) -> bool {
    let ending = path.rsplit_once('.').map(|(_, ending)| ending);
    ending.is_some_and(|ending| {
        RECORDINGS
            .iter()
            .any(|known| ending.eq_ignore_ascii_case(known))
    })
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MomentLink {
    /// The recording, as the server names it.
    pub path: String,
    /// In seconds from its start.
    pub from: u32,
    pub to: Option<u32>,
}

impl MomentLink {
    /// The moment that `t` says: `12:34`, `1:02:03`, `754.2`, with an end or without.
    pub(super) fn read(path: String, t: &str) -> Option<Self> {
        let t = t.strip_prefix("npt:").unwrap_or(t);
        let (from, to) = match t.split_once(',') {
            Some((from, to)) => (from, seconds(to)),
            None => (t, None),
        };
        let from = seconds(from)?;
        let to = to.filter(|to| *to > from);
        Some(Self { path, from, to })
    }

    /// What the server is asked, for the chat `thread`.
    pub fn request(&self, thread: &str) -> Value {
        let mut payload = json!({"threadId": thread, "path": self.path, "from": self.from});
        if let Some(to) = self.to {
            payload["to"] = json!(to);
        }
        payload
    }

    /// "Talk.mp3, 12:34", by the name that the owner knows the recording by in the thread of `detail`.
    pub fn title(&self, detail: Option<&Detail>) -> String {
        format!("{}, {}", name_in(&self.path, detail), clock(self.from))
    }

    /// The link again, as [`super::place_link`] reads it.
    pub fn address(&self) -> String {
        let to = self
            .to
            .map_or(String::new(), |to| format!(",{}", clock(to)));
        format!("{}#t={}{to}", written(&self.path), clock(self.from))
    }

    /// Whether `other` begins in this moment.
    pub(crate) fn holds(&self, other: &Self) -> bool {
        (self.from..=self.to.unwrap_or(self.from)).contains(&other.from)
    }
}

/// `12:34` in seconds; what is under a second is left out.
fn seconds(said: &str) -> Option<u32> {
    let whole = said.split_once('.').map_or(said, |(whole, _)| whole);
    let parts = whole.split(':');
    if parts.clone().count() > 3 {
        return None;
    }
    let mut all: u32 = 0;
    for part in parts {
        let digits = !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
        let part: u32 = digits.then(|| part.parse().ok())??;
        all = all.checked_mul(60)?.checked_add(part)?;
    }
    (all <= LONGEST).then_some(all)
}

/// 754 seconds as "12:34".
pub fn clock(seconds: u32) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    match hours {
        0 => format!("{minutes}:{seconds:02}"),
        _ => format!("{hours}:{minutes:02}:{seconds:02}"),
    }
}

/// What the server gives of a moment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moment {
    /// What is said around it, in order; nothing where it was not heard yet.
    pub lines: Vec<Line>,
    /// An MP3 in base64, a minute long at most.
    pub sound: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// "12:34".
    pub at: String,
    pub text: String,
    /// It is of the moment itself.
    pub cited: bool,
}

/// Reads the server's answer; none where it is no moment.
pub fn given(answer: &Value) -> Option<Moment> {
    let sound = answer["sound"]["data"].as_str()?;
    let lines = answer["lines"].as_array()?.iter().filter_map(|line| {
        Some(Line {
            // A number of seconds out of range is brought back into it.
            at: clock(line["at"].as_f64()? as u32),
            text: line["text"].as_str()?.to_owned(),
            cited: line["cited"] == true,
        })
    });
    (!sound.is_empty()).then(|| Moment {
        lines: lines.collect(),
        sound: sound.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::super::{Place, place_link};
    use super::*;

    fn moment(href: &str) -> Option<(String, u32, Option<u32>)> {
        match place_link(href)? {
            Place::Moment(link) => Some((link.path, link.from, link.to)),
            Place::Page(link) => panic!("{link:?} is no moment"),
        }
    }

    #[test]
    fn a_moment_is_read_from_its_link() {
        let read = |t: &str| moment(&format!("a.mp3#t={t}")).map(|(_, from, to)| (from, to));
        assert_eq!(read("12:34"), Some((754, None)));
        assert_eq!(read("12:34,12:50"), Some((754, Some(770))));
        assert_eq!(read("1:02:03"), Some((3723, None)));
        assert_eq!(read("754"), Some((754, None)));
        assert_eq!(read("754.9,npt"), Some((754, None)));
        assert_eq!(read("npt:0:05,0:05"), Some((5, None)));
        assert_eq!(read("90:00"), Some((5_400, None)));
        for none in [
            "",
            ":",
            "1:",
            "x",
            "-3",
            "+3",
            "1:2:3:4",
            "24:00:01",
            "99999999999",
            ",5",
        ] {
            assert_eq!(read(none), None, "{none}");
        }
        let link = "files/r%C3%A9union%20%281%29.M4A#t=1:10,1:13";
        let path = "files/réunion (1).M4A".to_owned();
        assert_eq!(moment(link), Some((path, 70, Some(73))));
        assert_eq!(
            place_link(link).map(|link| link.address()).as_deref(),
            Some(link)
        );
        for other in [
            "https://a.example/a.mp3#t=3",
            "a.mp3",
            "a.mp3#page=3",
            ".mp3#t=1",
            "a.txt#t=1",
        ] {
            assert_eq!(place_link(other), None, "{other}");
        }
    }

    #[test]
    fn a_moment_is_asked_of_the_server_and_read_from_its_answer() {
        let Some(Place::Moment(link)) = place_link("a.mp3#t=12:34,12:50") else {
            panic!("a moment");
        };
        let asked = json!({"threadId": "t", "path": "a.mp3", "from": 754, "to": 770});
        assert_eq!(link.request("t"), asked);
        assert_eq!(link.title(None), "a document, 12:34");
        let line = json!({"at": 754.6, "text": "The refund comes in May.", "cited": true});
        let answer = json!({"lines": [line, {"at": "x"}], "sound": {"data": "SUQz", "from": 752}});
        let read = given(&answer).expect("a moment");
        assert_eq!(read.lines.len(), 1);
        assert_eq!(
            (read.lines[0].at.as_str(), read.lines[0].cited),
            ("12:34", true)
        );
        assert_eq!(read.sound, "SUQz");
        for none in [json!({}), json!({"lines": [], "sound": {"data": ""}})] {
            assert_eq!(given(&none), None);
        }
    }
}
