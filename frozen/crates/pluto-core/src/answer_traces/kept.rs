//! The traces of the thread on screen, kept while what they come from stays: a growing answer does
//! not have the whole chat read again.

use std::collections::HashMap;
use std::sync::Arc;

use super::{Runs, Trace};
use crate::memory::State;
use crate::model::{Detail, TurnItem};

#[derive(Default)]
pub struct Traces {
    thread: Option<String>,
    memory: Option<Arc<State>>,
    runs: Runs,
    /// What each run did, with the items that say it: an item that changes is another one.
    told: HashMap<String, (Vec<Arc<TurnItem>>, Arc<Trace>)>,
}

impl Traces {
    /// Whether these are the traces of `thread`, as `memory` has them.
    pub fn follows(&self, thread: &str, memory: Option<&Arc<State>>) -> bool {
        let same_memory = match (&self.memory, memory) {
            (Some(from), Some(memory)) => Arc::ptr_eq(from, memory),
            (from, memory) => from.is_none() && memory.is_none(),
        };
        same_memory && self.thread.as_deref() == Some(thread)
    }

    /// Takes the thread and the memory as they are now.
    pub fn follow(&mut self, detail: &Detail, memory: Option<&Arc<State>>) {
        if !self.follows(detail.id(), memory) {
            self.thread = Some(detail.id().to_owned());
            self.memory = memory.cloned();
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
        let trace = Arc::new(self.runs.trace(run, self.memory.as_deref(), title));
        let told = (items.clone(), trace.clone());
        self.told.insert(run.to_owned(), told);
        trace
    }
}
