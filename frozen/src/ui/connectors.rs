//! The connectors on Settings → Personalization: what the owner lets every chat's agent read besides
//! their chats (Pluto, not upstream). The list and its words are `pluto_core::connectors`.

use pluto_core::connectors::{self, Connector, Request};
use serde_json::Value;

use crate::app::App;
use crate::ui::chat_tools::row;
use crate::ui::memory_settings::MEMORY_PAGE;
use crate::ui::settings::{Control, Row, RowAction, Section};

/// Before the id of the connector that a row acts on.
const DISCONNECT_ROW: &str = "connector-off:";
const PLACE_ROW: &str = "connector-place:";
/// Before the id and the number of the place among those suggested, such as `notes:0`.
const SUGGESTED_ROW: &str = "connector-suggested:";
/// Before the id and the number of one of several places, such as `feeds:0`.
const SOURCE_ROW: &str = "connector-source:";

/// What Settings knows of the connectors, asked of the server as the page opens.
#[derive(Default)]
pub(crate) struct ConnectorSettings {
    all: connectors::Connectors,
    /// They were asked for since the page opened.
    asked: bool,
}

/// The place that the end of a row's id stands for, `feeds:0`, and its connector.
fn numbered(
    all: &connectors::Connectors,
    row: &str,
    place: impl Fn(&Connector, usize) -> Option<String>,
) -> Option<(&'static str, String)> {
    let (id, number) = row.split_once(':')?;
    let connector = all.known()?.iter().find(|one| one.kind.id == id)?;
    Some((connector.kind.id, place(connector, number.parse().ok()?)?))
}

impl App {
    pub(crate) fn connectors_section(&self) -> Option<Section> {
        if !connectors::are_there(&self.state.config) {
            return None;
        }
        let all = &self.chat_mode.connectors.all;
        let rows = match (all.known(), all.unknown()) {
            (_, Some(why)) => vec![row("connectors-unknown", "Unknown", why, Control::None)],
            (None, None) => vec![row("connectors-asked", "Looking…", "", Control::None)],
            (Some(known), None) => known
                .iter()
                .flat_map(|one| self.connector_rows(one))
                .collect(),
        };
        Some(Section {
            title: "What chats may read".into(),
            project: None,
            unavailable: None,
            rows,
        })
    }

    fn connector_rows(&self, connector: &Connector) -> Vec<Row> {
        let Connector { kind, place, .. } = connector;
        let all = &self.chat_mode.connectors.all;
        let changing = all.is_changing(kind.id);
        let failure = all.failure(kind.id);
        if let Some(place) = place {
            let about = format!("{} · {place}", connector.says);
            let label = if changing { "Waiting…" } else { "Disconnect" };
            let off = Control::OutlineXs { label, icon: "x" };
            let id = format!("{DISCONNECT_ROW}{}", kind.id);
            return vec![row(&id, kind.name, failure.unwrap_or(&about), off)];
        }
        let label = if changing { "Waiting…" } else { "Connect" };
        if kind.place.is_empty() {
            let id = format!("{SUGGESTED_ROW}{}:0", kind.id);
            let icon = "link-2";
            let on = match connector.only_place() {
                Some(_) => Control::OutlineXs { label, icon },
                None => Control::None,
            };
            return vec![row(&id, kind.name, failure.unwrap_or(kind.about), on)];
        }
        let mut rows = vec![row(kind.id, kind.name, kind.about, Control::None)];
        rows.extend(connector.sources.iter().enumerate().map(|(number, one)| {
            let id = format!("{SOURCE_ROW}{}:{number}", kind.id);
            let leaving = all.is_leaving(kind.id, &one.place);
            let label = if leaving { "Waiting…" } else { "Disconnect" };
            let about = format!("{} · {}", one.says, one.place);
            let off = Control::OutlineXs { label, icon: "x" };
            row(&id, &one.name, &about, off)
        }));
        rows.extend(connector.suggested.iter().enumerate().map(|(place, path)| {
            let id = format!("{SUGGESTED_ROW}{}:{place}", kind.id);
            let name = path.trim_end_matches(['/', '\\']);
            let name = name.rsplit(['/', '\\']).next().unwrap_or(path);
            let icon = "link-2";
            row(&id, name, path, Control::OutlineXs { label, icon })
        }));
        let write = Control::Field {
            value: String::new(),
            placeholder: kind.hint.into(),
            width: 288.0,
        };
        let about = match failure {
            Some(why) => why.to_owned(),
            // What it calls may take a while to answer, and no button of its own says so.
            None if changing && kind.is_many => "Waiting…".to_owned(),
            None => format!("{} Enter connects it.", kind.whereabouts),
        };
        rows.push(row(
            &format!("{PLACE_ROW}{}", kind.id),
            kind.place,
            &about,
            write,
        ));
        rows
    }

    /// Does `action` on a row of [`Self::connectors_section`]; false for another row.
    pub(crate) fn apply_connectors(&mut self, id: &str, action: &RowAction) -> bool {
        let all = &mut self.chat_mode.connectors.all;
        let request = if let Some(id) = id.strip_prefix(DISCONNECT_ROW) {
            all.disconnect(id)
        } else if let (Some(id), RowAction::Text(place)) = (id.strip_prefix(PLACE_ROW), action) {
            all.connect(id, place)
        } else if let Some(suggested) = id.strip_prefix(SUGGESTED_ROW) {
            let place = numbered(all, suggested, |one, number| {
                one.suggested.get(number).cloned()
            });
            place.and_then(|(id, place)| all.connect(id, &place))
        } else if let Some(source) = id.strip_prefix(SOURCE_ROW) {
            let place = numbered(all, source, |one, number| {
                one.sources.get(number).map(|source| source.place.clone())
            });
            place.and_then(|(id, place)| all.remove(id, &place))
        } else {
            return false;
        };
        self.ask_of_connectors(request);
        true
    }

    fn ask_of_connectors(&mut self, request: Option<Request>) {
        if let Some((key, method, payload)) = request {
            self.send_request(key.into(), method, payload);
        }
    }

    /// Every frame: asks for them once as their page opens.
    pub(crate) fn watch_connectors(&mut self) {
        let open = self.settings_page == Some(MEMORY_PAGE)
            && self.connected()
            && connectors::are_there(&self.state.config);
        let connectors = &mut self.chat_mode.connectors;
        if open && !std::mem::replace(&mut connectors.asked, open) {
            let request = connectors.all.look();
            self.ask_of_connectors(request);
        }
        self.chat_mode.connectors.asked = open;
    }

    /// The answers to what this module asks.
    pub(crate) fn connectors_result(&mut self, key: &str, result: &Result<Value, String>) -> bool {
        self.chat_mode.connectors.all.hear(key, result)
    }

    /// The connection dropped, and with it the answer on its way.
    pub(crate) fn connectors_lost(&mut self) {
        self.chat_mode.connectors = ConnectorSettings::default();
    }
}

#[cfg(test)]
#[path = "connectors/tests.rs"]
mod tests;
