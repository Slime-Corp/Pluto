//! Blender's own window on a design, which the owner opens and closes beside the design's page.

use eframe::egui::{Pos2, Rect, Ui};
use pluto_core::local_plugins::{self as lp, CLOSE_LIVE, Closing, OPEN_LIVE};

use super::{Call, WINDOW_KEY};
use crate::app::App;
use crate::theme;
use crate::ui::settings_parts::{Button, Look};
use crate::ui::toasts::{Action, Kind, Toast};
use crate::ui::widgets;

const ICON: &str = "box";
const OPEN: &str = "Open in Blender";
const CLOSE: &str = "Close Blender";

/// What the button on a design does.
pub(crate) struct DesignWindow {
    folder: String,
    /// The window that is open on it, which the button closes.
    open: Option<String>,
    /// The server can be asked now.
    is_ready: bool,
}

impl App {
    /// The window of the design in the shown thread; none for a design that Blender does not make,
    /// nor on a computer without it.
    pub(crate) fn design_window(&self) -> Option<DesignWindow> {
        let state = self.plugins.state.as_ref()?;
        let folder = self.workspace_cwd()?;
        if !self.has_local_plugins() || !self.is_blender_design(&folder) {
            return None;
        }
        let open = state
            .live_session_for(&folder)
            .map(|window| window.session_id.clone());
        (open.is_some() || state.blender_available()).then(|| DesignWindow {
            is_ready: self.can_ask_for_windows(),
            folder,
            open,
        })
    }

    pub(super) fn can_ask_for_windows(&self) -> bool {
        self.connected() && self.plugins.live.is_fresh() && !self.plugins.waits_for(WINDOW_KEY)
    }

    /// `anyway`: even when what is not saved in it cannot be copied.
    pub(crate) fn close_blender(&mut self, window: &str, anyway: bool) {
        let asked = lp::close_live_payload(window, anyway);
        let call = Call::CloseWindow(window.to_owned());
        self.ask_plugins(WINDOW_KEY, CLOSE_LIVE, asked, call);
    }

    /// Says what became of the unsaved work. It waits to be read: it is the only place that does.
    pub(super) fn blender_answered_closing(&mut self, window: &str, closing: Closing) {
        let mut toast = match closing {
            Closing::Closed { copy: None } => return,
            Closing::Closed { copy: Some(copy) } => {
                let said =
                    format!("What was not saved in it is on the server's computer, in {copy}");
                let mut toast = Toast::new(Kind::Info, "Blender is closed").description(said);
                toast.action = Some(("Copy the path".into(), Action::Copy(copy)));
                toast
            }
            Closing::StaysOpen(why) => {
                let said = format!(
                    "What is not saved in it could not be copied: {}. Save it in Blender, then close.",
                    why.trim_end_matches('.')
                );
                let mut toast = Toast::new(Kind::Warning, "Blender stays open").description(said);
                let anyway = Action::CloseBlenderAnyway(window.to_owned());
                toast.action = Some(("Close and lose it".into(), anyway));
                toast
            }
        };
        toast.timeout = None;
        self.toasts.add(toast);
    }

    fn toggle_design_window(&mut self, window: &DesignWindow) {
        match &window.open {
            Some(id) => self.close_blender(id, false),
            None => {
                let asked = lp::open_live_payload(&window.folder, None);
                self.ask_plugins(WINDOW_KEY, OPEN_LIVE, asked, Call::OpenWindow);
            }
        }
    }

    /// The button under the words of a design without a page, its top's middle at `at`.
    pub(crate) fn design_window_button(&mut self, ui: &Ui, at: Pos2, window: &DesignWindow) {
        let (label, look) = match window.open {
            Some(_) => (CLOSE, Look::Danger),
            None => (OPEN, Look::Outline),
        };
        let button = Button::new(label, look).icon(ICON).enabled(window.is_ready);
        let left_top = Pos2::new((at.x - button.width(ui) / 2.0).round(), at.y);
        let id = ui.id().with(("design-window", &window.folder));
        if button.show(ui, left_top, id).clicked() {
            self.toggle_design_window(window);
        }
    }

    /// The same, as an icon in the bar over a design's page.
    pub(crate) fn design_window_icon(&mut self, ui: &mut Ui, rect: Rect, window: &DesignWindow) {
        let (tip, color) = match window.open {
            Some(_) => (CLOSE, theme::foreground()),
            None => (OPEN, theme::muted_foreground()),
        };
        let color = theme::alpha(color, if window.is_ready { 1.0 } else { 0.4 });
        let clicked = widgets::icon_button(ui, rect, "design-window", ICON, 16.0, color, tip);
        if clicked.clicked() && window.is_ready {
            self.toggle_design_window(window);
        }
    }
}
