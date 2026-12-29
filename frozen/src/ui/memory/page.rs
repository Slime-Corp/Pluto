//! The memory's rows on Settings, Personalization: what it keeps by subject, what was forgotten and
//! changed, what is brought from another assistant and taken away, and who receives it.

use eframe::egui;
use pluto_core::memory::written::{Brought, Writes};
use pluto_core::memory::{self, Call, Setting, State, brought, taken};
use serde_json::json;

use super::Fills;
use crate::app::App;
use crate::ui::memory_settings::CLEAR_COMMAND;
use crate::ui::settings::{Control, Row, RowAction, Section, relative_time_label};
use crate::ui::thread_menu::Confirm;

/// How many changes are listed before all of them are asked for.
const LATEST: usize = 5;

fn row(id: &str, title: &str, description: &str, control: Control) -> Row {
    Row {
        id: id.into(),
        title: title.into(),
        description: description.into(),
        status: None,
        layers: false,
        reset: false,
        control,
    }
}

fn button(label: &'static str, icon: &'static str) -> Control {
    Control::OutlineXs { label, icon }
}

fn section(title: &str, rows: Vec<Row>) -> Section {
    Section {
        title: title.into(),
        project: None,
        unavailable: None,
        rows,
    }
}

fn since(at: Option<chrono::DateTime<chrono::Utc>>, now: chrono::DateTime<chrono::Utc>) -> String {
    let at = at.map(|at| relative_time_label(&at.to_rfc3339(), now));
    at.unwrap_or_default()
}

impl App {
    pub(crate) fn thread_title(&self, id: &str) -> Option<String> {
        let thread = self.state.threads.iter().find(|thread| thread.id == id)?;
        Some(thread.title.clone())
    }

    fn project_title(&self, id: &str) -> Option<String> {
        Some(self.state.project(id)?.title.clone())
    }

    /// The memory's part of the page, on a server that keeps it itself.
    pub(crate) fn remembered_sections(&self) -> Vec<Section> {
        let Some(state) = self.remembered.state() else {
            return vec![section("Memory", vec![self.memory_absence()])];
        };
        let mut sections = vec![section("Memory", self.memory_switches(&state))];
        let subjects = state.subjects();
        if subjects.is_empty() {
            let none = "It notes what helps from your chats, and what you tell it here.";
            let none = row("memory-none", "Nothing yet", none, Control::None);
            sections.push(section("What it keeps", vec![none]));
        }
        for (subject, entries) in subjects {
            let rows = entries.into_iter().map(|entry| {
                let from = entry.told_by(|id| self.thread_title(id));
                let title = format!("{from}, {}", since(entry.updated_at, self.now));
                let id = format!("remembered:{}", entry.id);
                row(&id, &title, &entry.shown(), button("Edit", "pencil"))
            });
            sections.push(section(&subject, rows.collect()));
        }
        let forgotten: Vec<Row> = state
            .forgotten()
            .map(|change| {
                let title = format!("Forgotten {}", since(change.at, self.now));
                let title = self.with_project(title, change.project());
                let id = format!("memory-undo:{}", change.id);
                let back = button("Bring back", "undo-2");
                row(&id, &title, &change.gone().join("\n"), back)
            })
            .collect();
        if !forgotten.is_empty() {
            let kept = row("memory-kept", memory::KEPT, "", Control::None);
            let rows = std::iter::once(kept).chain(forgotten);
            sections.push(section("Forgotten", rows.collect()));
        }
        sections.extend(self.memory_changes(&state));
        sections.push(self.memory_brought(&state));
        sections.extend(self.memory_receivers(&state));
        sections.extend(self.private_projects(&state));
        sections
    }

    fn with_project(&self, title: String, project: Option<&str>) -> String {
        match project.map(|id| self.project_title(id)) {
            None => title,
            Some(Some(project)) => format!("{title}, in {project}"),
            Some(None) => format!("{title}, in a project that is gone"),
        }
    }

    /// Why nothing is known of the memory.
    fn memory_absence(&self) -> Row {
        let live = &self.remembered.live;
        match live.failure() {
            Some(failure) => row(
                "memory-retry",
                "Could not read the memory",
                failure,
                button("Try again", "rotate-cw"),
            ),
            None if !self.connected() => row(
                "memory-status",
                "Not connected",
                "The memory shows again when the server is back.",
                Control::None,
            ),
            None => row("memory-status", "Loading\u{2026}", "", Control::None),
        }
    }

