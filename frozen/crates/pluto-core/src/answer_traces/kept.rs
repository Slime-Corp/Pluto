//! The traces of the thread on screen, kept while what they come from stays: a growing answer does
//! not have the whole chat read again.

use std::collections::HashMap;
use std::sync::Arc;

use super::{Runs, Trace};
use crate::chat_usage::Usages;
use crate::memory::State;
use crate::model::{Detail, TurnItem};
use crate::research::Research;

/// What the traces come from besides the thread, each as the server last told it: none where the chat
/// has no part in it.
#[derive(Clone, Default)]
pub struct Known {
    pub memory: Option<Arc<State>>,
    pub researches: Option<Arc<Vec<Research>>>,
    /// Where the owner asked to see it.
    pub usages: Option<Arc<Usages>>,
}

fn is_same<T>(one: &Option<Arc<T>>, other: &Option<Arc<T>>) -> bool {
    match (one, other) {
        (Some(one), Some(other)) => Arc::ptr_eq(one, other),
        (one, other) => one.is_none() && other.is_none(),
    }
}

#[derive(Default)]
pub struct Traces {
    thread: Option<String>,
    known: Known,
    runs: Runs,
    /// What each run did, with the items that say it: an item that changes is another one.
    told: HashMap<String, (Vec<Arc<TurnItem>>, Arc<Trace>)>,
}

impl Traces {
    /// Whether these are the traces of `thread`, as `known` has them.
    pub fn follows(&self, thread: &str, known: &Known) -> bool {
        is_same(&self.known.memory, &known.memory)
            && is_same(&self.known.researches, &known.researches)
            && is_same(&self.known.usages, &known.usages)
            && self.thread.as_deref() == Some(thread)
    }

    /// Takes the thread, and what is known besides, as they are now.
    pub fn follow(&mut self, detail: &Detail, known: &Known) {
        if !self.follows(detail.id(), known) {
            self.thread = Some(detail.id().to_owned());
            self.known = known.clone();
            self.told.clear();
        }
        self.runs = Runs::of(detail);
    }

    /// What the answer of `run` did ([`Runs::trace`]). The title of an old chat stays as it was
    /// first told.
    pub fn of(&mut self, run: &str, title: impl Fn(&str) -> Option<String>) -> Arc<Trace> {
        let Some(items) = self.runs.items.get(run) else {
            return Arc::default();
        };
        if let Some((from, trace)) = self.told.get(run)
            && from.len() == items.len()
            && from
                .iter()
                .zip(items)
                .all(|(from, item)| Arc::ptr_eq(from, item))
        {
            return trace.clone();
        }
        let trace = Arc::new(self.told_now(run, title));
        let told = (items.clone(), trace.clone());
        self.told.insert(run.to_owned(), told);
        trace
    }

    fn told_now(&self, run: &str, title: impl Fn(&str) -> Option<String>) -> Trace {
        let Known {
            memory,
            researches,
            usages,
        } = &self.known;
        let researches = researches.as_ref().map_or(&[][..], |all| all);
        let mut trace = self.runs.trace(run, memory.as_deref(), researches, title);
        if let Some(usage) = usages.as_ref().and_then(|usages| usages.get(run)) {
            trace.tell_usage(usage);
        }
        trace
    }
}
