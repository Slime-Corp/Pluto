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
    /// What is written to connect it.
    pub place: &'static str,
}

pub const KINDS: [Kind; 1] = [Kind {
    id: "notes",
    name: "Notes",
    icon: "file-text",
    about: "Your chats can search and read your notes: an Obsidian vault, or any folder of Markdown \
            files. Nothing is changed there. What a chat reads goes to the maker of its model.",
    place: "Path of the folder",
}];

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
}

/// A request to send: its key, its method and what goes with it.
pub type Request = (&'static str, &'static str, Value);

/// What a client knows of them, and what it waits for. One change goes at a time.
#[derive(Default)]
pub struct Connectors {
    known: Option<Vec<Connector>>,
    /// It was asked how they are. An answer that a change overtook tells of what was before it.
    looking: bool,
    /// The connector that is being connected or disconnected.
    changing: Option<&'static Kind>,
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
            suggested: suggested.filter_map(filled).collect(),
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
        self.changing.is_some_and(|kind| kind.id == id)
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
        let is_waiting = self.looking || self.changing.is_some();
        !is_waiting && self.known.is_none() && self.unknown.is_none()
    }

    /// Asks how they are, as their page opens. What failed before is forgotten.
    pub fn look(&mut self) -> Option<Request> {
        if self.looking || self.changing.is_some() {
            return None;
        }
        self.failure = None;
        self.unknown = None;
        self.looking = true;
        Some((LOOK_KEY, LOOK, json!({})))
    }

    /// Connects one to a place, or has it read another. None when nothing is written, or while it waits.
    pub fn connect(&mut self, id: &str, place: &str) -> Option<Request> {
        let place = place.trim();
        if place.is_empty() {
            return None;
        }
        self.change(id)?;
        Some((CHANGE_KEY, CONNECT, json!({"id": id, "place": place})))
    }

    pub fn disconnect(&mut self, id: &str) -> Option<Request> {
        self.change(id)?;
        Some((CHANGE_KEY, DISCONNECT, json!({"id": id})))
    }

    fn change(&mut self, id: &str) -> Option<()> {
        if self.changing.is_some() {
            return None;
        }
        self.changing = Some(kind(id)?);
        self.looking = false;
        self.failure = None;
        Some(())
    }

    /// Hears the server; false when `key` was not asked here.
    pub fn hear(&mut self, key: &str, result: &Result<Value, String>) -> bool {
        let changed = match key {
            LOOK_KEY if std::mem::take(&mut self.looking) => None,
            CHANGE_KEY => self.changing.take(),
            _ => return key == LOOK_KEY,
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
            (Err(why), Some(kind)) => self.failure = Some((kind, why)),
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
    fn a_lost_connection_leaves_nothing_waiting() {
        let mut connectors = Connectors::default();
        connectors.connect("notes", "~/Vault");
        connectors.lose();
        assert!(connectors.is_to_ask());
    }
}
