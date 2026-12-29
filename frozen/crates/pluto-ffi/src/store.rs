//! A small file of the app's private folder, kept whole in memory and written when it changes.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, Weak};

use crate::Hub;

/// Writes a file off the caller's thread (the interface's), durably, so that a crash never leaves
/// half of it. A failure shows as a toast.
#[derive(Clone)]
pub struct Store {
    /// None without a folder to write in, as in most tests.
    path: Option<PathBuf>,
    /// What the file holds, for the toast ("Settings").
    what: &'static str,
    /// The latest text, until a writer takes it: two quick changes never land out of order.
    latest: Arc<Mutex<Option<String>>>,
    writing: Arc<Mutex<()>>,
    hub: Weak<Hub>,
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

impl Store {
    pub fn new(dir: Option<&Path>, file: &str, what: &'static str) -> Self {
        Self {
            path: dir.map(|dir| dir.join(file)),
            what,
            latest: Default::default(),
            writing: Default::default(),
            hub: Weak::new(),
        }
    }

    /// Tells `hub` of a write that fails, once it exists.
    pub fn report_to(&mut self, hub: &Arc<Hub>) {
        self.hub = Arc::downgrade(hub);
    }

    /// The file's text, none when it is missing or cannot be read.
    pub fn read(&self) -> Option<String> {
        std::fs::read_to_string(self.path.as_ref()?).ok()
    }

    pub fn write(&self, text: String) {
        if self.path.is_none() {
            return;
        }
        *locked(&self.latest) = Some(text);
        let store = self.clone();
        std::thread::spawn(move || store.finish());
    }

    /// Writes here what no writer took yet, and waits for the one at work: for a caller whose
    /// process may stop right after. Never under the hub's lock, nor on the interface's thread.
    pub fn finish(&self) {
        let _writing = locked(&self.writing);
        let (Some(path), Some(text)) = (&self.path, locked(&self.latest).take()) else {
            return;
        };
        let written = pluto_core::durable::write(path, text.as_bytes());
        if let (Err(error), Some(hub)) = (written, self.hub.upgrade()) {
            let what = self.what;
            hub.update(|app, _| {
                app.session
                    .show_toast(format!("{what} could not be saved: {error}"));
            });
        }
    }
}
