//! A research in its chat: its plan corrected before it starts, where it is, the pages that wait
//! for the owner, and its report under the answer.

use super::*;

const LIVE: &str = "research:live:k";

fn research(fields: Value) -> Value {
    let mut research = json!({"id": "bees", "threadId": "k", "revision": 1, "title": "Bees",
        "steps": ["How many?", "Why?"], "state": "planned", "at": AT, "runIds": []});
    for (field, value) in fields.as_object().expect("fields") {
        research[field] = value.clone();
    }
    research
}

fn reported(states: &[&str]) -> Value {
    let quotes = states.iter().enumerate().map(|(at, state)| {
        json!({"id": at.to_string(), "url": format!("https://{at}.example/"), "text": "Bees",
            "state": state})
    });
    let quotes: Vec<Value> = quotes.collect();
    research(json!({"state": "done", "startedAt": AT, "runIds": ["r3"],
        "report": {"at": AT, "checking": false, "quotes": quotes, "madeId": "published:bees"}}))
}

fn tell(desk: &mut Desk, research: Value) {
    desk.receive(Event::Data(Route::Rpc(LIVE.into()), json!([research])));
    desk.steps(3);
}

/// The window on the chat `k`, whose last run is `r3`, on a server that keeps the researches.
/// `active`: that run goes on.
fn on(active: bool) -> Desk {
    let mut chat = titled("k", "chats", "Kitchen");
    chat["latestRunId"] = json!("r3");
    if active {
        chat["runtime"] = json!({"status": "running", "activeRunId": "r3"});
        chat["activeRunId"] = json!("r3");
        chat["status"] = json!("running");
    }
    let mut desk = chats(vec![chat]);
    desk.app().state.config["environment"]["capabilities"]["research"] = json!(true);
    desk.app().state.config["environment"]["capabilities"]["libraryMade"] = json!(true);
    desk.app().state.config["providers"][0]["usageLimits"] = json!({"windows": [
        {"kind": "session", "label": "Session", "usedPercent": 38}]});
    desk.select("k");
    let mut searched = said("k", "r3", "w", "");
    searched["type"] = json!("web_search");
    searched["patterns"] = json!(["bees"]);
    let mut messages = again::talks();
    messages.insert(5, searched);
    content(&mut desk, "k", talk("k", messages));
    desk.steps(3);
    let streams: Vec<_> = desk
        .sent()
        .into_iter()
        .filter_map(|action| match action {
            Action::Stream { key, payload, .. } if key == LIVE => Some(payload),
            _ => None,
        })
        .collect();
    assert_eq!(streams, [json!({"threadId": "k"})]);
    desk
}

/// Presses the button or the text that reads `label`, once the notice takes presses.
fn press(desk: &mut Desk, label: &str) {
    // What just came is not pressed by a hand that aimed at something else.
    std::thread::sleep(std::time::Duration::from_millis(600));
    desk.steps(3);
    super::answer_traces::press_text(desk, label);
}

fn asked(desk: &mut Desk) -> Vec<(String, &'static str, Value)> {
    let requests = desk.requests().into_iter();
    requests
        .filter(|(_, method, _)| method.starts_with("research."))
        .collect()
}

#[test]
fn a_plan_is_corrected_then_started_and_a_refusal_keeps_what_was_typed() {
    let mut desk = on(false);
    tell(&mut desk, research(json!({})));
    assert!(desk.shows("Plan ready: Bees"), "{:?}", desk.texts());
    press(&mut desk, "Read and start");
    assert!(desk.shows("Session 62%"), "{:?}", desk.texts());
    desk.harness.event(egui::Event::Text(" or many".into()));
    desk.steps(2);
    press(&mut desk, "Start");
    let mut requests = asked(&mut desk);
    assert_eq!(requests.len(), 1, "{requests:?}");
    let (key, method, payload) = requests.remove(0);
    assert_eq!(
        (method, &payload["revision"]),
        ("research.start", &json!(1))
    );
    let sent = payload.to_string();
    assert!(
        sent.contains(" or many") && sent.contains("How many?"),
        "{sent}"
    );
    // While it is on its way, a second press sends nothing.
    press(&mut desk, "Start");
    assert_eq!(asked(&mut desk), []);
    let route = Route::Rpc(key);
    desk.receive(Event::Failed(route, "The plan changed meanwhile.".into()));
    desk.steps(2);
    assert!(desk.shows("The plan changed meanwhile."));
    assert!(desk.shows(" or many"));
    press(&mut desk, "Start");
    let (key, ..) = asked(&mut desk).remove(0);
    desk.receive(Event::Data(Route::Rpc(key), json!({})));
    desk.steps(2);
    assert!(
        !desk.shows("The plan of the research"),
        "{:?}",
        desk.texts()
    );
}

