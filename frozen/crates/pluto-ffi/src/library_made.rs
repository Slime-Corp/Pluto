//! What agents made (`pluto_core::library_made`): the list, searched and filtered, then one of
//! them with its files, its versions and what it can be saved as. Two versions side by side and
//! comments are on the computer. `library_design.rs` holds what there is beside it.
//!
//! The list is followed only while one of its pages shows. A page that an agent wrote is never
//! drawn here: the server draws its picture, and the phone's browser opens the page itself, at an
//! address of the server that lasts an hour.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use pluto_core::http::{Cancel, Patience};
use pluto_core::library_made::shelf::{Shelf, Show};
use pluto_core::library_made::{
    CAPABILITY, Call, FileType, Given, Made, Save, Version, Versions, WATCH, Whole,
};
use pluto_core::protocol::Action;
use serde_json::{Value, json};

use crate::session::{Session, sentence};
use crate::times::relative_time;
use crate::{Core, Hub};

/// What the keys of its requests start with.
pub const PREFIX: &str = "library-made:";
const LIVE: &str = "library-made:live";
const LIST: &str = "library-made:list";
/// What the names of its pictures start with, among the session's images.
const PICTURE: &str = "made:";
pub const UNREADABLE: &str = "The server's answer is in a form that Pluto cannot read.";
const LOST: &str = "The connection dropped.";
const MAYBE_DONE: &str =
    "The connection dropped before the server answered, which may have done it all the same.";
/// The largest file that the phone saves: it is held whole in memory.
const MOST: u64 = 256 * 1024 * 1024;

/// What the phone knows of what was made on its server.
#[derive(Default)]
pub struct Things {
    /// How many of its pages show.
    showing: u32,
    shelf: Shelf,
    open: Option<Open>,
    calls: HashMap<u64, Call>,
    sent: u64,
    /// The file that the server prepared, to be brought to the phone.
    given: Option<Given>,
    /// What the screen is to do next, once.
    page: Option<String>,
    file: Option<MadeSaved>,
}

impl Things {
    /// The page of one of them shows, over the list's.
    pub fn is_one_shown(&self) -> bool {
        self.showing > 1
    }

    /// The file chosen in the open one; none for its first.
    pub fn chosen_file(&self) -> Option<&str> {
        self.open.as_ref()?.file.as_deref()
    }

    pub fn show_first_file(&mut self) {
        if let Some(open) = &mut self.open {
            open.file = None;
        }
    }
}

/// The one whose page is open.
struct Open {
    made: Made,
    /// Its files, as the version `whole_of` had them: the chosen one, once it answered.
    whole: Option<Whole>,
    whole_of: Option<String>,
    versions: Option<Versions>,
    failure: Option<String>,
    /// The version and the file that are chosen: as it is now, and the first, without one.
    version: Option<String>,
    file: Option<String>,
    /// What is waited for, and the folder that a file goes to.
    busy: Option<&'static str>,
    folder: PathBuf,
    /// What the last file prepared does not hold.
    notes: Vec<String>,
}

const OPENING: &str = "Opening\u{2026}";
const PREPARING: &str = "Preparing the file\u{2026}";
const RESTORING: &str = "Restoring\u{2026}";

/// Without it, nothing says a word of the list.
fn is_kept(session: &Session) -> bool {
    session.state.config["environment"]["capabilities"][CAPABILITY] == true
}

fn follow(session: &mut Session) {
    if session.made.showing > 0 && is_kept(session) && session.net.online() {
        session.send(Action::Stream {
            key: LIVE.into(),
            method: WATCH,
            payload: json!({}),
        });
    }
}

pub fn connected(session: &mut Session) {
    follow(session);
}

/// Asks for the next page of the list, when one is wanted.
fn read_on(session: &mut Session) {
    if session.made.showing == 0 || !session.net.online() {
        return;
    }
    if let Some(call) = session.made.shelf.next_call() {
        let sent = session.send(Action::Request {
            key: LIST.into(),
            method: call.method(),
            payload: call.payload(),
        });
        if !sent {
            let why = session.not_sent().to_owned();
            session.made.shelf.answered(&Err(why));
        }
    }
}

