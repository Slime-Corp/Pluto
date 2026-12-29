//! One thing made, over the Library's page: what it shows, its versions, two of them side by side,
//! and what it can be saved as.

use chrono::Utc;
use eframe::egui::{Id, Key, Pos2, Rect, Ui, Vec2};
use pluto_core::library_kinds::sheet::CodeProject;
use pluto_core::library_made::{Call, File, FileType, Given, Made, Save, Version, Versions, Whole};
use serde_json::Value;

use super::comments::Panel;
use super::parts::{Beside, Body};
use super::views::View;
use crate::app::App;
use crate::theme::{self, Weight, font};
use crate::ui::context_menu::Item;
use crate::ui::design::Width;
use crate::ui::forge::{Chosen, Menu, ago, give_back};
use crate::ui::settings_parts::{self, Button, Look, Said, hairline, icon_button, paint_text};
use crate::ui::toasts::{Kind, Toast};
use crate::ui::widgets;

const BAR: f32 = 44.0;
/// A narrower title says nothing: it is left out.
const LEAST_TITLE: f32 = 40.0;
const BUTTON: f32 = 24.0;
const ICON: f32 = 28.0;
pub(in crate::ui::library) const UNREADABLE: &str =
    "The server's answer is in a form that Pluto cannot read.";

/// The one that is open.
pub(super) struct Detail {
    pub(super) made: Made,
    /// Its files, as the version `whole_of` had them: that of the lasting view, once it answered.
    whole: Option<Whole>,
    whole_of: Option<String>,
    versions: Option<Versions>,
    /// The version whose files could not be read last, and why.
    failure: Option<(Option<String>, String)>,
    /// The file that was chosen; the first without one.
    file: Option<File>,
    /// What shows: a version, or two side by side, the earlier on the left.
    pub(super) views: Vec<View>,
    pub(super) width: Width,
    menu: Option<(Of, Menu, Id)>,
    /// The number of the export on its way.
    exporting: Option<u64>,
    /// The version to be written back, once the owner says yes.
    to_restore: Option<Version>,
    pub(super) panel: Panel,
    /// What else there is of it.
    pub(super) beside: Beside,
    /// The page was drawn since the last frame.
    pub(super) is_drawn: bool,
}

/// What a menu of the bar chooses.
#[derive(Clone, Copy, PartialEq)]
enum Of {
    File,
    /// The version of a view.
    Version(usize),
    Save,
    /// The project that it is built in.
    Build,
}

impl Detail {
    fn new(made: Made) -> Self {
        Self {
            made,
            whole: None,
            whole_of: None,
            versions: None,
            failure: None,
            file: None,
            views: vec![View::default()],
            width: Width::default(),
            menu: None,
            exporting: None,
            to_restore: None,
            panel: Panel::default(),
            beside: Beside::default(),
            is_drawn: true,
        }
    }

    pub(super) fn tabs(&self) -> impl Iterator<Item = u64> {
        self.views.iter().filter_map(|view| view.tab)
    }

    pub(super) fn forget_tabs(&mut self) {
        self.views.iter_mut().for_each(View::leave);
    }

    /// The version of the view that stays when two become one: on the right, the later.
    pub(super) fn lasting(&self) -> Option<String> {
        self.views.last()?.version.clone()
    }

    /// Leaves that view alone; gives the pages of the others, to be closed.
    fn keep_lasting(&mut self) -> Vec<u64> {
        let others = self.views.len().saturating_sub(1);
        self.views
            .drain(..others)
            .filter_map(|view| view.tab)
            .collect()
    }

    /// The name of the chosen file; none for the first.
    pub(super) fn file_name(&self) -> Option<&str> {
        self.file.as_ref().map(|file| file.name.as_str())
    }

    /// Leaves the chosen file for the first one, whose address is still to be asked.
    pub(super) fn show_first_file(&mut self) {
        self.file = None;
        self.views.iter_mut().for_each(View::drop_address);
    }