#[test]
fn where_it_is_is_said_and_one_that_stopped_goes_on() {
    let started = json!({"state": "started", "startedAt": AT, "runIds": ["r3"], "step": 2});
    let mut desk = on(true);
    tell(&mut desk, research(started.clone()));
    assert!(
        desk.shows("Deep research: step 2 of 2 \u{b7} 1 search"),
        "{:?}",
        desk.texts()
    );
    assert!(desk.shows("Why?"));
    let mut desk = on(false);
    tell(&mut desk, research(started));
    assert!(desk.shows("The research stopped before its report"));
    press(&mut desk, "Go on");
    let sent = desk.commands_of("message.dispatch");
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(sent[0]["text"], "Go on with the research.");
}

#[test]
fn only_the_pages_left_in_the_field_are_opened() {
    let mut desk = on(false);
    tell(&mut desk, reported(&["found", "waits"]));
    assert!(desk.shows("1 quote waits for you"), "{:?}", desk.texts());
    press(&mut desk, "See the pages");
    assert!(desk.shows("https://1.example/") && !desk.shows("https://0.example/"));
    press(&mut desk, "Open them");
    let requests = asked(&mut desk);
    let open = json!({"id": "bees", "open": ["https://1.example/"]});
    assert_eq!((requests[0].1, &requests[0].2), ("research.check", &open));
}

#[test]
fn its_report_opens_from_the_answer_and_a_page_is_looked_at_again() {
    let mut desk = on(false);
    tell(&mut desk, reported(&["found", "missing", "unreadable"]));
    let texts = desk.texts();
    let line = texts
        .iter()
        .find(|(text, _)| text.contains("Wrote a report"));
    let at = line.unwrap_or_else(|| panic!("{texts:?}")).1.center();
    desk.click_at(at);
    desk.steps(3);
    let report = "Bees \u{b7} 1 of 3 quotes has its words on the page";
    assert!(desk.shows(report), "{:?}", desk.texts());
    press(&mut desk, "1 quote: the page could not be read. Look again");
    let requests = asked(&mut desk);
    let again = json!({"id": "bees", "open": []});
    assert_eq!((requests[0].1, &requests[0].2), ("research.check", &again));
    press(&mut desk, report);
    assert_eq!(desk.app().page, Some(crate::app::Page::Library));
    let mut gets = desk.requests().into_iter();
    let get = gets.find(|(_, method, _)| *method == "libraryMade.get");
    assert_eq!(get.expect("its files are asked").2["id"], "published:bees");
}

/// The stream goes with the chat, and nothing is drawn again while a plan waits.
#[test]
fn nothing_goes_on_for_a_plan_that_waits_nor_for_a_chat_that_was_left() {
    let mut desk = on(false);
    tell(&mut desk, research(json!({})));
    let next = rests(&mut desk);
    assert!(next > std::time::Duration::from_secs(20), "{next:?}");
    desk.sent();
    desk.select("a");
    desk.steps(3);
    let stops = desk
        .sent()
        .into_iter()
        .filter(|action| matches!(action, Action::StopStream(key) if key == LIVE));
    assert_eq!(stops.count(), 1);
}

#[test]
fn a_connection_that_drops_gives_the_plan_back() {
    let mut desk = on(false);
    tell(&mut desk, research(json!({})));
    press(&mut desk, "Read and start");
    press(&mut desk, "Start");
    desk.receive(Event::Disconnected("gone".into()));
    desk.steps(3);
    assert!(
        desk.shows("Try again once it is back"),
        "{:?}",
        desk.texts()
    );
    assert!(desk.shows("Why?"));
}

#[test]
fn a_plan_that_was_hidden_comes_back_as_another_one() {
    let mut desk = on(false);
    tell(&mut desk, research(json!({})));
    let texts = desk.texts();
    let button = texts.iter().find(|(text, _)| text == "Read and start");
    let button = button.expect("the button shows").1;
    std::thread::sleep(std::time::Duration::from_millis(600));
    desk.steps(3);
    desk.click_at(button.right_center() + egui::vec2(8.0 + 2.0 + 12.0, 0.0));
    desk.steps(2);
    assert!(!desk.shows("Plan ready: Bees"), "{:?}", desk.texts());
    tell(&mut desk, research(json!({"revision": 2})));
    assert!(desk.shows("Plan ready: Bees"));
}
