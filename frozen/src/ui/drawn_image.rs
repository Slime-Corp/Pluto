//! An image of the Library in its conversation (`pluto_core::library_drawn`): the picture that the
//! server kept, with who drew it under it, or why there is none and who can still be asked. A plain
//! row: the one on uwui is drawn already.

use chrono::{DateTime, Utc};
use eframe::egui::{Pos2, Sense, Ui, Vec2};
use pluto_core::library_drawn::{File, comes_back};
use serde_json::json;

use crate::app::App;
use crate::theme;
use crate::timeline::DrawnEntry;
use crate::ui::attachments::{self, MediaState};
use crate::ui::media::{Source, file_reference};
use crate::ui::settings_parts::wrapped;

/// "It comes back tomorrow at 9:10 AM.", until then.
pub(crate) fn return_line(at: Option<DateTime<Utc>>) -> Option<String> {
    let now = Utc::now();
    let at = at.filter(|at| *at > now)?;
    let when = crate::ui::usage::upcoming_time(&at.to_rfc3339(), now);
    let is_hour = when.starts_with(|c: char| c.is_ascii_digit()) && !when.contains('/');
    Some(comes_back(&match is_hour {
        true => format!("at {when}"),
        false => when,
    }))
}

impl App {
    pub(crate) fn drawn_row(&mut self, ui: &mut Ui, entry: &DrawnEntry, width: f32) {
        let drawn = &entry.drawn;
        if let Some(file) = &drawn.file {
            self.drawn_picture(ui, &entry.source_thread_id, file, width);
        }
        if let Some(by) = &drawn.by {
            said(ui, by, false, width);
        }
        if let Some(problem) = &drawn.problem {
            said(ui, &problem.text, true, width);
            let rest = [return_line(problem.resets_at), problem.ways_left()];
            for line in rest.into_iter().flatten() {
                said(ui, &line, false, width);
            }
        }
    }

    fn drawn_picture(&mut self, ui: &mut Ui, thread: &str, file: &File, width: f32) {
        let key = format!("md-file:{thread}:{}", file.path);
        let state = attachments::media_state(&key);
        if state.is_none() {
            attachments::mark_loading(&key);
            self.send_request(
                format!("attachment:{key}"),
                "assets.createUrl",
                json!({"resource": {"_tag": "media-file", "threadId": thread, "path": file.path}}),
            );
        }
        let image = match state {
            Some(MediaState::Ready(image)) => Some(image),
            _ => None,
        };
        let source = Source {
            name: file.name.clone(),
            reference: Some(file_reference(&file.path, self.workspace_cwd().as_deref())),
            key,
            local_file: None,
        };
        self.picture_row(ui, source, image, width);
    }
}

/// A line under the picture, or in its place.
fn said(ui: &mut Ui, text: &str, is_problem: bool, width: f32) {
    let color = match is_problem {
        true => theme::error_foreground(),
        false => theme::muted_foreground(),
    };
    let at = Pos2::new(ui.cursor().left(), ui.cursor().top() + 4.0);
    let height = wrapped(ui, at, text, 13.0, color, width);
    ui.allocate_exact_size(Vec2::new(width, height + 4.0), Sense::hover());
}