    /// The file that shows. One that was chosen stays so in a version that has it not.
    fn shown_file(&self) -> Option<&File> {
        let first = || self.whole.as_ref()?.file(None);
        self.file.as_ref().or_else(first)
    }

    /// Its name: a comment is on a file.
    pub(super) fn shown_name(&self) -> Option<&str> {
        self.shown_file().map(|file| file.name.as_str())
    }

    pub(super) fn shown_type(&self) -> Option<&FileType> {
        self.shown_file().map(|file| &file.file_type)
    }

    /// The file that shows, as the version of that view has it, when the server told that one.
    fn told_file(&self, view: usize) -> Option<&File> {
        let view = self.views.get(view)?;
        let whole = self.whole.as_ref()?;
        whole
            .file(self.file_name())
            .filter(|_| view.version == self.whole_of)
    }

    /// What is said under the file of a view, a line each, and whether its check found a fault.
    pub(super) fn about(&self, view: usize) -> (Vec<String>, bool) {
        let shown = self.views.get(view).map(|view| &view.version);
        if let Some((version, why)) = &self.failure
            && Some(version) == shown
        {
            return (vec![format!("Its files could not be read: {why}")], true);
        }
        let is_now = self.shows_now(view);
        self.told_file(view).map_or((Vec::new(), false), |file| {
            let wrong = file.check.as_ref().is_some_and(|check| !check.ok);
            (file.about(is_now), is_now && wrong)
        })
    }

    /// Whether that view shows what the picture of the whole is of: its first file, as it is now.
    pub(super) fn shows_pictured(&self, view: usize) -> bool {
        let first = self.whole.as_ref().and_then(|whole| whole.file(None));
        self.shows_now(view) && first.is_some() && self.told_file(view) == first
    }

    fn shows_now(&self, view: usize) -> bool {
        self.views
            .get(view)
            .is_some_and(|view| view.version.is_none())
    }

    fn saves(&self) -> Vec<Save> {
        let whole = self.whole.as_ref();
        whole.map_or(Vec::new(), |whole| whole.saves(self.file_name()))
    }

    fn version(&self, id: &str) -> Option<&Version> {
        let listed = &self.versions.as_ref()?.listed;
        listed.iter().find(|version| version.id == id)
    }

    /// What a version is called: "Now", or when it was.
    fn name_of(&self, version: Option<&str>) -> String {
        let Some(id) = version else {
            return "Now".into();
        };
        let at = self.version(id).and_then(|version| version.at);
        at.map_or("Earlier".into(), |at| {
            widgets::timestamp_tooltip(&at.to_rfc3339())
        })
    }
}

impl App {
    pub(super) fn open_made(&mut self, made: Made) {
        self.close_made();
        self.library.menu = None;
        let id = made.id.clone();
        self.library.made.open = Some(Detail::new(made));
        self.ask_comments(&id);
        self.ask_parts(&id);
        self.ask_made(Call::Versions { id });
        self.read_made();
    }

    /// Opens a page that is known by its id alone, over the Library.
    pub(crate) fn open_made_page(&mut self, id: String) {
        self.open_library();
        self.open_made(Made::page(id, String::new()));
    }

    pub(super) fn close_made(&mut self) {
        let tabs: Vec<u64> = self.library.made.tabs().collect();
        self.close_made_tabs(tabs);
        self.library.made.open = None;
        let remarks = &mut self.library.made.remarks;
        remarks.retain(|_, remarks| remarks.is_busy());
    }

    /// Asks the files of what shows, and an address for each view that has none.
    fn read_made(&mut self) {
        let Some(open) = &self.library.made.open else {
            return;
        };
        let (id, version) = (open.made.id.clone(), open.lasting());
        self.ask_made(Call::Get { id, version });
        self.ask_made_views();
    }

    /// The list may have changed: so may the one that is open. It is told after each connection too.
    pub(super) fn made_may_have_changed(&mut self) {
        let Some(open) = &mut self.library.made.open else {
            return;
        };
        open.views.iter_mut().for_each(View::try_again);
        let (id, version) = (open.made.id.clone(), open.lasting());
        self.ask_comments(&id);
        self.ask_parts(&id);
        self.ask_made(Call::Versions { id: id.clone() });
        self.ask_made(Call::Get { id, version });
    }

