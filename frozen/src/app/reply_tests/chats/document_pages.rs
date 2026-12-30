//! The page of a document that an answer cites opens over the window, from the text of the answer
//! and from the line under it.

use super::*;

const LINK: &str = "lease-1-pdf.pdf#page=3&lines=4-9";

/// The chat `k`, whose answer cites a page, on a server that shows pages or not.
fn cited(shows_pages: bool) -> Desk {
    let mut asked = said("k", "r1", "u1", "How long is the notice?");
    asked["attachments"] = json!([{"type": "file", "id": "lease-1-pdf", "name": "Lease.pdf"}]);
    let mut search = said("k", "r1", "d1", "");
    search["type"] = json!("dynamic_tool");
    search["toolName"] = json!("mcp__t3-code__document_search");
    search["input"] = json!({"query": "notice"});
    search["output"] = json!({"chatTool": {"found": [{"document": "lease-1-pdf.pdf", "page": 3,
        "link": LINK, "extract": "The notice is one month."}]}});
    let answer = said("k", "r1", "a1", &format!("[page 3]({LINK})"));
    let mut desk = again::on(vec![asked, search, answer]);
    desk.app().state.config["environment"]["capabilities"]["chatsDocumentPage"] =
        json!(shows_pages);
    desk.steps(3);
    desk.sent();
    desk
}

/// The key of the page that the server was asked for.
fn asked(desk: &mut Desk) -> Option<String> {
    let mut requests = desk.requests();
    requests.retain(|(_, method, _)| *method == "chats.documentPage");
    assert!(requests.len() <= 1, "{requests:?}");
    let (key, _, payload) = requests.pop()?;
    let expected = json!({"threadId": "k", "path": "lease-1-pdf.pdf", "page": 3, "lines": [4, 9]});
    assert_eq!(payload, expected);
    Some(key)
}

fn drawn(desk: &mut Desk, key: String) {
    use base64::Engine;
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(40, 60, image::Rgba([255; 4]))
        .write_to(&mut png, image::ImageFormat::Png)
        .expect("a picture");
    let data = base64::engine::general_purpose::STANDARD.encode(png.into_inner());
    let page = json!({"type": "image/png", "data": data, "width": 40, "height": 60});
    desk.receive(Event::Data(Route::Rpc(key), page));
    // It is decoded beside.
    for _ in 0..200 {
        desk.steps(1);
        if desk.app().document_pages.is_idle() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("the page was never decoded");
}

const TITLE: &str = "Lease.pdf, page 3";

#[test]
fn a_page_opens_from_the_answer_and_from_the_line_under_it() {
    let mut desk = cited(true);
    answer_traces::press_text(&mut desk, "page 3");
    let key = asked(&mut desk).expect("the page is asked for");
    assert!(
        desk.shows("Opening Lease.pdf, page 3"),
        "{:?}",
        desk.texts()
    );
    drawn(&mut desk, key);
    desk.steps(3);
    assert!(desk.shows(TITLE), "{:?}", desk.texts());
    assert!(!desk.shows("Opening Lease.pdf, page 3"));
    desk.app().lightbox = None;
    desk.steps(2);

    answer_traces::press_text(&mut desk, "Found a passage");
    let step = "Lease.pdf, page 3: \u{201c}The notice is one month.\u{201d}";
    answer_traces::press_text(&mut desk, step);
    let key = asked(&mut desk).expect("the page is asked for");
    // The owner went elsewhere meanwhile: nothing covers what they read.
    desk.app().select_thread(None);
    drawn(&mut desk, key);
    assert!(desk.app().lightbox.is_none());
}

#[test]
fn a_page_that_cannot_be_shown_says_why() {
    let mut desk = cited(true);
    answer_traces::press_text(&mut desk, "page 3");
    let key = asked(&mut desk).expect("the page is asked for");
    let why = "This document is no longer in the chat.";
    desk.receive(Event::Failed(Route::Rpc(key), why.into()));
    desk.steps(3);
    assert!(desk.shows("This page cannot be shown"));
    assert!(desk.shows(why), "{:?}", desk.texts());
    assert!(desk.app().document_pages.is_idle());
}

#[test]
fn a_server_that_shows_no_page_is_not_asked_for_one() {
    let mut desk = cited(false);
    answer_traces::press_text(&mut desk, "page 3");
    assert_eq!(asked(&mut desk), None);
}
