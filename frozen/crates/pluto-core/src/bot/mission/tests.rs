use chrono::TimeZone;

use super::*;

fn when(at: DateTime<Utc>) -> String {
    at.format("%d %H:%M").to_string()
}

fn at(day: u32, hour: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, day, hour, 0, 0).unwrap()
}

/// A mission whose line has `more` beside its counts.
fn mission(more: Value) -> Mission {
    let mut line = json!({"id": "m", "title": "Flat in Lyon", "state": "active", "version": 7,
        "counts": {"waiting": 2, "suits": 1, "check": 3, "others": 18, "unjudged": 0},
        "lookedAt": "2026-12-30T14:00:00.000Z", "nextAt": "2026-12-30T15:00:00.000Z",
        "endsAt": "2027-03-30T10:00:00.000Z"});
    for (name, value) in more.as_object().expect("an object") {
        line[name] = value.clone();
    }
    Mission::read(&line).expect("a mission")
}

fn says(more: Value) -> (String, bool) {
    let stands = mission(more).stands(false, &when);
    (stands.says, stands.is_wrong)
}

#[test]
fn a_line_says_how_the_mission_stands() {
    let calm = |says: &str| (says.to_owned(), false);
    assert_eq!(says(json!({})), calm("Last look 30 14:00, next 30 15:00"));
    let paused = mission(json!({})).stands(true, &when);
    assert_eq!(paused.says, "Last look 30 14:00", "the whole Bot is paused");
    assert_eq!(
        says(json!({"lookedAt": null, "nextAt": null})),
        calm("No look yet")
    );
    assert_eq!(says(json!({"working": true})), calm("At work now"));
    assert_eq!(says(json!({"state": "paused"})), calm("Paused"));
    assert_eq!(says(json!({"state": "ended"})), calm("Ended"));
    assert_eq!(says(json!({"state": "resting"})), calm("resting"));
    assert_eq!(
        says(json!({"state": "unreadable"})),
        ("Its file cannot be read.".into(), true)
    );
}

#[test]
fn a_line_says_what_stops_it() {
    let halt = |kind: &str, why: &str| {
        says(json!({"halt": {"kind": kind, "why": why, "until": "2026-12-30T16:40:00.000Z"}}))
    };
    let wrong = |says: &str| (says.to_owned(), true);
    let calm = |says: &str| (says.to_owned(), false);
    assert_eq!(
        halt("file", "it is of a newer Pluto"),
        wrong("It is of a newer Pluto.")
    );
    assert_eq!(halt("full", "The disk is full"), wrong("The disk is full."));
    assert_eq!(
        halt("paused", "Its file was damaged."),
        wrong("Paused by itself. Its file was damaged.")
    );
    let ended =
        json!({"state": "ended", "halt": {"kind": "paused", "why": "Its file was damaged."}});
    assert_eq!(says(ended), wrong("Ended. Its file was damaged."));
    assert!(
        halt("model", "")
            .0
            .starts_with("Nothing judges what it finds")
    );
    assert!(halt("other", "").1);
    assert_eq!(
        halt("unread", "the site refuses"),
        wrong("Its list could not be read. The site refuses. Next try: 30 16:40.")
    );
    assert_eq!(
        halt("silent", ""),
        wrong("Its model does not answer. Asked again: 30 16:40.")
    );
    assert_eq!(
        halt("readings", ""),
        calm("2 items wait: the readings of the day are used. The next one: 30 16:40.")
    );
    assert_eq!(
        halt("pages", ""),
        calm("2 items wait for a page to be read. The next one: 30 16:40.")
    );
    assert!(halt("strike", "the site is closed").1, "a newer server's");
}

#[test]
fn a_line_says_what_there_is_to_look_at() {
    assert_eq!(
        mission(json!({})).found().as_deref(),
        Some("1 suits, 3 to check")
    );
    let counts = |suits: u64, unjudged: u64| {
        mission(json!({"counts": {"suits": suits, "unjudged": unjudged}})).found()
    };
    assert_eq!(counts(4, 0).as_deref(), Some("4 suit"));
    assert_eq!(counts(0, 2).as_deref(), Some("2 to check"));
    assert_eq!(counts(0, 0), None);
    assert_eq!(mission(json!({"counts": null})).found(), None);
}