    pub(super) fn made_answered(
        &mut self,
        number: u64,
        call: Call,
        result: &Result<Value, String>,
    ) {
        if let Call::Restore { id, .. } = &call {
            self.made_restored(id, result);
            return;
        }
        if self.comments_answered(number, &call, result) {
            return;
        }
        let Some(open) = &mut self.library.made.open else {
            return;
        };
        match call {
            Call::Get { id, version } if id == open.made.id => {
                if version != open.lasting() {
                    return;
                }
                let whole = result.as_ref().map_err(String::clone);
                let whole = whole.and_then(|value| Whole::read(value).ok_or(UNREADABLE.into()));
                match whole {
                    Ok(whole) => {
                        // Written since: what shows of now is asked again.
                        if open.made.at != whole.made.at {
                            open.views.iter_mut().for_each(View::renew);
                        }
                        open.made = whole.made.clone();
                        (open.whole, open.whole_of) = (Some(whole), version);
                        open.failure = None;
                    }
                    // A lost connection is said elsewhere, and what is open is asked again after it.
                    Err(why) if open.whole.is_some() && why == crate::ui::library::LOST => {}
                    Err(why) => open.failure = Some((version, why)),
                }
                self.ask_made_views();
            }
            Call::Versions { id } if id == open.made.id => {
                if let Some(versions) = result.as_ref().ok().and_then(Versions::read) {
                    open.versions = Some(versions);
                }
            }
            Call::Open { .. } => self.made_opened(number, result),
            Call::Export { .. } if open.exporting == Some(number) => {
                open.exporting = None;
                let server = url::Url::parse(self.connect.server.trim()).ok();
                let given = result.clone().and_then(|told| {
                    let given = server.and_then(|server| Given::read(&told, &server));
                    given.ok_or_else(|| UNREADABLE.to_owned())
                });
                match given {
                    Ok(given) => self.save_made(given),
                    Err(why) => self.made_failed("Could not prepare the file", why),
                }
            }
            _ => {}
        }
    }

    /// Says what a restore came to, though the page that asked for it was left.
    fn made_restored(&mut self, id: &str, result: &Result<Value, String>) {
        let versions = result.as_ref().map_err(String::clone);
        let versions = versions.and_then(|told| Versions::read(told).ok_or(UNREADABLE.into()));
        let versions = match versions {
            Ok(versions) => versions,
            Err(why) => return self.made_failed("Could not restore this version", why),
        };
        let title = "Restored as a new version".to_owned();
        self.toasts.add(Toast::new(Kind::Success, title));
        self.library.made.shelf.changed();
        let open = self.library.made.open.as_mut();
        if let Some(open) = open.filter(|open| open.made.id == id) {
            open.versions = Some(versions);
            let tabs = open.keep_lasting();
            open.views.iter_mut().for_each(|view| view.show(None));
            self.close_made_tabs(tabs);
            self.read_made();
        }
    }

    /// Says what the file does not hold, then asks where it goes.
    fn save_made(&mut self, given: Given) {
        if !given.notes.is_empty() {
            let title = format!("{} is not whole", given.name);
            let mut toast = Toast::new(Kind::Warning, title).description(given.notes.join("\n"));
            toast.timeout = None;
            self.toasts.add(toast);
        }
        #[cfg(test)]
        self.library.made.saved.push(given);
        #[cfg(not(test))]
        if let Some(ctx) = &self.egui_ctx {
            super::save::save(given, self.connect.token.clone(), ctx.clone());
        }
    }

    fn export_made(&mut self, save: Save) {
        let Some(open) = &self.library.made.open else {
            return;
        };
        let (id, version) = (open.made.id.clone(), open.lasting());
        let number = self.ask_made(Call::Export {
            id,
            version,
            file: save.file,
            to: save.form,
        });
        if let Some(open) = &mut self.library.made.open {
            open.exporting = Some(number);
        }
    }