fn ask(session: &mut Session, call: Call) {
    session.made.sent += 1;
    let number = session.made.sent;
    let sent = session.send(Action::Request {
        key: format!("{PREFIX}call:{number}"),
        method: call.method(),
        payload: call.payload(),
    });
    if sent {
        session.made.calls.insert(number, call);
    } else {
        let why = session.not_sent().to_owned();
        told(session, call, &Err(why));
    }
}

/// Asks what the open one is now.
fn read_open(session: &mut Session, hub: Option<&Arc<Hub>>) {
    let Some(open) = &session.made.open else {
        return;
    };
    let (id, version) = (open.made.id.clone(), open.version.clone());
    if let Some(hub) = hub {
        crate::library_design::read(session, hub, &id);
    }
    ask(session, Call::Versions { id: id.clone() });
    ask(session, Call::Get { id, version });
}

/// Hears the answer to what this module asked by `key`.
pub fn answered(session: &mut Session, hub: &Arc<Hub>, key: &str, result: &Result<Value, String>) {
    let number = key.strip_prefix("library-made:call:").map(str::parse);
    if key == LIVE {
        // One that ends says it too: the list is read once more, then stands as it is.
        session.made.shelf.changed();
        // The page of the open one is over that of the list, which stays.
        if result.is_ok() && session.made.is_one_shown() {
            read_open(session, Some(hub));
        }
    } else if key == LIST {
        session.made.shelf.answered(result);
    } else if let Some(Ok(number)) = number
        && let Some(call) = session.made.calls.remove(&number)
    {
        told(session, call, result);
        fetch(session, hub);
    }
    read_on(session);
}

/// The connection is gone, and with it the answers to what was asked.
pub fn lost(session: &mut Session) {
    session.made.shelf.lost();
    for (_, call) in std::mem::take(&mut session.made.calls) {
        let why = match call {
            Call::Restore { .. } => MAYBE_DONE,
            _ => LOST,
        };
        told(session, call, &Err(why.into()));
    }
}

fn told(session: &mut Session, call: Call, result: &Result<Value, String>) {
    if let Call::Restore { id, .. } = &call {
        restored(session, id, result);
        return;
    }
    let server = url::Url::parse(session.link.address().trim()).ok();
    let Some(open) = &mut session.made.open else {
        return;
    };
    let result = result.as_ref().map_err(String::clone);
    let given = |value: &Value| Given::read(value, server.as_ref()?);
    let mut failed = None;
    match call {
        Call::Get { id, version } if id == open.made.id && version == open.version => {
            match result.and_then(|value| Whole::read(value).ok_or(UNREADABLE.into())) {
                Ok(whole) => {
                    open.made = whole.made.clone();
                    (open.whole, open.whole_of) = (Some(whole), version);
                    open.failure = None;
                }
                Err(why) => open.failure = Some(why),
            }
        }
        Call::Versions { id } if id == open.made.id => {
            // Without them, the page shows what is there now.
            if let Some(versions) = result.ok().and_then(Versions::read) {
                open.versions = Some(versions);
            }
        }
        Call::Open { id, .. } if id == open.made.id => {
            open.busy = None;
            match result.and_then(|value| given(value).ok_or(UNREADABLE.into())) {
                Ok(given) => session.made.page = Some(given.url.into()),
                Err(why) => failed = Some(("Could not open it", why)),
            }
        }
        Call::Export { id, .. } if id == open.made.id => {
            match result.and_then(|value| given(value).ok_or(UNREADABLE.into())) {
                Ok(given) => session.made.given = Some(given),
                Err(why) => {
                    open.busy = None;
                    failed = Some(("Could not prepare the file", why));
                }
            }
        }
        _ => {}
    }
    if let Some((what, why)) = failed {
        session.show_toast(format!("{what}: {}", sentence(&why)));
    }
}

