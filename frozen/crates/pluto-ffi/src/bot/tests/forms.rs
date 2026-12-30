//! What it is asked to follow, a page shared to it, and its settings.

use super::*;

const ZONE: &str = "Europe/Paris";

fn set(core: &Core, input: BotInput, value: &str) {
    core.bot_form_set(input, value.into());
}

fn inputs(core: &Core) -> Vec<BotInput> {
    let fields = core.bot_form().unwrap().fields.into_iter();
    let inputs = fields.map(|field| match field {
        BotField::Line { input, .. }
        | BotField::Choice { input, .. }
        | BotField::Switch { input, .. }
        | BotField::Pick { input, .. } => input,
        BotField::Moment { .. } => BotInput::Day,
    });
    inputs.collect()
}

#[test]
fn a_page_is_followed_from_what_was_typed() {
    let (core, server) = hearing(told());
    assert!(core.bot_form_open(None));
    set(&core, BotInput::Kind, "page");
    use BotInput::{Address, Every, Kind, Sought, Title, When};
    assert_eq!(inputs(&core), [Kind, Address, When, Every, Title]);
    core.bot_form_send(ZONE.into());
    let problem = core.bot_form().unwrap().problem;
    assert_eq!(problem.as_deref(), Some("Write the address of the page."));
    set(&core, Address, "example.org/b");
    assert_eq!(core.bot_form().unwrap().problem, None);
    set(&core, When, "It shows a text");
    assert_eq!(inputs(&core), [Kind, Address, When, Sought, Every, Title]);
    set(&core, Sought, "In stock");
    set(&core, Every, "30");
    core.bot_form_send(ZONE.into());
    let (key, payload) = asked(&server, "bot.follow");
    let watch = json!({"type": "page", "url": "https://example.org/b", "everyMinutes": 30,
        "when": {"type": "shows", "text": "In stock"}});
    assert_eq!(payload, json!({"watch": watch}));
    // What is typed now would go with the form.
    set(&core, Address, "else.example");
    assert!(core.bot_form().unwrap().busy);
    server.replies(&core, &key, Err("This address is refused."));
    let form = core.bot_form().unwrap();
    assert_eq!(form.problem.as_deref(), Some("This address is refused."));
    core.bot_form_send(ZONE.into());
    let (key, _) = asked(&server, "bot.follow");
    server.replies(&core, &key, Ok(Value::Null));
    assert_eq!(core.bot_form(), None);
}

#[test]
fn what_is_followed_is_changed_in_what_changed_alone() {
    let (core, server) = hearing(told());
    assert!(core.bot_form_open(Some("f1".into())));
    let form = core.bot_form().unwrap();
    assert_eq!(
        (&*form.title, &*form.button),
        ("Edit what Moon follows", "Save")
    );
    assert!(!inputs(&core).contains(&BotInput::Kind));
    set(&core, BotInput::Title, "A thing");
    core.bot_form_send(ZONE.into());
    let (_, payload) = asked(&server, "bot.edit");
    assert_eq!(payload, json!({"id": "f1", "title": "A thing"}));
    assert!(!core.bot_form_open(Some("gone".into())));
}

#[test]
fn a_connection_that_drops_leaves_what_was_typed() {
    let (core, server) = hearing(told());
    core.bot_form_open(None);
    set(&core, BotInput::Thread, "t2");
    core.bot_form_send(ZONE.into());
    server.hangs_up(&core);
    let form = core.bot_form().unwrap();
    assert!(!form.busy && !form.can_send);
    assert_eq!(form.problem.as_deref(), Some(LOST));
    assert!(form.note.unwrap().starts_with("Not connected"));
}

#[test]
fn a_followed_thread_is_not_offered_twice() {
    let (core, _server) = hearing(told());
    core.bot_form_open(None);
    let threads = core.bot_form_threads(String::new());
    let offered: Vec<_> = threads.iter().map(|one| (&*one.id, one.enabled)).collect();
    assert_eq!(offered.len(), 2, "its own conversation is not one of them");
    assert!(offered.contains(&("t1", false)) && offered.contains(&("t2", true)));
    assert_eq!(core.bot_form_threads("demo wri".into()).len(), 1);
}