    /// Draws the one that is open over `body`; false when none is.
    pub(in crate::ui::library) fn made_page(&mut self, ui: &mut Ui, body: Rect) -> bool {
        let Some(mut open) = self.library.made.open.take() else {
            return false;
        };
        open.is_drawn = true;
        if let Some((_, menu, _)) = &mut open.menu {
            menu.keys(ui);
        }
        let split = body.top() + BAR;
        let bar = Rect::from_min_max(body.min, Pos2::new(body.right(), split));
        let under = Rect::from_min_max(Pos2::new(body.left(), split), body.max);
        hairline(ui, body.left(), body.right(), split - 1.0);
        let mut wishes = Vec::new();
        self.made_bar(ui, bar, &mut open, &mut wishes);
        let failure = open.failure.as_ref().map(|(_, why)| why.clone());
        let failure = failure.filter(|_| open.whole.is_none());
        self.library.made.open = Some(open);
        if self.connected() {
            self.ask_made_views();
        }
        match failure {
            Some(failure) => {
                let blank = crate::ui::forge::Blank {
                    icon: "triangle-alert",
                    title: "Could not open it",
                    text: &failure,
                    buttons: &[super::super::TRY_AGAIN],
                };
                if blank.show(ui, under).is_some() {
                    self.read_made();
                }
            }
            None => {
                let under = self.made_strip(ui, under);
                if !self.made_beside(ui, under) {
                    let page = self.made_with_comments(ui, under);
                    self.made_views(ui, page);
                }
            }
        }
        self.made_menu(ui, &mut wishes);
        self.made_confirmation(ui, &mut wishes);
        for wish in wishes {
            self.do_made(wish);
        }
        true
    }

