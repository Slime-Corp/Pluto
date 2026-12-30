//! The researches of a chat (docs/rules/research.md): the plan that the owner corrects before it
//! starts, how far it is, and the report whose quotes the server looks for on their pages.
//!
//! The server tells all those of a chat again at each change, and is the only one to write them: a
//! client that was closed finds them as they are now. What is said of a quote is about its words and
//! its page, never about what the report claims.

use serde_json::{Value, json};

use crate::forge::{filled, one_line, words};

/// The capability of a server that keeps the researches. On another one, a research is a message
/// like any other.
pub const CAPABILITY: &str = "research";
/// The stream of a chat's researches.
pub const SUBSCRIBE: &str = "research.subscribe";
/// What asks a research that stopped to go on.
pub const GO_ON: &str = "Go on with the research.";
/// The most steps, and characters of a step and of the title, that the server takes.
const MOST_STEPS: usize = 12;
const LONGEST_STEP: usize = 300;
const LONGEST_TITLE: usize = 120;

/// Above the field that corrects a plan.
pub const PLAN_TITLE: &str = "The plan of the research";
pub const PLAN_HINT: &str = "The title, then a step on each line";
pub const PLAN_SAVE: &str = "Start";
/// Above the addresses that wait.
pub const PAGES_TITLE: &str = "Pages to open";
pub const PAGES_HINT: &str = "An address on each line";
pub const PAGES_SAVE: &str = "Open them";
/// Why the owner is asked, and what they can do.
pub const PAGES_ABOUT: &str = "The agent quotes these pages, and Pluto saw no search give their addresses. An address can carry away what a chat knows: take out those that you would not open.";

words! {
    /// What was found of a quote. `Cut`: its words are there, and it says itself that it leaves some
    /// out. `Unreadable`: its page could not be read. `Waits`: no source gave the address, which the
    /// server opens once the owner agrees.
    Found {
        Checking = "checking",
        Whole = "found",
        Cut = "cut",
        Missing = "missing",
        Unreadable = "unreadable",
        Waits = "waits",
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quote {
    pub url: String,
    pub found: Found,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// Some of its quotes are being looked for.
    pub checking: bool,
    pub quotes: Vec<Quote>,
    /// Its page in the Library, once the first check is over.
    pub made: Option<String>,
    /// Its page could not be written: what `made` opens is the one before it.
    pub unwritten: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Research {
    pub id: String,
    /// The chat that it is of: a fork also shows those of the chat that it comes from.
    pub thread: String,
    revision: Value,
    pub title: String,
    pub steps: Vec<String>,
    /// The owner started it.
    pub started: bool,
    /// Which of its steps it is at, from 1.
    pub step: Option<usize>,
    /// The runs that worked on it.
    pub runs: Vec<String>,
    pub report: Option<Report>,
}

/// What a client asks of the server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Call {
    Start {
        id: String,
        revision: Value,
        title: String,
        steps: Vec<String>,
    },
    /// Looks again for the quotes whose page could not be read, and opens these pages.
    Check { id: String, open: Vec<String> },
}

impl Call {
    pub fn method(&self) -> &'static str {
        match self {
            Self::Start { .. } => "research.start",
            Self::Check { .. } => "research.check",
        }
    }

    pub fn payload(&self) -> Value {
        match self {
            Self::Start {
                id,
                revision,
                title,
                steps,
            } => json!({"id": id, "revision": revision, "title": title, "steps": steps}),
            Self::Check { id, open } => json!({"id": id, "open": open}),
        }
    }

    /// What is said when it could not be done.
    pub fn failed(&self) -> &'static str {
        match self {
            Self::Start { .. } => "The research did not start",
            Self::Check { .. } => "The quotes were not looked for again",
        }
    }
}

fn texts(value: &Value) -> Vec<String> {
    let texts = value.as_array().into_iter().flatten();
    texts.filter_map(filled).collect()
}