/// Says what a restore came to, though the page that asked for it was left.
fn restored(session: &mut Session, id: &str, result: &Result<Value, String>) {
    let versions = result.as_ref().map_err(String::clone);
    let versions = versions.and_then(|told| Versions::read(told).ok_or(UNREADABLE.into()));
    let open = session.made.open.as_mut();
    let open = open.filter(|open| open.made.id == id);
    let shows = open.is_some();
    match versions {
        Ok(versions) => {
            if let Some(open) = open {
                open.busy = None;
                open.versions = Some(versions);
                open.version = None;
            }
            session.show_toast("Restored as a new version");
            session.made.shelf.changed();
            if shows {
                read_open(session, None);
            }
        }
        Err(why) => {
            if let Some(open) = open {
                open.busy = None;
            }
            session.show_toast(format!("Could not restore it: {}", sentence(&why)));
        }
    }
}

/// Brings the file that the server prepared to the phone, for the screen to ask where it goes.
fn fetch(session: &mut Session, hub: &Arc<Hub>) {
    let Some(given) = session.made.given.take() else {
        return;
    };
    let Some(open) = &session.made.open else {
        return;
    };
    let (id, folder) = (open.made.id.clone(), open.folder.clone());
    let hub = Arc::downgrade(hub);
    std::thread::spawn(move || {
        let brought = bring(&given, &folder);
        let Some(hub) = hub.upgrade() else {
            return;
        };
        hub.update(|app, _| {
            let session = &mut app.session;
            let waits = |open: &&mut Open| open.made.id == id && open.busy == Some(PREPARING);
            // Its page was closed meanwhile.
            let Some(open) = session.made.open.as_mut().filter(waits) else {
                return;
            };
            open.busy = None;
            match brought {
                Ok(path) => {
                    open.notes = given.notes;
                    hand_over(session, &path, given.name);
                }
                Err(why) => session.show_toast(format!("Could not save {}: {why}", given.name)),
            }
        });
    });
}

pub fn bring(given: &Given, folder: &Path) -> Result<PathBuf, String> {
    let size = given.size.unwrap_or(MOST);
    if size > MOST {
        return Err("It is larger than 256 MB. Save it on the computer.".into());
    }
    let patience = Patience {
        time: Duration::from_secs(30),
        bytes: size + 64 * 1024,
    };
    // Its address is enough: the token stays out of it.
    let answer = pluto_core::http::call(&given.url, "", None, patience, &Cancel::default())?;
    let bytes = match answer {
        (200, bytes) if given.size.is_none_or(|size| size == bytes.len() as u64) => bytes,
        (200, _) => return Err("It did not come whole.".into()),
        (404, _) => return Err("It is no longer there. Prepare it again.".into()),
        (status, _) => return Err(format!("The server answered {status}.")),
    };
    // What a file saved before left there.
    let _ = std::fs::remove_dir_all(folder);
    let path = folder.join(&given.name);
    let written = std::fs::create_dir_all(folder).and_then(|()| std::fs::write(&path, bytes));
    written.map_err(|error| error.to_string())?;
    Ok(path)
}

/// Has the screen ask where the file at `path` goes.
pub fn hand_over(session: &mut Session, path: &Path, name: String) {
    session.made.file = Some(MadeSaved {
        path: path.to_string_lossy().into_owned(),
        mime: mime(&name).into(),
        name,
    });
}

/// What Android names the file's type, for the folder that it is put in.
fn mime(name: &str) -> &'static str {
    let extension = name.rsplit_once('.').map_or("", |(_, extension)| extension);
    match extension.to_ascii_lowercase().as_str() {
        "html" | "htm" => "text/html",
        "pdf" => "application/pdf",
        "png" => "image/png",
        "zip" => "application/zip",
        "csv" => "text/csv",
        "jpg" | "jpeg" => "image/jpeg",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "mp3" => "audio/mpeg",
        _ => "application/octet-stream",
    }
}

/// One of the list.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MadeRow {
    pub id: String,
    pub title: String,
    /// "Website · 2d · First ideas".
    pub about: String,
    pub icon: String,
    /// Names its picture as it is now, for `made_picture`; none when it has none.
    pub picture: Option<String>,
}

