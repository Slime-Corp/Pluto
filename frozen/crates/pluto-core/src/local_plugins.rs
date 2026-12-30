//! Local plugins on the server (`docs/rules/local-plugins.md`): host programs driven beside
//! Pluto's built-in tools (Blender, OnlyOffice, Typst). Built-in modules only, probed on demand, never polled.

use serde_json::{Value, json};

use crate::forge::{filled, one_line};

/// Capability advertised by a server that supports local plugins.
pub const CAPABILITY: &str = "localPlugins";
pub const SUBSCRIBE: &str = "localPlugins.subscribe";
pub const PROBE: &str = "localPlugins.probe";
pub const UPDATE: &str = "localPlugins.update";
pub const OPEN_LIVE: &str = "localPlugins.openLive";
pub const CLOSE_LIVE: &str = "localPlugins.closeLive";

/// Blender's id, as a plugin and as the engine of a design.
pub const BLENDER: &str = "blender";
/// The plugin that draws the pages of Office files, whose only setting is its path.
pub const ONLYOFFICE: &str = "onlyoffice";
/// The plugin that sets documents and reports as PDFs: a path, and what a document starts with.
pub const TYPST: &str = "typst";

/// Whether the design that `profile` (`.pluto/design.json`) describes is made with Blender: only
/// such a one opens in it.
pub fn is_made_with_blender(profile: &str) -> bool {
    serde_json::from_str::<Value>(profile)
        .is_ok_and(|profile| profile["engine"]["id"].as_str() == Some(BLENDER))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Unprobed,
    Available,
    Unavailable,
}

impl Status {
    fn read(value: &Value) -> Self {
        match value.as_str() {
            Some("available") => Self::Available,
            Some("unavailable") => Self::Unavailable,
            _ => Self::Unprobed,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Unprobed => "Not checked yet",
            Self::Available => "Available",
            Self::Unavailable => "Unavailable",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    Eevee,
    CyclesCpu,
    CyclesHip,
}

impl Backend {
    pub const ALL: [Self; 3] = [Self::Eevee, Self::CyclesCpu, Self::CyclesHip];

    pub fn id(self) -> &'static str {
        match self {
            Self::Eevee => "eevee",
            Self::CyclesCpu => "cycles-cpu",
            Self::CyclesHip => "cycles-hip",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Eevee => "EEVEE (GPU)",
            Self::CyclesCpu => "Cycles (CPU)",
            Self::CyclesHip => "Cycles (HIP GPU)",
        }
    }

    fn read(value: &Value) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|backend| value.as_str() == Some(backend.id()))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Backends {
    pub eevee: bool,
    pub cycles_cpu: bool,
    pub cycles_hip: bool,
}

impl Backends {
    fn read(value: &Value) -> Self {
        Self {
            eevee: value["eevee"] == true,
            cycles_cpu: value["cyclesCpu"] == true,
            cycles_hip: value["cyclesHip"] == true,
        }
    }