    fn made_bar(&mut self, ui: &mut Ui, bar: Rect, open: &mut Detail, wishes: &mut Vec<Wish>) {
        let middle = bar.center().y;
        let listens = self.connected();
        let icon_at =
            |x: f32| Rect::from_min_size(Pos2::new(x, middle - ICON / 2.0), Vec2::splat(ICON));
        let back = icon_at(bar.left() + 8.0);
        let id = Id::new("library-made-back");
        if icon_button(ui, back, id, "arrow-left", "Back to the Library", true).clicked() {
            wishes.push(Wish::Close);
        }
        let mut right = bar.right() - 12.0;
        let mut opened = None;
        // From the right: what it is saved as, its conversation, its comments, two
        // versions, the version, the width.
        let mut button = |ui: &Ui, button: Button<'_>, of: &str| {
            right -= button.width(ui);
            let at = Pos2::new(right, middle - BUTTON / 2.0);
            let response = button.show(ui, at, Id::new(("library-made-bar", of)));
            right -= 6.0;
            response
        };
        let busy = open.exporting.is_some();
        let words = if busy {
            "Preparing\u{2026}"
        } else {
            "Save as\u{2026}"
        };
        let can_save = listens && !busy && !open.saves().is_empty();
        // Of two versions, it would not say which one it saves.
        if open.views.len() == 1 {
            let save = Button::new(words, Look::Primary).icon("download");
            let save = button(ui, save.enabled(can_save), "save");
            if can_save && save.clicked() {
                opened = Some((Of::Save, save));
            }
        }
        if self.can_build(open) {
            let build = Button::new("Build it\u{2026}", Look::Outline).icon("hammer");
            let can = listens && !open.beside.is_building();
            let build = button(ui, build.enabled(can), "build");
            if can && build.clicked() {
                opened = Some((Of::Build, build));
            }
        }
        if open.made.thread.is_some() {
            let talk = Button::new("Conversation", Look::Outline).icon("message-square");
            if button(ui, talk, "talk").clicked() {
                wishes.push(Wish::Conversation);
            }
        }
        if self.has_comments(open) {
            let label = self.comments_label(&open.made.id);
            let comments = Button::new(&label, Look::Outline).icon("message-square-plus");
            if button(ui, comments.named("Comments"), "comments").clicked() {
                wishes.push(Wish::Comments);
            }
        }
        let has_versions = !open.earlier().is_empty();
        if has_versions {
            let (words, icon) = match open.views.len() {
                1 => ("Compare", "columns-2"),
                _ => ("One version", "square"),
            };
            if button(ui, Button::new(words, Look::Outline).icon(icon), "compare").clicked() {
                wishes.push(Wish::Compare);
            }
        }
        if has_versions && open.views.len() == 1 {
            let version = open.views[0].version.as_deref();
            if version.is_some() && open.versions.as_ref().is_some_and(|told| told.can_restore) {
                let restoring = self.library.made.is_restoring(&open.made.id);
                let words = match restoring {
                    true => "Restoring\u{2026}",
                    false => "Restore",
                };
                let can = listens && !restoring;
                let restore = Button::new(words, Look::Outline).icon("rotate-ccw");
                if button(ui, restore.enabled(can), "restore").clicked() && can {
                    open.to_restore = version.and_then(|id| open.version(id)).cloned();
                }
            }
            let name = open.name_of(version);
            let versions = Button::new(&name, Look::Outline).icon("clock");
            let versions = button(ui, versions.named("Version"), "version");
            if versions.clicked() {
                opened = Some((Of::Version(0), versions));
            }
        }
        for (width, icon, tip) in Width::ALL.into_iter().rev() {
            right -= ICON;
            let place = icon_at(right);
            if open.width == width {
                let radius = eframe::egui::CornerRadius::same(theme::CONTROL_RADIUS);
                ui.painter().rect_filled(place, radius, theme::accent());
            }
            let id = Id::new(("library-made-width", icon));
            if icon_button(ui, place, id, icon, tip, true).clicked() {
                open.width = width;
            }
            right -= 2.0;
        }
        // What room is left is the title's, and the file's.
        let left = back.right() + 6.0;
        let room = right - 8.0 - left;
        let mut after = left;
        if room >= LEAST_TITLE {
            let (medium, color) = (font(14.0, Weight::Medium), theme::foreground());
            let title = &open.made.title;
            let drawn = widgets::galley_truncated(ui, title, medium, color, 20.0, room);
            after += drawn.size().x + 8.0;
            paint_text(ui, Pos2::new(left, middle - 10.0), drawn, title);
        }
        let files = open.whole.as_ref().map_or(0, |whole| whole.files.len());
        if (files > 1 || open.file.is_some())
            && let Some(file) = open.shown_file()
        {
            let title = file.title();
            let choice = Button::new(&title, Look::Plain).icon("chevron-down");
            let choice = choice.named("File");
            if after + choice.width(ui) < right {
                let at = Pos2::new(after, middle - BUTTON / 2.0);
                let response = choice.show(ui, at, Id::new("library-made-file"));
                if response.clicked() {
                    opened = Some((Of::File, response));
                }
            }
        }
        if let Some((of, response)) = opened {
            open.toggle_menu(of, &response);
        }
    }

    /// The version of each of two views, over them.
    pub(super) fn made_view_bar(&mut self, ui: &mut Ui, place: Rect, index: usize) {
        let Some(open) = &mut self.library.made.open else {
            return;
        };
        let name = open.name_of(open.views[index].version.as_deref());
        let said = ["Version on the left", "Version on the right"][index.min(1)];
        let choice = Button::new(&name, Look::Outline).icon("clock").named(said);
        let at = Pos2::new(place.left() + 8.0, place.center().y - BUTTON / 2.0);
        let response = choice.show(ui, at, Id::new(("library-made-view", index)));
        if response.clicked() {
            open.toggle_menu(Of::Version(index), &response);
        }
    }

    fn made_menu(&mut self, ui: &mut Ui, wishes: &mut Vec<Wish>) {
        let projects = self.code_projects();
        let Some(open) = &mut self.library.made.open else {
            return;
        };
        let Some((of, mut menu, button)) = open.menu.take() else {
            return;
        };
        let mut items = match of {
            Of::Build => {
                let projects = projects.iter().enumerate();
                let item = |(at, project): (usize, &CodeProject)| {
                    Item::new(at.to_string(), &project.title).icon("folder")
                };
                projects.map(item).collect()
            }
            of => open.items(of),
        };
        match menu.show(ui, &mut items) {
            Chosen::Nothing => open.menu = Some((of, menu, button)),
            Chosen::Closed => {
                if ui.input(|input| input.key_pressed(Key::Escape)) {
                    give_back(ui, button);
                }
            }
            Chosen::Item(chosen) => {
                if of == Of::Build {
                    let project = chosen.parse().ok().and_then(|at: usize| projects.get(at));
                    wishes.extend(project.map(|project| Wish::Build(project.id.clone())));
                } else if let Ok(chosen) = chosen.parse() {
                    wishes.push(Wish::Chosen(of, chosen));
                }
            }
        }
    }

    fn made_confirmation(&mut self, ui: &mut Ui, wishes: &mut Vec<Wish>) {
        let Some(open) = &mut self.library.made.open else {
            return;
        };
        let Some(version) = &open.to_restore else {
            return;
        };
        let about = "The design\u{2019}s files become what they were then. What they are now is \
            kept as a version, and can be restored too.";
        let title = format!("Restore {}?", open.name_of(Some(&version.id)));
        let screen = ui.ctx().content_rect();
        match settings_parts::confirm(ui, screen, &title, about, "Restore") {
            Some(Said::Go) => wishes.push(Wish::Restore(version.id.clone())),
            Some(Said::Close) => {}
            None => return,
        }
        open.to_restore = None;
    }

    /// Shows the file `name` of the one that is open, as it is now: of one version, if two showed.
    pub(super) fn show_made_file_now(&mut self, name: &str) {
        let Some(open) = &mut self.library.made.open else {
            return;
        };
        let tabs = open.keep_lasting();
        let was_now = open.lasting().is_none();
        if !was_now {
            open.views.iter_mut().for_each(|view| view.show(None));
        }
        self.close_made_tabs(tabs);
        self.show_made_file(name);
        if !was_now {
            self.read_made();
        }
    }

    /// Shows the file `name` of the one that is open, unless it does.
    pub(super) fn show_made_file(&mut self, name: &str) {
        let Some(open) = &mut self.library.made.open else {
            return;
        };
        if open.shown_name() == Some(name) {
            return;
        }
        let whole = open.whole.as_ref();
        if let Some(file) = whole.and_then(|whole| whole.file(Some(name))).cloned() {
            self.choose_made_file(file);
        }
    }

    fn choose_made_file(&mut self, file: File) {
        if let Some(open) = &mut self.library.made.open {
            open.beside.turn_to(Body::Page);
            open.file = Some(file);
            open.views.iter_mut().for_each(View::drop_address);
            self.ask_made_views();
        }
    }

    fn do_made(&mut self, wish: Wish) {
        let Some(open) = &mut self.library.made.open else {
            return;
        };
        match wish {
            Wish::Close => self.close_made(),
            Wish::Build(project) => self.build_made(project),
            // Its menu names the project.
            Wish::Chosen(Of::Build, _) => {}
            Wish::Comments => self.toggle_comments(),
            Wish::Conversation => {
                let thread = open.made.thread.clone();
                self.select_thread(thread);
            }
            Wish::Compare => {
                if open.views.len() > 1 {
                    let tabs = open.keep_lasting();
                    self.close_made_tabs(tabs);
                    return;
                }
                let before = open.before(open.lasting().as_deref());
                let mut view = View::default();
                view.show(before);
                open.views.insert(0, view);
                self.ask_made_views();
            }
            Wish::Restore(version) => {
                let id = open.made.id.clone();
                self.ask_made(Call::Restore { id, version });
            }
            Wish::Chosen(Of::File, at) => {
                let files = open.whole.as_ref().map(|whole| &whole.files);
                if let Some(file) = files.and_then(|files| files.get(at)).cloned() {
                    self.choose_made_file(file);
                }
            }
            Wish::Chosen(Of::Version(view), at) => {
                let version = open.choice(at);
                if let Some(view) = open.views.get_mut(view) {
                    view.show(version);
                    self.read_made();
                }
            }
            Wish::Chosen(Of::Save, at) => {
                if let Some(save) = open.saves().into_iter().nth(at) {
                    self.export_made(save);
                }
            }
        }
    }
}

