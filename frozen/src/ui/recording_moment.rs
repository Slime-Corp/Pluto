//! The moment of a recording that an answer cites (`pluto_core::document_links::moments`): what is said
//! around it, the cited sentences marked, and a short part of its sound, which nothing plays unless
//! the owner asks.

use base64::Engine;
use eframe::egui::{CornerRadius, Rect, Sense, Ui, Vec2};
use pluto_core::document_links::moments::{Line, Moment};

use crate::app::{App, Screen};
use crate::theme::{self, Weight, font};
use crate::ui::read_aloud::DICTATED;
use crate::ui::settings_parts::{Go, Heading, Said, dialog_with, paint_text, wrapped};
use crate::ui::widgets;

const WIDTH: f32 = 560.0;
/// "1:02:03" and the room after it.
const TIME: f32 = 64.0;
const TEXT: f32 = 14.0;
const PAD: Vec2 = Vec2::new(8.0, 5.0);

pub(super) struct Shown {
    /// The chat that cites it.
    thread: String,
    title: String,
    moment: Moment,
    /// Why its sound is not heard.
    failure: Option<String>,
}

impl Shown {
    pub(super) fn new(thread: String, title: String, moment: Moment) -> Self {
        Self {
            thread,
            title,
            moment,
            failure: None,
        }
    }
}

impl App {
    /// Whether the window of a moment is open: the shortcuts of what lies under it wait.
    pub(crate) fn recording_moment_open(&self) -> bool {
        self.document_pages.moment.is_some()
    }

    /// Every frame: a moment goes, with its sound, once its chat is not what is on the screen.
    pub(crate) fn watch_recording_moment(&mut self) {
        let Some(shown) = &self.document_pages.moment else {
            return;
        };
        let is_open = self.screen == Screen::Main
            && self.settings_page.is_none()
            && self.page.is_none()
            && self
                .current_thread()
                .is_some_and(|thread| thread.id == shown.thread);
        if !is_open {
            self.document_pages.moment = None;
            self.read_aloud.stop_excerpt();
        }
    }

    /// The window of the moment, while it is open.
    pub(crate) fn recording_moment_dialog(&mut self, ui: &mut Ui, screen: Rect) {
        let Some(mut shown) = self.document_pages.moment.take() else {
            return;
        };
        let plays = self.read_aloud.excerpt_plays().unwrap_or_else(|why| {
            shown.failure = Some(why);
            false
        });
        let heading = Heading {
            title: &shown.title,
            about: if shown.moment.lines.is_empty() {
                "What is said there was not written down yet. Its sound can be heard."
            } else {
                "What is said around this moment, as a speech model heard it."
            },
            closes: true,
        };
        let go = Go {
            label: if plays { "Stop" } else { "Listen" },
            enabled: true,
            danger: false,
        };
        let said = dialog_with(ui, screen, WIDTH, &heading, &go, "Close", |ui| {
            ui.add_space(16.0);
            for line in &shown.moment.lines {
                row(ui, line);
            }
            if let Some(why) = &shown.failure {
                let width = ui.available_width();
                let at = ui.cursor().min + Vec2::new(0.0, 8.0);
                let height = 8.0 + wrapped(ui, at, why, 12.0, theme::error_foreground(), width);
                ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
            }
            None
        });
        match said {
            Some(Said::Close) => {
                self.read_aloud.stop_excerpt();
                return;
            }
            Some(Said::Go) if plays => self.read_aloud.stop_excerpt(),
            Some(Said::Go) => shown.failure = self.listen_to(&shown.moment, ui).err(),
            None => {}
        }
        self.document_pages.moment = Some(shown);
    }

    fn listen_to(&mut self, moment: &Moment, ui: &Ui) -> Result<(), String> {
        // The microphone would hear it.
        if self.voice.dictating() {
            return Err(DICTATED.into());
        }
        let mp3 = base64::engine::general_purpose::STANDARD.decode(&moment.sound);
        let mp3 = mp3.map_err(|_| "The sound that the server gave cannot be read.")?;
        self.read_aloud.play_excerpt(&mp3, ui.ctx())
    }
}

/// "12:34  What was said", marked where the answer cites it.
fn row(ui: &mut Ui, line: &Line) {
    let width = ui.available_width();
    let (color, weight) = if line.cited {
        (theme::foreground(), Weight::Medium)
    } else {
        (theme::muted_foreground(), Weight::Regular)
    };
    let height = widgets::line_height_for(TEXT);
    let room = width - TIME - 2.0 * PAD.x;
    let text = widgets::galley(ui, &line.text, font(TEXT, weight), color, height, room);
    let size = Vec2::new(width, text.size().y + 2.0 * PAD.y);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    if line.cited {
        let fill = theme::accent();
        ui.painter().rect_filled(rect, CornerRadius::same(6), fill);
    }
    let muted = theme::muted_foreground();
    let small = font(12.0, Weight::Regular);
    let time = widgets::galley(ui, &line.at, small, muted, height, TIME);
    paint_text(ui, rect.min + PAD, time, &line.at);
    paint_text(ui, rect.min + PAD + Vec2::new(TIME, 0.0), text, &line.text);
}