    pub fn supports(&self, backend: Backend) -> bool {
        match backend {
            Backend::Eevee => self.eevee,
            Backend::CyclesCpu => self.cycles_cpu,
            Backend::CyclesHip => self.cycles_hip,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Probe {
    pub status: Status,
    pub binary_path: Option<String>,
    pub version: Option<String>,
    pub tested_range: String,
    pub backends: Backends,
    pub reason: Option<String>,
    pub host_ram_mib: Option<u64>,
    pub probed_at: Option<String>,
}

impl Probe {
    fn read(value: &Value) -> Self {
        Self {
            status: Status::read(&value["status"]),
            binary_path: filled(&value["binaryPath"]).map(|s| one_line(&s)),
            version: filled(&value["version"]).map(|s| one_line(&s)),
            tested_range: filled(&value["testedRange"]).unwrap_or_default(),
            backends: Backends::read(&value["backends"]),
            reason: filled(&value["reason"]).map(|s| one_line(&s)),
            host_ram_mib: value["hostRamMiB"].as_u64(),
            probed_at: filled(&value["probedAt"]),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlenderSettings {
    pub binary_path: String,
    /// None for one that a later server has and this client does not know.
    pub backend: Option<Backend>,
    pub gpu_enabled: bool,
    pub memory_limit_mib: i64,
    pub max_threads: i64,
}

impl BlenderSettings {
    fn read(value: &Value) -> Self {
        Self {
            binary_path: value["binaryPath"].as_str().unwrap_or_default().to_owned(),
            backend: Backend::read(&value["backend"]),
            gpu_enabled: value["gpuEnabled"] == true,
            memory_limit_mib: value["memoryLimitMiB"].as_i64().unwrap_or(2048),
            max_threads: value["maxThreads"].as_i64().unwrap_or(4),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngineOption {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UseDefault {
    pub use_id: String,
    pub label: String,
    pub engines: Vec<EngineOption>,
    pub selected: String,
}

impl UseDefault {
    fn read(value: &Value) -> Option<Self> {
        let use_id = filled(&value["useId"])?;
        let label = one_line(&filled(&value["label"]).unwrap_or_else(|| use_id.clone()));
        let engines: Vec<EngineOption> = value["engines"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|e| {
                let id = filled(&e["id"])?;
                let name = one_line(&filled(&e["name"]).unwrap_or_else(|| id.clone()));
                Some(EngineOption { id, name })
            })
            .collect();
        let selected = filled(&value["selected"])
            .or_else(|| engines.first().map(|e| e.id.clone()))
            .unwrap_or_default();
        Some(Self {
            use_id,
            label,
            engines,
            selected,
        })
    }

    pub fn selected_name(&self) -> &str {
        self.engines
            .iter()
            .find(|e| e.id == self.selected)
            .map_or(self.selected.as_str(), |e| e.name.as_str())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveSession {
    pub session_id: String,
    pub design_folder: String,
    /// Other paths by which the same folder was asked for, through a link.
    pub other_paths: Vec<String>,
    pub blend_file: Option<String>,
    pub started_at: String,
    pub backend: Option<String>,
}

impl LiveSession {
    fn read(value: &Value) -> Option<Self> {
        Some(Self {
            session_id: filled(&value["sessionId"])?,
            design_folder: filled(&value["designFolder"])?,
            other_paths: value["otherPaths"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(filled)
                .collect(),
            blend_file: filled(&value["blendFile"]),
            started_at: filled(&value["startedAt"]).unwrap_or_default(),
            backend: filled(&value["backend"]).map(|s| one_line(&s)),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plugin {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub enabled: bool,
    pub probe: Probe,
    pub settings: BlenderSettings,
    /// The memory and the threads that the server's computer can give at most, where it says so.
    pub most_memory_mib: Option<i64>,
    pub most_threads: Option<i64>,
    pub defaults: Vec<UseDefault>,
}

impl Plugin {
    fn read(value: &Value) -> Option<Self> {
        let id = filled(&value["id"])?;
        let name = one_line(&filled(&value["name"]).unwrap_or_else(|| id.clone()));
        let summary = one_line(value["summary"].as_str().unwrap_or_default());
        let defaults = value["defaults"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(UseDefault::read)
            .collect();
        Some(Self {
            id,
            name,
            summary,
            enabled: value["enabled"] == true,
            probe: Probe::read(&value["probe"]),
            settings: BlenderSettings::read(&value["settings"]),
            most_memory_mib: value["most"]["memoryLimitMiB"].as_i64(),
            most_threads: value["most"]["maxThreads"].as_i64(),
            defaults,
        })
    }
}

impl Plugin {
    /// Whether this computer can render with `backend`, the graphics card allowed or not. Before
    /// it was looked at, nothing is ruled out.
    pub fn can_render_with(&self, backend: Backend) -> bool {
        self.probe.status != Status::Available || self.probe.backends.supports(backend)
    }

    /// Why a render is not made with the backend that was chosen, when it is not: the processor
    /// stands in for the graphics card, as the server does (`pickEffectiveBackend`).
    pub fn stands_in(&self) -> Option<&'static str> {
        let chosen = self.settings.backend?;
        if chosen == Backend::CyclesCpu {
            None
        } else if !self.settings.gpu_enabled {
            Some("Renders use Cycles (CPU) while GPU access is off.")
        } else if !self.can_render_with(chosen) {
            Some("Renders use Cycles (CPU): this computer cannot use the chosen backend.")
        } else {
            None
        }
    }

    /// The backend that renders use, in a word.
    pub fn renders_with(&self) -> &'static str {
        match (self.stands_in(), self.settings.backend) {
            (Some(_), _) => Backend::CyclesCpu.label(),
            (None, Some(backend)) => backend.label(),
            (None, None) => "Another backend",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub plugins: Vec<Plugin>,
    pub live_sessions: Vec<LiveSession>,
    pub problem: Option<String>,
}

impl State {
    pub fn read(value: &Value) -> Option<Self> {
        let plugins = value["plugins"]
            .as_array()?
            .iter()
            .filter_map(Plugin::read)
            .collect();
        let live_sessions = value["liveSessions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(LiveSession::read)
            .collect();
        Some(Self {
            plugins,
            live_sessions,
            problem: filled(&value["problem"]).map(|s| one_line(&s)),
        })
    }

    pub fn plugin(&self, id: &str) -> Option<&Plugin> {
        self.plugins.iter().find(|p| p.id == id)
    }

    pub fn blender(&self) -> Option<&Plugin> {
        self.plugin(BLENDER)
    }

    /// The plugins that this client has no page for: a later server's.
    pub fn others(&self) -> impl Iterator<Item = &Plugin> {
        let has_page = |p: &&Plugin| [BLENDER, ONLYOFFICE, TYPST].contains(&&*p.id);
        self.plugins.iter().filter(move |p| !has_page(p))
    }

    pub fn blender_available(&self) -> bool {
        self.blender()
            .is_some_and(|p| p.enabled && p.probe.status == Status::Available)
    }

    pub fn live_session_for(&self, design_folder: &str) -> Option<&LiveSession> {
        let is_it =
            |path: &String| path.trim_end_matches('/') == design_folder.trim_end_matches('/');
        self.live_sessions
            .iter()
            .find(|s| is_it(&s.design_folder) || s.other_paths.iter().any(is_it))
    }
}

pub fn probe_payload(plugin_id: &str, force: bool) -> Value {
    json!({ "pluginId": plugin_id, "force": force })
}

pub fn set_enabled_payload(plugin_id: &str, enabled: bool) -> Value {
    json!({ "pluginId": plugin_id, "enabled": enabled })
}

pub fn set_backend_payload(plugin_id: &str, backend: Backend) -> Value {
    json!({ "pluginId": plugin_id, "settings": { "backend": backend.id() } })
}

pub fn set_gpu_payload(plugin_id: &str, gpu_enabled: bool) -> Value {
    json!({ "pluginId": plugin_id, "settings": { "gpuEnabled": gpu_enabled } })
}

pub fn set_binary_path_payload(plugin_id: &str, binary_path: &str) -> Value {
    json!({ "pluginId": plugin_id, "settings": { "binaryPath": binary_path.trim() } })
}

pub fn set_limits_payload(plugin_id: &str, memory_limit_mib: i64, max_threads: i64) -> Value {
    json!({
        "pluginId": plugin_id,
        "settings": { "memoryLimitMiB": memory_limit_mib, "maxThreads": max_threads }
    })
}

pub fn set_default_payload(plugin_id: &str, use_id: &str, engine_id: &str) -> Value {
    json!({ "pluginId": plugin_id, "defaults": { use_id: engine_id } })
}

pub fn open_live_payload(design_folder: &str, blend_file: Option<&str>) -> Value {
    match blend_file {
        Some(file) if !file.is_empty() => {
            json!({ "designFolder": design_folder, "blendFile": file })
        }
        _ => json!({ "designFolder": design_folder }),
    }
}

/// `anyway`: even when what is not saved in the window cannot be copied.
pub fn close_live_payload(session_id: &str, anyway: bool) -> Value {
    if anyway {
        json!({ "sessionId": session_id, "anyway": true })
    } else {
        json!({ "sessionId": session_id })
    }
}

/// How the closing of a window ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Closing {
    /// With the place, on the server's computer, of a copy of what was not saved.
    Closed { copy: Option<String> },
    /// It stays open: what is not saved in it could not be copied, for this reason.
    StaysOpen(String),
}

impl Closing {
    pub fn read(value: &Value) -> Self {
        match filled(&value["notCopied"]) {
            Some(why) => Self::StaysOpen(one_line(&why)),
            // A window that was no longer there is closed too.
            None => Self::Closed {
                copy: filled(&value["copyKeptAt"]),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_is_found_by_each_path_that_asked_for_it() {
        let state = State::read(&json!({"plugins": [], "liveSessions": [{"sessionId": "s",
            "designFolder": "/link", "otherPaths": ["/designs/lamp", 3]}]}));
        let state = state.expect("a state");
        for path in ["/link", "/designs/lamp/"] {
            assert!(state.live_session_for(path).is_some(), "{path}");
        }
        assert!(state.live_session_for("/designs").is_none());
    }

    #[test]
    fn a_closing_says_what_became_of_the_unsaved_work() {
        let closed = |copy: Option<&str>| Closing::Closed {
            copy: copy.map(str::to_owned),
        };
        let read = |value| Closing::read(&value);
        assert_eq!(read(json!({"closed": true})), closed(None));
        assert_eq!(read(json!({"closed": false})), closed(None));
        let kept = json!({"closed": true, "copyKeptAt": "/kept/a.blend"});
        assert_eq!(read(kept), closed(Some("/kept/a.blend")));
        let open = json!({"closed": false, "notCopied": "No space\nleft"});
        assert_eq!(read(open), Closing::StaysOpen("No space left".into()));
    }

    #[test]
    fn reads_blender_state_and_live_sessions() {
        let raw = json!({
            "plugins": [{
                "id": "blender",
                "name": "Blender",
                "summary": "3D and renders",
                "enabled": true,
                "probe": {
                    "status": "available",
                    "binaryPath": "/usr/bin/blender",
                    "version": "5.3.1",
                    "testedRange": "4.2–5.x",
                    "backends": { "eevee": true, "cyclesCpu": true, "cyclesHip": true },
                    "hostRamMiB": 65536
                },
                "settings": {
                    "binaryPath": "",
                    "backend": "eevee",
                    "gpuEnabled": true,
                    "memoryLimitMiB": 4096,
                    "maxThreads": 8
                },
                "defaults": [{
                    "useId": "three:a-game",
                    "label": "3D for a game (.glb)",
                    "engines": [
                        {"id": "threejs", "name": "three.js"},
                        {"id": "blender", "name": "Blender"}
                    ],
                    "selected": "blender"
                }]
            }],
            "liveSessions": [{
                "sessionId": "s1",
                "designFolder": "/designs/lamp",
                "startedAt": "2026-12-29T12:00:00Z",
                "backend": "VULKAN"
            }]
        });
        let state = State::read(&raw).expect("valid state");
        assert!(state.blender_available());
        let blender = state.blender().expect("blender");
        assert_eq!(blender.probe.version.as_deref(), Some("5.3.1"));
        assert!(blender.probe.backends.supports(Backend::Eevee));
        assert!(blender.probe.backends.supports(Backend::CyclesHip));
        assert_eq!(blender.defaults[0].selected_name(), "Blender");
        assert_eq!(
            state
                .live_session_for("/designs/lamp/")
                .map(|s| s.session_id.as_str()),
            Some("s1")
        );
    }

    #[test]
    fn rejects_invalid_root_and_tolerates_unknown_plugins() {
        assert_eq!(State::read(&json!({})), None);
        let state = State::read(&json!({
            "plugins": [
                {"id": "onlyoffice", "name": "OnlyOffice", "enabled": true, "defaults": [],
                    "probe": {"status": "available"}, "settings": {"binaryPath": "/opt/office"}},
                {"id": "slime", "name": "SlimeEngine", "enabled": false, "probe": {}, "settings": {}, "defaults": []}],
            "liveSessions": []
        }))
        .expect("tolerant state");
        assert!(!state.blender_available());
        let others: Vec<_> = state.others().map(|p| p.name.as_str()).collect();
        assert_eq!(others, ["SlimeEngine"]);
        let office = state.plugin(ONLYOFFICE).expect("OnlyOffice");
        assert_eq!(office.settings.binary_path, "/opt/office");
    }

    fn blender(status: &str, gpu: bool, backend: &str) -> Plugin {
        let told = json!({"id": "blender", "enabled": true,
            "probe": {"status": status, "backends": {"eevee": true, "cyclesCpu": true}},
            "settings": {"backend": backend, "gpuEnabled": gpu}});
        Plugin::read(&told).expect("a plugin")
    }

    #[test]
    fn says_what_renders_when_the_chosen_backend_does_not() {
        for (gpu, backend, renders) in [
            (true, "eevee", "EEVEE (GPU)"),
            (false, "eevee", "Cycles (CPU)"),
            // This computer has no HIP.
            (true, "cycles-hip", "Cycles (CPU)"),
            (false, "cycles-cpu", "Cycles (CPU)"),
            (true, "cycles-optix", "Another backend"),
        ] {
            let plugin = blender("available", gpu, backend);
            assert_eq!(plugin.renders_with(), renders, "{backend}, GPU {gpu}");
            let is_replaced = renders == "Cycles (CPU)" && backend != "cycles-cpu";
            assert_eq!(plugin.stands_in().is_some(), is_replaced);
        }
        assert!(!blender("available", true, "eevee").can_render_with(Backend::CyclesHip));
        assert!(blender("unprobed", true, "eevee").can_render_with(Backend::CyclesHip));
    }

    #[test]
    fn a_design_says_whether_it_is_made_with_blender() {
        assert!(is_made_with_blender(
            r#"{"version":1,"engine":{"id":"blender","name":"Blender"}}"#
        ));
        for other in [
            r#"{"version":1,"engine":{"id":"threejs"}}"#,
            r#"{"version":1}"#,
            "",
            "[]",
        ] {
            assert!(!is_made_with_blender(other), "{other}");
        }
    }
}
