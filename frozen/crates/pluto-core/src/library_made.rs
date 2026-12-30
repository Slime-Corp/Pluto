//! What agents made (docs/library.md): the designs and the published pages that the server lists,
//! the files of each, and what a client asks of them. `shelf` holds the list that a client shows,
//! `comments` what the owner says of one.
//!
//! The list is read from the server and kept nowhere. Its titles are written by agents and by the
//! pages that they made: each is drawn on one line, and a character that would not show is named.
//! A type or an export that this version does not know is kept as it came, and shown by its name.

pub mod comments;
pub mod shelf;

use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use url::Url;

use crate::forge::{filled, one_line, words};
use crate::timeline::parse_time;

/// The capability of a server that lists what was made.
pub const CAPABILITY: &str = "libraryMade";
/// The stream that says when the list may have changed.
pub const WATCH: &str = "libraryMade.watch";

/// What the list shows before anything was made.
pub const EMPTY: &str = "The pages, reports and designs your agents make are kept here.";

words! {
    /// What a file is.
    FileType {
        Page = "page",
        Document = "document",
        Slides = "slides",
        Sheet = "sheet",
        Object = "object",
        Video = "video",
        Audio = "audio",
        Image = "image",
    }
}
words! {
    /// What a file, or a whole design, can be given as.
    Form {
        Html = "html",
        Pdf = "pdf",
        // A research's report, set by the Typst of the server's computer.
        Typst = "typst",
        Image = "image",
        File = "file",
        Zip = "zip",
    }
}

impl FileType {
    pub fn label(&self) -> &str {
        match self {
            Self::Page => "Page",
            Self::Document => "Document",
            Self::Slides => "Slides",
            Self::Sheet => "Spreadsheet",
            Self::Object => "3D object",
            Self::Video => "Video",
            Self::Audio => "Sound",
            Self::Image => "Image",
            Self::Unknown(word) => unknown(word),
        }
    }
}

impl Form {
    pub fn label(&self) -> &str {
        match self {
            Self::Html => "One HTML file",
            Self::Pdf => "PDF",
            Self::Typst => "PDF (Typst)",
            Self::Image => "Image (PNG)",
            Self::File => "The file itself",
            Self::Zip => "All its files (ZIP)",
            Self::Unknown(word) => unknown(word),
        }
    }
}

/// The word of a later server, or what stands for one that is missing.
fn unknown(word: &str) -> &str {
    if word.is_empty() { "File" } else { word }
}

/// One thing made.
#[derive(Clone, Debug, PartialEq)]
pub struct Made {
    pub id: String,
    /// A design project, and not a page that a conversation published.
    pub is_design: bool,
    pub title: String,
    /// The name of its kind, when it has one: "Website".
    pub kind: Option<String>,
    pub file_type: FileType,
    pub at: Option<DateTime<Utc>>,
    pub project: Option<String>,
    pub project_title: Option<String>,
    /// The conversation that it comes from, or that worked on it last.
    pub thread: Option<String>,
    pub thread_title: Option<String>,
    /// Names its picture as it is now: another name once it has changed.
    pub picture: Option<String>,
}

impl Made {
    /// A page that a conversation published, known by its id alone until the server tells it.
    pub fn page(id: String, title: String) -> Self {
        Self {
            id,
            is_design: false,
            title,
            kind: None,
            file_type: FileType::Page,
            at: None,
            project: None,
            project_title: None,
            thread: None,
            thread_title: None,
            picture: None,
        }
    }

    /// `None` for one that nothing could be asked about.
    fn read(value: &Value) -> Option<Self> {
        let line = |name: &str| filled(&value[name]).map(|text| one_line(&text));
        let file_type = FileType::of(value["type"].as_str().unwrap_or_default());
        Some(Self {
            id: filled(&value["id"])?,
            is_design: value["source"] == "design",
            title: line("title").unwrap_or_else(|| "Untitled".into()),
            kind: line("kind"),
            file_type,
            at: value["at"].as_str().and_then(parse_time),
            project: filled(&value["projectId"]),
            project_title: line("projectTitle"),
            thread: filled(&value["threadId"]),
            thread_title: line("threadTitle"),
            picture: filled(&value["picture"]),
        })
    }

    /// "Website", or else what its file is.
    pub fn label(&self) -> &str {
        self.kind.as_deref().unwrap_or(self.file_type.label())
    }

