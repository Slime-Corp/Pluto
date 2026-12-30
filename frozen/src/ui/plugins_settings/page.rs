//! What the Plugins page shows.

use eframe::egui::{Align, Frame, Id, Margin, Pos2, Rect, TextEdit, Ui, UiBuilder, Vec2};
use pluto_core::local_plugins::{self as lp, BLENDER, Backend, LiveSession, Plugin, Status};
use serde_json::Value;

use super::{Program, UPDATE_KEY};
use crate::app::App;
use crate::theme::{self, Weight, font};
use crate::ui::settings::switch;
use crate::ui::settings_parts::{BUTTON, Button, Look, PAD, Sheet, Tone, show_focus, wrapped};
use crate::ui::snooze_dialog::field as outlined;

const SWITCH: f32 = 30.0;
/// The narrowest that the words beside a control are, before they go over it.
const WORDS: f32 = 160.0;
const PATH_FIELD: &str = "plugins-path";

/// What was asked on the page this frame.
enum Act {
    /// Of the program at this place.
    Check(usize),
    Change(Value),
    SavePath(usize),
    Close(String),
}

/// A choice of a row, and whether it is the current one.
struct Choice {
    label: String,
    is_current: bool,
    enabled: bool,
    change: Value,
}

struct Page {
    sheet: Sheet,
    /// The settings can be changed now.
    can_change: bool,
    acts: Vec<Act>,
}

impl App {
    pub(crate) fn plugins_page(&mut self, ui: &mut Ui, left: f32, top: f32, width: f32) -> f32 {
        let is_fresh = self.connected() && self.plugins.live.is_fresh();
        let mut page = Page {
            sheet: Sheet::new(left, top, width),
            can_change: is_fresh && !self.plugins.waits_for(UPDATE_KEY),
            acts: Vec::new(),
        };
        if !self.has_local_plugins() {
            page.only(ui, Tone::Quiet, "This server has no plugins yet.");
            return page.sheet.y;
        }
        let Some(state) = self.plugins.state.clone() else {
            match self.plugins.live.failure() {
                Some(failure) => page.only(ui, Tone::Error, failure),
                None => page.only(ui, Tone::Quiet, "Loading the plugins…"),
            }
            return page.sheet.y;
        };
        if let Some(failure) = self.plugins.live.failure() {
            let old = format!("What this page shows may be old. {failure}");
            page.warning(ui, &old);
        }
        if let Some(problem) = &state.problem {
            page.warning(ui, problem);
        }
        for place in 0..self.plugins.programs.len() {
            let is_checking = self
                .plugins
                .waits_for(self.plugins.programs[place].of.probe_key);
            let program = &mut self.plugins.programs[place];
            let (id, target) = (program.of.id, program.of.target);
            let Some(plugin) = state.plugin(id) else {
                continue;
            };
            let from = page.sheet.y;
            page.program(ui, plugin, (place, program), is_checking, is_fresh);
            let card = Rect::from_min_max(
                Pos2::new(left, from),
                Pos2::new(left + width, page.sheet.y - 32.0),
            );
            self.settings_target_row(ui, target, card);
            page.defaults(ui, plugin);
        }
        page.windows(ui, &state.live_sessions, self.can_ask_for_windows());
        page.others(ui, state.others());
        if state.plugins.is_empty() {
            page.only(ui, Tone::Quiet, "This server has no plugins yet.");
        }
        let (bottom, acts) = (page.sheet.y, page.acts);
        for act in acts {
            match act {
                Act::Check(place) => self.check_program(place, true),
                Act::Change(change) => self.change_plugin(change, None),
                Act::SavePath(place) => {
                    let program = &self.plugins.programs[place];
                    let (id, typed) = (program.of.id, program.path.clone());
                    let change = lp::set_binary_path_payload(id, &typed);
                    self.change_plugin(change, Some((id, typed)));
                }
                Act::Close(window) => self.close_blender(&window, false),
            }
        }
        bottom
    }
}