/// The list, under the kinds of the Library's page.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MadeList {
    pub rows: Vec<MadeRow>,
    pub loading: bool,
    pub failure: Option<String>,
    /// What to say in place of an empty list.
    pub nothing: Option<String>,
    pub query: String,
    pub filters: Vec<MadeChoice>,
    pub more: bool,
}

/// One of several to choose from.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MadeChoice {
    pub name: String,
    pub detail: Option<String>,
    pub chosen: bool,
}

/// One thing made.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MadeView {
    pub row: MadeRow,
    /// The conversation that made it.
    pub thread: Option<String>,
    pub failure: Option<String>,
    /// What is waited for.
    pub busy: Option<String>,
    /// Its files, when it has several.
    pub files: Vec<MadeChoice>,
    /// As it is now, then its versions, the latest first; empty when it has none.
    pub versions: Vec<MadeChoice>,
    /// "4 older ones are not listed."
    pub older: Option<String>,
    /// The chosen version can be written back.
    pub can_restore: bool,
    /// What it can be saved as.
    pub saves: Vec<String>,
    /// What the last file prepared does not hold.
    pub notes: Vec<String>,
    /// What its check found of the chosen file, and who drew it, a line each.
    pub about: Vec<String>,
    /// The first of them says a fault.
    pub is_wrong: bool,
}

/// A file on the phone, to be put where the owner says.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MadeSaved {
    pub path: String,
    pub name: String,
    pub mime: String,
}

fn row(made: &Made) -> MadeRow {
    let when = made
        .at
        .map(|at| relative_time(&at.to_rfc3339(), Utc::now()));
    let about = [Some(made.label()), when.as_deref(), made.place()];
    let icon = match made.file_type {
        FileType::Image => "image",
        FileType::Page if made.is_design => "panels-top-left",
        _ => "file-text",
    };
    let about: Vec<_> = about.into_iter().flatten().collect();
    MadeRow {
        id: made.id.clone(),
        title: made.title.clone(),
        about: about.join(" \u{b7} "),
        icon: icon.into(),
        picture: made.picture.clone(),
    }
}

impl Open {
    fn earlier(&self) -> &[Version] {
        let told = self.versions.as_ref();
        told.map_or(&[], |told| told.earlier(self.made.is_design))
    }

    fn saves(&self) -> Vec<Save> {
        let whole = self.whole.as_ref();
        whole.map_or(Vec::new(), |whole| whole.saves(self.file.as_deref()))
    }

    fn view(&self) -> MadeView {
        let files = self.whole.iter().flat_map(|whole| &whole.files);
        let shown = self.whole.as_ref();
        let shown = shown.and_then(|whole| whole.file(self.file.as_deref()));
        let is_now = self.version.is_none();
        let told = shown.filter(|_| self.version == self.whole_of);
        let about = told.map_or(Vec::new(), |file| file.about(is_now));
        let check = told.and_then(|file| file.check.as_ref());
        // Its picture is of its first file, as it is now: until its files come, that one shows.
        let first = self.whole.as_ref().and_then(|whole| whole.file(None));
        let is_first = self.whole.is_none() || (told.is_some() && told == first);
        let mut row = row(&self.made);
        row.picture = row.picture.filter(|_| is_now && is_first);
        let files = files.map(|file| MadeChoice {
            name: file.title(),
            detail: None,
            chosen: shown == Some(file),
        });
        let mut versions = Vec::new();
        if !self.earlier().is_empty() {
            versions.push(MadeChoice {
                name: "Now".into(),
                detail: None,
                chosen: self.version.is_none(),
            });
        }
        versions.extend(self.earlier().iter().map(|version| {
            let about = version.changes().or_else(|| version.thread_title.clone());
            MadeChoice {
                name: about.unwrap_or("Published".into()),
                detail: version
                    .at
                    .map(|at| relative_time(&at.to_rfc3339(), Utc::now())),
                chosen: self.version.as_ref() == Some(&version.id),
            }
        }));
        let older = self.versions.as_ref().map_or(0, |told| told.older);
        let can_restore = self.versions.as_ref().is_some_and(|told| told.can_restore);
        let files: Vec<_> = files.collect();
        MadeView {
            row,
            thread: self.made.thread.clone(),
            failure: self.failure.clone(),
            busy: self.busy.map(str::to_owned),
            files: if files.len() > 1 { files } else { Vec::new() },
            versions,
            older: (older > 0).then(|| format!("{older} older ones are not listed.")),
            can_restore: can_restore && self.version.is_some(),
            saves: self.saves().into_iter().map(|save| save.label).collect(),
            notes: self.notes.clone(),
            about,
            is_wrong: is_now && check.is_some_and(|check| !check.ok),
        }
    }
}

