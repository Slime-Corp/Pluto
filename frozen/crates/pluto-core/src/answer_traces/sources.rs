//! The pages behind an answer, from what its searches gave and the addresses that it links to.

use std::collections::HashMap;

use serde_json::Value;
use url::Url;

use super::failed;
use crate::forge::{filled, one_line};
use crate::model::TurnItem;
use crate::tool_presentation::{read_result, t3_tool};

/// The most links that are read of an answer, and pages that are listed.
const MAX: usize = 100;
/// How much of a page's text is shown, in characters.
const EXTRACT: usize = 300;

/// A page behind an answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Source {
    pub url: String,
    /// Its title, else its address without the scheme.
    pub title: String,
    pub host: String,
    pub date: Option<String>,
    pub extract: Option<String>,
    /// The answer links to it.
    pub cited: bool,
    /// The agent opened it, and did not only see it in a list.
    pub read: bool,
    /// A search or a reading gave it. Codex does not say what its searches gave: a page that its
    /// answer links to is not known to come from one.
    pub given: bool,
}

impl Source {
    /// Where it is, its date, and what is not known of it: "guide.example \u{b7} 3 May 2026".
    pub fn about(&self) -> String {
        let doubt = "the agent does not say that it found it";
        let doubt = (!self.given).then_some(doubt);
        let about = [Some(self.host.as_str()), self.date.as_deref(), doubt];
        let about: Vec<&str> = about.into_iter().flatten().collect();
        about.join(" \u{b7} ")
    }
}

/// What an answer's searches gave, by address, in the order of their finding.
#[derive(Default)]
pub(super) struct Found {
    pages: Vec<Source>,
    places: HashMap<String, usize>,
    /// A search was made that does not say what it gave.
    silent: bool,
}

impl Found {
    pub(super) fn take(&mut self, item: &TurnItem) {
        if failed(item) {
            return;
        }
        if item.kind == "web_search" {
            let asked = item.get("patterns")[0].as_str().unwrap_or_default();
            let opened = address(asked);
            let results = item.get("results").as_array();
            for result in results.into_iter().flatten() {
                // What was read, where a reading gives the text without the address.
                let url = result["url"].as_str().or(opened.as_ref().map(|_| asked));
                self.add(url, result, "snippet", opened.is_some());
            }
            if results.is_none_or(Vec::is_empty) {
                match opened {
                    Some(_) => self.add(Some(asked), &Value::Null, "", true),
                    None => self.silent = true,
                }
            }
        } else if let Some(tool) = item.str("toolName").and_then(t3_tool) {
            let Some(result) = read_result(item.get("output")).0 else {
                return;
            };
            let pages = result.get("chatTool").map(|trace| &trace["pages"]);
            for page in pages.and_then(Value::as_array).into_iter().flatten() {
                let read = tool.name == "web_read";
                self.add(page["url"].as_str(), page, "extract", read);
            }
        }
    }

    fn add(&mut self, url: Option<&str>, page: &Value, extract: &str, read: bool) {
        let Some(url) = url.and_then(address) else {
            return;
        };
        let place = *self.places.entry(same_page(&url)).or_insert_with(|| {
            self.pages.push(Source::at(&url));
            self.pages.len() - 1
        });
        let source = &mut self.pages[place];
        source.given = true;
        source.read |= read;
        if let Some(title) = filled(&page["title"]) {
            source.title = one_line(&title);
        }
        if source.date.is_none() {
            source.date = filled(&page["date"]).map(|date| one_line(&date));
        }
        // A list's extract says why the page was found; the start of a page often says its menu.
        if source.extract.is_none() {
            source.extract = page[extract].as_str().and_then(start);
        }
    }

    /// The pages that the answer links to, in its order, then those that were read; when there is
    /// neither, those that were found.
    pub(super) fn behind(mut self, answer: &str) -> Vec<Source> {
        let mut listed = Vec::new();
        for link in links(answer) {
            let Some(url) = address(link.url) else {
                continue;
            };
            let Some(place) = self.places.get(&same_page(&url)) else {
                // Without a search that may have given it, it is a link like another.
                if self.silent {
                    self.places.insert(same_page(&url), self.pages.len());
                    let mut source = Source::at(&url);
                    if let Some(name) = link.name {
                        source.title = one_line(name);
                    }
                    source.cited = true;
                    self.pages.push(source);
                    listed.push(self.pages.len() - 1);
                }
                continue;
            };
            if !std::mem::replace(&mut self.pages[*place].cited, true) {
                listed.push(*place);
            }
        }
        let read = (0..self.pages.len()).filter(|&place| {
            let page = &self.pages[place];
            page.read && !page.cited
        });
        listed.extend(read);
        if listed.is_empty() {
            listed.extend(0..self.pages.len());
        }
        listed.truncate(MAX);
        let take = |place| std::mem::take(&mut self.pages[place]);
        listed.into_iter().map(take).collect()
    }
}

impl Source {
    fn at(url: &Url) -> Self {
        let shown = url.as_str().split_once("://").map_or("", |(_, rest)| rest);
        Self {
            title: one_line(shown.trim_end_matches('/')),
            host: host(url).to_owned(),
            url: url.to_string(),
            ..Self::default()
        }
    }
}

/// Whether a `web_search` item opened a page, rather than looked for some.
pub(super) fn opens(item: &TurnItem) -> bool {
    item.get("patterns")[0].as_str().and_then(address).is_some()
}

/// The address of a page that a click may open: what stands before an `@` reads like a host and is
/// none.
pub(super) fn address(text: &str) -> Option<Url> {
    let url = Url::parse(text.trim()).ok()?;
    let web = matches!(url.scheme(), "http" | "https") && url.has_host();
    (web && url.username().is_empty() && url.password().is_none()).then_some(url)
}

