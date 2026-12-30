//! The page of a document that an answer cites, over the window as a picture
//! (`pluto_core::document_links`): the server draws it, its passage marked.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui;
use pluto_core::document_links::{self as links, PageLink};
use serde_json::Value;

use crate::app::App;
use crate::ui::toasts::{Kind, Toast};
use crate::ui::{attachments, lightbox};

/// What the keys of its requests start with; the number of the press follows.
const PREFIX: &str = "document-page:";

#[derive(Default)]
pub(crate) struct DocumentPages {
    pressed: u64,
    opening: Option<Opening>,
}

/// The page that was pressed last. A newer one takes its place.
struct Opening {
    key: String,
    thread: String,
    title: String,
    /// The notice that says that it comes: a page may wait for another work of the server's.
    notice: u64,
    state: State,
}

impl DocumentPages {
    #[cfg(test)]
    pub(crate) fn is_idle(&self) -> bool {
        self.opening.is_none()
    }
}

enum State {
    Asked,
    /// The picture that the server gave, in base64.
    Given(String),
    Decoding(Receiver<Option<image::RgbaImage>>),
}

/// Some ten million pixels: not in the time of a frame.
fn decode(data: String, ctx: &egui::Context) -> Receiver<Option<image::RgbaImage>> {
    use base64::Engine;
    let (sent, decoded) = channel();
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let bytes = base64::engine::general_purpose::STANDARD.decode(data);
        // Nobody waits for it once another page was pressed.
        let _ = sent.send(bytes.ok().and_then(|bytes| attachments::decode(&bytes)));
        ctx.request_repaint();
    });
    decoded
}

impl App {
    /// Opens the page that `link` leads to. False where no server can show it: outside a chat, or
    /// on a server that does not know how.
    pub(crate) fn open_document_page(&mut self, link: &PageLink) -> bool {
        let thread = self.current_thread();
        let Some(thread) = thread.filter(|thread| self.is_chat_thread(thread)) else {
            return false;
        };
        if !self.capability(links::CAPABILITY) || !self.connected() {
            return false;
        }
        let detail = self.current_detail();
        let title = link.title(detail.as_deref());
        self.leave_document_page();
        let pages = &mut self.document_pages;
        pages.pressed += 1;
        let key = format!("{PREFIX}{}", pages.pressed);
        let notice = Toast::new(Kind::Loading, format!("Opening {title}"));
        self.document_pages.opening = Some(Opening {
            key: key.clone(),
            thread: thread.id.clone(),
            title,
            notice: self.toasts.add(notice),
            state: State::Asked,
        });
        self.send_request(key, links::READ, link.request(&thread.id));
        true
    }

    fn leave_document_page(&mut self) {
        if let Some(opening) = self.document_pages.opening.take() {
            self.toasts.close(opening.notice);
        }
    }

    pub(crate) fn document_page_result(
        &mut self,
        key: &str,
        result: &Result<Value, String>,
    ) -> bool {
        if !key.starts_with(PREFIX) {
            return false;
        }
        let opening = self.document_pages.opening.as_mut();
        let Some(opening) = opening.filter(|opening| opening.key == key) else {
            return true;
        };
        match result {
            Ok(answer) => match links::drawn(answer) {
                Some(data) => opening.state = State::Given(data),
                None => self.document_page_failed(""),
            },
            Err(why) => self.document_page_failed(why),
        }
        true
    }

    fn document_page_failed(&mut self, why: &str) {
        self.leave_document_page();
        let title = "This page cannot be shown";
        self.toasts
            .add_once(Toast::new(Kind::Error, title).description(why));
    }

    /// Shows the page that was asked for once its picture is there, if its chat still is.
    pub(crate) fn show_document_page(&mut self, ctx: &egui::Context) {
        let Some(opening) = &mut self.document_pages.opening else {
            return;
        };
        let image = match &mut opening.state {
            State::Asked => return,
            State::Given(data) => {
                opening.state = State::Decoding(decode(std::mem::take(data), ctx));
                return;
            }
            State::Decoding(decoded) => match decoded.try_recv() {
                Ok(image) => image,
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => None,
            },
        };
        let Some(image) = image else {
            self.document_page_failed("");
            return;
        };
        let Some(opening) = self.document_pages.opening.take() else {
            return;
        };
        self.toasts.close(opening.notice);
        let open = self.current_thread();
        if open.is_some_and(|thread| thread.id == opening.thread) {
            let page = lightbox::Item {
                name: opening.title,
                key: opening.key,
                image: Arc::new(image),
                source: None,
            };
            self.open_lightbox(vec![page], 0);
        }
    }

    /// The connection was lost, and the answer with it.
    pub(crate) fn document_page_lost(&mut self) {
        let opening = self.document_pages.opening.as_ref();
        if opening.is_some_and(|opening| matches!(opening.state, State::Asked)) {
            self.leave_document_page();
        }
    }
}
