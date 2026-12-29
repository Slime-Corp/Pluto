//! What a design under way holds, from "Create" until its thread is there: the words and the
//! references that were typed come back to the page whenever it does not start.

use pluto_core::library_kinds::sheet::Asked;

use super::{DesignHome, Source};
use crate::app::{App, Page};
use crate::model::ModelSelection;
use crate::ui::composer::TurnSend;
use crate::ui::drafts::ComposerDraft;
use crate::ui::toasts::Kind;

/// The page's own draft, among those of the composers.
pub(crate) const DRAFT: &str = "design-home";

/// What was chosen for a design whose thread is on its way.
pub(super) struct Launched {
    /// Of the message that starts its thread (`TurnSend::send_key`).
    key: String,
    /// What asks the server for the same design again.
    asked: Option<Asked>,
    source: Option<Source>,
    folder: String,
    folder_edited: bool,
    model: Option<ModelSelection>,
}

impl App {
    /// What leaves with the design: its references go from the page, and its words stay to be read.
    pub(super) fn held_design(&mut self) -> ComposerDraft {
        ComposerDraft {
            text: self.design_home.brief.trim().to_owned(),
            images: std::mem::take(&mut self.composer_images),
            files: std::mem::take(&mut self.composer_files),
            ..Default::default()
        }
    }

    /// The design was not made: what it held is on the page again, with `why`.
    pub(super) fn give_design_back(&mut self, mut held: ComposerDraft, why: String) {
        // Its words never left.
        held.text.clear();
        self.return_to_composer(DRAFT, held);
        self.design_refused(why);
    }

    /// Says why a design did not start: on the page, or in a notice for who left it.
    pub(crate) fn design_refused(&mut self, why: String) {
        if self.page == Some(Page::Design) {
            self.design_home.error = Some(why);
        } else {
            let place = "What you wrote is on the design's page.";
            self.notify(Kind::Error, format!("{why} {place}"));
        }
    }

    /// Starts the thread of a design whose folder is ready. `pages` is that folder, when the
    /// design's pages show beside the thread.
    pub(super) fn launch_design(
        &mut self,
        send: TurnSend,
        held: ComposerDraft,
        pages: Option<&str>,
    ) {
        let (key, thread) = (send.send_key(), send.thread_id.clone());
        let mut home = std::mem::take(&mut self.design_home);
        home.launched.push(Launched {
            key: key.clone(),
            asked: home.sheet.started(),
            source: home.source,
            folder: home.folder,
            folder_edited: home.folder_edited,
            model: home.model,
        });
        self.design_home = DesignHome {
            sheet: home.sheet,
            launched: home.launched,
            ..DesignHome::default()
        };
        self.hold_sent(key.clone(), DRAFT.to_owned(), held);
        if !self.start_turn(send) {
            // It said why.
            self.give_back(&key);
            return;
        }
        if let Some(folder) = pages {
            self.mark_design_project(folder);
        }
        // Who left the page meanwhile stays where they went.
        if self.page == Some(Page::Design) {
            self.select_thread(Some(thread));
        }
    }

    /// The thread of the message `key` started.
    pub(crate) fn design_started(&mut self, key: &str) {
        self.look_read(key);
        self.design_home.launched.retain(|design| design.key != key);
    }

    /// Before the page shows, or changes: what the designs that did not start held is there again,
    /// before what was typed since.
    pub(super) fn take_back_design(&mut self) {
        let Some(back) = self.take_stored_draft(DRAFT) else {
            return;
        };
        self.composer_images.splice(0..0, back.images);
        self.composer_files.splice(0..0, back.files);
        if back.text.is_empty() {
            return;
        }
        let launched = std::mem::take(&mut self.design_home.launched);
        let (leaving, mut returned): (Vec<_>, Vec<_>) = launched
            .into_iter()
            .partition(|design| self.held_for(&design.key).is_some());
        let home = &mut self.design_home;
        home.launched = leaving;
        if !home.brief.trim().is_empty() {
            home.brief = format!("{}\n\n{}", back.text, home.brief);
            return;
        }
        home.brief = back.text;
        // The choices go with the words, when they are those of one design.
        if returned.len() != 1 {
            return;
        }
        if let Some(design) = returned.pop() {
            if let Some(asked) = design.asked {
                home.sheet.did_not_start(asked);
            }
            home.source = design.source;
            home.folder = design.folder;
            home.folder_edited = design.folder_edited;
            home.model = design.model;
        }
    }
}
