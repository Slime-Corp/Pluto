//! The owner's comments on what agents made: each is on an element of a page, or on a part of one,
//! and they leave together in one message (docs/rules/what-agents-made.md).
//!
//! The server keeps them. What a page says of its elements was written by an agent: it is cut to
//! what the server takes, and shown on one line.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde_json::{Value, json};

use crate::commands::message_dispatch;
use crate::context;
use crate::forge::{filled, one_line, words};
use crate::timeline::parse_time;

/// The capability of a server that keeps comments.
pub const CAPABILITY: &str = "libraryComments";
/// How long one is at most, in UTF-16 units, as the server counts.
pub const LONGEST: usize = 4_000;
/// How large its picture is at most, in bytes.
pub const PICTURE_BYTES: usize = 512 * 1024;

const SELECTOR: usize = 2_000;
const TAG: usize = 100;
const TEXT: usize = 200;
const TOLD: usize = 4_000;

/// A rectangle, in CSS pixels or in parts of another one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Area {
    /// `None` for what is no rectangle.
    pub fn read(value: &Value) -> Option<Self> {
        let side = |name: &str| {
            let side = value[name].as_f64()? as f32;
            side.is_finite().then_some(side)
        };
        let (width, height) = (side("width")?, side("height")?);
        (width >= 0.0 && height >= 0.0).then_some(Self {
            x: side("x")?,
            y: side("y")?,
            width,
            height,
        })
    }

    fn to_json(self) -> Value {
        json!({"x": self.x, "y": self.y, "width": self.width, "height": self.height})
    }

    /// This one, in parts of `whole`: what is out of it is cut.
    fn within(self, whole: Self) -> Self {
        let part = |at: f32, start: f32, length: f32| match length > 0.0 {
            true => ((at - start) / length).clamp(0.0, 1.0),
            false => 0.0,
        };
        let left = part(self.x, whole.x, whole.width);
        let top = part(self.y, whole.y, whole.height);
        Self {
            x: left,
            y: top,
            width: part(self.x + self.width, whole.x, whole.width) - left,
            height: part(self.y + self.height, whole.y, whole.height) - top,
        }
    }

    /// The part `part` of this one.
    fn part(self, part: Self) -> Self {
        Self {
            x: self.x + part.x * self.width,
            y: self.y + part.y * self.height,
            width: part.width * self.width,
            height: part.height * self.height,
        }
    }
}

/// An element of a page, as the page described it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Element {
    /// The CSS selector that finds it.
    pub selector: String,
    pub tag: String,
    /// The start of the text that it shows.
    pub text: String,
    /// What its agent is told besides; empty in a comment that the server lists.
    pub html: String,
    pub styles: String,
}

impl Element {
    /// `None` for what is no element.
    pub fn read(value: &Value) -> Option<Self> {
        let part = |name: &str, most: usize| cut(value[name].as_str().unwrap_or_default(), most);
        let tag = part("tag", TAG);
        (!tag.trim().is_empty()).then(|| Self {
            selector: part("selector", SELECTOR),
            tag,
            text: part("text", TEXT),
            html: part("html", TOLD),
            styles: part("styles", TOLD),
        })
    }

    fn to_json(&self) -> Value {
        json!({"selector": self.selector, "tag": self.tag, "text": self.text,
            "html": self.html, "styles": self.styles})
    }

    /// `h1 “Welcome”`, or its selector when it shows no text.
    pub fn label(&self) -> String {
        const SHOWN: usize = 40;
        if self.text.is_empty() {
            return match self.selector.as_str() {
                "" => format!("<{}>", self.tag),
                selector => one_line(selector),
            };
        }
        let short: String = self.text.chars().take(SHOWN).collect();
        let more = match self.text.chars().count() > SHOWN {
            true => "\u{2026}",
            false => "",
        };
        one_line(&format!("{} \u{201c}{short}{more}\u{201d}", self.tag))
    }