pub(super) fn host(url: &Url) -> &str {
    let host = url.host_str().unwrap_or_default();
    host.strip_prefix("www.").unwrap_or(host)
}

/// The same for two addresses of one page, as far as they tell.
fn same_page(url: &Url) -> String {
    let path = url.path().trim_end_matches('/');
    let port = url.port().map_or(String::new(), |port| format!(":{port}"));
    let query = url.query().map_or(String::new(), |query| {
        let kept = |pair: &&str| !pair.starts_with("utm_");
        let kept: Vec<_> = query.split('&').filter(kept).collect();
        kept.join("&")
    });
    format!("{}{port}{path}?{query}", host(url))
}

/// The start of a page's text, on one line.
fn start(text: &str) -> Option<String> {
    // The rest of a long page is not even looked at.
    let end = text
        .char_indices()
        .nth(EXTRACT * 4)
        .map_or(text.len(), |(at, _)| at);
    let line = one_line(&text[..end]);
    let line = line.trim();
    if line.is_empty() {
        return None;
    }
    Some(match line.char_indices().nth(EXTRACT) {
        Some((at, _)) => format!("{}…", line[..at].trim_end()),
        None => line.to_owned(),
    })
}

#[derive(Debug, PartialEq, Eq)]
struct Link<'a> {
    name: Option<&'a str>,
    url: &'a str,
}

/// What a Markdown text says out of its code, in pieces of a line at most.
pub(crate) fn outside_code(text: &str) -> impl Iterator<Item = &str> {
    let mut fence: Option<&str> = None;
    let lines = text.lines().filter(move |line| {
        let start = line.trim_start();
        let mark = ["```", "~~~"]
            .into_iter()
            .find(|mark| start.starts_with(mark));
        match (fence, mark) {
            (Some(open), Some(mark)) if open == mark => fence = None,
            (None, Some(mark)) => fence = Some(mark),
            (None, None) => return true,
            (Some(_), _) => {}
        }
        false
    });
    // Every other piece between back quotes is code.
    lines.flat_map(|line| line.split('`').step_by(2))
}

/// The web addresses of a Markdown text, but for those in its code, with the words that link to
/// them.
fn links(text: &str) -> Vec<Link<'_>> {
    let mut links = Vec::new();
    for piece in outside_code(text) {
        let mut from = 0;
        while let Some(at) = piece[from..].find("http").map(|at| from + at) {
            if links.len() >= MAX {
                return links;
            }
            let url = web_address(&piece[at..]);
            if !url.is_empty() {
                let before = &piece[from..at];
                links.push(Link {
                    name: name_before(before),
                    url,
                });
            }
            from = at + url.len().max("http".len());
        }
    }
    links
}

/// The address that `text` starts with, or nothing.
fn web_address(text: &str) -> &str {
    let after = ["https://", "http://"]
        .iter()
        .find_map(|scheme| text.strip_prefix(scheme));
    if !after.is_some_and(|host| host.starts_with(char::is_alphanumeric)) {
        return "";
    }
    let mut depth = 0_usize;
    let end = text.find(|c: char| {
        match c {
            '(' => depth += 1,
            ')' if depth == 0 => return true,
            ')' => depth -= 1,
            _ => {}
        }
        c.is_whitespace() || matches!(c, '<' | '>' | '"' | ']' | '|')
    });
    let address = &text[..end.unwrap_or(text.len())];
    address.trim_end_matches(['.', ',', ';', ':', '!', '?', '*', '_', '\''])
}

/// The words of the link whose address follows `before`: `… [words](`.
fn name_before(before: &str) -> Option<&str> {
    let words = before
        .strip_suffix('<')
        .unwrap_or(before)
        .strip_suffix("](")?;
    let name = words[words.rfind('[')? + 1..].trim();
    (!name.is_empty()).then_some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn addresses(text: &str) -> Vec<(Option<&str>, &str)> {
        let links = links(text).into_iter();
        links.map(|link| (link.name, link.url)).collect()
    }

    #[test]
    fn an_answers_links_are_read_however_they_are_written() {
        let text = "See [the paper](https://a.example/x_(y)), <https://b.example/>, \
            [two](<https://c.example>) and https://d.example/z.\n[1]: https://e.example/1 \"One\"\n\
            | https://f.example/t| [**B**](http://g.example/) http is no address, nor https://";
        assert_eq!(
            addresses(text),
            [
                (Some("the paper"), "https://a.example/x_(y)"),
                (None, "https://b.example/"),
                (Some("two"), "https://c.example"),
                (None, "https://d.example/z"),
                (None, "https://e.example/1"),
                (None, "https://f.example/t"),
                (Some("**B**"), "http://g.example/"),
            ]
        );
    }

    #[test]
    fn code_links_to_nothing() {
        let text = "`curl https://a.example` then\n```sh\ncurl https://b.example\n~~~\nhttps://c.example\n```\nhttps://d.example";
        assert_eq!(addresses(text), [(None, "https://d.example")]);
    }

    #[test]
    fn two_addresses_of_a_page_are_one() {
        let same = |left: &str, right: &str| {
            same_page(&address(left).unwrap()) == same_page(&address(right).unwrap())
        };
        assert!(same("https://www.a.example/x/", "http://A.example/x#part"));
        assert!(same(
            "https://a.example/x?utm_source=z",
            "https://a.example/x"
        ));
        assert!(!same(
            "https://a.example/x?id=1",
            "https://a.example/x?id=2"
        ));
        assert!(!same("https://a.example:8443/x", "https://a.example/x"));
        assert!(address("https://a.example@evil.example/").is_none());
        assert!(address("file:///etc/passwd").is_none());
    }
}
