//! What the Library does of a design beside showing it (docs/library.md): the look that a project of
//! code has or could be given, the directions drawn for one request, and the design handed to a
//! project, then compared with what was built.
//!
//! All of it is the server's. What an agent wrote is a stranger's: a name is drawn on one line, and a
//! character that would not show is named.

use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use url::Url;

use crate::forge::{every_line, filled, one_line};
use crate::library_kinds::sheet::Prepared;
use crate::library_made::{FileType, Given};
use crate::timeline::parse_time;

/// The capability of a server that does all of this.
pub const CAPABILITY: &str = "libraryDesign";
/// The file of a project that tells its look.
pub const LOOK_FILE: &str = "DESIGN.md";

fn line(value: &Value) -> Option<String> {
    filled(value).map(|text| one_line(&text))
}

/// A project's `DESIGN.md`, or what would be written there.
#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    /// To be shown, and never sent back.
    pub text: String,
    /// Its start alone.
    pub is_cut: bool,
    /// Names what the server read, whole.
    revision: String,
}

impl Text {
    fn read(value: &Value) -> Option<Self> {
        Some(Self {
            text: every_line(value["text"].as_str()?),
            is_cut: value["isCut"] == true,
            revision: filled(&value["revision"])?,
        })
    }
}

/// What a project says of its look.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub project: String,
    pub name: String,
    /// Its `DESIGN.md`, when it has one.
    pub now: Option<Text>,
    /// Why that file cannot be written.
    pub problem: Option<String>,
}

impl Look {
    /// The answer to `Call::Look`; `None` for what is none.
    pub fn read(value: &Value) -> Option<Self> {
        Some(Self {
            project: filled(&value["projectId"])?,
            name: line(&value["projectName"]).unwrap_or_else(|| "The project".into()),
            now: Text::read(&value["now"]),
            problem: line(&value["problem"]),
        })
    }

    /// Where a design that takes this look finds it.
    pub fn about(&self) -> String {
        let name = &self.name;
        match self.now {
            Some(_) => format!("The agent follows {LOOK_FILE}, where {name} tells its look."),
            None => format!(
                "{name} has no {LOOK_FILE}: the agent looks for its look in its code, each time."
            ),
        }
    }
}

/// The look that a design would give its project, beside what is there now.
#[derive(Clone, Debug, PartialEq)]
pub struct Proposed {
    pub of: Look,
    pub text: Text,
}

impl Proposed {
    /// The answer to `Call::ProposedLook`; `None` for what is none.
    pub fn read(value: &Value) -> Option<Self> {
        Some(Self {
            of: Look::read(value)?,
            text: Text::read(&value["proposed"])?,
        })
    }

    /// The project says it already.
    pub fn is_kept(&self) -> bool {
        let now = self.of.now.as_ref();
        now.is_some_and(|now| now.revision == self.text.revision)
    }

    /// What keeping it does, said before it is asked.
    pub fn about(&self) -> String {
        let name = &self.of.name;
        match self.of.now {
            _ if self.is_kept() => format!("{LOOK_FILE} of {name} says it already."),
            Some(_) => format!(
                "It takes the place of what {LOOK_FILE} says in {name}. The server puts that aside \
                 first."
            ),
            None => format!("It is written in {LOOK_FILE}, at the root of {name}."),
        }
    }

    /// What the button that keeps it says.
    pub fn verb(&self) -> &'static str {
        match self.of.now {
            Some(_) => "Replace DESIGN.md",
            None => "Write DESIGN.md",
        }
    }

    /// Why it cannot be written.
    pub fn problem(&self) -> Option<String> {
        let now = self.of.now.as_ref();
        if self.of.problem.is_some() || self.is_kept() {
            self.of.problem.clone()
        } else if self.text.is_cut {
            Some("It is too long to be shown whole, and so to be kept.".into())
        } else if now.is_some_and(|now| now.is_cut) {
            Some(format!(
                "What {LOOK_FILE} says now is too long to be shown whole, and so to be replaced. \
                 Change it by hand."
            ))
        } else {
            None
        }
    }

    /// Writes it, unless it cannot be or is there already. The server refuses when either text is no
    /// longer the one that was shown.
    pub fn keep(&self, id: &str) -> Option<Call> {
        let can = self.problem().is_none() && !self.is_kept();
        can.then(|| Call::KeepLook {
            id: id.to_owned(),
            revision: self.text.revision.clone(),
            over: self.of.now.as_ref().map(|now| now.revision.clone()),
        })
    }
}