    /// Where it was made: its conversation for a page, its project for a design.
    pub fn place(&self) -> Option<&str> {
        let (first, second) = match self.is_design {
            // A design has the name of its project: its conversation says more.
            true => (&self.thread_title, &None),
            false => (&self.thread_title, &self.project_title),
        };
        first.as_deref().or(second.as_deref())
    }
}

/// One file of a thing made.
#[derive(Clone, Debug, PartialEq)]
pub struct File {
    /// Inside its folder, as the server names it: it is asked for by this name.
    pub name: String,
    pub file_type: FileType,
    pub size: u64,
    pub at: Option<DateTime<Utc>>,
    pub forms: Vec<Form>,
    /// Who drew an image, as the server says it.
    pub drawn_by: Option<String>,
    /// What the server found of it, as it is now.
    pub check: Option<Check>,
}

/// What the server found when it checked a file that serves elsewhere.
#[derive(Clone, Debug, PartialEq)]
pub struct Check {
    pub ok: bool,
    /// A line each; the first says what is wrong when something is.
    pub notes: Vec<String>,
}

impl File {
    fn read(value: &Value) -> Option<Self> {
        Some(Self {
            name: filled(&value["name"])?,
            file_type: FileType::of(value["type"].as_str().unwrap_or_default()),
            size: value["sizeBytes"].as_u64().unwrap_or_default(),
            at: value["at"].as_str().and_then(parse_time),
            forms: forms(&value["exports"]),
            drawn_by: filled(&value["drawnBy"]).map(|text| one_line(&text)),
            check: Check::read(&value["check"]),
        })
    }

    /// Its name on one line.
    pub fn title(&self) -> String {
        one_line(&self.name)
    }

    /// What is said under it, a line each: what its check found, then who drew it. A check is of the
    /// file as it is now: beside a version (`is_now` false), it would be of another file.
    pub fn about(&self, is_now: bool) -> Vec<String> {
        let check = self.check.iter().filter(|_| is_now);
        let found = check.flat_map(|check| {
            std::iter::once(check.title().to_owned()).chain(check.notes.iter().cloned())
        });
        found.chain(self.drawn_by.clone()).collect()
    }
}

impl Check {
    fn read(value: &Value) -> Option<Self> {
        let notes = value["notes"].as_array().into_iter().flatten();
        Some(Self {
            ok: value["ok"].as_bool()?,
            notes: notes.filter_map(Value::as_str).map(one_line).collect(),
        })
    }

    pub fn title(&self) -> &'static str {
        match self.ok {
            true => "Checked: nothing wrong was found.",
            false => "Checked: something is wrong.",
        }
    }
}

fn forms(list: &Value) -> Vec<Form> {
    let words = list.as_array().into_iter().flatten();
    words.filter_map(Value::as_str).map(Form::of).collect()
}

/// One thing made with all its files.
#[derive(Clone, Debug, PartialEq)]
pub struct Whole {
    pub made: Made,
    /// The one to show first, then the others by name.
    pub files: Vec<File>,
    /// What it can be given as, all its files together.
    pub forms: Vec<Form>,
}

impl Whole {
    /// The answer to `Call::Get`; `None` for what is none.
    pub fn read(value: &Value) -> Option<Self> {
        let files = value["files"].as_array()?;
        Some(Self {
            made: Made::read(&value["made"])?,
            files: files.iter().filter_map(File::read).collect(),
            forms: forms(&value["exports"]),
        })
    }

    /// The file of that name, or the first without a name.
    pub fn file(&self, name: Option<&str>) -> Option<&File> {
        match name {
            Some(name) => self.files.iter().find(|file| file.name == name),
            None => self.files.first(),
        }
    }

    /// What it can be saved as while `file` shows: that file in each of its forms, then all of them.
    pub fn saves(&self, file: Option<&str>) -> Vec<Save> {
        let of_file = self.file(file).into_iter().flat_map(|file| {
            file.forms.iter().map(|form| Save {
                file: Some(file.name.clone()),
                form: form.clone(),
                label: match form {
                    Form::File => file.title(),
                    form => form.label().to_owned(),
                },
            })
        });
        let whole = self.forms.iter().map(|form| Save {
            file: None,
            form: form.clone(),
            label: form.label().to_owned(),
        });
        of_file.chain(whole).collect()
    }
}