    /// The `element` record that rides on a message: the agent gets the page's name, the selector,
    /// the HTML and the notable styles.
    pub fn record(&self, page: &str, title: Option<&str>) -> Value {
        json!({
            "version": 1,
            "contextId": format!("element_{}", uuid::Uuid::new_v4().simple()),
            "kind": "element",
            "label": context::sanitize_label(&self.label(), "element"),
            "pageUrl": page,
            "pageTitle": title.unwrap_or(page),
            "tagName": self.tag,
            "selector": Some(&self.selector).filter(|selector| !selector.is_empty()),
            "htmlPreview": self.html,
            "componentName": null,
            "source": null,
            "styles": self.styles,
        })
    }
}

/// The start of `text`, of `most` UTF-16 units at most.
fn cut(text: &str, most: usize) -> String {
    let mut length = 0;
    let kept = text.chars().take_while(|letter| {
        length += letter.len_utf16();
        length <= most
    });
    kept.collect()
}

/// What was pointed at on a page: an element, or a part of the smallest one that holds it.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    pub element: Element,
    /// Where the element is, from the page's top left corner.
    pub bounds: Area,
    /// In parts of `bounds`; none for the whole element.
    pub region: Option<Area>,
    /// How wide the page is laid out.
    pub width: f32,
    /// Where it is in what is in view.
    pub seen: Area,
}

impl Spot {
    /// The page's answer about what it shows at a point, or in the region that it repeats, in CSS
    /// pixels of what is in view.
    pub fn read(told: &Value) -> Option<Self> {
        let in_view = Area::read(told)?;
        let number = |name: &str| told[name].as_f64().map(|number| number as f32);
        let (left, top) = (number("scrollX")?, number("scrollY")?);
        let region = Area::read(&told["region"]).map(|region| region.within(in_view));
        Some(Self {
            element: Element::read(told)?,
            bounds: Area {
                x: in_view.x + left,
                y: in_view.y + top,
                ..in_view
            },
            region,
            width: number("pageWidth")?,
            seen: region.map_or(in_view, |region| in_view.part(region)),
        })
    }

    /// Where it is, from the page's top left corner.
    pub fn area(&self) -> Area {
        self.region
            .map_or(self.bounds, |region| self.bounds.part(region))
    }
}

/// A comment to be kept.
#[derive(Clone, Debug, PartialEq)]
pub struct Written {
    /// Made here: asked again after a cut, the server keeps it once.
    pub id: String,
    pub text: String,
    /// The page that it is on, and the version that showed.
    pub file: String,
    pub version: Option<String>,
    pub spot: Spot,
    /// What it is on as it looked, a PNG in base64.
    pub picture: Option<String>,
}

impl Written {
    pub(super) fn to_json(&self) -> Value {
        let mut comment = json!({"id": self.id, "text": self.text.trim(), "file": self.file,
            "width": self.spot.width, "box": self.spot.bounds.to_json(),
            "element": self.spot.element.to_json()});
        if let Some(version) = &self.version {
            comment["version"] = json!(version);
        }
        if let Some(region) = self.spot.region {
            comment["region"] = region.to_json();
        }
        if let Some(picture) = &self.picture {
            comment["picture"] = json!(picture);
        }
        comment
    }
}

words! {
    /// Whether its agent was told: `Sending` while nobody knows whether the message arrived.
    State {
        ToSend = "toSend",
        Sending = "sending",
        Sent = "sent",
    }
}

/// A comment as the server keeps it.
#[derive(Clone, Debug, PartialEq)]
pub struct Comment {
    pub id: String,
    pub text: String,
    pub file: String,
    pub version: Option<String>,
    pub element: Element,
    pub region: Option<Area>,
    pub width: f32,
    pub state: State,
    pub sent_at: Option<DateTime<Utc>>,
    /// The address of its picture, to join to the server's.
    pub picture: Option<String>,
}