/// What the answer to `Call::KeepLook` says was done.
pub fn kept_look(value: &Value) -> Option<String> {
    let look = Look::read(value)?;
    let name = look.name;
    Some(match line(&value["setAside"]) {
        Some(place) => format!("What {LOOK_FILE} said in {name} before is in {place}."),
        None => format!("Designs that take the look of {name} follow {LOOK_FILE} from now on."),
    })
}

/// A design in which an agent reads the look of a project: where to start its thread, and what to
/// ask there.
#[derive(Clone, Debug, PartialEq)]
pub struct LookAsked {
    pub place: Prepared,
    pub title: String,
    pub brief: String,
}

impl LookAsked {
    /// The answer to `Call::ReadLook`; `None` for what is none.
    pub fn read(value: &Value) -> Option<Self> {
        Some(Self {
            place: Prepared::read(value)?,
            title: line(&value["title"])?,
            brief: filled(&value["brief"])?,
        })
    }
}

/// One of the answers drawn for one request.
#[derive(Clone, Debug, PartialEq)]
pub struct Direction {
    pub name: String,
    pub about: Option<String>,
    /// The file that it starts with, as the server names it.
    pub file: String,
    pub file_type: FileType,
    /// Names its picture as it is now.
    pub picture: Option<String>,
}

impl Direction {
    fn read(value: &Value) -> Option<Self> {
        let file = filled(&value["file"])?;
        Some(Self {
            name: line(&value["name"]).unwrap_or_else(|| one_line(&file)),
            about: line(&value["about"]),
            file_type: FileType::of(value["type"].as_str().unwrap_or_default()),
            picture: filled(&value["picture"]),
            file,
        })
    }
}

/// The project that a design can give its look to.
#[derive(Clone, Debug, PartialEq)]
pub struct GivenLook {
    pub name: String,
    /// The project says it already.
    pub is_kept: bool,
}

impl GivenLook {
    pub fn about(&self) -> String {
        let name = &self.name;
        match self.is_kept {
            true => format!("{LOOK_FILE} of {name} tells this look."),
            false => format!("This look was read from {name}, which does not have it written yet."),
        }
    }
}

/// The design beside what was built from it, at one moment.
#[derive(Clone, Debug, PartialEq)]
pub struct Compared {
    pub id: String,
    pub at: Option<DateTime<Utc>>,
    pub name: String,
    /// What still differs, as the agent that built it says.
    pub note: Option<String>,
}

impl Compared {
    fn read(value: &Value) -> Option<Self> {
        Some(Self {
            id: filled(&value["id"])?,
            at: value["at"].as_str().and_then(parse_time),
            name: line(&value["name"]).unwrap_or_else(|| "Comparison".into()),
            note: line(&value["note"]),
        })
    }
}

/// A design handed to a project of code.
#[derive(Clone, Debug, PartialEq)]
pub struct Build {
    pub id: String,
    pub at: Option<DateTime<Utc>>,
    pub project_name: String,
    /// The conversation that builds it, once there is one.
    pub thread: Option<String>,
    pub thread_title: Option<String>,
    /// The latest first.
    pub comparisons: Vec<Compared>,
}

impl Build {
    fn read(value: &Value) -> Option<Self> {
        let comparisons = value["comparisons"].as_array().into_iter().flatten();
        Some(Self {
            id: filled(&value["id"])?,
            at: value["at"].as_str().and_then(parse_time),
            project_name: line(&value["projectName"]).unwrap_or_else(|| "A project".into()),
            thread: filled(&value["threadId"]),
            thread_title: line(&value["threadTitle"]),
            comparisons: comparisons.filter_map(Compared::read).collect(),
        })
    }

    /// What is said in place of its comparisons while it has none.
    pub fn nothing(&self) -> &'static str {
        match self.thread {
            Some(_) => "Its agent has not compared what it built with the design yet.",
            None => "Its conversation has not started yet.",
        }
    }
}

/// What there is of all this for one thing made.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Parts {
    /// Empty for a design that is one answer.
    pub directions: Vec<Direction>,
    /// The file of the one that the owner kept.
    kept: Option<String>,
    pub look: Option<GivenLook>,
    /// The latest first.
    pub builds: Vec<Build>,
}

impl Parts {
    /// The answer to `Call::Parts` or `Call::KeepDirection`; `None` for what is none.
    pub fn read(value: &Value) -> Option<Self> {
        let builds = value["builds"].as_array()?;
        let told = &value["directions"];
        let all = told["all"].as_array().into_iter().flatten();
        let look = &value["look"];
        Some(Self {
            directions: all.filter_map(Direction::read).collect(),
            kept: filled(&told["kept"]),
            look: filled(&look["projectId"]).map(|_| GivenLook {
                name: line(&look["projectName"]).unwrap_or_else(|| "its project".into()),
                is_kept: look["isKept"] == true,
            }),
            builds: builds.iter().filter_map(Build::read).collect(),
        })
    }

