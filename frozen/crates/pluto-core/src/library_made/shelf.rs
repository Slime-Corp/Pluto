//! The list of what was made, as a client shows it: searched and filtered by the server, and read a
//! page at a time as it is scrolled.
//!
//! One request is on its way at a time. What a search or a change of the list makes old is dropped
//! when it comes, and asked for again: a list never mixes two of them. What shows stays until the
//! next answer, so that nothing blinks while one types.

use std::collections::HashSet;

use serde_json::{Value, json};

use super::{Call, Made};

/// How many are asked for at once, and how many the server gives at most.
const PAGE: usize = 60;
const MOST: usize = 500;

/// What the list keeps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Show {
    #[default]
    All,
    Designs,
    Pages,
    Documents,
}

impl Show {
    pub const EACH: [Self; 4] = [Self::All, Self::Designs, Self::Pages, Self::Documents];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Designs => "Designs",
            Self::Pages => "Pages",
            Self::Documents => "Documents",
        }
    }

    fn word(self) -> Option<&'static str> {
        match self {
            Self::All => None,
            Self::Designs => Some("designs"),
            Self::Pages => Some("pages"),
            Self::Documents => Some("documents"),
        }
    }
}

/// A page of the list, asked of the server.
#[derive(Clone, Debug, PartialEq)]
pub struct Ask {
    query: String,
    show: Show,
    /// The end of the page before; the first page without it.
    after: Option<String>,
    limit: usize,
}

impl Ask {
    pub(super) fn payload(&self) -> Value {
        let mut payload = json!({"limit": self.limit});
        if !self.query.is_empty() {
            payload["query"] = json!(self.query);
        }
        if let Some(word) = self.show.word() {
            payload["show"] = json!(word);
        }
        if let Some(after) = &self.after {
            payload["after"] = json!(after);
        }
        payload
    }
}

/// What came so far of a list that is read again. It shows once it is as long as the one before.
#[derive(Clone, Debug)]
struct Again {
    made: Vec<Made>,
    next: String,
    until: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Shelf {
    query: String,
    show: Show,
    /// The latest first.
    made: Vec<Made>,
    /// The list being read again, while the server gives less at once than shows.
    again: Option<Again>,
    /// What to ask the next page with; `None` once all are here.
    next: Option<String>,
    total: usize,
    all: usize,
    /// An answer has come since the client is on this server.
    is_known: bool,
    /// What shows is not what the search asks for, or may have changed since.
    is_old: bool,
    /// Another search or filter: what shows says nothing of how far to read.
    starts_over: bool,
    /// The end of the list is in sight.
    wants_more: bool,
    asked: Option<Ask>,
    failure: Option<String>,
}

impl Shelf {
    /// To be read from its start: the page opened, or the server said that it changed.
    pub fn changed(&mut self) {
        self.is_old = true;
        self.failure = None;
    }

    pub fn look_for(&mut self, query: &str) {
        let query = query.trim();
        if self.query != query {
            self.query = query.to_owned();
            self.start_over();
        }
    }

    pub fn show(&mut self, show: Show) {
        if self.show != show {
            self.show = show;
            self.start_over();
        }
    }

    fn start_over(&mut self) {
        self.next = None;
        self.wants_more = false;
        self.starts_over = true;
        self.changed();
    }

    /// The end of what is here came in sight.
    pub fn reached_end(&mut self) {
        self.wants_more = self.next.is_some() && self.failure.is_none();
    }

    /// Asks again after a failure.
    pub fn retry(&mut self) {
        self.changed();
    }

    /// The connection dropped: no answer comes to what was asked, and the list may have changed.
    pub fn lost(&mut self) {
        self.asked = None;
        self.is_old = true;
    }

    /// What to ask the server now, once.
    pub fn next_call(&mut self) -> Option<Call> {
        if self.asked.is_some() || self.failure.is_some() {
            return None;
        }
        let ask = if self.is_old {
            self.again = None;
            self.ask(None, self.length_shown().clamp(PAGE, MOST))
        } else if let Some(again) = &self.again {
            let left = again.until.saturating_sub(again.made.len());
            self.ask(Some(again.next.clone()), left.clamp(PAGE, MOST))
        } else if self.wants_more {
            self.wants_more = false;
            self.ask(Some(self.next.clone()?), PAGE)
        } else {
            return None;
        };
        self.is_old = false;
        self.asked = Some(ask.clone());
        Some(Call::List(ask))
    }

    /// How many a list that is read again must hold not to shrink under its reader.
    fn length_shown(&self) -> usize {
        if self.starts_over { 0 } else { self.made.len() }
    }

    fn ask(&self, after: Option<String>, limit: usize) -> Ask {
        Ask {
            query: self.query.clone(),
            show: self.show,
            after,
            limit,
        }
    }

