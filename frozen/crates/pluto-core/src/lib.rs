//! What the Pluto clients share: the server connection (`protocol`), the
//! conversation model it fills (`model`) and the timeline built from it
//! (`timeline`, with the published pages, MCP apps and generated images
//! it places).

use std::sync::Arc;
use std::time::Duration;

pub mod access;
pub mod agent_names;
pub mod agent_requests;
pub mod answer_traces;
pub mod background_tasks;
pub mod bot;
pub mod change_request;
pub mod chat_files;
pub mod chat_requests;
pub mod chat_setup;
pub mod chat_templates;
pub mod chat_tools;
pub mod chat_usage;
pub mod chat_versions;
pub mod clone_address;
pub mod command_output;
pub mod commands;
pub mod connectors;
pub mod context;
pub mod deleted_chat_files;
pub mod diagnostics;
pub mod diff;
pub mod document_links;
pub mod durable;
pub mod forge;
#[cfg(any(test, feature = "fuzzing"))]
pub mod fuzzing;
pub mod generated_images;
pub mod html_render;
pub mod http;
pub mod issues;
pub mod library_design;
pub mod library_drawn;
pub mod library_kinds;
pub mod library_made;
mod listing;
pub mod local_plugins;
pub mod local_servers;
pub mod mcp_app;
pub mod mcp_servers;
pub mod media;
pub mod memory;
pub mod merged_threads;
pub mod message_search;
pub mod model;
pub mod model_options;
pub mod notifications;
pub mod order_keys;
pub mod pasted_secrets;
pub mod peer_links;
pub mod phone_alerts;
pub mod projects;
pub mod protocol;
pub mod provider_setup;
pub mod pull_requests;
pub mod read_aloud;
pub mod repositories;
pub mod requests;
pub mod research;
pub mod scheduled_tasks;
pub mod secret_requests;
pub mod server_link;
pub mod server_settings;
pub mod snooze_presets;
pub mod spaces;
pub mod terminal_output;
pub mod text_generators;
pub mod thread_groups;
pub mod thread_handoff;
pub mod thread_tags;
pub mod time_zone;
pub mod timeline;
pub mod tool_presentation;
pub mod undrawn;
pub mod usage_access;
pub mod used_memories;
pub mod version;
pub mod voice;
pub mod waiting_list;
pub mod wake;
pub mod webhook_tasks;
pub mod workflows;
pub mod worktree_layout;
pub mod worktree_setup;

/// Asks the client's interface to redraw, now or after a delay; the
/// connection worker calls it when an event arrives.
#[derive(Clone)]
pub struct Repaint(Arc<dyn Fn(Option<Duration>) + Send + Sync>);

impl Repaint {
    pub fn new(redraw: impl Fn(Option<Duration>) + Send + Sync + 'static) -> Self {
        Self(Arc::new(redraw))
    }

    pub fn now(&self) {
        (self.0)(None);
    }

    pub fn after(&self, delay: Duration) {
        (self.0)(Some(delay));
    }
}
