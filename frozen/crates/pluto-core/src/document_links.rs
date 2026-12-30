//! The link of an answer to a page of a PDF: `files/lease.pdf#page=3&lines=4-9`. Pluto's server
//! gives it to the agent with what it read or found (`documents/chatDocuments.ts`), and shows that
//! page as a picture, those lines marked, to a client that opens no PDF (`chats.documentPage`).

use serde_json::{Value, json};

use crate::answer_traces::document_name;
use crate::forge::filled;
use crate::media::percent_decode;
use crate::model::Detail;

pub const READ: &str = "chats.documentPage";
/// A server without it shows no page.
pub const CAPABILITY: &str = "chatsDocumentPage";

/// The most links that are read of an answer.
const MAX: usize = 100;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PageLink {
    /// The document, as the server names it: `files/lease.pdf`, or the name of an attached file.
    pub path: String,
    pub page: u32,
    /// The first and the last of the lines to mark.
    pub lines: Option<(u32, u32)>,
}

impl PageLink {
    /// What the server is asked, for the chat `thread`.
    pub fn request(&self, thread: &str) -> Value {
        let mut payload = json!({"threadId": thread, "path": self.path, "page": self.page});
        if let Some((first, last)) = self.lines {
            payload["lines"] = json!([first, last]);
        }
        payload
    }

    /// "Lease.pdf, page 3", by the name that the owner knows the document by in the thread of `detail`.
    pub fn title(&self, detail: Option<&Detail>) -> String {
        let name = document_name(&self.path, |id| {
            let rows = detail?.visible.iter().map(|row| &row.item);
            let mut files = rows
                .filter(|item| item.kind == "user_message")
                .flat_map(|item| item.get("attachments").as_array().into_iter().flatten());
            files
                .find(|file| file["id"] == id)
                .and_then(|file| filled(&file["name"]))
        });
        format!("{name}, page {}", self.page)
    }

    /// The link again, as [`page_link`] reads it.
    pub fn address(&self) -> String {
        let mut address = String::new();
        for byte in self.path.bytes() {
            match byte {
                b'/' | b'.' | b'-' | b'_' => address.push(byte.into()),
                _ if byte.is_ascii_alphanumeric() => address.push(byte.into()),
                _ => address.push_str(&format!("%{byte:02X}")),
            }
        }
        address.push_str(&format!("#page={}", self.page));
        if let Some((first, last)) = self.lines {
            address.push_str(&format!("&lines={first}-{last}"));
        }
        address
    }
}

/// The picture in the server's answer, a PNG or a JPEG in base64.
pub fn drawn(answer: &Value) -> Option<String> {
    let data = answer["data"].as_str()?;
    (!data.is_empty()).then(|| data.to_owned())
}

/// The page that a link leads to; none for a link to anything else.
pub fn page_link(href: &str) -> Option<PageLink> {
    let href = href.trim();
    let href = href.strip_prefix('<').unwrap_or(href);
    let (place, fragment) = href.strip_suffix('>').unwrap_or(href).split_once('#')?;
    // An address of the web may end the same way.
    let scheme = place.split_once(':').is_some_and(|(scheme, _)| {
        !scheme.is_empty() && scheme.bytes().all(|byte| byte.is_ascii_alphanumeric())
    });
    if scheme {
        return None;
    }
    let path = percent_decode(place);
    let end = path.len().checked_sub(".pdf".len())?;
    let is_pdf = path
        .get(end..)
        .is_some_and(|end| end.eq_ignore_ascii_case(".pdf"));
    if !is_pdf || end == 0 || path.starts_with("//") || path.contains('\0') {
        return None;
    }
    let field = |name: &str| {
        let mut fields = fragment
            .split('&')
            .filter_map(|field| field.split_once('='));
        fields
            .find(|(field, _)| *field == name)
            .map(|(_, value)| value)
    };
    let lines = field("lines").and_then(|lines| {
        let (first, last) = lines.split_once('-')?;
        Some((first.parse().ok()?, last.parse().ok()?))
    });
    Some(PageLink {
        path,
        page: field("page")?.parse().ok().filter(|page| *page > 0)?,
        lines: lines.filter(|(first, last)| 0 < *first && first <= last),
    })
}

/// The pages of documents that a Markdown text links to, but for those in its code.
pub(crate) fn cited(text: &str) -> Vec<PageLink> {
    let mut found = Vec::new();
    for piece in crate::answer_traces::outside_code(text) {
        // Each address ends before the next one: a text of links that never end is gone through once.
        for rest in piece.split("](").skip(1) {
            let end = match rest.strip_prefix('<') {
                Some(_) => rest.find('>'),
                None => rest.find(|c: char| c.is_whitespace() || c == ')'),
            };
            found.extend(end.and_then(|end| page_link(&rest[..end])));
            if found.len() >= MAX {
                return found;
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(path: &str, page: u32, lines: Option<(u32, u32)>) -> Option<PageLink> {
        let path = path.to_owned();
        Some(PageLink { path, page, lines })
    }

    #[test]
    fn a_page_is_read_from_its_link() {
        let read = page_link("files/Bail%20%281%29%20%C3%A9t%C3%A9.pdf#page=3&lines=4-9");
        assert_eq!(read, link("files/Bail (1) été.pdf", 3, Some((4, 9))));
        assert_eq!(read, page_link(&read.clone().unwrap().address()));
        let read = page_link("</srv/chats/a.PDF#page=12>");
        assert_eq!(read, link("/srv/chats/a.PDF", 12, None));
        // Lines that are none show the page all the same.
        for lines in ["", "&lines=9-4", "&lines=0-4", "&lines=x", "&zoom=2"] {
            let read = page_link(&format!("a.pdf#page=1{lines}"));
            assert_eq!(read, link("a.pdf", 1, None), "{lines}");
        }
        for other in [
            "https://a.example/a.pdf#page=3",
            "//a.example/a.pdf#page=3",
            "file:///a.pdf#page=3",
            "a.pdf",
            "a.pdf#page=0",
            "a.pdf#page=99999999999",
            ".pdf#page=1",
            "é#page=1",
            "a.md#page=1",
            "%00.pdf#page=1",
            "#page=1",
        ] {
            assert_eq!(page_link(other), None, "{other}");
        }
    }

    #[test]
    fn an_answers_pages_are_those_that_it_links_to() {
        let text = "See [page 3](files/a.pdf#page=3&lines=1-2), [4](<b.pdf#page=4>)\n\
            `[no](c.pdf#page=5)` [web](https://a.example/d.pdf#page=6) [open](e.pdf#page=7";
        let pages: Vec<_> = cited(text).into_iter().map(|link| link.page).collect();
        assert_eq!(pages, [3, 4]);
        let many = "[x](a.pdf#page=1)".repeat(1_000);
        assert_eq!(cited(&many).len(), MAX);
    }

    #[test]
    fn links_that_never_end_take_no_time() {
        let started = std::time::Instant::now();
        for never in ["](", "](<", "](a.pdf#page=1"] {
            assert_eq!(cited(&never.repeat(500_000)), []);
        }
        // Gone through again from each link, it takes minutes.
        assert!(started.elapsed().as_secs() < 5, "{:?}", started.elapsed());
    }

    #[test]
    fn the_server_is_asked_for_the_page_with_its_lines() {
        let read = page_link("a.pdf#page=3&lines=4-9").unwrap();
        assert_eq!(
            read.request("t"),
            json!({"threadId": "t", "path": "a.pdf", "page": 3, "lines": [4, 9]})
        );
    }
}
