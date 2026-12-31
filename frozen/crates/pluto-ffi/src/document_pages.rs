//! The place of a document that an answer cites (`pluto_core::document_links`), asked of the server: a
//! page as a picture, for the phone's viewer, or a moment of a recording, with its sound.

use base64::Engine;
use pluto_core::document_links::{self as links, Place, moments};
use pluto_core::protocol::Action;
use serde_json::Value;

use crate::Core;
use crate::session::{Session, sentence};

/// What the keys of its requests start with.
pub const PREFIX: &str = "document-page:";

#[derive(Default)]
pub struct DocumentPages {
    /// The place that was pressed last. A newer one takes its place.
    opening: Option<Opening>,
    /// And its thread.
    shown: Option<(String, Shown)>,
    sent: u64,
}

struct Opening {
    /// Of its request.
    key: String,
    thread: String,
    title: String,
    is_moment: bool,
}

enum Shown {
    Page(DocumentPage),
    Moment(RecordingMoment),
}

/// A page to show, as the server drew it.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DocumentPage {
    /// "Lease.pdf, page 3".
    pub title: String,
    /// A PNG or a JPEG.
    pub picture: Vec<u8>,
}

/// A moment of a recording to show.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RecordingMoment {
    /// "Talk.mp3, 12:34".
    pub title: String,
    /// What is said around it; nothing where it was not heard yet.
    pub lines: Vec<MomentLine>,
    /// An MP3, a minute long at most.
    pub sound: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MomentLine {
    /// "12:34".
    pub at: String,
    pub text: String,
    /// The answer cites it.
    pub cited: bool,
}

fn open(session: &mut Session, thread: &str, link: &Place) {
    let detail = session.state.detail.as_deref();
    let detail = detail.filter(|detail| detail.id() == thread);
    let (capability, method, title, payload, cannot) = match link {
        Place::Page(link) => (
            links::CAPABILITY,
            links::READ,
            link.title(detail),
            link.request(thread),
            "This server cannot show the page of a document.",
        ),
        Place::Moment(link) => (
            moments::CAPABILITY,
            moments::READ,
            link.title(detail),
            link.request(thread),
            "This server cannot give a moment of a recording.",
        ),
    };
    if session.state.config["environment"]["capabilities"][capability] != true {
        return session.show_toast(cannot);
    }
    let pages = &mut session.document_pages;
    pages.sent += 1;
    let key = format!("{PREFIX}{}", pages.sent);
    let sent = session.send(Action::Request {
        key: key.clone(),
        method,
        payload,
    });
    if !sent {
        return session.show_toast(session.not_sent());
    }
    session.show_toast(format!("Opening {title}"));
    session.document_pages.opening = Some(Opening {
        key,
        thread: thread.to_owned(),
        title,
        is_moment: matches!(link, Place::Moment(_)),
    });
    session.document_pages.shown = None;
}

/// Reads what the server gave of the place called `title`.
fn read(title: String, is_moment: bool, answer: &Value) -> Option<Shown> {
    let bytes = |data: String| base64::prelude::BASE64_STANDARD.decode(data).ok();
    if !is_moment {
        let picture = bytes(links::drawn(answer)?)?;
        return Some(Shown::Page(DocumentPage { title, picture }));
    }
    let moment = moments::given(answer)?;
    let line = |line: moments::Line| MomentLine {
        at: line.at,
        text: line.text,
        cited: line.cited,
    };
    Some(Shown::Moment(RecordingMoment {
        title,
        lines: moment.lines.into_iter().map(line).collect(),
        sound: bytes(moment.sound)?,
    }))
}

/// Hears the place asked by `key`.
pub fn answered(session: &mut Session, key: &str, result: &Result<Value, String>) {
    let pages = &mut session.document_pages;
    let Some(opening) = pages.opening.take_if(|opening| opening.key == key) else {
        return;
    };
    let shown = result.as_ref().map_err(|why| sentence(why));
    let shown = shown.and_then(|answer| {
        read(opening.title, opening.is_moment, answer)
            .ok_or_else(|| "The server's answer cannot be read.".into())
    });
    match shown {
        Ok(shown) => pages.shown = Some((opening.thread, shown)),
        Err(why) => session.show_toast(format!("{}: {why}", unopened(opening.is_moment))),
    }
}

fn unopened(is_moment: bool) -> &'static str {
    if is_moment {
        "Could not open the moment"
    } else {
        "Could not open the page"
    }
}

/// The connection is gone, and with it the answer.
pub fn lost(session: &mut Session) {
    if let Some(opening) = session.document_pages.opening.take() {
        let what = unopened(opening.is_moment);
        session.show_toast(format!("{what}: the connection dropped."));
    }
}

#[uniffi::export]
impl Core {
    /// Asks for the page or the moment that a link of an answer of `thread` leads to, for
    /// `take_document_page` or `take_recording_moment`. False for a link to anything else.
    pub fn open_document_place(&self, thread: String, link: String) -> bool {
        let Some(link) = links::place_link(&link) else {
            return false;
        };
        self.update(|app, _| open(&mut app.session, &thread, &link));
        true
    }

    /// The page to show over `thread`, once. What another thread asked for is dropped: it was left.
    pub fn take_document_page(&self, thread: String) -> Option<DocumentPage> {
        match self.take_shown(&thread, false)? {
            Shown::Page(page) => Some(page),
            Shown::Moment(_) => None,
        }
    }

    /// The moment to show over `thread`, once, as [`Core::take_document_page`].
    pub fn take_recording_moment(&self, thread: String) -> Option<RecordingMoment> {
        match self.take_shown(&thread, true)? {
            Shown::Moment(moment) => Some(moment),
            Shown::Page(_) => None,
        }
    }