#[test]
fn a_reminder_speaks_of_this_phone() {
    let (core, server) = hearing(told());
    core.bot_form_open(None);
    set(&core, BotInput::Kind, "reminder");
    assert!(
        core.bot_form()
            .unwrap()
            .about
            .ends_with("on this phone's clock.")
    );
    set(&core, BotInput::Reminder, "To call");
    core.bot_form_send(ZONE.into());
    let (_, payload) = asked(&server, "bot.follow");
    assert_eq!(payload["watch"]["timeZone"], ZONE);
}

#[test]
fn a_shared_page_opens_the_form_on_it() {
    let (core, _server) = hearing(told());
    core.bot_share(
        Some("A thing in stock".into()),
        "https://shop.example/a?b=1&c=2".into(),
    );
    assert!(core.bot_form_shared());
    assert!(!core.bot_form_shared(), "once");
    let form = core.bot_form().unwrap();
    let values = form.fields.iter().filter_map(|field| match field {
        BotField::Line { input, value, .. } => Some((*input, &**value)),
        _ => None,
    });
    let values: Vec<_> = values.collect();
    assert_eq!(
        values,
        [
            (BotInput::Address, "https://shop.example/a?b=1&c=2"),
            (BotInput::Title, "A thing in stock"),
        ]
    );
}

#[test]
fn a_shared_page_waits_for_the_bot_to_be_heard() {
    let core = core();
    core.bot_share(None, "Look: https://example.org/a.".into());
    assert!(!core.bot_form_shared());
    let server = online_with(&core, config(true));
    assert!(!core.bot_form_shared());
    says(&core, &server, told());
    assert!(core.bot_form_shared());
    // A server without a Bot says so.
    let core = core_without_bot();
    assert_eq!(toast(&core), "This server has no Bot to watch a page.");
    assert!(!core.bot_form_shared());
}

fn core_without_bot() -> Arc<Core> {
    let core = core();
    core.bot_share(None, "https://example.org/a".into());
    online_with(&core, config(false));
    core
}

#[test]
fn the_address_is_found_among_what_is_shared() {
    let read = |subject: Option<&str>, text: &str| {
        form::Shared::read(subject, text).map(|shared| shared.told())
    };
    let pair = |address: &str, title: &str| Some((address.to_owned(), title.to_owned()));
    let page = "https://example.org/a";
    assert_eq!(read(None, page), pair(page, ""));
    assert_eq!(
        read(None, "A thing - https://example.org/a"),
        pair(page, "A thing")
    );
    assert_eq!(
        read(None, "\u{201c}A thing\u{201d}\nhttps://example.org/a."),
        pair(page, "A thing")
    );
    assert_eq!(
        read(Some("Its title"), "See (https://example.org/a)"),
        pair(page, "Its title")
    );
    let bracket = "https://example.org/a_(b)";
    assert_eq!(read(None, bracket), pair(bracket, ""));
    for nothing in [
        "",
        "no address",
        "file:///etc/passwd",
        "javascript:alert(1)",
        "https://",
    ] {
        assert_eq!(read(None, nothing), None, "{nothing}");
    }
    let long = "\u{1f600}".repeat(200);
    let (_, title) = read(Some(&long), page).unwrap();
    assert_eq!(title.encode_utf16().count(), 120);
}

fn readers() -> Value {
    json!({"readers": [
        {"instanceId": "claude", "name": "Claude", "pays": "Your plan.", "terms": "Its terms.",
            "acts": true, "models": [{"model": "haiku", "name": "Haiku 5.5"}]},
        {"instanceId": "codex", "name": "Codex", "pays": "Your other plan.",
            "refusal": "Codex is not signed in.", "models": []},
    ]})
}

