//! A short sound that the server gave whole, played once on a thread of its own.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use pluto_core::Repaint;
use pluto_core::wake::Wake;

use super::player::{Players, Sound, Trouble};

const UNPLAYED: &str = "The sound could not be played.";
/// Nothing is to be done at a given second of it: its end wakes its thread.
const NOTHING_NEXT: f64 = 3_600.0;

/// It is heard until it ends or this is dropped.
pub(super) struct Excerpt(Arc<Shared>);

struct Shared {
    stopped: AtomicBool,
    wake: Wake,
    ended: OnceLock<Result<(), String>>,
}

impl Excerpt {
    pub(super) fn start(mp3: &[u8], players: Players, repaint: Repaint) -> std::io::Result<Self> {
        let shared = Arc::new(Shared {
            stopped: AtomicBool::new(false),
            wake: Wake::new()?,
            ended: OnceLock::new(),
        });
        let sound = Sound::default();
        sound.add(mp3);
        sound.end();
        let own = shared.clone();
        std::thread::Builder::new()
            .name("excerpt".into())
            .spawn(move || {
                let mut follow = |_| (!own.stopped.load(Ordering::Relaxed)).then_some(NOTHING_NEXT);
                let played = players.play(&sound, 0.0, 1.0, &own.wake, &mut follow);
                let ended = played.map(|_| ()).map_err(|trouble| match trouble {
                    Trouble::Missing(programs) => {
                        format!("Install {programs} on this computer to hear it.")
                    }
                    Trouble::Failed(words) => format!("{UNPLAYED} {words}").trim().to_owned(),
                });
                let _ = own.ended.set(ended);
                repaint.now();
            })?;
        Ok(Self(shared))
    }

    /// How it ended, if it did.
    pub(super) fn ended(&self) -> Option<Result<(), String>> {
        self.0.ended.get().cloned()
    }
}

impl Drop for Excerpt {
    fn drop(&mut self) {
        self.0.stopped.store(true, Ordering::Relaxed);
        self.0.wake.notify();
    }
}