#[test]
fn the_end_can_be_put_off_once_it_is_near() {
    let ends = |at: &str| mission(json!({ "endsAt": at }));
    let near = ends("2027-01-02T09:00:00.000Z");
    let later = Utc.with_ymd_and_hms(2027, 4, 2, 9, 0, 0).unwrap();
    assert_eq!(near.longer(at(30, 10)), Some(later));
    assert_eq!(ends("2027-01-02T11:00:00.000Z").longer(at(30, 10)), None);
    let over = mission(json!({"endsAt": "2026-12-30T10:00:00.000Z", "state": "ended"}));
    assert_eq!(over.longer(at(30, 10)), None, "it ended for good");
}

#[test]
fn a_list_of_missions_is_read_whatever_it_holds() {
    assert_eq!(Mission::list(&Value::Null), None, "an older server");
    let list = json!([{"id": "a"}, 3, null, {"title": "no id"}, {"id": "a", "title": "twice"},
        {"id": "b", "version": -1, "counts": [1], "halt": "no", "endsAt": "tomorrow"}]);
    let missions = Mission::list(&list).expect("a list");
    let ids: Vec<&str> = missions.iter().map(|one| &*one.id).collect();
    assert_eq!(ids, ["a", "b"]);
    assert!(!missions[0].can_be_read());
    assert_eq!((missions[1].counts, missions[1].ends_at), (None, None));
}

#[test]
fn an_amount_is_said_with_its_currency() {
    let said = |amount: f64| {
        let currency = "€".to_owned();
        Amount { amount, currency }.said()
    };
    assert_eq!(said(900.0), "900\u{a0}€");
    assert_eq!(said(1250.0), "1\u{a0}250\u{a0}€");
    assert_eq!(said(1_234_567.5), "1\u{a0}234\u{a0}567.50\u{a0}€");
    assert_eq!(said(-1500.0), "-1\u{a0}500\u{a0}€");
    assert_eq!(said(-100.0), "-100\u{a0}€");
}

fn asked() -> Value {
    json!({"version": 1, "url": "https://flats.example/", "question": "Two rooms", "keepInMind": ["No ground floor"],
        "most": {"amount": 900, "currency": "€"}, "everyMinutes": 60, "readings": 20, "read": 3,
        "model": {"instanceId": "claude", "model": "opus"}, "madeAt": "2026-12-30T10:00:00.000Z",
        "endsAt": "2027-03-30T10:00:00.000Z"})
}

#[test]
fn what_was_asked_is_read_whole_or_not_at_all() {
    let read = Asked::read(&asked()).expect("what was asked");
    let counts = mission(json!({})).counts.expect("counts");
    assert_eq!(
        read.pace(counts),
        "Every hour, 24 items read, 3 of 20 readings in 24 hours"
    );
    assert_eq!(
        read.most.map(|most| most.said()).as_deref(),
        Some("900\u{a0}€")
    );
    let without = |name: &str, value: Value| {
        let mut asked = asked();
        asked[name] = value;
        Asked::read(&asked)
    };
    assert_eq!(
        without("most", Value::Null).map(|asked| asked.most),
        Some(None)
    );
    // Half of it would be sent back as a change.
    for (name, value) in [
        ("most", json!({"amount": 900})),
        ("keepInMind", json!(["a", 3])),
        ("keepInMind", Value::Null),
        ("model", Value::Null),
        ("version", Value::Null),
        ("endsAt", json!("soon")),
        ("question", Value::Null),
    ] {
        assert_eq!(without(name, value), None, "{name}");
    }
}