/// The researches that the server tells, the oldest first; `None` for what is no list. One that
/// cannot be read is left out.
pub fn read(value: &Value) -> Option<Vec<Research>> {
    let list = value.as_array()?;
    Some(list.iter().filter_map(Research::read).collect())
}

impl Research {
    fn read(value: &Value) -> Option<Self> {
        let report = &value["report"];
        let quotes = report["quotes"].as_array().into_iter().flatten();
        let quotes = quotes.filter_map(|quote| {
            Some(Quote {
                url: filled(&quote["url"])?,
                found: Found::of(quote["state"].as_str()?),
            })
        });
        Some(Self {
            id: filled(&value["id"])?,
            thread: filled(&value["threadId"])?,
            revision: value["revision"].clone(),
            title: one_line(&filled(&value["title"])?),
            steps: texts(&value["steps"]),
            // A later server may know more moments than these: none of them is a plan that waits.
            started: value["state"] != "planned",
            step: value["step"].as_u64().map(|step| step as usize),
            runs: texts(&value["runIds"]),
            report: report.is_object().then(|| Report {
                checking: report["checking"] == true,
                quotes: quotes.collect(),
                made: filled(&report["madeId"]),
                unwritten: report["unwritten"] == true,
            }),
        })
    }

    /// The plan as it is corrected: the title, then a step on each line.
    pub fn plan(&self) -> String {
        let lines = std::iter::once(self.title.as_str());
        let lines = lines.chain(self.steps.iter().map(String::as_str));
        lines.collect::<Vec<_>>().join("\n")
    }

    /// Starts the research on the plan as `text` has it, or says why it cannot.
    pub fn start(&self, text: &str) -> Result<Call, String> {
        let mut lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
        let title = lines.next().ok_or("Write a title, then a step.")?;
        let steps: Vec<String> = lines.map(str::to_owned).collect();
        // As the server counts them.
        let length = |text: &str| text.encode_utf16().count();
        if steps.is_empty() {
            return Err("Write a step under the title.".into());
        }
        if steps.len() > MOST_STEPS {
            return Err(format!("A plan has at most {MOST_STEPS} steps."));
        }
        if length(title) > LONGEST_TITLE {
            return Err(format!(
                "The first line is the title: at most {LONGEST_TITLE} characters."
            ));
        }
        if let Some(at) = steps.iter().position(|step| length(step) > LONGEST_STEP) {
            return Err(format!(
                "Step {} is too long: at most {LONGEST_STEP} characters.",
                at + 1
            ));
        }
        Ok(Call::Start {
            id: self.id.clone(),
            revision: self.revision.clone(),
            title: title.to_owned(),
            steps,
        })
    }

    fn quotes(&self) -> &[Quote] {
        self.report.as_ref().map_or(&[], |report| &report.quotes)
    }

    fn count(&self, is: impl Fn(&Found) -> bool) -> usize {
        self.quotes().iter().filter(|one| is(&one.found)).count()
    }

    /// The addresses that wait for the owner, whole, a line each.
    pub fn pages(&self) -> String {
        let mut pages: Vec<&str> = Vec::new();
        for quote in self.quotes() {
            if quote.found == Found::Waits && !pages.contains(&quote.url.as_str()) {
                pages.push(&quote.url);
            }
        }
        pages.join("\n")
    }

    /// Has the server open those of the waiting pages that `text` still has, and look again at what
    /// it could not read.
    pub fn open(&self, text: &str) -> Result<Call, String> {
        let kept: Vec<&str> = text.lines().map(str::trim).collect();
        let pages = self.pages();
        let open: Vec<String> = pages
            .lines()
            .filter(|page| kept.contains(page))
            .map(str::to_owned)
            .collect();
        if open.is_empty() {
            return Err("Leave at least one of the addresses as it was.".into());
        }
        let id = self.id.clone();
        Ok(Call::Check { id, open })
    }

