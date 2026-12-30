//! The page of a document that an answer cites (`pluto_core::document_links`), asked of the server
//! as a picture, for the phone's viewer.

use base64::Engine;
use pluto_core::document_links::{self as links, PageLink};
use pluto_core::protocol::Action;
use serde_json::Value;

use crate::Core;
use crate::session::{Session, sentence};

/// What the keys of its requests start with.
pub const PREFIX: &str = "document-page:";

#[derive(Default)]
pub struct DocumentPages {
    /// The page that was pressed last. A newer one takes its place.
    opening: Option<Opening>,
    /// And its thread.
    shown: Option<(String, DocumentPage)>,
    sent: u64,
}

struct Opening {
    /// Of its request.
    key: String,
    thread: String,
    title: String,
}

/// A page to show, as the server drew it.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DocumentPage {
    /// "Lease.pdf, page 3".
    pub title: String,
    /// A PNG or a JPEG.
    pub picture: Vec<u8>,
}

fn open(session: &mut Session, thread: &str, link: &PageLink) {
    if session.state.config["environment"]["capabilities"][links::CAPABILITY] != true {
        return session.show_toast("This server cannot show the page of a document.");
    }
    let detail = session.state.detail.as_deref();
    let title = link.title(detail.filter(|detail| detail.id() == thread));
    let pages = &mut session.document_pages;
    pages.sent += 1;
    let key = format!("{PREFIX}{}", pages.sent);
    let sent = session.send(Action::Request {
        key: key.clone(),
        method: links::READ,
        payload: link.request(thread),
    });
    if !sent {
        return session.show_toast(session.not_sent());
    }
    session.show_toast(format!("Opening {title}"));
    session.document_pages.opening = Some(Opening {
        key,
        thread: thread.to_owned(),
        title,
    });
    session.document_pages.shown = None;
}

/// Hears the page asked by `key`.
pub fn answered(session: &mut Session, key: &str, result: &Result<Value, String>) {
    let pages = &mut session.document_pages;
    let Some(opening) = pages.opening.take_if(|opening| opening.key == key) else {
        return;
    };
    let picture = result.as_ref().map_err(|why| sentence(why));
    let picture = picture.and_then(|answer| {
        let data = links::drawn(answer);
        let bytes = data.and_then(|data| base64::prelude::BASE64_STANDARD.decode(data).ok());
        bytes.ok_or_else(|| "The server's answer cannot be read.".into())
    });
    match picture {
        Ok(picture) => {
            let title = opening.title;
            pages.shown = Some((opening.thread, DocumentPage { title, picture }));
        }
        Err(why) => session.show_toast(format!("Could not open the page: {why}")),
    }
}

/// The connection is gone, and with it the answer.
pub fn lost(session: &mut Session) {
    if session.document_pages.opening.take().is_some() {
        session.show_toast("Could not open the page: the connection dropped.");
    }
}

#[uniffi::export]
impl Core {
    /// Asks for the page that a link of an answer of `thread` leads to, for `take_document_page`.
    /// False for a link to anything else.
    pub fn open_document_page(&self, thread: String, link: String) -> bool {
        let Some(link) = links::page_link(&link) else {
            return false;
        };
        self.update(|app, _| open(&mut app.session, &thread, &link));
        true
    }

    /// The page to show over `thread`, once. One that another thread asked for is dropped: it was left.
    pub fn take_document_page(&self, thread: String) -> Option<DocumentPage> {
        let shown = self.hub.lock().session.document_pages.shown.take();
        shown.filter(|(of, _)| *of == thread).map(|(_, page)| page)
    }

    /// The thread is out of sight: the page that it asked for would open late, over something else.
    pub fn leave_document_page(&self) {
        let pages = &mut self.hub.lock().session.document_pages;
        (pages.opening, pages.shown) = (None, None);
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
            assert!(core.open_document_page("k".into(), LINK.into()));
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
            core.leave_document_page();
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
        assert!(!core.open_document_page("k".into(), "https://a.example/a.pdf#page=1".into()));
        assert!(core.open_document_page("k".into(), LINK.into()));
        assert!(server.requests().is_empty());
        let why = "This server cannot show the page of a document.";
        assert_eq!(toast(&core), why);
    }
}