fn item(more: Value) -> Item {
    let mut item = json!({"id": 4, "standing": "suits", "url": "https://flats.example/4",
        "text": "2 rooms, 45 m² | 780 € with charges | Lyon", "isCut": true,
        "firstAt": "2026-12-30T11:00:00.000Z", "seenAt": "2026-12-30T14:00:00.000Z",
        "verdict": {"at": "2026-12-30T11:01:00.000Z", "model": "opus",
            "amount": {"amount": 780, "currency": "€"}, "why": "it has two rooms",
            "rests": [{"part": "card", "words": "780 € with charges"}, {"part": "page"}]}});
    for (name, value) in more.as_object().expect("an object") {
        item[name] = value.clone();
    }
    Item::read(&item).expect("an item")
}

#[test]
fn an_item_says_why_it_stands_where_it_does() {
    let flat = item(json!({}));
    assert_eq!(flat.title, "2 rooms, 45 m²");
    assert_eq!(flat.about, "780 € with charges \u{b7} Lyon\u{2026}");
    let most = |currency: &str| Amount {
        amount: 900.0,
        currency: currency.into(),
    };
    let quote = "It has two rooms. \u{201c}780 € with charges\u{201d}";
    assert_eq!(
        flat.why(Some(&most("€"))),
        Some(format!("780\u{a0}€ of 900\u{a0}€. {quote}"))
    );
    // Never set beside another currency's.
    let alone = Some(format!("780\u{a0}€. {quote}"));
    assert_eq!(
        (flat.why(Some(&most("CHF"))), flat.why(None)),
        (alone.clone(), alone)
    );
    // A page writes the sign that several currencies share.
    let dollars = item(json!({"verdict": {"amount": {"amount": 780, "currency": "$"}}}));
    let of = |most| dollars.why(Some(&most)).expect("why");
    assert_eq!(of(most("US$")), "780\u{a0}$ of 900\u{a0}US$.");
    assert_eq!(of(most("SEK")), "780\u{a0}$.");
    let canadian = item(json!({"verdict": {"amount": {"amount": 780, "currency": "CA$"}}}));
    assert_eq!(
        canadian.why(Some(&most("US$"))).as_deref(),
        Some("780\u{a0}CA$.")
    );
    let said = |more: Value| item(more).why(None);
    assert_eq!(
        said(json!({"corrected": true})).as_deref(),
        Some("You said that it suits.")
    );
    assert_eq!(
        said(json!({"corrected": false})).as_deref(),
        Some("You said that it does not suit.")
    );
    assert_eq!(said(json!({"standing": "waiting"})), None);
    assert_eq!(
        said(json!({"standing": "waiting", "waitsForPage": true})).as_deref(),
        Some("It waits for its own page to be read.")
    );
    assert_eq!(said(json!({"verdict": null})), None);
}

#[test]
fn an_item_says_when_it_was_seen() {
    assert_eq!(item(json!({})).seen(&when), "First seen 30 11:00.");
    let gone = item(json!({"leftAt": "2026-12-30T14:00:00.000Z", "looksLike": 2}));
    assert_eq!(
        gone.seen(&when),
        "First seen 30 11:00. No longer there since 30 14:00. Another one has the same words."
    );
}

/// A server that keeps a shortlist says more of an item, and a client that knows none shows what it showed.
#[test]
fn an_item_of_a_shortlist_is_read_by_what_is_known_of_it() {
    let more = json!({"price": {"amount": 760, "currency": "€"}, "lists": [{"id": 1}],
        "also": [{"id": 7, "lists": [{"id": 2}], "price": {"amount": 790, "currency": "€"}}],
        "note": "Call on Monday", "cardAlone": true,
        "moved": {"at": "2026-12-30T11:00:00.000Z", "was": "780 €", "now": "760 €"}});
    assert_eq!(item(more), item(json!({})));
    let mut verdict = json!({"at": "2026-12-30T11:01:00.000Z", "why": "it has two rooms",
        "rests": [{"part": "card", "words": "780 €"}]});
    let known = item(json!({"verdict": verdict.clone()}));
    verdict["unanswered"] = json!(["Not on the ground floor"]);
    verdict["rests"][0]["at"] = json!("2026-12-30T11:00:00.000Z");
    assert_eq!(item(json!({"verdict": verdict})), known);
    // What two that are one come to is said in the journal in whole words.
    let line = json!({"id": 1, "at": "2026-12-30T11:00:00.000Z", "what": "united",
        "detail": "Found to be the same as another: they have the same reference"});
    assert_eq!(
        Entry::read(&line).expect("a line").says,
        "Found to be the same as another: they have the same reference"
    );
}

