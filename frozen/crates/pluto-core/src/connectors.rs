//! The connectors: what the owner lets every chat's agent read besides their chats (Pluto's server,
//! `connectors.look`). This is the one list of them, for the computer and the phone. The server reads
//! each by tools of its own, and changes nothing there.

use serde_json::{Value, json};

use crate::forge::{filled, one_line};

/// What a server that has them says in its environment's capabilities.
pub const CAPABILITY: &str = "connectors";
const LOOK: &str = "connectors.look";
const CONNECT: &str = "connectors.connect";
const DISCONNECT: &str = "connectors.disconnect";
/// The keys of the requests made here: how they are, and the change of one.
const LOOK_KEY: &str = "connectors";
const CHANGE_KEY: &str = "connectors-change";

/// One that this client knows.
#[derive(Debug, PartialEq, Eq)]
pub struct Kind {
    pub id: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    /// What it gives the chats, for who has not connected it.
    pub about: &'static str,
    /// What is written to connect it; empty for one that has a single place, which the server suggests.
    pub place: &'static str,
    /// Such a place, shown where nothing is written yet.
    pub hint: &'static str,
    /// Where that place is.
    pub whereabouts: &'static str,
    /// It reads several: each is added to the others, and leaves alone.
    pub is_many: bool,
}

const ON_THE_COMPUTER: &str = "On the computer that runs the server.";

pub const KINDS: [Kind; 4] = [
    Kind {
        id: "notes",
        name: "Notes",
        icon: "file-text",
        about: "Your chats can search and read your notes: an Obsidian vault, or any folder of \
                Markdown files. Nothing is changed there. What a chat reads goes to the maker of \
                its model.",
        place: "Path of the folder",
        hint: "~/Notes",
        whereabouts: ON_THE_COMPUTER,
        is_many: false,
    },
    Kind {
        id: "zotero",
        name: "Zotero",
        icon: "book-open",
        about: "Your chats can search and read your Zotero library: its items, your notes and \
                highlights, the text of its files. Zotero may be open or closed, and nothing is \
                changed there. What a chat reads goes to the maker of its model.",
        place: "Path of Zotero's folder",
        hint: "~/Zotero",
        whereabouts: ON_THE_COMPUTER,
        is_many: false,
    },
    Kind {
        id: "feeds",
        name: "Feeds",
        icon: "rss",
        about: "Your chats can search and read the RSS and Atom feeds that you follow: news, blogs, \
                papers. They are asked for only when a chat needs them. Add public ones alone: a \
                chat reads them without asking you.",
        place: "Address of a feed",
        hint: "https://example.com",
        whereabouts: "Or of a site that has one.",
        is_many: true,
    },
    Kind {
        id: "github",
        name: "GitHub",
        icon: "github",
        about: "Your chats can search and read what is public on GitHub: projects, releases, \
                issues, discussions, security advisories. No account is used, and nothing is \
                changed there. What a chat looks for goes to GitHub.",
        place: "",
        hint: "",
        whereabouts: "",
        is_many: false,
    },
];

/// One of those that a connector of several places reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub place: String,
    /// What it calls itself.
    pub name: String,
    /// "38 entries", or why it could not be read the last time.
    pub says: String,
    pub is_in_trouble: bool,
}

/// A connector as the server last told of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Connector {
    pub kind: &'static Kind,
    /// Where it reads; none when it is not connected.
    pub place: Option<String>,
    /// "Obsidian vault, 312 notes", or why it cannot be read now.
    pub says: String,
    pub is_in_trouble: bool,
    /// Places found on the server's computer, one of which may be the owner's.
    pub suggested: Vec<String>,
    /// All that one of several places reads.
    pub sources: Vec<Source>,
}

impl Connector {
    /// The place to connect of one that has no other: nothing is written for it.
    pub fn only_place(&self) -> Option<&str> {
        let is_only = self.kind.place.is_empty() && !self.is_connected();
        is_only.then(|| self.suggested.first())?.map(String::as_str)
    }

    pub fn is_connected(&self) -> bool {
        self.place.is_some() || !self.sources.is_empty()
    }
}

/// A request to send: its key, its method and what goes with it.
pub type Request = (&'static str, &'static str, Value);