    /// The answer to what `next_call` asked. The next call may be wanted at once.
    pub fn answered(&mut self, answer: &Result<Value, String>) {
        let Some(asked) = self.asked.take() else {
            return;
        };
        let is_other = asked.query != self.query || asked.show != self.show;
        if is_other || (asked.after.is_some() && self.is_old) {
            self.is_old = true;
            return;
        }
        let list = answer.as_ref().map_err(String::clone).and_then(|value| {
            let made = value["made"].as_array();
            let made = made.ok_or("The server's answer is in a form that Pluto cannot read.")?;
            Ok((
                made.iter().filter_map(Made::read).collect::<Vec<_>>(),
                value,
            ))
        });
        let (made, value) = match list {
            Ok(list) => list,
            Err(why) => {
                self.failure = Some(why);
                return;
            }
        };
        let next = value["next"].as_str().map(str::to_owned);
        // A server that gives the place that was asked for would be asked it for ever.
        let next = next.filter(|next| Some(next) != asked.after.as_ref());
        let (mut all, until) = match self.again.take() {
            Some(again) => (again.made, again.until),
            None if asked.after.is_none() => (Vec::new(), self.length_shown()),
            None => (std::mem::take(&mut self.made), 0),
        };
        let known: HashSet<_> = all.iter().map(|one| one.id.clone()).collect();
        all.extend(made.into_iter().filter(|one| !known.contains(&one.id)));
        if let Some(next) = next.clone().filter(|_| all.len() < until) {
            let made = all;
            self.again = Some(Again { made, next, until });
            return;
        }
        self.made = all;
        self.next = next;
        self.starts_over = false;
        let count = |name: &str| value[name].as_u64().unwrap_or_default() as usize;
        self.total = count("total").max(self.made.len());
        self.all = count("all").max(self.total);
        self.is_known = true;
        self.failure = None;
    }

    pub fn made(&self) -> &[Made] {
        &self.made
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn shown(&self) -> Show {
        self.show
    }

    /// How many the search and the filter keep, on the server.
    pub fn total(&self) -> usize {
        self.total
    }

    pub fn has_more(&self) -> bool {
        self.next.is_some()
    }

    /// No answer has come yet.
    pub fn is_loading(&self) -> bool {
        !self.is_known && self.failure.is_none()
    }

    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }

