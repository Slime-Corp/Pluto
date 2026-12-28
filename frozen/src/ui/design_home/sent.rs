//! What a design under way holds, from "Create" until its thread is there: the words and the
//! references that were typed come back to the page whenever it does not start.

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
    thread: String,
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

    /// Starts the thread of a design whose `folder` is ready.
    pub(super) fn launch_design(&mut self, send: TurnSend, held: ComposerDraft, folder: &str) {
        let (key, thread) = (send.send_key(), send.thread_id.clone());
        let home = std::mem::take(&mut self.design_home);
        self.design_home = DesignHome {
            sheet: home.sheet,
            launched: Some(Launched {
                thread: thread.clone(),
                source: home.source,
                folder: home.folder,
                folder_edited: home.folder_edited,
                model: home.model,
            }),
            ..DesignHome::default()
        };
        self.hold_sent(key.clone(), DRAFT.to_owned(), held);
        if !self.start_turn(send) {
            // It said why.
            self.give_back(&key);
            return;
        }
        self.mark_design_project(folder);
        // Who left the page meanwhile stays where they went.
        if self.page == Some(Page::Design) {
            self.select_thread(Some(thread));
        }
    }

    /// The thread `thread` started: the same words asked again are another design.
    pub(crate) fn design_started(&mut self, thread: &str) {
        let home = &mut self.design_home;
        if home.launched.take_if(|it| it.thread == thread).is_some() {
            home.sheet.started();
        }
    }

    /// As the page shows: what a design that did not start held, before what is there now.
    pub(super) fn take_back_design(&mut self) {
        let Some(back) = self.take_stored_draft(DRAFT) else {
            return;
        };
        self.composer_images.splice(0..0, back.images);
        self.composer_files.splice(0..0, back.files);
        if back.text.is_empty() {
            return;
        }
        let home = &mut self.design_home;
        let is_empty = home.brief.trim().is_empty();
        home.brief = match is_empty {
            true => back.text,
            false => format!("{}\n\n{}", back.text, home.brief),
        };
        // The choices go with the words, unless others were made for what was typed since.
        if let Some(launched) = home.launched.take().filter(|_| is_empty)
            && home.source.is_none()
        {
            home.source = launched.source;
            home.folder = launched.folder;
            home.folder_edited = launched.folder_edited;
            home.model = launched.model;
        }
    }
}
