//! Writes what the server prepared where the owner says.

use std::time::Duration;

use eframe::egui;
use pluto_core::library_made::Given;

use crate::http::{Cancel, Patience};
use crate::ui::media::notify;

/// The largest file that is saved: it is held whole in memory.
const MOST: u64 = 1024 * 1024 * 1024;

/// Asks where `given` goes, then writes it there, whole or not at all.
pub(super) fn save(given: Given, token: zeroize::Zeroizing<String>, ctx: egui::Context) {
    std::thread::spawn(move || {
        let chosen = rfd::FileDialog::new()
            .set_file_name(&given.name)
            .save_file();
        // The dialog was closed.
        let Some(path) = chosen else {
            return;
        };
        let saved = fetch(&given, &token).and_then(|bytes| {
            pluto_core::durable::save(&path, &bytes).map_err(|error| error.to_string())
        });
        let told = match saved {
            Ok(()) => format!("Saved to {}", path.display()),
            Err(error) => format!("Could not save {}: {error}", given.name),
        };
        notify(told, &ctx);
    });
}

fn fetch(given: &Given, token: &str) -> Result<Vec<u8>, String> {
    let size = given.size.unwrap_or(MOST);
    if size > MOST {
        return Err("It is larger than 1 GB.".into());
    }
    let patience = Patience {
        time: Duration::from_secs(30),
        bytes: size + 64 * 1024,
    };
    let (status, bytes) = crate::http::call(&given.url, token, None, patience, &Cancel::default())?;
    match status {
        200 if given.size.is_none_or(|size| size == bytes.len() as u64) => Ok(bytes),
        200 => Err("It did not come whole.".into()),
        404 => Err("It is no longer there. Prepare it again.".into()),
        status => Err(format!("The server answered {status}.")),
    }
}