/// One way to save a thing made.
#[derive(Clone, Debug, PartialEq)]
pub struct Save {
    /// The file it is of; all of them without one.
    pub file: Option<String>,
    pub form: Form,
    pub label: String,
}

/// A file that the server gives at an address of its own, for an hour.
#[derive(Clone, Debug, PartialEq)]
pub struct Given {
    pub url: Url,
    /// Its name, to be shown and to be saved under.
    pub name: String,
    /// What it is, when the server says so: the first file of a version may be of another type.
    pub file_type: Option<FileType>,
    pub size: Option<u64>,
    /// What it does not hold, a line each.
    pub notes: Vec<String>,
}

impl Given {
    /// The answer to `Call::Picture`, `Call::Open` or `Call::Export`, of the server at `server`.
    /// `None` for what is none, an address on another host included.
    pub fn read(value: &Value, server: &Url) -> Option<Self> {
        let url = server.join(value["relativeUrl"].as_str()?).ok()?;
        let name = filled(&value["fileName"]).or_else(|| filled(&value["name"]))?;
        let notes = value["notes"].as_array().into_iter().flatten();
        (url.origin() == server.origin()).then(|| Self {
            url,
            name: file_name(&name),
            file_type: value["type"].as_str().map(FileType::of),
            size: value["sizeBytes"].as_u64(),
            notes: notes.filter_map(Value::as_str).map(one_line).collect(),
        })
    }
}

/// The last part of a name, without what no file system takes: it is a name to save under.
fn file_name(name: &str) -> String {
    let last = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let kept = last.chars().map(|letter| match letter {
        '<' | '>' | ':' | '"' | '|' | '?' | '*' => '-',
        letter if letter.is_control() => '-',
        letter => letter,
    });
    let name: String = kept.collect();
    let name = match name.trim().trim_start_matches('.') {
        "" => return "export".into(),
        name if name.len() <= LONGEST_NAME => return name.to_owned(),
        name => name,
    };
    // Cut before its extension, which says what the file is.
    let cut = name.rfind('.').filter(|at| name.len() - at <= 16);
    let (stem, extension) = name.split_at(cut.unwrap_or(name.len()));
    let end = stem.floor_char_boundary(LONGEST_NAME - extension.len());
    format!("{}{extension}", stem[..end].trim_end())
}

/// In bytes: a disk takes 255, some of them for what tells two files of one name apart.
const LONGEST_NAME: usize = 200;

/// A state that a thing made had: a design after a conversation's turn, or a page as it was
/// published.
#[derive(Clone, Debug, PartialEq)]
pub struct Version {
    pub id: String,
    pub at: Option<DateTime<Utc>>,
    /// Some of the files that differ from the version before, a line each.
    pub changed: Vec<String>,
    /// How many differ.
    pub changed_count: usize,
    /// The conversation whose turn made it.
    pub thread_title: Option<String>,
}

impl Version {
    fn read(value: &Value) -> Option<Self> {
        let changed = value["changed"].as_array().into_iter().flatten();
        let changed: Vec<_> = changed.filter_map(Value::as_str).map(one_line).collect();
        let count = value["changedCount"].as_u64().unwrap_or_default() as usize;
        Some(Self {
            id: filled(&value["id"])?,
            at: value["at"].as_str().and_then(parse_time),
            changed_count: count.max(changed.len()),
            changed,
            thread_title: filled(&value["threadTitle"]).map(|text| one_line(&text)),
        })
    }

    /// "index.html, a.css and 3 more"; `None` for a page, which is one file.
    pub fn changes(&self) -> Option<String> {
        const NAMED: usize = 2;
        let named = &self.changed[..self.changed.len().min(NAMED)];
        let names = named.join(", ");
        match self.changed_count - named.len() {
            _ if named.is_empty() => None,
            0 => Some(names),
            more => Some(format!("{names} and {more} more")),
        }
    }
}

/// The versions of a thing made.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Versions {
    /// The latest first.
    pub listed: Vec<Version>,
    /// How many older ones are not listed.
    pub older: usize,
    /// One can be written back as a new version.
    pub can_restore: bool,
}

impl Versions {
    /// The answer to `Call::Versions` or `Call::Restore`; `None` for what is none.
    pub fn read(value: &Value) -> Option<Self> {
        let listed = value["versions"].as_array()?;
        Some(Self {
            listed: listed.iter().filter_map(Version::read).collect(),
            older: value["older"].as_u64().unwrap_or_default() as usize,
            can_restore: value["canRestore"] == true,
        })
    }