/// What a page says is a text on one line, and opens nothing but the web.
#[test]
fn a_hostile_item_stays_a_text() {
    let hostile = item(json!({"text": "\u{202e}a\nb | \u{0} | | c", "url": "file:///etc/passwd"}));
    assert_eq!(hostile.url, None);
    assert!(!hostile.title.contains('\n') && !hostile.about.contains('\n'));
    assert_eq!(item(json!({"url": "javascript:alert(1)"})).url, None);
    assert_eq!(item(json!({"text": ""})).title, "An item without words");
    assert_eq!(Item::read(&json!({"id": -1})), None);
}

#[test]
fn a_line_of_the_journal_says_what_failed() {
    let says = |what: &str, detail: &str| {
        let line =
            json!({"id": 1, "at": "2026-12-30T11:00:00.000Z", "what": what, "detail": detail});
        Entry::read(&line).expect("a line").says
    };
    assert_eq!(says("looked", "24 read, 1 new"), "24 read, 1 new");
    assert_eq!(
        says("missed", "the site refuses"),
        "Could not look: the site refuses"
    );
    assert_eq!(says("gone", "2 rooms"), "No longer there: 2 rooms");
    assert_eq!(says("moved", ""), "moved");
}

fn read_list(more: Value) -> ListRead {
    let mut read = json!({"url": "https://flats.example/", "title": "Flats", "count": 60,
        "first": [{"text": "2 rooms | 780 €"}, 4], "needs": 30, "left": 50});
    for (name, value) in more.as_object().expect("an object") {
        read[name] = value.clone();
    }
    ListRead::read(&read, at(30, 10)).expect("what was read")
}

#[test]
fn what_was_read_is_said_before_the_yes() {
    let read = read_list(json!({}));
    assert_eq!(read.found(), "60 items on it.");
    assert_eq!(read.first, [("2 rooms".to_owned(), "780 €".to_owned())]);
    let more = read_list(json!({"hasMore": true, "cut": "the third page refuses"}));
    assert_eq!(
        more.found(),
        "60 items on it, and more after them. The rest could not be read. The third page refuses."
    );
    let none = read_list(json!({"count": 0, "saysNone": "No result"}));
    assert!(none.is_a_list() && none.found().contains("No result"));
    let other = read_list(json!({"count": 0}));
    assert!(!other.is_a_list());
    assert_eq!(other.found(), "No list was found on this page.");
}

#[test]
fn what_was_read_grows_old() {
    let read = read_list(json!({}));
    let after = |minutes| read.is_old(at(30, 10) + chrono::Duration::minutes(minutes));
    assert!(!after(0) && !after(10) && after(11));
}

#[test]
fn what_judging_takes_is_said_before_the_yes() {
    let takes = |needs: u64, left: u64, readings: u64| {
        read_list(json!({"needs": needs, "left": left})).takes(readings)
    };
    assert_eq!(takes(0, 50, 20), None);
    let enough = takes(1, 50, 20).expect("a sentence");
    assert!(
        enough.contains("1 reading at most") && !enough.contains("waits"),
        "{enough}"
    );
    assert!(
        takes(30, 50, 20)
            .expect("a sentence")
            .contains("the rest waits")
    );
    assert!(
        takes(10, 5, 20)
            .expect("a sentence")
            .contains("the rest waits")
    );
}