/// What a client knows of them, and what it waits for. One change goes at a time.
#[derive(Default)]
pub struct Connectors {
    known: Option<Vec<Connector>>,
    /// It was asked how they are.
    looking: bool,
    /// A change was asked before that answer came, which then tells of what was before it. No other
    /// look goes until it came: the two answers could not be told apart.
    is_look_overtaken: bool,
    /// The connector that is being connected or disconnected, and which of its places is leaving alone.
    changing: Option<(&'static Kind, Option<String>)>,
    /// What went wrong with one last time.
    failure: Option<(&'static Kind, String)>,
    /// Why the server did not tell of them.
    unknown: Option<String>,
}

/// Whether the server of this configuration has connectors.
pub fn are_there(config: &Value) -> bool {
    config["environment"]["capabilities"][CAPABILITY] == true
}

fn kind(id: &str) -> Option<&'static Kind> {
    KINDS.iter().find(|kind| kind.id == id)
}

fn source(one: &Value) -> Option<Source> {
    // It is sent back as it is, to take this one away.
    let place = one["place"].as_str().filter(|place| !place.is_empty())?;
    Some(Source {
        place: place.to_owned(),
        name: filled(&one["name"]).map_or_else(|| place.to_owned(), |name| one_line(&name)),
        says: one_line(one["says"].as_str().unwrap_or_default()),
        is_in_trouble: one["isInTrouble"] == true,
    })
}

/// None for an answer that is not one. A connector that this client does not know is left out.
fn read(answer: &Value) -> Option<Vec<Connector>> {
    let told = answer["connectors"].as_array()?;
    let known = told.iter().filter_map(|one| {
        let suggested = one["suggested"].as_array().into_iter().flatten();
        Some(Connector {
            kind: kind(one["id"].as_str()?)?,
            place: filled(&one["place"]).map(|place| one_line(&place)),
            says: one_line(one["says"].as_str().unwrap_or_default()),
            is_in_trouble: one["isInTrouble"] == true,
            suggested: suggested
                .filter_map(Value::as_str)
                .filter(|path| !path.trim().is_empty())
                .map(str::to_owned)
                .collect(),
            sources: one["places"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(source)
                .collect(),
        })
    });
    Some(known.collect())
}

impl Connectors {
    /// None until the server told of them.
    pub fn known(&self) -> Option<&[Connector]> {
        self.known.as_deref()
    }

    pub fn is_changing(&self, id: &str) -> bool {
        self.changing
            .as_ref()
            .is_some_and(|(kind, _)| kind.id == id)
    }

    /// Whether one of its several places is being taken away.
    pub fn is_leaving(&self, id: &str, place: &str) -> bool {
        let changing = self.changing.as_ref();
        changing.is_some_and(|(kind, leaving)| kind.id == id && leaving.as_deref() == Some(place))
    }

    /// Why the last change of a connector was refused.
    pub fn failure(&self, id: &str) -> Option<&str> {
        let (kind, why) = self.failure.as_ref()?;
        (kind.id == id).then_some(why)
    }

    /// Why the server did not tell of them.
    pub fn unknown(&self) -> Option<&str> {
        self.unknown.as_deref()
    }

    /// Nothing is known of them, nor asked: a new connection forgets them.
    pub fn is_to_ask(&self) -> bool {
        !self.is_waiting() && self.known.is_none() && self.unknown.is_none()
    }

    fn is_waiting(&self) -> bool {
        self.looking || self.is_look_overtaken || self.changing.is_some()
    }

    /// Asks how they are, as their page opens. What failed before is forgotten.
    pub fn look(&mut self) -> Option<Request> {
        if self.changing.is_none() {
            self.failure = None;
        }
        if self.is_waiting() {
            return None;
        }
        self.unknown = None;
        self.looking = true;
        Some((LOOK_KEY, LOOK, json!({})))
    }

    /// Connects one to a place, or has it read another. None when nothing is written, or while it waits.
    pub fn connect(&mut self, id: &str, place: &str) -> Option<Request> {
        // The name of a folder may end with a blank, but what is written by hand ends with one by mistake.
        let is_suggested = |one: &Connector| one.suggested.iter().any(|path| path == place);
        let is_known = self.known().is_some_and(|all| all.iter().any(is_suggested));
        let place = if is_known { place } else { place.trim() };
        if place.is_empty() {
            return None;
        }
        self.change(id, None)?;
        Some((CHANGE_KEY, CONNECT, json!({"id": id, "place": place})))
    }

    pub fn disconnect(&mut self, id: &str) -> Option<Request> {
        self.change(id, None)?;
        Some((CHANGE_KEY, DISCONNECT, json!({"id": id})))
    }

    /// Takes away one of its several places.
    pub fn remove(&mut self, id: &str, place: &str) -> Option<Request> {
        self.change(id, Some(place.to_owned()))?;
        Some((CHANGE_KEY, DISCONNECT, json!({"id": id, "place": place})))
    }

    fn change(&mut self, id: &str, leaving: Option<String>) -> Option<()> {
        if self.changing.is_some() {
            return None;
        }
        self.changing = Some((kind(id)?, leaving));
        self.is_look_overtaken |= std::mem::take(&mut self.looking);
        self.failure = None;
        Some(())
    }

    /// Hears the server; false when `key` was not asked here.
    pub fn hear(&mut self, key: &str, result: &Result<Value, String>) -> bool {
        let changed = match key {
            LOOK_KEY if std::mem::take(&mut self.looking) => None,
            LOOK_KEY => {
                self.is_look_overtaken = false;
                return true;
            }
            CHANGE_KEY => self.changing.take(),
            _ => return false,
        };
        let told = match result {
            Ok(answer) => read(answer).ok_or("The server's answer cannot be read.".to_owned()),
            Err(why) => Err(why.clone()),
        };
        match (told, changed) {
            (Ok(known), _) => {
                self.known = Some(known);
                self.unknown = None;
            }
            (Err(why), Some((kind, _))) => self.failure = Some((kind, why)),
            (Err(why), None) => self.unknown = Some(why),
        }
        true
    }

    /// The connection is gone, and with it the answer to what was asked.
    pub fn lose(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(place: Value, says: &str) -> Value {
        json!({"connectors": [
            {"id": "notes", "place": place, "says": says, "isInTrouble": false,
                "suggested": ["/home/me/Vault", 3, ""]},
            {"id": "of-a-later-server", "place": "/x", "says": "", "isInTrouble": false,
                "suggested": []},
        ]})
    }

    #[test]
    fn they_are_told_connected_and_disconnected() {
        let mut connectors = Connectors::default();
        assert!(connectors.is_to_ask());
        assert_eq!(connectors.look(), Some((LOOK_KEY, LOOK, json!({}))));
        assert!(!connectors.is_to_ask());
        assert!(connectors.hear(LOOK_KEY, &Ok(told(Value::Null, ""))));
        let [notes] = connectors.known().unwrap() else {
            panic!("one that this client knows");
        };
        assert_eq!((notes.kind.name, &notes.place), ("Notes", &None));
        assert_eq!(notes.suggested, ["/home/me/Vault"]);

        let asked = connectors.connect("notes", " ~/Vault ");
        let payload = json!({"id": "notes", "place": "~/Vault"});
        assert_eq!(asked, Some((CHANGE_KEY, CONNECT, payload)));
        assert!(connectors.is_changing("notes"));
        // A second press asks nothing more.
        assert_eq!(connectors.connect("notes", "~/Other"), None);
        assert_eq!(connectors.disconnect("notes"), None);
        connectors.hear(
            CHANGE_KEY,
            &Ok(told(json!("/home/me/Vault"), "Obsidian vault,\n3 notes")),
        );
        let notes = &connectors.known().unwrap()[0];
        assert_eq!(notes.place.as_deref(), Some("/home/me/Vault"));
        assert_eq!(notes.says, "Obsidian vault, 3 notes");
        assert!(!connectors.is_changing("notes"));

        let asked = connectors.disconnect("notes");
        assert_eq!(
            asked,
            Some((CHANGE_KEY, DISCONNECT, json!({"id": "notes"})))
        );
    }

    #[test]
    fn one_without_a_place_to_write_is_connected_to_what_the_server_says() {
        let mut connectors = Connectors::default();
        let told = |place: Value, suggested: Value| {
            json!({"connectors": [
                {"id": "github", "place": place, "says": "", "suggested": suggested},
                {"id": "notes", "place": null, "says": "", "suggested": ["/home/me/Vault"]},
            ]})
        };
        connectors.look();
        connectors.hear(LOOK_KEY, &Ok(told(Value::Null, json!(["github.com"]))));
        let places = |connectors: &Connectors| -> Vec<Option<String>> {
            let known = connectors.known().unwrap().iter();
            known
                .map(|one| one.only_place().map(str::to_owned))
                .collect()
        };
        assert_eq!(places(&connectors), [Some("github.com".to_owned()), None]);
        let payload = json!({"id": "github", "place": "github.com"});
        assert_eq!(
            connectors.connect("github", "github.com"),
            Some((CHANGE_KEY, CONNECT, payload))
        );
        connectors.hear(CHANGE_KEY, &Ok(told(json!("github.com"), json!([]))));
        assert_eq!(places(&connectors), [None, None]);
        assert!(connectors.known().unwrap()[0].is_connected());
    }

    #[test]
    fn a_refusal_is_said_of_its_connector_until_the_next_try() {
        let mut connectors = Connectors::default();
        connectors.look();
        connectors.hear(LOOK_KEY, &Ok(told(Value::Null, "")));
        connectors.connect("notes", "~");
        connectors.hear(CHANGE_KEY, &Err("Choose the one of your notes.".into()));
        assert_eq!(
            connectors.failure("notes"),
            Some("Choose the one of your notes.")
        );
        assert!(connectors.known().is_some() && connectors.unknown().is_none());
        connectors.connect("notes", "~/Vault");
        assert_eq!(connectors.failure("notes"), None);
    }

    #[test]
    fn what_is_not_there_is_not_asked_nor_taken() {
        let mut connectors = Connectors::default();
        assert_eq!(connectors.connect("notes", "  "), None);
        assert_eq!(connectors.connect("mail", "~/x"), None);
        assert!(!connectors.is_changing("notes"));
        assert!(!connectors.hear("another", &Ok(json!({}))));
        connectors.look();
        connectors.hear(LOOK_KEY, &Ok(json!({"connectors": 3})));
        assert!(connectors.known().is_none());
        assert_eq!(
            connectors.unknown(),
            Some("The server's answer cannot be read.")
        );
        assert!(are_there(
            &json!({"environment": {"capabilities": {"connectors": true}}})
        ));
        assert!(!are_there(&json!({"environment": {}})));
    }

    #[test]
    fn the_answer_to_a_look_is_not_that_of_a_change() {
        let mut connectors = Connectors::default();
        connectors.look();
        connectors.connect("notes", "~/Vault");
        // Of before the change: it frees no button, and its failure is not the change's.
        assert!(connectors.hear(LOOK_KEY, &Err("The disk is away.".into())));
        assert!(connectors.is_changing("notes"));
        assert_eq!(
            (connectors.failure("notes"), connectors.unknown()),
            (None, None)
        );
        connectors.hear(CHANGE_KEY, &Ok(told(json!("/home/me/Vault"), "3 notes")));
        assert!(!connectors.is_changing("notes") && connectors.known().is_some());
    }

    #[test]
    fn a_late_answer_is_not_taken_for_that_of_a_later_look() {
        let mut connectors = Connectors::default();
        connectors.look();
        connectors.disconnect("notes");
        connectors.hear(CHANGE_KEY, &Ok(told(Value::Null, "")));
        // The page is opened again, while the first look is still not answered.
        assert_eq!(connectors.look(), None);
        connectors.hear(LOOK_KEY, &Ok(told(json!("/home/me/Vault"), "3 notes")));
        assert_eq!(connectors.known().unwrap()[0].place, None);
        assert!(connectors.look().is_some());
    }

    #[test]
    fn a_folder_that_was_found_is_connected_by_its_exact_name() {
        let mut connectors = Connectors::default();
        connectors.look();
        let mut answer = told(Value::Null, "");
        answer["connectors"][0]["suggested"] = json!(["/home/me/Vault "]);
        connectors.hear(LOOK_KEY, &Ok(answer));
        let (_, _, payload) = connectors.connect("notes", "/home/me/Vault ").unwrap();
        assert_eq!(payload["place"], "/home/me/Vault ");
    }

    #[test]
    fn feeds_are_added_and_leave_one_by_one() {
        let feeds = |places: Value| {
            json!({"connectors": [{"id": "feeds", "place": null, "says": "", "isInTrouble": false,
                "suggested": [], "places": places}]})
        };
        let mut connectors = Connectors::default();
        connectors.look();
        connectors.hear(LOOK_KEY, &Ok(feeds(json!([]))));
        assert!(!connectors.known().unwrap()[0].is_connected());
        let address = "https://blog.example/feed.xml";
        let on = json!([
            {"place": address, "name": "A\nblog", "says": "2 entries", "isInTrouble": false},
            {"place": "https://x.example/", "name": " ", "says": "No.", "isInTrouble": true},
            {"place": "", "name": "none"}, 3,
        ]);
        let (_, _, payload) = connectors.connect("feeds", " blog.example ").unwrap();
        assert_eq!(payload, json!({"id": "feeds", "place": "blog.example"}));
        connectors.hear(CHANGE_KEY, &Ok(feeds(on)));
        let known = &connectors.known().unwrap()[0];
        assert!(known.is_connected() && known.place.is_none());
        let told = known.sources.iter();
        let told: Vec<_> = told
            .map(|one| (one.name.as_str(), one.is_in_trouble))
            .collect();
        assert_eq!(told, [("A blog", false), ("https://x.example/", true)]);

        let (_, method, payload) = connectors.remove("feeds", address).unwrap();
        assert_eq!(
            (method, payload),
            (DISCONNECT, json!({"id": "feeds", "place": address}))
        );
        assert!(connectors.is_changing("feeds") && connectors.is_leaving("feeds", address));
        assert!(!connectors.is_leaving("feeds", "https://x.example/"));
        connectors.hear(CHANGE_KEY, &Ok(feeds(json!([]))));
        assert!(!connectors.is_leaving("feeds", address));
    }

    #[test]
    fn a_lost_connection_leaves_nothing_waiting() {
        let mut connectors = Connectors::default();
        connectors.connect("notes", "~/Vault");
        connectors.lose();
        assert!(connectors.is_to_ask());
    }
}