    pub fn is_kept(&self, direction: &Direction) -> bool {
        self.kept.as_ref() == Some(&direction.file)
    }

    pub fn has_kept(&self) -> bool {
        self.directions.iter().any(|one| self.is_kept(one))
    }

    /// Several directions, of which none is kept yet: nobody knows which one is meant.
    pub fn awaits_choice(&self) -> bool {
        !self.directions.is_empty() && !self.has_kept()
    }

    /// The direction that starts with that file.
    pub fn direction(&self, file: &str) -> Option<&Direction> {
        self.directions.iter().find(|one| one.file == file)
    }

    /// The file to build when `chosen` was opened last, or none for the first, which is the kept
    /// direction: another that was only looked at is not built in its place.
    pub fn to_build(&self, chosen: Option<String>) -> Option<String> {
        chosen.filter(|file| {
            let direction = self.direction(file);
            !self.has_kept() || direction.is_none_or(|one| self.is_kept(one))
        })
    }

    /// "Quiet is kept. The others stay here."; or what there is to do.
    pub fn about_directions(&self) -> String {
        let kept = self.directions.iter().find(|one| self.is_kept(one));
        kept.map_or_else(
            || "Keep the one to go on with. The others stay here.".into(),
            |kept| format!("{} is kept. The others stay here.", kept.name),
        )
    }

    /// The comparison `id`, with its build.
    pub fn compared(&self, id: &str) -> Option<(&Build, &Compared)> {
        self.builds.iter().find_map(|build| {
            let mut comparisons = build.comparisons.iter();
            let one = comparisons.find(|one| one.id == id)?;
            Some((build, one))
        })
    }
}

/// What to ask in a new conversation of a project, for it to build a design.
#[derive(Clone, Debug, PartialEq)]
pub struct BuildAsked {
    pub project: String,
    pub brief: String,
}

impl BuildAsked {
    /// The answer to `Call::Build`; `None` for what is none.
    pub fn read(value: &Value) -> Option<Self> {
        Some(Self {
            project: filled(&value["projectId"])?,
            brief: filled(&value["brief"])?,
        })
    }
}

/// The pictures of the answer to `Call::Comparison`, of the server at `server`: side by side at one
/// width, in this order, each with what it is of.
pub fn pictures(value: &Value, server: &Url) -> Option<Vec<(String, Given)>> {
    let pictures = value["pictures"].as_array()?.iter();
    let pictures = pictures.filter_map(|told| {
        let name = line(&told["name"])?;
        Some((name, Given::read(told, server)?))
    });
    Some(pictures.collect())
}

/// What a client asks. Each is answered once; a refusal is said as the server wrote it.
#[derive(Clone, Debug, PartialEq)]
pub enum Call {
    /// What a project says of its look.
    Look {
        project: String,
    },
    /// Has an agent read it in its code. The same `request` answers the same design.
    ReadLook {
        request: String,
        project: String,
    },
    /// What the design `id` would write.
    ProposedLook {
        id: String,
    },
    KeepLook {
        id: String,
        revision: String,
        over: Option<String>,
    },
    /// Of one thing made; asked again when the list of the Library may have changed.
    Parts {
        id: String,
    },
    /// The picture of one file.
    Still {
        id: String,
        file: String,
    },
    /// Keeps the direction of that file, or none.
    KeepDirection {
        id: String,
        file: Option<String>,
    },
    /// Hands a thing made to a project of code.
    Build {
        id: String,
        version: Option<String>,
        file: Option<String>,
        project: String,
    },
    Comparison {
        build: String,
        comparison: String,
    },
}