    /// What to say in place of an empty list; `None` when it is not, or not known yet.
    pub fn nothing(&self) -> Option<String> {
        if !self.is_known || !self.made.is_empty() {
            return None;
        }
        Some(match (self.all, self.query.as_str()) {
            (0, _) => super::EMPTY.to_owned(),
            (_, "") => "Nothing here yet.".to_owned(),
            (_, query) => format!("Nothing here is named \u{201c}{query}\u{201d}."),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(ids: std::ops::Range<usize>, next: Option<&str>) -> Result<Value, String> {
        let made: Vec<_> = ids.map(|id| json!({"id": format!("m{id}")})).collect();
        Ok(json!({"made": made, "next": next, "total": 100, "all": 200}))
    }

    /// The payload of what is to be asked now.
    fn asked(shelf: &mut Shelf) -> Option<Value> {
        shelf.next_call().map(|call| call.payload())
    }

    #[test]
    fn it_is_read_a_page_at_a_time_and_read_again_where_it_stood() {
        let mut shelf = Shelf::default();
        assert_eq!(asked(&mut shelf), None);
        shelf.changed();
        assert!(shelf.is_loading());
        assert_eq!(asked(&mut shelf), Some(json!({"limit": 60})));
        // One request at a time.
        shelf.changed();
        assert_eq!(asked(&mut shelf), None);
        shelf.answered(&page(0..60, Some("p60")));
        assert_eq!((shelf.made().len(), shelf.total()), (60, 100));
        // It changed while that was on its way.
        assert_eq!(asked(&mut shelf), Some(json!({"limit": 60})));
        shelf.answered(&page(0..60, Some("p60")));
        assert_eq!(asked(&mut shelf), None);
        shelf.reached_end();
        assert_eq!(
            asked(&mut shelf),
            Some(json!({"limit": 60, "after": "p60"}))
        );
        // One that was moved is not shown twice.
        shelf.answered(&page(59..100, None));
        assert_eq!(shelf.made().len(), 100);
        shelf.reached_end();
        assert_eq!(asked(&mut shelf), None);
    }

    #[test]
    fn a_list_scrolled_far_is_read_again_as_long_as_it_is() {
        let mut shelf = Shelf::default();
        shelf.changed();
        shelf.next_call();
        shelf.answered(&page(0..90, Some("p")));
        shelf.changed();
        assert_eq!(asked(&mut shelf), Some(json!({"limit": 90})));
        shelf.answered(&page(0..900, Some("p")));
        shelf.changed();
        assert_eq!(asked(&mut shelf), Some(json!({"limit": 500})));
        // Read to its end as well, but for another search, which starts over.
        shelf.answered(&page(0..100, None));
        shelf.changed();
        assert_eq!(asked(&mut shelf), Some(json!({"limit": 100})));
        shelf.answered(&page(0..100, None));
        shelf.look_for("shop");
        assert_eq!(
            asked(&mut shelf),
            Some(json!({"limit": 60, "query": "shop"}))
        );
    }

    #[test]
    fn a_list_longer_than_the_server_gives_at_once_never_shrinks() {
        let mut shelf = Shelf::default();
        shelf.changed();
        shelf.next_call();
        shelf.answered(&page(0..900, None));
        shelf.changed();
        assert_eq!(asked(&mut shelf), Some(json!({"limit": 500})));
        shelf.answered(&page(1000..1500, Some("p500")));
        assert_eq!(shelf.made().len(), 900, "what shows waits for the rest");
        let rest = json!({"limit": 400, "after": "p500"});
        assert_eq!(asked(&mut shelf), Some(rest.clone()));
        // Another change starts it over; so does a failure that is tried again.
        shelf.changed();
        shelf.answered(&page(1500..1900, None));
        assert_eq!(asked(&mut shelf), Some(json!({"limit": 500})));
        shelf.answered(&page(1000..1500, Some("p500")));
        assert_eq!(asked(&mut shelf), Some(rest.clone()));
        shelf.answered(&Err("It took too long.".into()));
        assert_eq!((shelf.made().len(), asked(&mut shelf)), (900, None));
        shelf.retry();
        assert_eq!(asked(&mut shelf), Some(json!({"limit": 500})));
        shelf.answered(&page(1000..1500, Some("p500")));
        assert_eq!(asked(&mut shelf), Some(rest));
        shelf.answered(&page(1500..1900, Some("p900")));
        assert_eq!((shelf.made().len(), asked(&mut shelf)), (900, None));
        assert_eq!(shelf.made()[0].id, "m1000");
        shelf.reached_end();
        let more = json!({"limit": 60, "after": "p900"});
        assert_eq!(asked(&mut shelf), Some(more));
    }

    #[test]
    fn an_answer_to_an_older_search_is_dropped() {
        let mut shelf = Shelf::default();
        shelf.changed();
        shelf.next_call();
        shelf.answered(&page(0..2, None));
        shelf.look_for("s");
        assert_eq!(asked(&mut shelf), Some(json!({"limit": 60, "query": "s"})));
        shelf.look_for(" shop ");
        shelf.show(Show::Pages);
        shelf.answered(&page(5..6, None));
        // What showed stays until the right answer.
        assert_eq!(shelf.made().len(), 2);
        let payload = json!({"limit": 60, "query": "shop", "show": "pages"});
        assert_eq!(asked(&mut shelf), Some(payload));
        shelf.answered(&Ok(json!({"made": [], "total": 0, "all": 2})));
        assert_eq!(
            shelf.nothing().unwrap(),
            "Nothing here is named \u{201c}shop\u{201d}."
        );
        shelf.look_for("shop ");
        assert_eq!(asked(&mut shelf), None);
    }

    #[test]
    fn a_page_asked_before_the_list_changed_is_not_added_to_the_new_one() {
        let mut shelf = Shelf::default();
        shelf.changed();
        shelf.next_call();
        shelf.answered(&page(0..60, Some("p60")));
        shelf.reached_end();
        shelf.next_call();
        shelf.changed();
        shelf.answered(&page(60..100, None));
        assert_eq!(shelf.made().len(), 60);
        assert_eq!(asked(&mut shelf), Some(json!({"limit": 60})));
    }

    #[test]
    fn a_failure_is_said_and_asked_again_only_when_told() {
        let mut shelf = Shelf::default();
        shelf.changed();
        shelf.next_call();
        shelf.answered(&Err("The Library could not be read.".into()));
        assert_eq!(shelf.failure(), Some("The Library could not be read."));
        assert!(!shelf.is_loading() && shelf.nothing().is_none());
        shelf.reached_end();
        assert_eq!(asked(&mut shelf), None);
        shelf.retry();
        assert!(asked(&mut shelf).is_some());
        shelf.answered(&Ok(json!({"unreadable": true})));
        assert!(shelf.failure().is_some());
    }

    #[test]
    fn a_connection_that_drops_leaves_the_list_to_be_asked_again() {
        let mut shelf = Shelf::default();
        shelf.changed();
        shelf.next_call();
        shelf.answered(&page(0..60, Some("p60")));
        shelf.reached_end();
        shelf.next_call();
        shelf.lost();
        assert_eq!(shelf.made().len(), 60);
        assert_eq!(asked(&mut shelf), Some(json!({"limit": 60})));
        // The answer of before the cut comes to nothing asked twice.
        shelf.answered(&page(0..60, Some("p60")));
        shelf.answered(&page(60..61, None));
        assert_eq!(shelf.made().len(), 60);
    }

    #[test]
    fn an_empty_library_and_a_server_that_turns_in_circles_are_told_apart() {
        let mut shelf = Shelf::default();
        shelf.changed();
        shelf.next_call();
        assert_eq!(shelf.nothing(), None);
        shelf.answered(&Ok(json!({"made": [], "total": 0, "all": 0})));
        assert_eq!(shelf.nothing().unwrap(), super::super::EMPTY);
        shelf.changed();
        shelf.next_call();
        shelf.answered(&page(0..1, Some("same")));
        shelf.reached_end();
        shelf.next_call();
        shelf.answered(&page(1..2, Some("same")));
        assert!(!shelf.has_more());
    }
}