    /// Those to choose from beside what is there now. The last page published is what is there; a
    /// design may have been changed since its last version was kept.
    pub fn earlier(&self, is_design: bool) -> &[Version] {
        self.listed
            .get(usize::from(!is_design)..)
            .unwrap_or_default()
    }

    /// What to say in place of an empty list.
    pub const NONE: &str = "No version is kept yet: one is after each turn that changes its files.";
}

/// What a client asks about what was made. Each is answered once; a refusal is said as the server
/// wrote it.
#[derive(Clone, Debug, PartialEq)]
pub enum Call {
    /// A page of the list (`shelf::Shelf` asks it).
    List(shelf::Ask),
    /// Its files, as a version had them or as they are.
    Get {
        id: String,
        version: Option<String>,
    },
    /// Its picture, which the server draws the first time.
    Picture {
        id: String,
    },
    /// One of its files, to be shown; the first without a name.
    Open {
        id: String,
        version: Option<String>,
        file: Option<String>,
    },
    /// One of its files, or all of them, to be kept.
    Export {
        id: String,
        version: Option<String>,
        file: Option<String>,
        to: Form,
    },
    Versions {
        id: String,
    },
    /// Writes a version back as a new one, and answers with the versions.
    Restore {
        id: String,
        version: String,
    },
    /// The comments on it, whatever the version; the three after it answer with them too.
    Comments {
        id: String,
    },
    AddComment {
        id: String,
        comment: Box<comments::Written>,
    },
    ChangeComment {
        id: String,
        comment: String,
        text: String,
    },
    RemoveComment {
        id: String,
        comment: String,
    },
    /// Those to send, for one message (`comments::Batch`).
    GatherComments {
        id: String,
    },
    /// The message `message` was refused: its comments are to send again.
    ReleaseComments {
        id: String,
        message: String,
    },
}

