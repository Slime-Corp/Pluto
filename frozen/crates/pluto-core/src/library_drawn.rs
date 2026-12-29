//! An image that an agent drew for the Library, as the server tells it on the call that drew it
//! (`LibraryDrawn`): the file that it kept and who drew it, or why there is none and who else can be
//! asked.

use chrono::{DateTime, Utc};
use serde_json::Value;

use crate::forge::{filled, one_line};
use crate::model::TurnItem;
use crate::timeline::parse_time;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawn {
    pub file: Option<File>,
    /// "Codex, GPT-6.3 Astra, with GPT Image".
    pub by: Option<String>,
    pub problem: Option<Problem>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct File {
    /// In the design's folder.
    pub name: String,
    /// On the server's machine.
    pub path: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    pub text: String,
    /// When what is missing comes back, if that is known.
    pub resets_at: Option<DateTime<Utc>>,
    /// "Antigravity, with Nano Banana".
    pub others: Vec<String>,
}

/// What `item` drew; `None` for any other call, and for one that says nothing to show.
pub fn from_tool_item(item: &TurnItem) -> Option<Drawn> {
    read(item.get("drawn"))
}

fn read(value: &Value) -> Option<Drawn> {
    let file = &value["file"];
    let file = filled(&file["path"]).map(|path| File {
        name: filled(&file["name"]).unwrap_or_else(|| last_part(&path).to_owned()),
        path,
    });
    let problem = &value["problem"];
    let problem = filled(&problem["text"]).map(|text| Problem {
        text: one_line(&text),
        resets_at: problem["resetsAt"].as_str().and_then(parse_time),
        others: {
            let others = problem["others"].as_array().into_iter().flatten();
            others
                .filter_map(filled)
                .map(|other| one_line(&other))
                .collect()
        },
    });
    let by = filled(&value["drawnBy"]).map(|by| one_line(&by));
    (file.is_some() || problem.is_some()).then_some(Drawn { file, by, problem })
}

fn last_part(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// "It comes back tomorrow at 9:10 AM.", for the client that writes `when` in its own way.
pub fn comes_back(when: &str) -> String {
    format!("It comes back {when}.")
}

impl Problem {
    /// Who can still be asked, when somebody can.
    pub fn ways_left(&self) -> Option<String> {
        let (last, others) = self.others.split_last()?;
        let others = match others.is_empty() {
            true => last.clone(),
            false => format!("{}, or of {last}", others.join(", of ")),
        };
        Some(format!("This image can still be asked of {others}."))
    }
}

/// What is made in a folder, by its profile (`.pluto/design.json`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Made {
    /// Pages, which show beside the thread.
    Pages,
    /// Images that an agent draws, which show in the thread. Who draws them is chosen for them alone.
    Images,
}

/// What `profile` says is made; nothing when it is no design's.
pub fn made(profile: &str) -> Option<Made> {
    let profile: Value = serde_json::from_str(profile).ok()?;
    let version = &profile["version"];
    (!version.is_null()).then(|| match profile["isDrawn"] == true {
        true => Made::Images,
        false => Made::Pages,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn an_image_says_where_it_is_and_who_drew_it() {
        let told = json!({"file": {"name": "image-1.png", "path": "/d/cover/image-1.png"},
            "drawnBy": "Codex, GPT-6.3 Astra, with GPT Image", "later": 1});
        let drawn = read(&told).expect("an image");
        let file = drawn.file.expect("a file");
        assert_eq!(
            (&*file.name, &*file.path),
            ("image-1.png", "/d/cover/image-1.png")
        );
        assert_eq!(
            drawn.by.as_deref(),
            Some("Codex, GPT-6.3 Astra, with GPT Image")
        );
        assert_eq!(drawn.problem, None);
        let bare = read(&json!({"file": {"path": "/d/cover/a.webp"}})).expect("an image");
        assert_eq!(bare.file.map(|file| file.name), Some("a.webp".into()));
        for nothing in [
            json!(null),
            json!({}),
            json!("x"),
            json!({"file": {}, "drawnBy": "Codex"}),
        ] {
            assert_eq!(read(&nothing), None, "{nothing}");
        }
    }

    #[test]
    fn a_limit_says_who_can_still_be_asked() {
        let problem = |others: Value| {
            let told = json!({"problem": {"text": "The plan has\nno image left.",
                "resetsAt": "2026-12-29T13:00:00.000Z", "others": others}});
            let drawn = read(&told).expect("a problem");
            drawn.problem.expect("a problem")
        };
        let alone = problem(json!([]));
        assert_eq!(alone.text, "The plan has no image left.");
        assert_eq!(alone.resets_at, parse_time("2026-12-29T13:00:00Z"));
        assert_eq!(alone.ways_left(), None);
        assert_eq!(
            problem(json!(["Antigravity, with Nano Banana", 3])).ways_left(),
            Some("This image can still be asked of Antigravity, with Nano Banana.".into())
        );
        assert_eq!(
            problem(json!(["A", "B", "C"])).ways_left(),
            Some("This image can still be asked of A, of B, or of C.".into())
        );
        assert_eq!(problem(json!("none")).ways_left(), None);
    }

    #[test]
    fn an_image_has_no_page_to_show() {
        let page = r#"{"version": 1, "kind": "website"}"#;
        assert_eq!(made(page), Some(Made::Pages));
        let image = r#"{"version": 1, "kind": "image", "isDrawn": true}"#;
        assert_eq!(made(image), Some(Made::Images));
        assert_eq!((made("{}"), made("not a profile")), (None, None));
    }
}