    /// The thread is out of sight: what it asked for would open late, over something else.
    pub fn leave_document_place(&self) {
        let pages = &mut self.hub.lock().session.document_pages;
        (pages.opening, pages.shown) = (None, None);
    }
}

impl Core {
    fn take_shown(&self, thread: &str, is_moment: bool) -> Option<Shown> {
        let shown = &mut self.hub.lock().session.document_pages.shown;
        let shown = shown.take_if(|(_, shown)| matches!(shown, Shown::Moment(_)) == is_moment)?;
        (shown.0 == thread).then_some(shown.1)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::session::fake_server::{core, online_at};

    const LINK: &str = "files/lease.pdf#page=3&lines=4-9";

    fn toast(core: &Core) -> String {
        let toast = core.hub.lock().session.toast.clone();
        toast.map(|(text, _)| text).unwrap_or_default()
    }

    fn config(shows_pages: bool) -> Value {
        json!({"settings": {},
            "environment": {"capabilities": {"chatsDocumentPage": shows_pages}}})
    }

    #[test]
    fn a_page_that_an_answer_cites_comes_to_the_phone_or_says_why_not() {
        let core = core();
        let server = online_at(&core, "nowhere", config(true));
        server.requests();
        let press = || {
            assert!(core.open_document_place("k".into(), LINK.into()));
            let mut requests = server.requests();
            assert_eq!(requests.len(), 1, "{requests:?}");
            requests.remove(0)
        };
        let (key, method, payload) = press();
        assert_eq!(method, "chats.documentPage");
        let expected =
            json!({"threadId": "k", "path": "files/lease.pdf", "page": 3, "lines": [4, 9]});
        assert_eq!(payload, expected);
        assert_eq!(toast(&core), "Opening lease.pdf, page 3");
        let page = json!({"type": "image/png", "data": "UE5H", "width": 1, "height": 1});
        server.replies(&core, &key, Ok(page.clone()));
        let shown = DocumentPage {
            title: "lease.pdf, page 3".into(),
            picture: b"PNG".into(),
        };
        assert_eq!(core.take_document_page("k".into()), Some(shown));
        assert_eq!(core.take_document_page("k".into()), None);

        // Nor over another chat, opened meanwhile.
        let (key, ..) = press();
        server.replies(&core, &key, Ok(page.clone()));
        assert_eq!(core.take_document_page("other".into()), None);
        assert_eq!(core.take_document_page("k".into()), None);

        // Nor once its chat was left, when that chat is seen again.
        for comes_before in [true, false] {
            let (key, ..) = press();
            if comes_before {
                server.replies(&core, &key, Ok(page.clone()));
            }
            core.leave_document_place();
            if !comes_before {
                server.replies(&core, &key, Ok(page.clone()));
            }
            assert_eq!(core.take_document_page("k".into()), None);
        }

        // The page pressed last is the one that shows.
        let (first, ..) = press();
        let (second, ..) = press();
        server.replies(&core, &first, Ok(page));
        assert_eq!(core.take_document_page("k".into()), None);
        server.replies(
            &core,
            &second,
            Err("This document is no longer in the chat."),
        );
        let why = "Could not open the page: This document is no longer in the chat.";
        assert_eq!(toast(&core), why);
        press();
        server.hangs_up(&core);
        let why = "Could not open the page: the connection dropped.";
        assert_eq!(toast(&core), why);
    }

    #[test]
    fn another_link_is_not_a_page_and_an_older_server_says_so() {
        let core = core();
        let server = online_at(&core, "nowhere", config(false));
        server.requests();
        assert!(!core.open_document_place("k".into(), "https://a.example/a.pdf#page=1".into()));
        assert!(core.open_document_place("k".into(), LINK.into()));
        assert!(server.requests().is_empty());
        let why = "This server cannot show the page of a document.";
        assert_eq!(toast(&core), why);
    }

    #[test]
    fn a_moment_that_an_answer_cites_comes_with_its_sound() {
        let core = core();
        let config = json!({"settings": {},
            "environment": {"capabilities": {"chatsRecordingMoment": true}}});
        let server = online_at(&core, "nowhere", config);
        server.requests();
        let press = || {
            let link = "files/talk.mp3#t=12:34,12:50";
            assert!(core.open_document_place("k".into(), link.into()));
            server.requests().remove(0)
        };
        let (key, method, payload) = press();
        assert_eq!(method, "chats.recordingMoment");
        let expected = json!({"threadId": "k", "path": "files/talk.mp3", "from": 754, "to": 770});
        assert_eq!(payload, expected);
        assert_eq!(toast(&core), "Opening talk.mp3, 12:34");
        let line = json!({"at": 754.2, "text": "In May.", "cited": true});
        let answer = json!({"lines": [line],
            "sound": {"type": "audio/mpeg", "data": "SUQz", "from": 752}});
        server.replies(&core, &key, Ok(answer));
        assert_eq!(core.take_document_page("k".into()), None);
        let shown = RecordingMoment {
            title: "talk.mp3, 12:34".into(),
            lines: vec![MomentLine {
                at: "12:34".into(),
                text: "In May.".into(),
                cited: true,
            }],
            sound: b"ID3".into(),
        };
        assert_eq!(core.take_recording_moment("k".into()), Some(shown));
        assert_eq!(core.take_recording_moment("k".into()), None);
        let (key, ..) = press();
        server.replies(&core, &key, Ok(json!({})));
        let why = "Could not open the moment: The server's answer cannot be read.";
        assert_eq!(toast(&core), why);
    }
}