    fn memory_switches(&self, state: &State) -> Vec<Row> {
        let mut rows = Vec::new();
        if !self.memory_listens() {
            rows.push(Row {
                title: "What follows may be old".into(),
                ..self.memory_absence()
            });
        }
        if let Some(problem) = &state.problem {
            let title = "Something is wrong with its file";
            rows.push(row("memory-problem", title, problem, Control::None));
        }
        let learn = "After a chat goes quiet, its own agent reads it and notes what it taught about \
                     you. A chat with a local model is read by a local model only.";
        let learn = match state.readings() {
            Some(cost) => format!("{learn} {cost}"),
            None => learn.to_owned(),
        };
        let switches = [
            (
                "memory-enabled",
                "Use memory",
                "Your chats know what follows, and note what you ask them to remember. Off, \
                 nothing is used nor noted, and nothing is lost.",
                state.enabled,
            ),
            ("memory-auto", "Learn from chats", &learn, state.learn),
            (
                "memory-sensitive",
                "Keep private subjects too",
                "Health, beliefs, money. Off, it does not note them.",
                state.sensitive,
            ),
        ];
        rows.extend(
            switches.map(|(id, title, text, on)| row(id, title, text, Control::Switch(on))),
        );
        rows.push(row(
            "memory-say",
            "Say what to change",
            "\u{201c}I moved to Lyon\u{201d}, \u{201c}Forget the cooking\u{201d}: the model that \
             writes your titles makes the change.",
            button("Say", "message-square"),
        ));
        rows.push(row(
            "memory-add",
            "Add a memory",
            "Write something your chats should know about you.",
            button("Add", "plus"),
        ));
        if state.of(None).next().is_some() {
            rows.push(row(
                "memory-clear",
                "Forget everything",
                "It can be brought back for 30 days.",
                Control::Destructive {
                    label: "Forget all",
                    icon: "trash-2",
                },
            ));
        }
        rows
    }

    /// What was added and corrected, by whom, to be undone.
    fn memory_changes(&self, state: &State) -> Option<Section> {
        let total = state.undoable().count();
        let shown = if self.remembered.every_change {
            total
        } else {
            LATEST
        };
        let changes = state.undoable().take(shown).map(|change| {
            let from = change.told_by(|id| self.thread_title(id));
            let title = format!("{from}, {}", since(change.at, self.now));
            let title = self.with_project(title, change.project());
            let id = format!("memory-undo:{}", change.id);
            row(
                &id,
                &title,
                &change.lines().join("\n"),
                button("Undo", "undo-2"),
            )
        });
        let mut rows: Vec<Row> = changes.collect();
        if total > shown {
            let title = format!("{} more", total - shown);
            let all = button("Show all", "chevron-down");
            rows.push(row("memory-changes", &title, "", all));
        }
        (!rows.is_empty()).then(|| section("Latest changes", rows))
    }

    fn memory_brought(&self, state: &State) -> Section {
        let mut rows = vec![
            row(
                "memory-question",
                "From another assistant",
                &format!("Ask it this, then paste its answer: {}", brought::QUESTION),
                button("Copy", "copy"),
            ),
            row(
                "memory-answer",
                "Its answer",
                "You then choose what to keep, line by line.",
                button("Paste", "square-pen"),
            ),
        ];
        let lines = &self.remembered.brought;
        rows.extend(lines.iter().enumerate().map(|(place, line)| {
            let title = if line.kept { "Kept" } else { "Refused" };
            let id = format!("memory-brought:{place}");
            row(&id, title, &line.new.text, Control::Switch(line.kept))
        }));
        if !lines.is_empty() {
            let kept = lines.iter().filter(|line| line.kept).count();
            let title = format!("{kept} of {} to keep", lines.len());
            rows.push(row("memory-keep", &title, "", button("Keep them", "check")));
            let again = "Leave it all";
            rows.push(row("memory-drop", again, "", button("Discard", "x")));
        }
        if !state.entries.is_empty() {
            rows.push(row(
                "memory-export",
                "Take it elsewhere",
                "A folder with a Markdown file for each subject and each project.",
                button("Export", "download"),
            ));
        }
        section("Bring it, take it", rows)
    }

    /// Which agents receive the memory.
    fn memory_receivers(&self, state: &State) -> Option<Section> {
        let agents = self.providers().iter();
        let agents = agents.filter(|agent| agent["enabled"] == true && agent["installed"] == true);
        let rows: Vec<Row> = agents
            .filter_map(|agent| {
                let id = agent["instanceId"].as_str()?;
                let name = agent["displayName"].as_str().unwrap_or(id);
                let on = !state.withheld_from.iter().any(|withheld| withheld == id);
                let row_id = format!("memory-agent:{id}");
                let text = "Its chats receive your memory, and are read.";
                Some(row(&row_id, name, text, Control::Switch(on)))
            })
            .collect();
        (!rows.is_empty()).then(|| section("Who receives it", rows))
    }