/// What was asked of the page while it was drawn.
enum Wish {
    Close,
    Conversation,
    Comments,
    Compare,
    Restore(String),
    /// In the project of this id.
    Build(String),
    /// The item of a menu at this place.
    Chosen(Of, usize),
}

impl Detail {
    fn toggle_menu(&mut self, of: Of, response: &eframe::egui::Response) {
        let same = |(open, ..): &(Of, Menu, Id)| *open == of;
        let at = response.rect.right_bottom() + Vec2::new(0.0, 4.0);
        let left = response.rect.left_bottom() + Vec2::new(0.0, 4.0);
        self.menu = match self.menu.take().filter(same) {
            Some(_) => None,
            None if of == Of::File || matches!(of, Of::Version(_)) && self.views.len() > 1 => {
                Some((of, Menu::onwards_from(left), response.id))
            }
            None => Some((of, Menu::under(at), response.id)),
        };
    }

    /// The items of a menu, each named by its place.
    fn items(&self, of: Of) -> Vec<Item> {
        match of {
            Of::File => {
                let files = self.whole.iter().flat_map(|whole| &whole.files);
                let shown = self.shown_file().map(|file| &file.name);
                let item = |(at, file): (usize, &File)| Item {
                    selected: Some(&file.name) == shown,
                    ..Item::new(at.to_string(), file.title()).icon(super::icon_of(&file.file_type))
                };
                files.enumerate().map(item).collect()
            }
            Of::Version(view) => {
                let shown = self.views.get(view).and_then(|view| view.version.as_ref());
                let mut items = vec![Item {
                    selected: shown.is_none(),
                    ..Item::new("0", "Now")
                }];
                for (at, version) in self.earlier().iter().enumerate() {
                    let when = version.at.map(|at| ago(&at.to_rfc3339(), Utc::now()));
                    let label = version.changes().or_else(|| version.thread_title.clone());
                    items.push(Item {
                        selected: Some(&version.id) == shown,
                        detail: when,
                        ..Item::new((at + 1).to_string(), label.unwrap_or("Published".into()))
                    });
                }
                let older = self.versions.as_ref().map_or(0, |told| told.older);
                if older > 0 {
                    let said = format!("{older} older ones are not listed.");
                    items.push(Item {
                        note: Some(theme::muted_foreground()),
                        ..Item::new("", said)
                    });
                }
                items
            }
            // Its projects are not the design's.
            Of::Build => Vec::new(),
            Of::Save => {
                let item = |(at, save): (usize, Save)| {
                    Item::new(at.to_string(), save.label).icon("download")
                };
                self.saves().into_iter().enumerate().map(item).collect()
            }
        }
    }

    /// The versions to choose from beside "Now".
    fn earlier(&self) -> &[Version] {
        let told = self.versions.as_ref();
        told.map_or(&[], |told| told.earlier(self.made.is_design))
    }

    /// The version at this place of the menu; none for now.
    fn choice(&self, at: usize) -> Option<String> {
        let version = self.earlier().get(at.checked_sub(1)?)?;
        Some(version.id.clone())
    }

    /// The one before `version`, or the oldest. The last version of a design is most often what
    /// shows now: the one before it is.
    fn before(&self, version: Option<&str>) -> Option<String> {
        let earlier = self.earlier();
        let at = version.and_then(|id| earlier.iter().position(|one| one.id == id));
        let next = at
            .map_or(usize::from(self.made.is_design), |at| at + 1)
            .min(earlier.len().saturating_sub(1));
        earlier.get(next).map(|version| version.id.clone())
    }
}