    /// Looks again at the pages that could not be read.
    pub fn look_again(&self) -> Call {
        let id = self.id.clone();
        Call::Check { id, open: vec![] }
    }

    pub fn missing(&self) -> usize {
        self.count(|found| *found == Found::Missing)
    }

    pub fn unreadable(&self) -> usize {
        self.count(|found| *found == Found::Unreadable)
    }

    pub fn waiting(&self) -> usize {
        self.count(|found| *found == Found::Waits)
    }

    /// What came of its quotes: "12 of 15 quotes have their words on the page". Of the words alone.
    pub fn found(&self) -> Option<String> {
        let all = self.quotes().len();
        let is_there = |found: &Found| matches!(found, Found::Whole | Found::Cut);
        let there = self.count(is_there);
        let have = if there == 1 { "has its" } else { "have their" };
        (all > 0).then(|| {
            let quotes = if all == 1 { "quote" } else { "quotes" };
            format!("{there} of {all} {quotes} {have} words on the page")
        })
    }
}

/// Where the chat is, for [`notice`].
#[derive(Clone, Copy, Debug, Default)]
pub struct Place<'a> {
    pub thread: &'a str,
    pub active_run: Option<&'a str>,
    pub latest_run: Option<&'a str>,
}

/// What the run of a research did so far.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Looked {
    pub searches: usize,
    pub pages: usize,
}

/// What stands above the composer for the last research of a chat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub research: String,
    /// What it speaks of: one that was hidden comes back for another plan.
    pub key: String,
    pub title: String,
    pub about: Option<String>,
    pub press: Option<Press>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// Reads the plan, corrects it and starts it.
    Plan,
    /// Shows the addresses that wait.
    Pages,
    /// Sends [`GO_ON`].
    GoOn,
}

impl Press {
    pub fn label(self) -> &'static str {
        match self {
            Self::Plan => "Read and start",
            Self::Pages => "See the pages",
            Self::GoOn => "Go on",
        }
    }
}

fn counted(count: usize, one: &str, many: &str) -> String {
    match count {
        1 => format!("1 {one}"),
        _ => format!("{count} {many}"),
    }
}

/// What to say of the last research of a chat; nothing once it is done, or once the chat went on to
/// something else. A plan that waits stays: it is started whenever the owner wants.
pub fn notice(
    researches: &[Research],
    place: Place,
    looked: impl FnOnce(&[String]) -> Looked,
) -> Option<Notice> {
    let mut of_it = researches.iter().rev();
    let research = of_it.find(|one| one.thread == place.thread)?;
    let notice = |title: String, about: Option<String>, press| {
        Some(Notice {
            research: research.id.clone(),
            key: format!("{}:{}:{press:?}", research.id, research.revision),
            title,
            about,
            press,
        })
    };
    if !research.started {
        let title = format!("Plan ready: {}", research.title);
        let about = "Nothing is searched until you start it.";
        return notice(title, Some(about.into()), Some(Press::Plan));
    }
    let is_of_it =
        |run: Option<&str>| run.is_some_and(|run| research.runs.iter().any(|of| of == run));
    if let Some(report) = &research.report {
        if report.checking {
            let left = research.count(|found| *found == Found::Checking);
            let title = "Looking for its quotes on their pages".to_owned();
            let about = (left > 0).then(|| format!("{left} left"));
            return notice(title, about, None);
        }
        let waiting = research.waiting();
        if waiting > 0 && is_of_it(place.latest_run) {
            let title = match waiting {
                1 => "1 quote waits for you to let its page be opened".to_owned(),
                _ => format!("{waiting} quotes wait for you to let their pages be opened"),
            };
            return notice(title, None, Some(Press::Pages));
        }
        return None;
    }
    if is_of_it(place.active_run) || place.active_run.is_some() && research.runs.is_empty() {
        let Looked { searches, pages } = looked(&research.runs);
        let steps = research.steps.len();
        let step = research.step.filter(|step| (1..=steps).contains(step));
        let mut said = vec![match step {
            Some(step) => format!("Deep research: step {step} of {steps}"),
            None => "Deep research under way".to_owned(),
        }];
        if searches > 0 {
            said.push(counted(searches, "search", "searches"));
        }
        if pages > 0 {
            said.push(counted(pages, "page read", "pages read"));
        }
        let about = step.map(|step| one_line(&research.steps[step - 1]));
        return notice(said.join(" \u{b7} "), about, None);
    }
    if place.active_run.is_none() && is_of_it(place.latest_run) {
        let title = "The research stopped before its report".to_owned();
        return notice(title, None, Some(Press::GoOn));
    }
    None
}