    /// The projects that nothing leaves, and how to add one.
    fn private_projects(&self, state: &State) -> Option<Section> {
        let private = state.private_projects.iter().map(|id| {
            let title = self.project_title(id);
            let title = title.unwrap_or_else(|| "A project that is gone".into());
            let text = "Nothing said there reaches your other chats.";
            let row_id = format!("memory-private:{id}");
            row(&row_id, &title, text, Control::Switch(true))
        });
        let mut rows: Vec<Row> = private.collect();
        let mut open: Vec<(String, String)> = self
            .state
            .projects
            .iter()
            .filter(|project| !state.private_projects.contains(&project.id))
            .filter(|project| !self.is_chats(project) || self.is_chat_project(project))
            .map(|project| (project.id.clone(), project.title.clone()))
            .collect();
        open.sort_by_key(|(_, title)| title.to_lowercase());
        if !open.is_empty() {
            open.insert(0, (String::new(), "Choose\u{2026}".into()));
            rows.push(row(
                "memory-private",
                "Make a project private",
                "Your chats can look up the names, dates and threads of the others.",
                Control::Select {
                    value: String::new(),
                    options: open,
                    width: 200.0,
                    icon: None,
                },
            ));
        }
        (!rows.is_empty()).then(|| section("Private projects", rows))
    }

    pub(crate) fn apply_remembered(&mut self, ctx: &egui::Context, id: &str, action: RowAction) {
        let set = |setting| Call::Set(setting);
        let call = match (id.split_once(':').unwrap_or((id, "")), action) {
            (("memory-enabled", _), RowAction::Toggle(on)) => set(Setting::Enabled(on)),
            (("memory-auto", _), RowAction::Toggle(on)) => set(Setting::Learn(on)),
            (("memory-sensitive", _), RowAction::Toggle(on)) => set(Setting::Sensitive(on)),
            (("memory-agent", agent), RowAction::Toggle(on)) => {
                set(Setting::Agent(agent.to_owned(), on))
            }
            (("memory-private", project), RowAction::Toggle(on)) => {
                set(Setting::Private(project.to_owned(), on))
            }
            (("memory-private", _), RowAction::Select(project)) if !project.is_empty() => {
                set(Setting::Private(project, true))
            }
            (("memory-undo", change), RowAction::Click) => Call::Undo {
                change: change.to_owned(),
            },
            (("memory-brought", place), RowAction::Toggle(on)) => {
                let place = place.parse::<usize>().ok();
                let line = place.and_then(|place| self.remembered.brought.get_mut(place));
                if let Some(line) = line {
                    line.kept = on;
                }
                return;
            }
            (("remembered", id), RowAction::Click) => return self.correct_remembered(id),
            ((id, _), RowAction::Click) => return self.press_remembered(ctx, id),
            _ => return,
        };
        self.change_remembered(call);
    }

    fn press_remembered(&mut self, ctx: &egui::Context, id: &str) {
        match id {
            "memory-retry" => self.retry_memory(),
            "memory-say" => self.write_memory(Fills::Memory(Writes::Sentence), String::new()),
            "memory-add" => self.add_remembered(None),
            "memory-answer" => self.write_memory(Fills::Answer, String::new()),
            "memory-question" => ctx.copy_text(brought::QUESTION.to_owned()),
            "memory-changes" => self.remembered.every_change = true,
            "memory-drop" => self.remembered.brought.clear(),
            "memory-keep" => self.keep_brought(),
            "memory-export" => self.export_memory(ctx),
            "memory-clear" => {
                self.confirm = Some(Confirm {
                    title: "Forget everything?".into(),
                    message: "Your chats will know nothing more of you. This page can bring it \
                              back for 30 days."
                        .into(),
                    confirm_label: "Forget all",
                    command: json!({"type": CLEAR_COMMAND}),
                    more: Vec::new(),
                });
            }
            _ => {}
        }
    }

    /// Keeps the lines that were not refused; they show until the server took them.
    fn keep_brought(&mut self) {
        if self.remembered.keeping.is_some() {
            return;
        }
        let Some(call) = Brought::keep(&self.remembered.brought) else {
            self.remembered.brought.clear();
            return;
        };
        if self.memory_listens() {
            self.remembered.keeping = Some(self.ask_memory(call));
        } else {
            self.change_remembered(call);
        }
    }

    fn export_memory(&self, ctx: &egui::Context) {
        if let Some(state) = self.remembered.state() {
            let files = taken::files(&state, |id| self.project_title(id));
            let files = files.into_iter().map(|file| (file.name, file.text));
            crate::ui::media::save_text_folder(taken::FOLDER, files.collect(), ctx);
        }
    }
}
