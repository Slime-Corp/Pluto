//! The name of the time zone that this computer's hours are read in, for an hour that is kept on
//! the server.
//!
//! `chrono` reads the hours, and does not say in which zone. The name is looked for where it looks:
//! the lines cited are those of its version 0.4.45, in `src/offset/local/`.

use std::path::Path;

/// The folders of the tz database, in `chrono`'s order (`tz_info/timezone.rs:633`).
const FOLDERS: [&str; 4] = [
    "/usr/share/zoneinfo",
    "/share/zoneinfo",
    "/etc/zoneinfo",
    "/usr/share/lib/zoneinfo",
];

/// The name of the zone, `tz` being the variable `TZ` and `system` the name in the system's setting.
/// `None` when nothing names it for sure.
pub fn name(tz: Option<&str>, system: impl FnOnce() -> Option<String>) -> Option<String> {
    // On Windows `chrono` asks the system alone (`windows.rs:138`).
    match tz.filter(|_| !cfg!(windows)) {
        // The system's own file (`tz_info/timezone.rs:32` and `:43`).
        None | Some("localtime" | "/etc/localtime" | ":/etc/localtime") => system(),
        // Empty, it is UTC (`tz_info/timezone.rs:39`).
        Some("") => Some("UTC".to_owned()),
        Some(tz) => in_database(tz, Path::is_file).map(str::to_owned),
    }
}

/// The zone of the tz database that `tz` names: "Asia/Tokyo" or the path of its file, with a colon
/// before it or not (`tz_info/timezone.rs:56` to `:62`).
///
/// Anything else has no name. It may be a rule, such as "CET-1CEST,M3.5.0,M10.5.0/3". If it is not,
/// `chrono` takes the system's zone without a word, or UTC where `/usr/share/zoneinfo` is missing
/// (`unix.rs:80` to `:104`): to tell which would be to read rules as it does.
fn in_database(tz: &str, is_file: impl Fn(&Path) -> bool) -> Option<&str> {
    let path = tz.strip_prefix(':').unwrap_or(tz);
    // Joined to a folder, a whole path stays as it is.
    let mut files = FOLDERS.iter().map(|folder| Path::new(folder).join(path));
    if !files.any(|file| is_file(&file)) {
        return None;
    }
    match path.starts_with('/') {
        true => Some(path.rsplit_once("/zoneinfo/")?.1),
        false => Some(path),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A computer whose tz database is in one folder, as on NixOS.
    #[test]
    fn a_name_is_one_whose_file_is_opened() {
        let files = ["/etc/zoneinfo/Asia/Tokyo", "/data/tokyo"];
        let named = |tz| {
            in_database(tz, |file| {
                files.iter().any(|known| file == Path::new(known))
            })
        };
        for tz in ["Asia/Tokyo", ":Asia/Tokyo"] {
            assert_eq!(named(tz), Some("Asia/Tokyo"), "{tz}");
        }
        for tz in ["/etc/zoneinfo/Asia/Tokyo", ":/etc/zoneinfo/Asia/Tokyo"] {
            assert_eq!(named(tz), Some("Asia/Tokyo"), "{tz}");
        }
        for tz in [
            // The same zone, by a path that leads nowhere.
            "/usr/share/zoneinfo/Asia/Tokyo",
            "/data/tokyo",
            "Asia",
            "Mars/Olympus",
            "CET-1CEST,M3.5.0,M10.5.0/3",
            "<+11>-11",
            " Asia/Tokyo",
            ":localtime",
            ":",
            "::",
            "/",
            "\u{e9}",
        ] {
            assert_eq!(named(tz), None, "{tz}");
        }
    }

    #[cfg(not(windows))]
    #[test]
    fn the_variable_comes_before_the_system() {
        let paris = || Some("Europe/Paris".to_owned());
        for tz in [None, Some("localtime"), Some(":/etc/localtime")] {
            assert_eq!(name(tz, paris), paris(), "{tz:?}");
            assert_eq!(name(tz, || None), None, "{tz:?}");
        }
        assert_eq!(name(Some(""), paris).as_deref(), Some("UTC"));
        for tz in ["Mars/Olympus", "CET-1", "/"] {
            assert_eq!(name(Some(tz), paris), None, "{tz}");
        }
    }
}