impl Page {
    fn only(&mut self, ui: &mut Ui, tone: Tone, text: &str) {
        self.sheet.heading(ui, "Plugins", 0.0);
        self.sheet.card(ui, |sheet, ui| sheet.say(ui, tone, text));
    }

    fn warning(&mut self, ui: &mut Ui, text: &str) {
        self.sheet
            .card(ui, |sheet, ui| sheet.say(ui, Tone::Warning, text));
    }

    /// The card of a plugin, with what is `kept` of it and its place among the programs.
    fn program(
        &mut self,
        ui: &mut Ui,
        plugin: &Plugin,
        (place, kept): (usize, &mut Program),
        is_checking: bool,
        is_fresh: bool,
    ) {
        let label = if is_checking {
            "Checking…"
        } else {
            "Refresh"
        };
        let refresh = Button::new(label, Look::Outline)
            .icon("refresh-cw")
            .enabled(is_fresh && !is_checking);
        let room = refresh.width(ui);
        let end = self.sheet.heading(ui, kept.of.name, room);
        let at = Pos2::new(end.x - room, end.y + 2.0);
        if refresh
            .show(ui, at, ui.id().with(("plugins-check", place)))
            .clicked()
        {
            self.acts.push(Act::Check(place));
        }
        let can_change = self.can_change;
        let acts = &mut self.acts;
        self.sheet.card(ui, |sheet, ui| {
            let mut card = Card {
                sheet,
                can_change,
                acts,
            };
            card.status(ui, plugin, kept);
            if plugin.id == BLENDER {
                card.gpu(ui, plugin);
                card.backends(ui, plugin);
                card.limits(ui, plugin);
            }
            card.path(ui, place, kept);
        });
    }

    /// Which engine a design starts with, where there are several.
    fn defaults(&mut self, ui: &mut Ui, plugin: &Plugin) {
        let uses = plugin.defaults.iter().filter(|of| of.engines.len() > 1);
        let uses: Vec<_> = uses.collect();
        if uses.is_empty() {
            return;
        }
        self.sheet.heading(ui, "In the Library, start with", 0.0);
        let can_change = self.can_change;
        let acts = &mut self.acts;
        self.sheet.card(ui, |sheet, ui| {
            let mut card = Card {
                sheet,
                can_change,
                acts,
            };
            for of in uses {
                let choices = of.engines.iter().map(|engine| Choice {
                    label: engine.name.clone(),
                    is_current: of.selected == engine.id,
                    enabled: true,
                    change: lp::set_default_payload(&plugin.id, &of.use_id, &engine.id),
                });
                card.choices(ui, &of.label, None, choices.collect());
            }
        });
    }

    fn windows(&mut self, ui: &mut Ui, windows: &[LiveSession], can_close: bool) {
        if windows.is_empty() {
            return;
        }
        self.sheet.heading(ui, "Open Blender windows", 0.0);
        let acts = &mut self.acts;
        self.sheet.card(ui, |sheet, ui| {
            for window in windows {
                sheet.divide(ui);
                let top = sheet.y + 12.0;
                let close = Button::new("Close", Look::Danger).enabled(can_close);
                let right = sheet.left + sheet.width - PAD - close.width(ui);
                let at = Pos2::new(sheet.left + PAD, top + 4.0);
                let room = right - 12.0 - at.x;
                let color = theme::foreground();
                let height = wrapped(ui, at, &window.design_folder, 12.0, color, room);
                let id = ui.id().with(("plugins-close", &window.session_id));
                if close.show(ui, Pos2::new(right, top), id).clicked() {
                    acts.push(Act::Close(window.session_id.clone()));
                }
                sheet.y = top + (height + 4.0).max(BUTTON) + 12.0;
            }
        });
    }