impl Call {
    pub fn method(&self) -> &'static str {
        match self {
            Self::List(_) => "libraryMade.list",
            Self::Get { .. } => "libraryMade.get",
            Self::Picture { .. } => "libraryMade.picture",
            Self::Open { .. } => "libraryMade.open",
            Self::Export { .. } => "libraryMade.export",
            Self::Versions { .. } => "libraryMade.versions",
            Self::Restore { .. } => "libraryMade.restore",
            Self::Comments { .. } => "libraryMade.comments",
            Self::AddComment { .. } => "libraryMade.addComment",
            Self::ChangeComment { .. } => "libraryMade.changeComment",
            Self::RemoveComment { .. } => "libraryMade.removeComment",
            Self::GatherComments { .. } => "libraryMade.gatherComments",
            Self::ReleaseComments { .. } => "libraryMade.releaseComments",
        }
    }

    pub fn payload(&self) -> Value {
        let of = |id: &str, version: &Option<String>, file: &Option<String>| {
            let mut payload = json!({"id": id});
            for (name, value) in [("version", version), ("file", file)] {
                if let Some(value) = value {
                    payload[name] = json!(value);
                }
            }
            payload
        };
        match self {
            Self::List(ask) => ask.payload(),
            Self::Picture { id }
            | Self::Versions { id }
            | Self::Comments { id }
            | Self::GatherComments { id } => json!({"id": id}),
            Self::AddComment { id, comment } => json!({"id": id, "comment": comment.to_json()}),
            Self::ChangeComment { id, comment, text } => {
                json!({"id": id, "comment": comment, "text": text.trim()})
            }
            Self::RemoveComment { id, comment } => json!({"id": id, "comment": comment}),
            Self::ReleaseComments { id, message } => json!({"id": id, "messageId": message}),
            Self::Get { id, version } => of(id, version, &None),
            Self::Open { id, version, file } => of(id, version, file),
            Self::Export {
                id,
                version,
                file,
                to,
            } => {
                let mut payload = of(id, version, file);
                payload["to"] = json!(to.word());
                payload
            }
            Self::Restore { id, version } => json!({"id": id, "version": version}),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thing_made_is_read_with_what_a_later_server_adds() {
        let told = json!({
            "made": {"id": "design:p1", "source": "design", "title": "Shop\nfront", "kind": "Website",
                "type": "page", "at": "2026-12-28T10:00:00.000Z", "space": "code",
                "projectId": "p1", "projectTitle": "Shop", "threadId": "t1",
                "threadTitle": "First ideas", "picture": "17", "later": true},
            "files": [
                {"name": "index.html", "type": "page", "sizeBytes": 12,
                    "at": "2026-12-28T10:00:00.000Z", "exports": ["html", "pdf", "typst", "docx"]},
                {"name": "score.mid", "type": "music", "sizeBytes": 3, "exports": ["file"]},
                {"type": "page"},
                4,
            ],
            "exports": ["zip"],
        });
        let whole = Whole::read(&told).unwrap();
        assert!(whole.made.is_design);
        assert!(!whole.made.title.contains('\n'));
        assert_eq!(whole.made.label(), "Website");
        assert_eq!(whole.made.place(), Some("First ideas"));
        assert_eq!(whole.files.len(), 2);
        let forms: Vec<_> = whole.files[0].forms.iter().map(Form::label).collect();
        assert_eq!(forms, ["One HTML file", "PDF", "PDF (Typst)", "docx"]);
        assert_eq!(whole.files[1].file_type.label(), "music");
        assert_eq!(whole.forms, [Form::Zip]);
        let saves = |file| -> Vec<_> {
            let saves = whole.saves(file).into_iter();
            saves.map(|save| (save.file, save.label)).collect()
        };
        let html = |label: &str| (Some("index.html".to_owned()), label.to_owned());
        let zip = (None, "All its files (ZIP)".to_owned());
        let first = [
            html("One HTML file"),
            html("PDF"),
            html("PDF (Typst)"),
            html("docx"),
            zip.clone(),
        ];
        assert_eq!(saves(None), first);
        let score = (Some("score.mid".to_owned()), "score.mid".to_owned());
        assert_eq!(saves(Some("score.mid")), [score, zip.clone()]);
        assert_eq!(saves(Some("gone.html")), [zip]);
    }

    #[test]
    fn a_file_says_what_its_check_found_and_who_drew_it() {
        let file = |more: Value| {
            let mut told = json!({"name": "lamp.glb", "type": "object", "sizeBytes": 1});
            let more = more.as_object().unwrap().clone();
            told.as_object_mut().unwrap().extend(more);
            File::read(&told).unwrap()
        };
        let wrong = file(json!({"check": {"ok": false, "notes": ["It is\nopen.", 4, "2 parts."]}}));
        let open = one_line("It is\nopen.");
        let lines = ["Checked: something is wrong.", open.as_str(), "2 parts."];
        assert_eq!(wrong.about(true), lines);
        // A version is another file than the one that was checked.
        assert_eq!(wrong.about(false), [""; 0]);
        let drawn = file(json!({"drawnBy": "Drawn by a model"}));
        assert_eq!(drawn.about(false), ["Drawn by a model"]);
        for bad in [
            json!({}),
            json!({"check": {"notes": ["a"]}}),
            json!({"check": 3}),
        ] {
            assert_eq!(file(bad).check, None);
        }
    }

    #[test]
    fn what_is_no_thing_made_is_none() {
        for told in [
            json!(null),
            json!([]),
            json!({"files": []}),
            json!({"made": {"title": "Without an id"}, "files": []}),
            json!({"made": {"id": "x"}}),
        ] {
            assert_eq!(Whole::read(&told), None, "{told}");
        }
        let bare = Made::read(&json!({"id": "x"})).unwrap();
        assert_eq!((bare.title.as_str(), bare.label()), ("Untitled", "File"));
        assert_eq!((bare.at, bare.place()), (None, None));
    }

    #[test]
    fn a_file_is_given_at_an_address_of_the_server_alone() {
        let server = Url::parse("https://pluto.example:3773/").unwrap();
        let given = |value: Value| Given::read(&value, &server);
        let export = given(json!({"relativeUrl": "/api/library/a.b/Shop%20front.pdf",
            "fileName": "Shop front.pdf", "sizeBytes": 9, "notes": ["Not in the file: a.png."]}))
        .unwrap();
        assert_eq!(
            export.url.as_str(),
            "https://pluto.example:3773/api/library/a.b/Shop%20front.pdf"
        );
        assert_eq!(
            (export.name.as_str(), export.size),
            ("Shop front.pdf", Some(9))
        );
        assert_eq!(export.notes, ["Not in the file: a.png."]);
        assert_eq!(export.file_type, None);
        let page = given(json!({"relativeUrl": "/x", "name": "a.html", "type": "page"}));
        assert_eq!(page.unwrap().file_type, Some(FileType::Page));
        for relative in [
            "//elsewhere.example/x",
            "https://elsewhere.example/x",
            "file:///etc/x",
        ] {
            assert_eq!(given(json!({"relativeUrl": relative, "name": "x"})), None);
        }
        assert_eq!(given(json!({"name": "x"})), None);
    }

    #[test]
    fn a_name_to_save_under_leaves_its_folder_and_nothing_a_disk_refuses() {
        for (name, kept) in [
            ("../../.bashrc", "bashrc"),
            ("a\\b.html", "b.html"),
            ("What? \"Now\".pdf", "What- -Now-.pdf"),
            ("..", "export"),
            ("pages/", "export"),
            ("\u{e9}t\u{e9}.png", "\u{e9}t\u{e9}.png"),
        ] {
            assert_eq!(file_name(name), kept, "{name}");
        }
        // Three bytes each, where a disk takes 255 in all.
        let long = file_name(&format!("{}.html", "\u{8868}".repeat(120)));
        assert!(
            long.len() <= 200 && long.ends_with("\u{8868}.html"),
            "{long}"
        );
        assert!(file_name(&"a.b".repeat(120)).len() <= 200);
    }

    #[test]
    fn versions_are_read_with_what_each_changed() {
        let told = json!({
            "versions": [
                {"id": "c", "at": "2026-12-28T10:00:00.000Z", "threadTitle": "First\nideas",
                    "changed": ["index.html", "a\nb.css", "c.css"], "changedCount": 25},
                {"id": "b", "changed": ["index.html"], "changedCount": 1},
                {"id": "a", "changed": [], "changedCount": 0},
                {"changed": []},
            ],
            "older": 4, "canRestore": true,
        });
        let versions = Versions::read(&told).unwrap();
        assert_eq!((versions.older, versions.can_restore), (4, true));
        let changes: Vec<_> = versions.listed.iter().map(Version::changes).collect();
        let changes: Vec<_> = changes.iter().map(Option::as_deref).collect();
        let first = format!("index.html, {} and 23 more", one_line("a\nb.css"));
        assert_eq!(changes, [Some(first.as_str()), Some("index.html"), None]);
        // The last page published is what is there now.
        assert_eq!(versions.earlier(true).len(), 3);
        assert_eq!(versions.earlier(false).len(), 2);
        assert_eq!(Versions::default().earlier(false), []);
        assert_eq!(Versions::read(&json!({"older": 1})), None);
    }

    #[test]
    fn each_call_is_as_the_contract_writes_it() {
        let id = || "design:p1".to_owned();
        let file = Some("a b.html".to_owned());
        for (call, method, payload) in [
            (
                Call::Get {
                    id: id(),
                    version: Some("abc".into()),
                },
                "libraryMade.get",
                json!({"id": "design:p1", "version": "abc"}),
            ),
            (
                Call::Restore {
                    id: id(),
                    version: "abc".into(),
                },
                "libraryMade.restore",
                json!({"id": "design:p1", "version": "abc"}),
            ),
            (
                Call::Picture { id: id() },
                "libraryMade.picture",
                json!({"id": "design:p1"}),
            ),
            (
                Call::Open {
                    id: id(),
                    version: None,
                    file: None,
                },
                "libraryMade.open",
                json!({"id": "design:p1"}),
            ),
            (
                Call::Export {
                    id: id(),
                    version: None,
                    file,
                    to: Form::Pdf,
                },
                "libraryMade.export",
                json!({"id": "design:p1", "file": "a b.html", "to": "pdf"}),
            ),
            (
                Call::ChangeComment {
                    id: id(),
                    comment: "c1".into(),
                    text: " Bigger\n".into(),
                },
                "libraryMade.changeComment",
                json!({"id": "design:p1", "comment": "c1", "text": "Bigger"}),
            ),
            (
                Call::ReleaseComments {
                    id: id(),
                    message: "m1".into(),
                },
                "libraryMade.releaseComments",
                json!({"id": "design:p1", "messageId": "m1"}),
            ),
        ] {
            assert_eq!((call.method(), call.payload()), (method, payload));
        }
    }
}