impl Comment {
    fn read(value: &Value) -> Option<Self> {
        Some(Self {
            id: filled(&value["id"])?,
            text: value["text"].as_str()?.to_owned(),
            file: filled(&value["file"])?,
            version: filled(&value["version"]),
            element: Element::read(&value["element"])?,
            region: Area::read(&value["region"]),
            width: value["width"].as_f64().unwrap_or_default() as f32,
            state: State::of(value["state"].as_str().unwrap_or_default()),
            sent_at: value["sentAt"].as_str().and_then(parse_time),
            picture: filled(&value["picture"]),
        })
    }

    /// Where it is now that its element is at `element`.
    pub fn area(&self, element: Area) -> Area {
        self.region.map_or(element, |region| element.part(region))
    }

    /// What it is on: "h1 “Welcome”", or "A part of section".
    pub fn label(&self) -> String {
        match self.region {
            Some(_) => format!("A part of {}", self.element.label()),
            None => self.element.label(),
        }
    }
}

/// The comments on one thing made.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Comments {
    /// The first one made first.
    pub listed: Vec<Comment>,
    /// Why some do not show, or why none can be changed.
    pub problem: Option<String>,
}

impl Comments {
    /// The answer to all that is asked about them, but `Call::GatherComments`; `None` for what is
    /// none.
    pub fn read(value: &Value) -> Option<Self> {
        let listed = value["comments"].as_array()?;
        Some(Self {
            listed: listed.iter().filter_map(Comment::read).collect(),
            problem: filled(&value["problem"]),
        })
    }

    fn count(&self, state: &State) -> usize {
        let same = |comment: &&Comment| comment.state == *state;
        self.listed.iter().filter(same).count()
    }

    /// What the button that sends them says; `None` when none waits. While nobody knows whether a
    /// message arrived, the same one is sent again before any other: the server takes it once.
    pub fn send_label(&self) -> Option<String> {
        if self.count(&State::Sending) > 0 {
            return Some("Send again".into());
        }
        match self.count(&State::ToSend) {
            0 => None,
            1 => Some("Send 1 comment".into()),
            count => Some(format!("Send {count} comments")),
        }
    }
}

/// The comments that leave in one message, as the server gathered them.
#[derive(Clone, Debug, PartialEq)]
pub struct Batch {
    pub thread: String,
    pub message: String,
    pub command: String,
    title: String,
    comments: Vec<(Comment, Option<String>)>,
    /// How many stay to be sent after it.
    pub left: usize,
}

impl Batch {
    /// The answer to `Call::GatherComments`. `None` for what is none, or for one with a comment that
    /// cannot be read: it would be said to be sent though its agent was not told of it.
    pub fn read(value: &Value) -> Option<Self> {
        let comments = value["comments"].as_array()?;
        let comments: Option<Vec<_>> = comments
            .iter()
            .map(|told| Some((Comment::read(told)?, filled(&told["picture"]))))
            .collect();
        Some(Self {
            thread: filled(&value["threadId"])?,
            message: filled(&value["messageId"])?,
            command: filled(&value["commandId"])?,
            title: one_line(value["title"].as_str()?),
            comments: comments.filter(|comments| !comments.is_empty())?,
            left: value["left"].as_u64().unwrap_or_default() as usize,
        })
    }

    /// The message to dispatch, under the ids that the server gave, for the agent `model`; and the
    /// images to store for it first.
    pub fn message(&self, model: &Value, inline: bool) -> (Value, Vec<Value>) {
        let mut text = format!("Comments on \u{201c}{}\u{201d}:\n", self.title);
        let (mut records, mut images) = (Vec::new(), Vec::new());
        for (at, (comment, picture)) in self.comments.iter().enumerate() {
            let record = comment.element.record(&comment.file, None);
            let id = record["contextId"].as_str().unwrap_or_default();
            let chip = context::format_reference("element", id, &comment.element.label());
            let part = if comment.region.is_some() {
                "a part of "
            } else {
                ""
            };
            let mut seen = format!(
                "{}, {} px wide",
                one_line(&comment.file),
                comment.width.round()
            );
            if comment.version.is_some() {
                seen += ", an earlier version";
            }
            if let Some(picture) = picture {
                images.push(image(at + 1, picture));
                seen += &format!(", shown by attached picture {}", images.len());
            }
            // The lines after the first stay in the item of the list.
            let said = comment.text.trim().replace('\n', "\n   ");
            text += &format!("\n{}. {part}{chip} ({seen}): {said}", at + 1);
            records.push(record);
        }
        let mut message = message_dispatch(&self.thread, &text, model, "auto");
        message["messageId"] = json!(self.message);
        message["commandId"] = json!(self.command);
        context::apply(&mut message, &text, &records, inline);
        (message, images)
    }
}