fn open(session: &mut Session, hub: &Arc<Hub>, made: Option<Made>, folder: String) {
    let restored = session.made.calls.values().filter_map(|call| match call {
        Call::Restore { id, .. } => Some(id),
        _ => None,
    });
    let restored: Vec<&String> = restored.collect();
    session.made.open = made.map(|made| Open {
        busy: restored.contains(&&made.id).then_some(RESTORING),
        made,
        whole: None,
        whole_of: None,
        versions: None,
        failure: None,
        version: None,
        file: None,
        folder: PathBuf::from(folder),
        notes: Vec::new(),
    });
    session.made.page = None;
    session.made.file = None;
    read_open(session, Some(hub));
}

#[uniffi::export]
impl Core {
    /// A page of what was made shows, or shows no more.
    pub fn show_made(&self, shows: bool) {
        self.update(|app, _| {
            let session = &mut app.session;
            let was = session.made.showing;
            session.made.showing = if shows {
                was + 1
            } else {
                was.saturating_sub(1)
            };
            match (was, session.made.showing) {
                (0, 1) => follow(session),
                (1, 0) => {
                    session.send(Action::StopStream(LIVE.into()));
                    // Those of a long list would stay in the phone's memory.
                    let assets = &mut session.assets;
                    assets.retain(|key, _| !key.starts_with(PICTURE));
                }
                _ => {}
            }
        });
    }

    /// None on a server that does not list what was made.
    pub fn made(&self) -> Option<MadeList> {
        self.read(|app| {
            let shelf = &app.session.made.shelf;
            let filter = |show: Show| MadeChoice {
                name: show.label().into(),
                detail: None,
                chosen: shelf.shown() == show,
            };
            is_kept(&app.session).then(|| MadeList {
                rows: shelf.made().iter().map(row).collect(),
                loading: shelf.is_loading(),
                failure: shelf.failure().map(str::to_owned),
                nothing: shelf.nothing(),
                query: shelf.query().into(),
                filters: Show::EACH.map(filter).into(),
                more: shelf.has_more(),
            })
        })
    }

    pub fn look_for_made(&self, query: String) {
        self.update(|app, _| {
            app.session.made.shelf.look_for(&query);
            read_on(&mut app.session);
        });
    }

    /// Keeps the kind at `place` of `MadeList::filters`.
    pub fn filter_made(&self, place: u32) {
        self.update(|app, _| {
            if let Some(show) = Show::EACH.get(place as usize) {
                app.session.made.shelf.show(*show);
                read_on(&mut app.session);
            }
        });
    }

    /// The end of the list came in sight.
    pub fn more_made(&self) {
        self.update(|app, _| {
            app.session.made.shelf.reached_end();
            read_on(&mut app.session);
        });
    }

    pub fn retry_made(&self) {
        self.update(|app, _| {
            app.session.made.shelf.retry();
            read_on(&mut app.session);
        });
    }

    /// The picture of one, which the server draws the first time: asked for once.
    pub fn made_picture(&self, id: String, picture: String) -> Option<Vec<u8>> {
        let key = format!("{PICTURE}{id}:{picture}");
        let call = Call::Picture { id };
        // Nothing changes for the other screens: no notification.
        let mut app = self.hub.lock();
        let session = &mut app.session;
        session
            .served(&key, call.method(), call.payload())
            .map(|bytes| bytes.to_vec())
    }

    /// Opens the page of one of the list. What is brought for it to be saved goes under `folder`.
    pub fn open_made(&self, id: String, folder: String) {
        self.update(|app, hub| {
            let session = &mut app.session;
            let made = session.made.shelf.made().iter().find(|made| made.id == id);
            open(session, hub, made.cloned(), folder);
        });
    }