/// What is left of the agent's plan of use, from what the server knows of its provider: "Left of
/// your plan: Session 62%, Weekly 80%".
pub fn left_of_the_plan(provider: &Value) -> String {
    let limits = &provider["usageLimits"];
    let windows = limits["windows"].as_array().into_iter().flatten();
    let left: Vec<String> = windows
        .filter(|_| limits["unavailable"].is_null())
        .filter_map(|window| {
            let label = one_line(&filled(&window["label"])?);
            let used = window["usedPercent"].as_f64()?.clamp(0.0, 100.0);
            Some(format!("{label} {}%", (100.0 - used).round()))
        })
        .collect();
    if left.is_empty() {
        return "This agent does not say what is left of your plan with it.".into();
    }
    format!("Left of your plan with this agent: {}", left.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(more: Value) -> Research {
        let mut value = json!({"id": "r", "threadId": "chat", "revision": 2, "title": "Bees",
            "steps": ["How many?", "Why?"], "state": "started", "at": "", "runIds": ["run-1"]});
        value
            .as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        read(&json!([value])).unwrap().remove(0)
    }

    fn with(states: &[&str]) -> Research {
        let quotes = states.iter().enumerate().map(|(at, state)| {
            json!({"id": at.to_string(), "url": format!("https://{}.example/", at / 2), "text": "", "state": state})
        });
        let quotes: Vec<Value> = quotes.collect();
        told(
            json!({"report": {"at": "", "checking": states.contains(&"checking"), "quotes": quotes,
            "madeId": "published:x"}}),
        )
    }

    fn said(
        research: &Research,
        active: Option<&str>,
        latest: Option<&str>,
    ) -> Option<(String, Option<Press>)> {
        let place = Place {
            thread: "chat",
            active_run: active,
            latest_run: latest,
        };
        let looked = |_: &[String]| Looked {
            searches: 12,
            pages: 1,
        };
        let notice = notice(std::slice::from_ref(research), place, looked)?;
        Some((notice.title, notice.press))
    }

    #[test]
    fn a_plan_is_read_corrected_and_started_as_it_was_read() {
        let plan = told(json!({"state": "planned", "runIds": []}));
        assert_eq!(plan.plan(), "Bees\nHow many?\nWhy?");
        let (title, press) = said(&plan, None, Some("another")).unwrap();
        assert_eq!(
            (title.as_str(), press),
            ("Plan ready: Bees", Some(Press::Plan))
        );
        let call = plan.start("  Bees in winter \n\n Where? \r\n").unwrap();
        assert_eq!(call.method(), "research.start");
        assert_eq!(
            call.payload(),
            json!({"id": "r", "revision": 2, "title": "Bees in winter", "steps": ["Where?"]})
        );
    }

    #[test]
    fn a_plan_that_the_server_would_refuse_is_not_sent() {
        let plan = told(json!({"state": "planned"}));
        for (text, why) in [
            ("", "Write a title"),
            ("Only a title", "Write a step"),
            (&format!("Title{}", "\nstep".repeat(13)), "at most 12 steps"),
            (&format!("{}\nstep", "é".repeat(121)), "at most 120"),
            (
                &format!("Title\nstep\n{}", "🐝".repeat(151)),
                "Step 2 is too long",
            ),
        ] {
            let refusal = plan.start(text).unwrap_err();
            assert!(refusal.contains(why), "{text}: {refusal}");
        }
        assert!(
            plan.start(&format!("{}\n{}", "é".repeat(120), "🐝".repeat(150)))
                .is_ok()
        );
    }

    #[test]
    fn a_research_says_how_far_it_is_and_that_it_stopped() {
        let at = told(json!({"step": 2}));
        let (title, _) = said(&at, Some("run-1"), Some("run-1")).unwrap();
        assert_eq!(
            title,
            "Deep research: step 2 of 2 \u{b7} 12 searches \u{b7} 1 page read"
        );
        let (title, press) = said(&at, None, Some("run-1")).unwrap();
        assert!(title.contains("stopped"));
        assert_eq!(press, Some(Press::GoOn));
        // The chat went on to something else.
        assert_eq!(said(&at, None, Some("run-2")), None);
        assert_eq!(said(&at, Some("run-2"), Some("run-2")), None);
        // A step that is not in the plan is not made up.
        let odd = told(json!({"step": 7}));
        assert!(
            said(&odd, Some("run-1"), None)
                .unwrap()
                .0
                .starts_with("Deep research under way")
        );
        let of_a_fork = Research {
            thread: "source".into(),
            ..at
        };
        assert_eq!(said(&of_a_fork, Some("run-1"), None), None);
    }

    #[test]
    fn only_the_pages_that_the_owner_left_are_opened() {
        let research = with(&["found", "missing", "waits", "waits", "waits", "unreadable"]);
        assert_eq!(research.pages(), "https://1.example/\nhttps://2.example/");
        let (title, press) = said(&research, None, Some("run-1")).unwrap();
        assert!(title.starts_with("3 quotes wait"), "{title}");
        assert_eq!(press, Some(Press::Pages));
        let call = research
            .open("https://evil.example/\n https://2.example/ ")
            .unwrap();
        assert_eq!(
            call.payload(),
            json!({"id": "r", "open": ["https://2.example/"]})
        );
        assert!(research.open("").is_err());
        assert_eq!(
            research.look_again().payload(),
            json!({"id": "r", "open": []})
        );
        assert_eq!(said(&research, None, Some("run-2")), None);
    }

    #[test]
    fn what_was_found_is_said_of_the_words_alone() {
        let research = with(&["found", "cut", "missing", "a state of later"]);
        assert_eq!(
            research.found().unwrap(),
            "2 of 4 quotes have their words on the page"
        );
        assert_eq!(
            with(&["found"]).found().unwrap(),
            "1 of 1 quote has its words on the page"
        );
        assert_eq!(with(&[]).found(), None);
        let (title, _) = said(&with(&["found", "checking"]), None, Some("run-1")).unwrap();
        assert!(title.starts_with("Looking for its quotes"));
        assert_eq!(said(&with(&["found"]), None, Some("run-1")), None);
    }

    #[test]
    fn what_is_no_list_is_no_news_and_an_odd_one_is_left_out() {
        assert_eq!(read(&Value::Null), None);
        assert_eq!(read(&json!([null, 3, {"id": "x"}])), Some(vec![]));
        let odd = read(
            &json!([{"id": "x", "threadId": "t", "title": "T", "report": 4,
            "steps": "no", "step": -1}]),
        );
        assert_eq!(odd.unwrap()[0].steps, Vec::<String>::new());
    }

    #[test]
    fn what_is_left_of_the_plan_is_said_or_said_unknown() {
        let provider = json!({"usageLimits": {"windows": [
            {"label": "Session", "usedPercent": 38.4}, {"label": "Weekly", "usedPercent": 130}]}});
        assert_eq!(
            left_of_the_plan(&provider),
            "Left of your plan with this agent: Session 62%, Weekly 0%"
        );
        assert!(left_of_the_plan(&json!({})).contains("does not say"));
    }
}