/// An image to store for a message, from its base64.
fn image(number: usize, base64: &str) -> Value {
    let padding = base64
        .bytes()
        .rev()
        .take_while(|byte| *byte == b'=')
        .count();
    json!({
        "type": "image",
        "name": format!("comment-{number}.png"),
        "mimeType": "image/png",
        "sizeBytes": (base64.len() / 4 * 3).saturating_sub(padding),
        "dataUrl": format!("data:image/png;base64,{base64}"),
    })
}

/// Where the page that shows has the elements of the comments: read again as it changes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Places(HashMap<String, Option<Place>>);

/// Where an element is, and whether its text is another.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place(Area, bool);

impl Places {
    /// What the page is asked for: for each comment its selector, its tag and its text.
    pub fn wanted<'a>(comments: impl Iterator<Item = &'a Comment>) -> Value {
        let wanted = comments.map(|comment| {
            let Element {
                selector,
                tag,
                text,
                ..
            } = &comment.element;
            json!([comment.id, selector, tag, text])
        });
        wanted.collect()
    }

    /// Its answer: the comments' ids, each with the place of its element or nothing. `None` for what
    /// is none: that says nothing of any element.
    pub fn read(told: &Value) -> Option<Self> {
        let each = told.as_array()?.iter().map(|one| {
            let id = one[0].as_str()?.to_owned();
            let place = Area::read(&one[1]);
            Some((id, place.map(|area| Place(area, one[2] == true))))
        });
        each.collect::<Option<_>>().map(Self)
    }

    /// Where the comment is; `None` while its element is not found, or takes no room at this width.
    pub fn area(&self, comment: &Comment) -> Option<Area> {
        let Place(element, _) = self.0.get(&comment.id).copied().flatten()?;
        (element.width > 0.0 && element.height > 0.0).then(|| comment.area(element))
    }

    /// What is in the place of its element has another text: it was changed, or it is another one.
    pub fn is_changed(&self, comment: &Comment) -> bool {
        matches!(self.0.get(&comment.id), Some(Some(Place(_, true))))
    }

    /// Its element is there, and takes no room at this width.
    pub fn is_hidden(&self, comment: &Comment) -> bool {
        matches!(self.0.get(&comment.id), Some(Some(_))) && self.area(comment).is_none()
    }

    /// The page was asked, and has its element no more. One that is hidden at this width is there.
    pub fn is_lost(&self, comment: &Comment) -> bool {
        self.0.get(&comment.id) == Some(&None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(more: Value) -> Value {
        let mut told = json!({"x": 100.0, "y": 50.0, "width": 200.0, "height": 100.0,
            "scrollX": 0.0, "scrollY": 1000.0, "pageWidth": 800, "tag": "h1",
            "selector": "#title", "text": "Welcome", "html": "<h1>", "styles": "color: red;"});
        let more = more.as_object().unwrap().clone();
        told.as_object_mut().unwrap().extend(more);
        told
    }

    fn area(x: f32, y: f32, width: f32, height: f32) -> Area {
        Area {
            x,
            y,
            width,
            height,
        }
    }

    fn kept(id: &str, more: Value) -> Value {
        let mut kept = json!({"id": id, "at": "2026-12-28T10:00:00.000Z", "text": "Bigger",
            "file": "index.html", "width": 800, "state": "toSend",
            "box": {"x": 0, "y": 0, "width": 10, "height": 10},
            "element": {"selector": "#title", "tag": "h1", "text": "Welcome"}});
        let more = more.as_object().unwrap().clone();
        kept.as_object_mut().unwrap().extend(more);
        kept
    }

    fn comments(listed: &[Value]) -> Comments {
        Comments::read(&json!({"comments": listed})).unwrap()
    }

    #[test]
    fn a_region_follows_its_element_at_another_width() {
        let drawn = area(150.0, 75.0, 100.0, 25.0).to_json();
        let spot = Spot::read(&told(json!({"region": drawn}))).unwrap();
        assert_eq!(spot.bounds, area(100.0, 1050.0, 200.0, 100.0));
        assert_eq!(spot.region, Some(area(0.25, 0.25, 0.5, 0.25)));
        assert_eq!(spot.area(), area(150.0, 1075.0, 100.0, 25.0));
        assert_eq!(spot.seen, area(150.0, 75.0, 100.0, 25.0));
        let region = spot.region.unwrap().to_json();
        let comment = comments(&[kept("a", json!({"region": region}))])
            .listed
            .remove(0);
        // Its element is half as wide there, and lower.
        let now = comment.area(area(0.0, 2000.0, 100.0, 200.0));
        assert_eq!(now, area(25.0, 2050.0, 50.0, 50.0));
        // Drawn past the element: only what is on it is kept.
        let wide = area(0.0, 0.0, 900.0, 900.0).to_json();
        let out = Spot::read(&told(json!({"region": wide}))).unwrap();
        assert_eq!(out.region, Some(area(0.0, 0.0, 1.0, 1.0)));
    }

    #[test]
    fn what_a_page_says_of_an_element_is_cut_to_what_the_server_takes() {
        let long = "\u{1f600}".repeat(5_000);
        let spot = Spot::read(&told(
            json!({"selector": long, "text": long, "html": long, "styles": long}),
        ));
        let element = spot.unwrap().element;
        let units = |text: &str| text.encode_utf16().count();
        assert_eq!(units(&element.selector), SELECTOR);
        assert_eq!((units(&element.text), units(&element.html)), (TEXT, TOLD));
        assert!(element.label().chars().count() < 60);
        for bad in [
            json!({"tag": ""}),
            json!({"tag": 4}),
            json!({"width": -1}),
            json!({"x": "left"}),
            json!({"scrollY": null}),
            json!({"pageWidth": null}),
        ] {
            assert_eq!(Spot::read(&told(bad.clone())), None, "{bad}");
        }
        assert_eq!(Spot::read(&json!(null)), None);
    }

    #[test]
    fn comments_say_what_is_left_to_send() {
        let read = |states: &[&str]| {
            let each = states
                .iter()
                .enumerate()
                .map(|(at, state)| kept(&at.to_string(), json!({"state": state})));
            comments(&each.collect::<Vec<_>>()).send_label()
        };
        assert_eq!(read(&[]), None);
        assert_eq!(read(&["sent", "later"]), None);
        assert_eq!(read(&["toSend", "sent"]).unwrap(), "Send 1 comment");
        assert_eq!(read(&["toSend", "toSend"]).unwrap(), "Send 2 comments");
        assert_eq!(read(&["sending", "toSend"]).unwrap(), "Send again");
        let bad = json!({"comments": [kept("a", json!({})), {"id": "b"}, 4], "problem": "Old"});
        let read = Comments::read(&bad).unwrap();
        assert_eq!(
            (read.listed.len(), read.problem.as_deref()),
            (1, Some("Old"))
        );
        assert_eq!(Comments::read(&json!({"problem": "x"})), None);
    }

    #[test]
    fn they_leave_in_one_message_under_the_ids_of_the_server() {
        let region = json!({"x": 0, "y": 0, "width": 0.5, "height": 1});
        let element = json!({"selector": "main > p", "tag": "p", "text": "", "html": "<p>",
            "styles": "margin: 0;"});
        let told = json!({"threadId": "t1", "messageId": "m1", "commandId": "c1", "title": "Shop\nfront",
        "left": 3, "comments": [
            kept("a", json!({"text": " Bigger\nand red "})),
            kept("b", json!({"text": "Too tight", "file": "a b.html", "version": "abc",
                "width": 390, "region": region, "element": element, "picture": "QUJDRA=="})),
        ]});
        let batch = Batch::read(&told).unwrap();
        assert_eq!((batch.thread.as_str(), batch.left), ("t1", 3));
        let model = json!({"instanceId": "codex", "model": "gpt-6"});
        let (message, images) = batch.message(&model, true);
        assert_eq!(message["type"], "message.dispatch");
        assert_eq!(
            (&message["messageId"], &message["commandId"]),
            (&json!("m1"), &json!("c1"))
        );
        assert_eq!(message["modelSelection"], model);
        let records = message["context"]["records"].as_array().unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[1]["pageUrl"], "a b.html");
        assert_eq!(records[1]["htmlPreview"], "<p>");
        let chip = |at: usize| {
            let (id, label) = (&records[at]["contextId"], &records[at]["label"]);
            let (id, label) = (id.as_str().unwrap(), label.as_str().unwrap());
            context::format_reference("element", id, label)
        };
        let title = one_line("Shop\nfront");
        let wanted = format!(
            "Comments on \u{201c}{title}\u{201d}:\n\n1. {} (index.html, 800 px wide): Bigger\n   and red\
             \n2. a part of {} (a b.html, 390 px wide, an earlier version, shown by attached picture 1): \
             Too tight",
            chip(0),
            chip(1)
        );
        assert_eq!(message["text"], wanted.as_str());
        assert_eq!(images.len(), 1);
        assert_eq!(images[0]["sizeBytes"], 4);
        assert_eq!(images[0]["dataUrl"], "data:image/png;base64,QUJDRA==");
        // A server that reads no context has it all in the text.
        let (message, _) = batch.message(&model, false);
        assert!(message["context"].is_null());
        assert!(
            message["text"]
                .as_str()
                .unwrap()
                .contains("selector: main > p")
        );
    }

    #[test]
    fn a_batch_with_a_comment_that_cannot_be_read_is_not_sent() {
        for comments in [
            json!([]),
            json!([kept("a", json!({})), {"id": "b"}]),
            json!(null),
        ] {
            let told = json!({"threadId": "t", "messageId": "m", "commandId": "c", "title": "x",
                "comments": comments});
            assert_eq!(Batch::read(&told), None, "{told}");
        }
    }

    #[test]
    fn an_element_is_lost_only_when_the_page_says_so() {
        let read = comments(&[
            kept("a", json!({})),
            kept("b", json!({})),
            kept("c", json!({})),
            kept("d", json!({})),
        ]);
        let [a, b, c, d] = &read.listed[..] else {
            panic!("four comments")
        };
        let wanted = Places::wanted(read.listed.iter());
        assert_eq!(wanted[0], json!(["a", "#title", "h1", "Welcome"]));
        let hidden = json!({"x": 0, "y": 0, "width": 0, "height": 0});
        let found = json!({"x": 1, "y": 2, "width": 3, "height": 4});
        let places = Places::read(&json!([
            ["a", found, true],
            ["b", null],
            ["c", hidden, false]
        ]))
        .unwrap();
        assert_eq!(places.area(a), Some(area(1.0, 2.0, 3.0, 4.0)));
        for one in [b, c, d] {
            assert_eq!(places.area(one), None);
        }
        assert!(places.is_changed(a) && !places.is_changed(c) && !places.is_changed(b));
        assert!(places.is_hidden(c) && !places.is_hidden(a) && !places.is_hidden(b));
        let lost: Vec<bool> = [a, b, c, d].map(|one| places.is_lost(one)).into();
        assert_eq!(lost, [false, true, false, false]);
        for strange in [json!(null), json!({}), json!([[4, null]]), json!(["a"])] {
            assert_eq!(Places::read(&strange), None, "{strange}");
        }
    }
}