    /// The same for a page that is known by its id alone, as the report of a research.
    pub fn open_made_page(&self, id: String, folder: String) {
        self.update(|app, hub| {
            let made = Made::page(id, String::new());
            open(&mut app.session, hub, Some(made), folder);
        });
    }

    pub fn made_open(&self) -> Option<MadeView> {
        self.read(|app| app.session.made.open.as_ref().map(Open::view))
    }

    /// Asks again after a failure.
    pub fn read_made_again(&self) {
        self.update(|app, hub| read_open(&mut app.session, Some(hub)));
    }

    /// Chooses the file at `place` of `MadeView::files`.
    pub fn choose_made_file(&self, place: u32) {
        self.update(|app, _| {
            if let Some(open) = &mut app.session.made.open {
                let files = open.whole.as_ref().map(|whole| &whole.files);
                let file = files.and_then(|files| files.get(place as usize));
                open.file = file.map(|file| file.name.clone());
            }
        });
    }

    /// Chooses the version at `place` of `MadeView::versions`.
    pub fn choose_made_version(&self, place: u32) {
        self.update(|app, _| {
            if let Some(open) = &mut app.session.made.open {
                let earlier = (place as usize).checked_sub(1);
                let version = earlier.and_then(|at| open.earlier().get(at));
                open.version = version.map(|version| version.id.clone());
                read_open(&mut app.session, None);
            }
        });
    }

    /// Writes the chosen version back as a new one.
    pub fn restore_made(&self) {
        self.start_made(RESTORING, |open| {
            let id = open.made.id.clone();
            let version = open.version.clone()?;
            Some(Call::Restore { id, version })
        });
    }

    /// Asks for the address of what is chosen; `take_made_page` gives it.
    pub fn show_made_page(&self) {
        self.start_made(OPENING, |open| {
            Some(Call::Open {
                id: open.made.id.clone(),
                version: open.version.clone(),
                file: open.file.clone(),
            })
        });
    }

    /// Prepares the file at `place` of `MadeView::saves`; `take_made_file` gives it.
    pub fn save_made(&self, place: u32) {
        self.start_made(PREPARING, |open| {
            let save = open.saves().into_iter().nth(place as usize)?;
            Some(Call::Export {
                id: open.made.id.clone(),
                version: open.version.clone(),
                file: save.file,
                to: save.form,
            })
        });
    }

    /// The address to open in the phone's browser, once.
    pub fn take_made_page(&self) -> Option<String> {
        self.hub.lock().session.made.page.take()
    }

    /// The file to put where the owner says, once.
    pub fn take_made_file(&self) -> Option<MadeSaved> {
        self.hub.lock().session.made.file.take()
    }
}

impl Core {
    /// The open one, with the version and the file that are chosen.
    pub(crate) fn shown_made(&self) -> Option<(String, Option<String>, Option<String>)> {
        self.read(|app| {
            let open = app.session.made.open.as_ref()?;
            Some((
                open.made.id.clone(),
                open.version.clone(),
                open.file.clone(),
            ))
        })
    }

    /// Turns to the file `name`, as it is now, and asks for the address of its page.
    pub(crate) fn show_made_file(&self, name: String) {
        self.update(|app, _| {
            let session = &mut app.session;
            if let Some(open) = &mut session.made.open {
                open.file = Some(name);
                if open.version.take().is_some() {
                    read_open(session, None);
                }
            }
        });
        self.show_made_page();
    }

    /// Asks one thing at a time of the open one.
    fn start_made(&self, busy: &'static str, call: impl FnOnce(&Open) -> Option<Call>) {
        self.update(|app, _| {
            let session = &mut app.session;
            let open = session.made.open.as_mut();
            let Some(open) = open.filter(|open| open.busy.is_none()) else {
                return;
            };
            if let Some(call) = call(open) {
                open.busy = Some(busy);
                open.notes.clear();
                ask(session, call);
            }
        });
    }
}

#[cfg(test)]
#[path = "library_made/tests.rs"]
pub(crate) mod tests;