#[test]
fn each_request_has_the_form_of_the_contract() {
    let id = || "m".to_owned();
    let sent = |ask: Ask| (ask.method(), ask.payload());
    let most = Some(Amount {
        amount: 900.0,
        currency: "€".into(),
    });
    let url = "https://flats.example/".to_owned();
    assert_eq!(
        sent(Ask::ReadList { url, most }),
        (
            "bot.readList",
            json!({"url": "https://flats.example/", "most": {"amount": 900, "currency": "€"}})
        )
    );
    let standing = Standing::Check;
    assert_eq!(
        sent(Ask::Items {
            id: id(),
            standing,
            before: Some(9)
        }),
        (
            "bot.missionItems",
            json!({"id": "m", "standing": "check", "before": 9})
        )
    );
    assert_eq!(
        sent(Ask::Journal {
            id: id(),
            before: None
        }),
        ("bot.missionJournal", json!({"id": "m"}))
    );
    assert_eq!(
        sent(Ask::Set {
            id: id(),
            state: State::Paused
        }),
        ("bot.setMission", json!({"id": "m", "state": "paused"}))
    );
    assert_eq!(
        sent(Ask::Correct {
            id: id(),
            item: 4,
            suits: false
        }),
        (
            "bot.correctItem",
            json!({"id": "m", "item": 4, "suits": false})
        )
    );
    assert_eq!(
        sent(Ask::EraseItem { id: id(), item: 4 }),
        ("bot.eraseItem", json!({"id": "m", "item": 4}))
    );
    assert_eq!(
        sent(Ask::with_model("m", "claude", "opus")),
        (
            "bot.changeMission",
            json!({"id": "m", "model": {"instanceId": "claude", "model": "opus"}})
        )
    );
    assert_eq!(
        sent(Ask::until("m", at(30, 10))),
        (
            "bot.changeMission",
            json!({"id": "m", "endsAt": "2026-12-30T10:00:00.000Z"})
        )
    );
    for (ask, method) in [
        (Ask::Asked(id()), "bot.mission"),
        (Ask::Page(id()), "bot.missionPage"),
        (Ask::KeepPage(id()), "bot.keepMissionPage"),
        (Ask::Erase(id()), "bot.eraseMission"),
    ] {
        assert_eq!(sent(ask), (method, json!({"id": "m"})));
    }
}

/// What the person did and was not done is always said; what a page asked for is said on it.
#[test]
fn a_gesture_that_failed_is_said() {
    let id = || "m".to_owned();
    assert_eq!(Ask::Page(id()).failed(), None);
    let state = State::Ended;
    assert_eq!(
        Ask::Set { id: id(), state }.failed(),
        Some("Could not end the mission")
    );
    assert_eq!(
        Ask::Erase(id()).failed(),
        Some("Could not erase the mission")
    );
}

#[test]
fn an_erased_item_says_where_it_may_still_be() {
    assert_eq!(may_still_have_it(&json!({"damaged": []})), None);
    assert_eq!(may_still_have_it(&Value::Null), None);
    let said = may_still_have_it(&json!({"damaged": ["m.sqlite.damaged-1"]})).expect("a sentence");
    assert!(said.contains("m.sqlite.damaged-1"));
}

#[test]
fn the_model_that_judges_is_told_with_who_pays() {
    let readers = json!({"readers": [{"instanceId": "claude", "name": "Claude", "pays": "Your plan.",
        "terms": "Its terms.", "models": [{"model": "haiku", "name": "Haiku 5.5"}]}]});
    let readers = Reader::list(&readers).expect("readers");
    let wakes = |instance: &str| Wakes {
        instance: instance.into(),
        model: "haiku".into(),
        limit: 20,
        level: None,
    };
    let judge = Judge::of(&wakes("claude"), &readers);
    let told = (&*judge.says, &*judge.pays, &*judge.terms, judge.refusal);
    assert_eq!(
        told,
        ("Haiku 5.5, Claude", "Your plan.", "Its terms.", None)
    );
    let gone = Judge::of(&wakes("codex"), &readers);
    assert!(
        gone.refusal.is_some(),
        "it is never asked without a word of who pays"
    );
}

#[test]
fn dollars_are_compared_with_those_of_any_country_and_never_with_pesos() {
    let amount = |currency: &str| Amount {
        amount: 800.0,
        currency: currency.into(),
    };
    let compares = |one, other| amount(one).compares_with(&amount(other));
    assert!(compares("dollars", "US$") && compares("CA$", "dollars"));
    assert!(!compares("dollars", "MXN") && !compares("dollars", "€"));
    assert!(compares("$", "MXN") && !compares("US$", "CA$"));
}