impl Call {
    pub fn method(&self) -> &'static str {
        match self {
            Self::Look { .. } => "libraryDesign.look",
            Self::ReadLook { .. } => "libraryDesign.readLook",
            Self::ProposedLook { .. } => "libraryDesign.proposedLook",
            Self::KeepLook { .. } => "libraryDesign.keepLook",
            Self::Parts { .. } => "libraryDesign.partsOf",
            Self::Still { .. } => "libraryDesign.still",
            Self::KeepDirection { .. } => "libraryDesign.keepDirection",
            Self::Build { .. } => "libraryDesign.build",
            Self::Comparison { .. } => "libraryDesign.comparison",
        }
    }

    pub fn payload(&self) -> Value {
        match self {
            Self::Look { project } => json!({"projectId": project}),
            Self::ReadLook { request, project } => {
                json!({"requestId": request, "projectId": project})
            }
            Self::ProposedLook { id } | Self::Parts { id } => json!({"id": id}),
            Self::KeepLook { id, revision, over } => {
                json!({"id": id, "revision": revision, "over": over})
            }
            Self::Still { id, file } => json!({"id": id, "file": file}),
            Self::KeepDirection { id, file } => json!({"id": id, "file": file}),
            Self::Build {
                id,
                version,
                file,
                project,
            } => {
                let mut payload = json!({"id": id, "projectId": project});
                for (name, value) in [("version", version), ("file", file)] {
                    if let Some(value) = value {
                        payload[name] = json!(value);
                    }
                }
                payload
            }
            Self::Comparison { build, comparison } => {
                json!({"build": build, "comparison": comparison})
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(text: &str, revision: &str) -> Value {
        json!({"text": text, "revision": revision})
    }

    #[test]
    fn a_look_is_read_with_the_characters_that_would_not_show() {
        let bare = Look::read(&json!({"projectId": "p", "projectName": "Shop\nfront"})).unwrap();
        assert_eq!((bare.name.as_str(), &bare.now), ("Shop front", &None));
        assert!(bare.about().starts_with("Shop front has no DESIGN.md"));
        let told = json!({"projectId": "p", "projectName": "Shop",
            "now": text("# Look\n\n  - red\u{202e}der\n", "1")});
        let look = Look::read(&told).unwrap();
        let shown = look.now.as_ref().unwrap();
        assert!(shown.text.starts_with("# Look\n\n  - red"));
        assert!(!shown.text.contains('\u{202e}'), "{}", shown.text);
        assert!(look.about().starts_with("The agent follows DESIGN.md"));
        for told in [json!(null), json!({"projectName": "Shop"})] {
            assert_eq!(Look::read(&told), None);
        }
    }

    #[test]
    fn a_look_is_written_over_what_was_shown_alone() {
        let proposed = |now: Value, problem: Value| {
            Proposed::read(&json!({"projectId": "p", "projectName": "Shop", "now": now,
                "problem": problem, "proposed": text("new", "2")}))
            .unwrap()
        };
        let over = |call: Option<Call>| call.map(|call| call.payload());
        let first = proposed(json!(null), json!(null));
        assert_eq!(first.verb(), "Write DESIGN.md");
        let asked = json!({"id": "design:l", "revision": "2", "over": null});
        assert_eq!(over(first.keep("design:l")), Some(asked));
        let again = proposed(text("old", "1"), json!(null));
        assert_eq!(again.verb(), "Replace DESIGN.md");
        let asked = json!({"id": "design:l", "revision": "2", "over": "1"});
        assert_eq!(over(again.keep("design:l")), Some(asked));
        let same = proposed(text("new", "2"), json!(null));
        assert!(same.is_kept());
        assert_eq!(same.keep("design:l"), None);
        let link = proposed(text("old", "1"), json!("It is a link."));
        assert_eq!(link.keep("design:l"), None);
        assert_eq!(link.problem().as_deref(), Some("It is a link."));
        let mut long = proposed(json!(null), json!(null));
        long.text.is_cut = true;
        assert_eq!(long.keep("design:l"), None);
        assert!(long.problem().unwrap().starts_with("It is too long"));
        // What stands there was not seen whole either.
        let mut over_long = proposed(text("old", "1"), json!(null));
        over_long.of.now.as_mut().unwrap().is_cut = true;
        assert_eq!(over_long.keep("design:l"), None);
        assert!(over_long.problem().unwrap().contains("by hand"));
    }

    #[test]
    fn what_was_there_before_is_said_to_be_put_aside() {
        let mut told = json!({"projectId": "p", "projectName": "Shop", "now": text("new", "2")});
        assert!(kept_look(&told).unwrap().contains("from now on"));
        told["setAside"] = json!("looks/shop.md");
        assert!(kept_look(&told).unwrap().ends_with("is in looks/shop.md."));
        assert_eq!(kept_look(&json!({})), None);
    }

    #[test]
    fn the_kept_direction_is_built_whichever_was_opened() {
        let told = |kept: Value| {
            let one = |file: &str| json!({"name": file, "file": file, "type": "page"});
            let all = [one("quiet.html"), one("loud.html")];
            Parts::read(&json!({"directions": {"all": all, "kept": kept}, "builds": []})).unwrap()
        };
        let built = |parts: &Parts, file: &str| parts.to_build(Some(file.into()));
        let kept = told(json!("loud.html"));
        assert_eq!(built(&kept, "quiet.html"), None);
        assert_eq!(built(&kept, "loud.html").as_deref(), Some("loud.html"));
        assert_eq!(built(&kept, "help.html").as_deref(), Some("help.html"));
        assert_eq!(kept.to_build(None), None);
        let open = told(json!(null));
        assert_eq!(built(&open, "quiet.html").as_deref(), Some("quiet.html"));
    }

    fn parts() -> Parts {
        Parts::read(&json!({
            "directions": {"all": [
                {"name": "Quiet", "about": "Much air", "file": "quiet.html", "type": "page",
                    "picture": "1"},
                {"name": "Loud", "file": "loud.html", "type": "hologram"},
                {"name": "Without a file"},
            ], "kept": "quiet.html"},
            "look": {"projectId": "p", "projectName": "Shop", "isKept": false},
            "builds": [
                {"id": "b", "at": "2026-12-28T10:00:00.000Z", "projectId": "p",
                    "projectName": "Shop", "threadId": "t", "threadTitle": "Build\nit",
                    "comparisons": [{"id": "c", "name": "Home", "note": "The font."}, 4]},
                {"id": "a", "projectId": "p", "projectName": "Shop"},
                {"projectId": "p"},
            ],
        }))
        .unwrap()
    }

    #[test]
    fn the_parts_are_read_with_what_a_later_server_adds() {
        let parts = parts();
        let names: Vec<_> = parts.directions.iter().map(|one| &one.name).collect();
        assert_eq!(names, ["Quiet", "Loud"]);
        assert_eq!(parts.directions[1].file_type.label(), "hologram");
        assert!(parts.has_kept() && parts.is_kept(&parts.directions[0]));
        assert!(!parts.awaits_choice() && !Parts::default().awaits_choice());
        assert_eq!(
            parts.about_directions(),
            "Quiet is kept. The others stay here."
        );
        assert_eq!(parts.builds.len(), 2);
        assert_eq!(parts.builds[0].thread_title.as_deref(), Some("Build it"));
        assert!(parts.builds[1].nothing().contains("not started"));
        let (build, one) = parts.compared("c").unwrap();
        assert_eq!((build.id.as_str(), one.name.as_str()), ("b", "Home"));
        assert_eq!(parts.compared("d"), None);
        // One that was kept, then deleted, is kept no more.
        let gone = json!({"directions": {"all": [{"name": "Loud", "file": "loud.html"}],
            "kept": "quiet.html"}, "builds": []});
        assert!(!Parts::read(&gone).unwrap().has_kept());
        assert_eq!(Parts::read(&json!({"builds": []})), Some(Parts::default()));
        assert_eq!(Parts::read(&json!({"directions": {}})), None);
    }

    #[test]
    fn the_pictures_of_a_comparison_are_at_the_server_alone() {
        let server = Url::parse("https://pluto.example/").unwrap();
        let told = json!({"pictures": [
            {"name": "The design", "relativeUrl": "/a/design.png", "type": "image"},
            {"name": "What was built", "relativeUrl": "/a/built.png", "type": "image"},
            {"name": "Elsewhere", "relativeUrl": "//other.example/x", "type": "image"},
        ]});
        let pictures = pictures(&told, &server).unwrap();
        let names: Vec<_> = pictures.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["The design", "What was built"]);
        assert_eq!(super::pictures(&json!({}), &server), None);
    }

    #[test]
    fn each_call_is_as_the_contract_writes_it() {
        let id = || "design:p1".to_owned();
        let calls = [
            (
                Call::ReadLook {
                    request: "r".into(),
                    project: "p".into(),
                },
                "libraryDesign.readLook",
                json!({"requestId": "r", "projectId": "p"}),
            ),
            (
                Call::KeepDirection {
                    id: id(),
                    file: None,
                },
                "libraryDesign.keepDirection",
                json!({"id": "design:p1", "file": null}),
            ),
            (
                Call::Build {
                    id: id(),
                    version: None,
                    file: Some("quiet.html".into()),
                    project: "p".into(),
                },
                "libraryDesign.build",
                json!({"id": "design:p1", "file": "quiet.html", "projectId": "p"}),
            ),
            (
                Call::Comparison {
                    build: "b".into(),
                    comparison: "c".into(),
                },
                "libraryDesign.comparison",
                json!({"build": "b", "comparison": "c"}),
            ),
        ];
        for (call, method, payload) in calls {
            assert_eq!((call.method(), call.payload()), (method, payload));
        }
    }
}
