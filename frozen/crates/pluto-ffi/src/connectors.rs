//! The connectors on the phone (`pluto_core::connectors`): what the owner lets every chat's agent read
//! besides their chats. The folders are those of the computer that runs the server.

use pluto_core::connectors::{self, Connector, Request};

use crate::Core;
use crate::session::{Session, sentence};

/// One of those that a connector of several places reads.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ConnectorSource {
    pub place: String,
    pub name: String,
    /// "38 entries", or why it could not be read the last time.
    pub says: String,
    pub is_leaving: bool,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ConnectorRow {
    pub id: String,
    pub name: String,
    pub icon: String,
    /// What it gives the chats.
    pub about: String,
    /// What is to be written to connect it; empty where there is nothing to write.
    pub place_label: String,
    /// Such a place, shown where nothing is written yet.
    pub place_hint: String,
    /// Where that place is.
    pub whereabouts: String,
    /// It reads several, added one by one.
    pub is_many: bool,
    /// Its place to connect, where it has no other and nothing is to be written.
    pub only_place: Option<String>,
    /// Where it reads; none when it is not connected.
    pub place: Option<String>,
    /// "Obsidian vault, 312 notes", or why it cannot be read now.
    pub says: String,
    pub is_in_trouble: bool,
    /// Places found on the server's computer.
    pub suggested: Vec<String>,
    /// All that one of several places reads.
    pub sources: Vec<ConnectorSource>,
    pub is_connected: bool,
    /// The server was asked to connect it, or to disconnect it.
    pub is_changing: bool,
    /// Why the last change was refused.
    pub failure: Option<String>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ConnectorsView {
    /// None until the server told of them.
    pub connectors: Option<Vec<ConnectorRow>>,
    /// Why it did not.
    pub unknown: Option<String>,
    /// They are to be asked for by the page that shows them, as after a reconnection.
    pub is_to_ask: bool,
}

fn row(all: &connectors::Connectors, connector: &Connector) -> ConnectorRow {
    let kind = connector.kind;
    let sources = connector.sources.iter().map(|one| ConnectorSource {
        place: one.place.clone(),
        name: one.name.clone(),
        says: one.says.clone(),
        is_leaving: all.is_leaving(kind.id, &one.place),
    });
    ConnectorRow {
        id: kind.id.into(),
        name: kind.name.into(),
        icon: kind.icon.into(),
        about: kind.about.into(),
        place_label: kind.place.into(),
        place_hint: kind.hint.into(),
        whereabouts: kind.whereabouts.into(),
        is_many: kind.is_many,
        only_place: connector.only_place().map(str::to_owned),
        place: connector.place.clone(),
        says: connector.says.clone(),
        is_in_trouble: connector.is_in_trouble,
        suggested: connector.suggested.clone(),
        sources: sources.collect(),
        is_connected: connector.is_connected(),
        is_changing: all.is_changing(kind.id),
        failure: all.failure(kind.id).map(sentence),
    }
}

fn ask(
    session: &mut Session,
    request: impl FnOnce(&mut connectors::Connectors) -> Option<Request>,
) {
    // Nothing is left waiting for an answer that cannot come.
    if !session.net.online() || !connectors::are_there(&session.state.config) {
        return;
    }
    if let Some((key, method, payload)) = request(&mut session.connectors) {
        session.request(key, method, payload);
    }
}

#[uniffi::export]
impl Core {
    pub fn has_connectors(&self) -> bool {
        self.read(|app| connectors::are_there(&app.session.state.config))
    }

    /// Asks how they are, as their page opens.
    pub fn look_at_connectors(&self) {
        self.update(|app, _| ask(&mut app.session, connectors::Connectors::look));
    }

    pub fn connectors(&self) -> ConnectorsView {
        self.read(|app| {
            let all = &app.session.connectors;
            let known = all.known();
            ConnectorsView {
                connectors: known.map(|known| known.iter().map(|one| row(all, one)).collect()),
                unknown: all.unknown().map(sentence),
                is_to_ask: app.session.net.online() && all.is_to_ask(),
            }
        })
    }

    pub fn connect_connector(&self, id: String, place: String) {
        self.update(|app, _| ask(&mut app.session, |all| all.connect(&id, &place)));
    }

    pub fn disconnect_connector(&self, id: String) {
        self.update(|app, _| ask(&mut app.session, |all| all.disconnect(&id)));
    }

    /// Takes away one of its several places.
    pub fn remove_connector_source(&self, id: String, place: String) {
        self.update(|app, _| ask(&mut app.session, |all| all.remove(&id, &place)));
    }
}

#[cfg(test)]
mod tests {
    use pluto_core::protocol::{Event, Route};
    use serde_json::{Value, json};

    use crate::session::fake_server::{Server, core, online_with};

    fn asked(server: &Server) -> Vec<(String, Value)> {
        let sent = server.requests().into_iter();
        let sent = sent.filter(|(_, method, _)| method.starts_with("connectors."));
        sent.map(|(_, method, payload)| (method.to_owned(), payload))
            .collect()
    }

    #[test]
    fn notes_are_connected_and_disconnected_from_the_phone() {
        let core = core();
        let capabilities = json!({"capabilities": {"connectors": true}});
        let server = online_with(&core, json!({"environment": capabilities}));
        assert!(core.has_connectors());
        assert_eq!(core.connectors().connectors, None);
        asked(&server);
        assert!(core.connectors().is_to_ask);
        core.look_at_connectors();
        assert_eq!(asked(&server), [("connectors.look".to_owned(), json!({}))]);
        assert!(!core.connectors().is_to_ask);
        let says = |key: &str, place: Value| {
            let told = json!({"connectors": [{"id": "notes", "place": place, "says": "3 notes",
                "isInTrouble": false, "suggested": ["/home/me/Vault"]}]});
            server.says(&core, Event::Data(Route::Rpc(key.into()), told));
        };
        says("connectors", Value::Null);
        let notes = || core.connectors().connectors.unwrap().remove(0);
        assert_eq!((notes().place, notes().suggested.len()), (None, 1));
        assert_eq!(notes().place_hint, "~/Notes");

        core.connect_connector("notes".into(), "/home/me/Vault".into());
        assert!(notes().is_changing);
        let payload = json!({"id": "notes", "place": "/home/me/Vault"});
        assert_eq!(asked(&server), [("connectors.connect".to_owned(), payload)]);
        says("connectors-change", json!("/home/me/Vault"));
        assert_eq!(notes().place.as_deref(), Some("/home/me/Vault"));

        core.disconnect_connector("notes".into());
        assert_eq!(asked(&server).len(), 1);
        let why = "The settings cannot be written".to_owned();
        server.says(
            &core,
            Event::Failed(Route::Rpc("connectors-change".into()), why),
        );
        assert!(notes().failure.unwrap().starts_with("The settings"));
        assert!(!notes().is_changing);

        // The page still shows: it asks again once the connection is back, and not before.
        server.says(&core, Event::Disconnected("gone".into()));
        assert!(core.connectors().connectors.is_none() && !core.connectors().is_to_ask);
    }

    #[test]
    fn a_feed_leaves_the_others_from_the_phone() {
        let core = core();
        let capabilities = json!({"capabilities": {"connectors": true}});
        let server = online_with(&core, json!({"environment": capabilities}));
        core.look_at_connectors();
        let told = json!({"connectors": [{"id": "feeds", "place": null, "says": "",
        "isInTrouble": false, "suggested": [], "places": [
            {"place": "https://a.example/", "name": "A", "says": "1 entry", "isInTrouble": false},
            {"place": "https://b.example/", "name": "B", "says": "2 entries", "isInTrouble": false},
        ]}]});
        server.says(&core, Event::Data(Route::Rpc("connectors".into()), told));
        asked(&server);
        let feeds = || core.connectors().connectors.unwrap().remove(0);
        assert!(feeds().is_connected && feeds().is_many && feeds().place.is_none());
        core.remove_connector_source("feeds".into(), "https://b.example/".into());
        let payload = json!({"id": "feeds", "place": "https://b.example/"});
        assert_eq!(
            asked(&server),
            [("connectors.disconnect".to_owned(), payload)]
        );
        let leaving: Vec<_> = feeds().sources.iter().map(|one| one.is_leaving).collect();
        assert_eq!(leaving, [false, true]);
    }

    #[test]
    fn github_is_connected_from_the_phone_without_a_word_to_write() {
        let core = core();
        let capabilities = json!({"capabilities": {"connectors": true}});
        let server = online_with(&core, json!({"environment": capabilities}));
        core.look_at_connectors();
        let told = json!({"connectors": [{"id": "github", "place": null, "says": "",
            "isInTrouble": false, "suggested": ["github.com"]}]});
        server.says(&core, Event::Data(Route::Rpc("connectors".into()), told));
        let github = core.connectors().connectors.unwrap().remove(0);
        assert!(github.place_label.is_empty() && !github.is_connected);
        assert_eq!(github.only_place.as_deref(), Some("github.com"));
    }

    #[test]
    fn an_older_server_is_asked_nothing() {
        let core = core();
        let server = online_with(&core, json!({}));
        core.look_at_connectors();
        core.connect_connector("notes".into(), "~/x".into());
        assert!(!core.has_connectors() && asked(&server).is_empty());
    }

    #[test]
    fn the_phone_can_draw_the_icon_of_each() {
        for kind in &pluto_core::connectors::KINDS {
            assert!(!crate::icons::markup(kind.icon).is_empty(), "{}", kind.id);
        }
    }
}