#[test]
fn settings_send_what_changed_alone() {
    let (core, server) = hearing(told());
    assert!(core.bot_settings_open(ZONE.into()));
    let (key, _) = asked(&server, "bot.readers");
    let settings = core.bot_settings().unwrap();
    let looks = settings.looks.unwrap();
    assert_eq!(looks.name, "Moon");
    let chosen = looks.colours.iter().find(|one| one.choice.chosen).unwrap();
    assert_eq!((&*chosen.choice.value, chosen.face.dark), ("black", true));
    let projects = settings.projects.unwrap();
    assert_eq!((projects.len(), &*projects[0].label), (1, "Demo"));
    core.bot_settings_set(BotSetting::Quiet, "1".into());
    core.bot_settings_set(BotSetting::Project, "p".into());
    core.bot_settings_set(BotSetting::Wakes, "true".into());
    let settings = core.bot_settings().unwrap();
    assert!(!settings.can_save, "no model is chosen for the owner");
    assert!(settings.note.is_some());
    server.replies(&core, &key, Ok(readers()));
    let readers = core.bot_readers();
    assert_eq!(
        readers[1].refusal.as_deref(),
        Some("Codex is not signed in.")
    );
    core.bot_settings_model("claude".into(), "haiku".into());
    let waking = core.bot_settings().unwrap().waking.unwrap();
    assert_eq!(waking.model.as_deref(), Some("Haiku 5.5, Claude"));
    assert_eq!(waking.pays, ["Your plan.", "Its terms."]);
    core.bot_settings_set(BotSetting::Level, "1".into());
    core.bot_settings_set(BotSetting::Limit, "5".into());
    core.bot_settings_save();
    let (key, payload) = asked(&server, "bot.changeSettings");
    let quiet = json!({"from": "22:00", "to": "09:00", "timeZone": ZONE});
    let wakes = json!({"instanceId": "claude", "model": "haiku", "limit": 5,
        "initiative": "suggests"});
    assert_eq!(
        payload,
        json!({"quiet": quiet, "entrusted": ["p"], "wakes": wakes})
    );
    assert!(core.bot_settings().unwrap().busy);
    server.replies(&core, &key, Ok(Value::Null));
    assert_eq!(core.bot_settings(), None);
}

#[test]
fn settings_refused_stay_to_be_sent_again() {
    let (core, server) = hearing(told());
    core.bot_settings_open(ZONE.into());
    core.bot_settings_set(BotSetting::Name, "a".repeat(25));
    assert!(!core.bot_settings().unwrap().can_save);
    core.bot_settings_set(BotSetting::Name, "Sun".into());
    server.requests();
    core.bot_settings_save();
    let (key, payload) = asked(&server, "bot.changeSettings");
    assert_eq!(payload, json!({"face": {"name": "Sun"}}));
    server.replies(&core, &key, Err("No."));
    let settings = core.bot_settings().unwrap();
    assert_eq!(settings.problem.as_deref(), Some("No."));
    assert!(settings.can_save);
    // Nothing changed is nothing to send.
    core.bot_settings_open(ZONE.into());
    server.requests();
    core.bot_settings_save();
    assert_eq!((server.requests(), core.bot_settings()), (Vec::new(), None));
}

#[test]
fn settings_do_not_give_back_what_was_taken_away_elsewhere() {
    let mut state = told();
    state["settings"]["entrusted"] = json!(["gone", "p"]);
    let (core, server) = hearing(state.clone());
    core.bot_settings_open(ZONE.into());
    let serial = core.bot_settings().unwrap().serial;
    core.bot_settings_set(BotSetting::Quiet, "1".into());
    core.bot_settings_set(BotSetting::Project, "p".into());
    state["settings"]["entrusted"] = json!(["p"]);
    says(&core, &server, state.clone());
    assert_eq!(core.bot_settings().unwrap().serial, serial);
    // Its new name is typed over by nobody: the line shows it.
    state["settings"]["face"]["name"] = json!("Sun");
    says(&core, &server, state);
    let settings = core.bot_settings().unwrap();
    assert_eq!(settings.looks.unwrap().name, "Sun");
    assert_ne!(settings.serial, serial);
    server.requests();
    core.bot_settings_save();
    let (_, payload) = asked(&server, "bot.changeSettings");
    assert_eq!(payload["entrusted"], json!([]));
    assert_eq!(payload.get("face"), None);
}