    /// Those of a later server, which this client cannot set.
    fn others<'a>(&mut self, ui: &mut Ui, others: impl Iterator<Item = &'a Plugin>) {
        for other in others {
            self.sheet.heading(ui, &other.name, 0.0);
            self.sheet.card(ui, |sheet, ui| {
                if !other.summary.is_empty() {
                    sheet.say(ui, Tone::Quiet, &other.summary);
                }
                let status = other.probe.status.label();
                let said = format!("{status}. This version of Pluto has no settings for it.");
                sheet.say(ui, Tone::Quiet, &said);
            });
        }
    }
}

/// The rows of a card.
struct Card<'a> {
    sheet: &'a mut Sheet,
    can_change: bool,
    acts: &'a mut Vec<Act>,
}

impl Card<'_> {
    /// Words with a switch at their right.
    fn switched(&mut self, ui: &mut Ui, name: &'static str, about: &str, on: bool, change: Value) {
        self.sheet.divide(ui);
        let at = Pos2::new(self.sheet.left + PAD, self.sheet.y + 12.0);
        let room = self.sheet.width - 2.0 * PAD - SWITCH - 12.0;
        let title = wrapped(ui, at, name, 13.0, theme::foreground(), room);
        let under = Pos2::new(at.x, at.y + title + 2.0);
        let height = title + 2.0 + wrapped(ui, under, about, 12.0, theme::muted_foreground(), room);
        let mut part = ui.new_child(UiBuilder::new().id_salt(name));
        if !self.can_change {
            part.disable();
        }
        let right = self.sheet.left + self.sheet.width - PAD;
        if switch(&part, right, at.y + height / 2.0, on, name, name) {
            self.acts.push(Act::Change(change));
        }
        self.sheet.y = at.y + height + 12.0;
    }

    /// Words, and under them as many lines of buttons as the choices take.
    fn choices(&mut self, ui: &mut Ui, title: &str, about: Option<&str>, choices: Vec<Choice>) {
        self.sheet.divide(ui);
        let left = self.sheet.left + PAD;
        let room = self.sheet.width - 2.0 * PAD;
        let mut at = Pos2::new(left, self.sheet.y + 12.0);
        at.y += wrapped(ui, at, title, 13.0, theme::foreground(), room);
        if let Some(about) = about {
            at.y += 2.0;
            at.y += wrapped(ui, at, about, 12.0, theme::muted_foreground(), room);
        }
        at.y += 8.0;
        for choice in choices {
            let look = match choice.is_current {
                true => Look::Primary,
                false => Look::Outline,
            };
            let button =
                Button::new(&choice.label, look).enabled(self.can_change && choice.enabled);
            let width = button.width(ui);
            if at.x > left && at.x + width > left + room {
                at = Pos2::new(left, at.y + BUTTON + 6.0);
            }
            let id = ui.id().with(("plugins-choice", title, &choice.label));
            if button.show(ui, at, id).clicked() && !choice.is_current {
                self.acts.push(Act::Change(choice.change));
            }
            at.x += width + 6.0;
        }
        self.sheet.y = at.y + BUTTON + 12.0;
    }

    fn status(&mut self, ui: &mut Ui, plugin: &Plugin, kept: &Program) {
        let probe = &plugin.probe;
        let change = lp::set_enabled_payload(kept.of.id, !plugin.enabled);
        self.switched(ui, kept.of.switch, &plugin.summary, plugin.enabled, change);
        let mut known = vec![probe.status.label().to_owned()];
        if let Some(version) = &probe.version {
            known.push(format!("{} {version}", kept.of.name));
        }
        known.push(format!("tested with {}", probe.tested_range));
        if let Some(path) = &probe.binary_path {
            known.push(path.clone());
        }
        self.sheet.say(ui, Tone::Quiet, &known.join(" · "));
        if let Some(reason) = &probe.reason {
            let tone = match probe.status {
                Status::Available => Tone::Warning,
                Status::Unprobed | Status::Unavailable => Tone::Error,
            };
            self.sheet.say(ui, tone, reason);
        }
    }

    fn gpu(&mut self, ui: &mut Ui, blender: &Plugin) {
        let on = blender.settings.gpu_enabled;
        let about = "Renders that an agent starts reach the graphics card from their sandbox. Off, \
            they use the processor. Blender's own window always uses the card.";
        let change = lp::set_gpu_payload(BLENDER, !on);
        self.switched(ui, "GPU access", about, on, change);
    }

    fn backends(&mut self, ui: &mut Ui, blender: &Plugin) {
        let choices = Backend::ALL.into_iter().map(|backend| Choice {
            label: backend.label().to_owned(),
            is_current: blender.settings.backend == Some(backend),
            enabled: blender.can_render_with(backend),
            change: lp::set_backend_payload(BLENDER, backend),
        });
        self.choices(ui, "Render with", blender.stands_in(), choices.collect());
    }

    fn limits(&mut self, ui: &mut Ui, blender: &Plugin) {
        let (memory, threads) = (
            blender.settings.memory_limit_mib,
            blender.settings.max_threads,
        );
        let sizes = [2048, 4096, 8192].into_iter().map(|mib| Choice {
            label: format!("{} GiB", mib / 1024),
            is_current: memory == mib,
            enabled: blender.most_memory_mib.is_none_or(|most| mib <= most),
            change: lp::set_limits_payload(BLENDER, mib, threads),
        });
        let title = format!("Memory of a render: {:.3} GiB", memory as f64 / 1024.0);
        let title = title.replace(".000", "");
        self.choices(ui, &title, None, sizes.collect());
        let counts = [2, 4, 8].into_iter().map(|count| Choice {
            label: count.to_string(),
            is_current: threads == count,
            enabled: blender.most_threads.is_none_or(|most| count <= most),
            change: lp::set_limits_payload(BLENDER, memory, count),
        });
        let title = format!("Processor threads: {threads}");
        self.choices(ui, &title, None, counts.collect());
    }

    /// The path of a program, for a computer where it is not found alone.
    fn path(&mut self, ui: &mut Ui, place: usize, kept: &mut Program) {
        self.sheet.divide(ui);
        let left = self.sheet.left + PAD;
        let room = self.sheet.width - 2.0 * PAD;
        let mut at = Pos2::new(left, self.sheet.y + 12.0);
        let title = format!("Path of {}", kept.of.name);
        at.y += wrapped(ui, at, &title, 13.0, theme::foreground(), room) + 2.0;
        let about = "Empty, Pluto looks for it. A Flatpak or a Snap cannot be used.";
        at.y += wrapped(ui, at, about, 12.0, theme::muted_foreground(), room) + 8.0;
        let save =
            Button::new("Save path", Look::Outline).enabled(self.can_change && kept.path_typed);
        let beside = room - save.width(ui) - 8.0;
        let is_narrow = beside < WORDS;
        let width = if is_narrow { room } else { beside };
        let field = Rect::from_min_size(at, Vec2::new(width, BUTTON));
        outlined(ui, field, theme::CONTROL_RADIUS);
        let inner = field.shrink2(Vec2::new(8.0, 0.0));
        let edit = TextEdit::singleline(&mut kept.path)
            .id(Id::new((PATH_FIELD, kept.of.id)))
            .frame(Frame::NONE)
            .margin(Margin::ZERO)
            .hint_text(kept.of.path_hint)
            .vertical_align(Align::Center)
            .font(font(12.0, Weight::Regular));
        let mut child = ui.new_child(UiBuilder::new().max_rect(inner));
        let edited = child.add_sized(inner.size(), edit);
        show_focus(ui, &edited, field, theme::CONTROL_RADIUS);
        if edited.changed() {
            kept.path_typed = true;
        }
        let button = match is_narrow {
            true => Pos2::new(left, field.bottom() + 8.0),
            false => Pos2::new(field.right() + 8.0, at.y),
        };
        if save
            .show(ui, button, ui.id().with(("plugins-save-path", place)))
            .clicked()
        {
            self.acts.push(Act::SavePath(place));
        }
        self.sheet.y = button.y + BUTTON + 12.0;
    }
}
