//! The missions: their rows, the page of one in its states, the form that makes and changes one, an alert that
//! opens one, and what a dropped connection or another device does to each.

use super::*;

const URL: &str = "https://flats.example/lyon";
const NOTHING: Ok = Ok(Value::Null);
type Ok = Result<Value, &'static str>;

fn line(more: Value) -> Value {
    let mut line = json!({"id": "m1", "title": "Flat in Lyon", "state": "active", "version": 1,
        "counts": {"waiting": 2, "suits": 1, "check": 3, "others": 18, "unjudged": 1},
        "lookedAt": ago(20), "nextAt": ago(-40), "endsAt": ago(-90 * 24 * 60)});
    for (name, value) in more.as_object().unwrap() {
        line[name] = value.clone();
    }
    line
}

/// The Bot with `missions`, and a model that may judge.
fn holding(missions: Value) -> Value {
    let mut state = told();
    state["settings"]["wakes"] = json!({"instanceId": "claude", "model": "haiku", "limit": 20});
    state["missions"] = missions;
    state
}

fn list(count: u64) -> Value {
    json!({"url": URL, "title": "Flats to rent in Lyon", "count": count,
        "first": [{"text": "2 rooms, 45 m² | 780 €"}], "needs": 4, "left": 18})
}

fn readers() -> Value {
    json!({"readers": [{"instanceId": "claude", "name": "Claude", "pays": "Your plan.",
        "models": [{"model": "haiku", "name": "Haiku 5.5"}]}]})
}

fn asks() -> Value {
    json!({"version": 1, "url": URL, "question": "Two rooms", "most": {"amount": 900, "currency": "€"},
        "keepInMind": ["A lift"], "everyMinutes": 60, "readings": 20, "read": 3,
        "model": {"instanceId": "claude", "model": "haiku"}, "endsAt": ago(-90 * 24 * 60)})
}

fn answer_to(method: &str, input: &Value) -> Value {
    match method {
        "bot.mission" => asks(),
        "bot.missionItems" if input["standing"] == "suits" => json!({"items": [
            {"id": 9, "standing": "suits", "text": "2 rooms, 45 m² | 780 €", "firstAt": ago(180),
                "url": "https://flats.example/9"}]}),
        "bot.missionItems" => json!({"items": []}),
        "bot.missionJournal" => {
            json!({"lines": [{"id": 1, "at": ago(20), "what": "looked", "detail": "24 items"}]})
        }
        "bot.missionPage" => list(3),
        "bot.readers" => readers(),
        _ => Value::Null,
    }
}

/// Answers all that is asked, until nothing is; what `made` says of the mission in the place of `asks`.
fn serve_as(core: &Core, server: &Server, made: &Value) -> Vec<&'static str> {
    let mut methods = Vec::new();
    loop {
        let requests = server.requests();
        if requests.is_empty() {
            return methods;
        }
        for (key, method, input) in requests {
            methods.push(method);
            let answer = match method {
                "bot.mission" => made.clone(),
                _ => answer_to(method, &input),
            };
            server.replies(core, &key, Ok(answer));
        }
        assert!(methods.len() < 200, "it never stops asking: {methods:?}");
    }
}

fn serve(core: &Core, server: &Server) -> Vec<&'static str> {
    serve_as(core, server, &asks())
}

/// A phone in hand, on the Bot's page.
fn in_hand(missions: Value) -> (Arc<Core>, Server) {
    let (core, server) = hearing(holding(missions));
    core.set_foreground(true);
    core.bot_page(true);
    (core, server)
}

/// The page of the mission of `line`, with all that it asked for.
fn opened(line: Value) -> (Arc<Core>, Server) {
    let (core, server) = in_hand(json!([line]));
    core.bot_mission_open("m1".into());
    serve(&core, &server);
    (core, server)
}

fn back(core: &Core, state: Value) -> Server {
    let server = online_with(core, config(true));
    says(core, &server, state);
    server
}

fn page(core: &Core) -> BotMissionView {
    core.bot_mission("m1".into()).expect("its page")
}

fn form(core: &Core) -> BotMissionFormView {
    core.bot_mission_form().expect("the form")
}

fn set(core: &Core, input: BotMissionInput, value: &str) {
    core.bot_mission_form_set(input, value.into());
}

fn press(core: &Core) {
    core.bot_mission_form_press(form(core).asked);
}

/// What the line of `input` holds, and how many times the core changed it.
fn holds(core: &Core, input: BotMissionInput) -> (String, u64) {
    let mut fields = form(core).fields.into_iter();
    let found = fields.find_map(|field| match field {
        BotMissionField::Line {
            input: one,
            value,
            turn,
            ..
        } if one == input => Some((value, turn)),
        _ => None,
    });
    found.expect("a line")
}

/// The form of a new mission, whose page was read: the owner is asked to agree.
fn agreeing() -> (Arc<Core>, Server) {
    let (core, server) = in_hand(json!([]));
    assert!(core.bot_mission_form_open(None));
    set(&core, BotMissionInput::Address, "flats.example/lyon");
    set(&core, BotMissionInput::Question, "Two rooms");
    set(&core, BotMissionInput::Amount, "900");
    serve(&core, &server);
    press(&core);
    let (key, _) = asked(&server, "bot.readList");
    server.replies(&core, &key, Ok(list(3)));
    (core, server)
}

/// The yes was sent, and the connection dropped before its answer: what it asked.
fn lost_yes() -> (Arc<Core>, Value) {
    let (core, server) = agreeing();
    press(&core);
    let (_, making) = asked(&server, "bot.makeMission");
    server.hangs_up(&core);
    (core, making)
}

/// What the server says of the mission that `making` asked for.
fn made(making: &Value) -> Value {
    let mut asked = making.clone();
    asked["version"] = json!(1);
    asked["read"] = json!(0);
    asked
}

/// The state with the mission that `making` asked for.
fn with_made(making: &Value) -> Value {
    let line = line(json!({"id": making["id"], "title": making["title"]}));
    holding(json!([line]))
}

#[test]
fn the_missions_stand_on_its_page() {
    let (core, server) = hearing(told());
    assert_eq!(core.bot_view().missions, None, "a server without any");
    says(&core, &server, holding(json!([])));
    let view = core.bot_view();
    assert_eq!(view.missions, Some(vec![]));
    assert!(view.no_mission.unwrap().starts_with("None yet."));
    let halted =
        line(json!({"id": "m2", "title": "Bike", "counts": {}, "halt": {"kind": "other"}}));
    let state = holding(json!([line(json!({})), halted]));
    says(&core, &server, state);
    let view = core.bot_view();
    assert_eq!(view.no_mission, None);
    let rows = view.missions.unwrap();
    assert_eq!(rows[0].found.as_deref(), Some("1 suits, 4 to check"));
    assert!(!rows[0].wrong && rows[1].wrong);
    assert!(rows[1].stands.contains("Is it still the right one?"));
}

#[test]
fn the_page_asks_for_what_is_open_while_it_is_looked_at() {
    let (core, server) = in_hand(json!([line(json!({}))]));
    assert_eq!(core.bot_mission("m1".into()), None, "it was not opened");
    core.bot_mission_open("m1".into());
    let items = "bot.missionItems";
    assert_eq!(serve(&core, &server), ["bot.mission", items, items, items]);
    let view = page(&core);
    assert_eq!(view.question.as_deref(), Some("Two rooms"));
    assert_eq!(view.in_mind.as_deref(), Some("To keep in mind: A lift"));
    assert!(
        view.terms
            .unwrap()
            .starts_with("900\u{a0}€ at most \u{b7} Ends on ")
    );
    assert_eq!(view.paused, Some(false));
    let labels: Vec<_> = view.parts.iter().map(|part| &*part.label).collect();
    let expected = [
        "Suits (1)",
        "To check (3)",
        "Could not be judged (1)",
        "Not judged yet (2)",
        "Others (18)",
        "Journal",
    ];
    assert_eq!(labels, expected);
    let item = &view.parts[0].items[0];
    assert_eq!((&*item.title, &*item.about), ("2 rooms, 45 m²", "780 €"));
    assert!(item.refuses && !item.keeps && item.may);
    core.bot_mission_toggle("m1".into(), "journal".into());
    assert_eq!(serve(&core, &server), ["bot.missionJournal"]);
    assert_eq!(page(&core).parts[5].entries[0].says, "24 items");
    // Off screen, nothing is asked for, and what was missed is once it is back.
    core.set_foreground(false);
    says(
        &core,
        &server,
        holding(json!([line(json!({"version": 2}))])),
    );
    assert_eq!(server.requests(), []);
    core.set_foreground(true);
    assert_eq!(serve(&core, &server).len(), 5);
    core.bot_mission_close("m1".into());
    says(
        &core,
        &server,
        holding(json!([line(json!({"version": 3}))])),
    );
    assert_eq!(server.requests(), []);
}

#[test]
fn a_mission_is_corrected_paused_ended_and_erased() {
    let (core, server) = opened(line(json!({})));
    core.bot_mission_correct("m1".into(), 9, false);
    core.bot_mission_correct("m1".into(), 9, false);
    let (key, input) = asked(&server, "bot.correctItem");
    assert_eq!(input, json!({"id": "m1", "item": 9, "suits": false}));
    assert!(!page(&core).parts[0].items[0].may && page(&core).may);
    server.replies(&core, &key, Err("The disk is full"));
    assert_eq!(
        toast(&core),
        "Could not correct this item. The disk is full."
    );
    core.bot_mission_act("m1".into(), BotMissionAct::Pause);
    let (key, input) = asked(&server, "bot.setMission");
    assert_eq!(input, json!({"id": "m1", "state": "paused"}));
    assert!(!page(&core).may && !page(&core).can_change);
    server.replies(&core, &key, NOTHING);
    let end = BotMissionFinal::End;
    let said = core.bot_mission_final("m1".into(), end.clone()).unwrap();
    assert_eq!(
        (&*said.title, &*said.button),
        ("End this mission?", "End it")
    );
    core.bot_mission_do("m1".into(), end);
    let (key, input) = asked(&server, "bot.setMission");
    assert_eq!(input, json!({"id": "m1", "state": "ended"}));
    server.replies(&core, &key, NOTHING);
    let title = "2 rooms, 45 m²".to_owned();
    core.bot_mission_do("m1".into(), BotMissionFinal::EraseItem { item: 9, title });
    let (key, input) = asked(&server, "bot.eraseItem");
    assert_eq!(input, json!({"id": "m1", "item": 9}));
    server.replies(&core, &key, Ok(json!({"damaged": ["m1.damaged.sqlite"]})));
    assert!(toast(&core).contains("m1.damaged.sqlite"));
    core.bot_mission_do("m1".into(), BotMissionFinal::Erase);
    let (key, _) = asked(&server, "bot.eraseMission");
    server.replies(&core, &key, NOTHING);
    assert_eq!(toast(&core), "The mission is erased");
    says(&core, &server, holding(json!([])));
    assert_eq!(core.bot_mission("m1".into()), None, "its page closes");
}

#[test]
fn what_it_asks_is_agreed_to_as_it_was_read() {
    let (core, server) = opened(line(json!({"halt": {"kind": "other"}})));
    let view = page(&core);
    let now = view.page_now.unwrap();
    assert_eq!(now.read.unwrap().found, "3 items on it.");
    // It is read again before the press comes: that one is not to what stands there now.
    core.bot_mission_look_again("m1".into());
    let (key, _) = asked(&server, "bot.missionPage");
    server.replies(&core, &key, Ok(list(1)));
    core.bot_mission_yes("m1".into(), BotMissionYes::Keep, view.asked);
    assert_eq!(server.requests(), []);
    core.bot_mission_yes("m1".into(), BotMissionYes::Keep, page(&core).asked);
    let (key, input) = asked(&server, "bot.keepMissionPage");
    assert_eq!(input, json!({"id": "m1"}));
    server.replies(&core, &key, NOTHING);
    // The Bot has another model than the one agreed to.
    let state = holding(json!([line(
        json!({"halt": {"kind": "model"}, "version": 2})
    )]));
    says(&core, &server, state);
    assert!(serve(&core, &server).contains(&"bot.readers"));
    let now = page(&core).model_now.unwrap();
    assert_eq!(now.button.as_deref(), Some("Have Haiku 5.5, Claude judge"));
    assert!(now.judge.lines.contains(&"Your plan.".to_owned()));
    core.bot_mission_yes("m1".into(), BotMissionYes::Judge, page(&core).asked);
    let (key, input) = asked(&server, "bot.changeMission");
    let model = json!({"instanceId": "claude", "model": "haiku"});
    assert_eq!(input, json!({"id": "m1", "model": model}));
    server.replies(&core, &key, NOTHING);
    let near = line(json!({"endsAt": ago(-2 * 24 * 60), "version": 3}));
    says(&core, &server, holding(json!([near])));
    serve(&core, &server);
    assert!(page(&core).longer.unwrap().contains("It can go on until"));
    core.bot_mission_yes("m1".into(), BotMissionYes::Longer, page(&core).asked);
    let (_, input) = asked(&server, "bot.changeMission");
    assert!(input["endsAt"].is_string());
}

#[test]
fn a_mission_is_made_in_two_steps_and_its_page_opens() {
    let (core, server) = agreeing();
    let view = form(&core);
    assert_eq!((&*view.title, view.is_yes), ("Is this your list?", true));
    let agreement = view.agreement.unwrap();
    assert_eq!(agreement.list.found, "3 items on it.");
    assert_eq!(agreement.judge.name.as_deref(), Some("Haiku 5.5, Claude"));
    assert_eq!(
        holds(&core, BotMissionInput::Title),
        ("Flats to rent in Lyon".into(), 1)
    );
    // Back is to what was asked, and the yes is to what was read.
    assert!(core.bot_mission_form_back());
    assert!(!core.bot_mission_form_back(), "the page is left then");
    press(&core);
    let (key, input) = asked(&server, "bot.readList");
    assert_eq!(input["most"], json!({"amount": 900, "currency": "€"}));
    server.replies(&core, &key, Ok(list(2)));
    core.bot_mission_form_press(view.asked);
    assert_eq!(
        server.requests(),
        [],
        "another list than the one that was shown"
    );
    set(&core, BotMissionInput::Address, "else.example");
    press(&core);
    let (key, making) = asked(&server, "bot.makeMission");
    assert_eq!(making["url"], URL);
    // The state comes first: the answer is waited for.
    says(&core, &server, with_made(&making));
    assert!(form(&core).busy);
    server.replies(&core, &key, Ok(json!({"id": making["id"]})));
    assert_eq!(core.bot_mission_form(), None);
    assert_eq!(
        core.take_bot_mission(true).as_deref(),
        making["id"].as_str()
    );
    assert_eq!(core.take_bot_mission(true), None, "once");
}

/// The form of a mission that the Bot proposes, the models that can judge being known.
fn proposed() -> (Arc<Core>, Server) {
    let (core, server) = in_hand(json!([]));
    let mut state = holding(json!([]));
    let act = json!({"type": "mission", "title": "By the sea", "url": URL, "question": "Two rooms",
        "most": {"amount": 900, "currency": "CHF"}, "everyMinutes": 120});
    state["asks"] =
        json!([{"id": "0123456789abcdef", "at": ago(1), "why": "Yours to say.", "act": act}]);
    says(&core, &server, state);
    assert!(core.bot_mission_form_open_proposed("0123456789abcdef".into()));
    let methods = serve(&core, &server);
    assert!(!methods.contains(&"bot.readList") && !methods.contains(&"bot.makeMission"));
    (core, server)
}

#[test]
fn what_the_bot_proposes_fills_the_form_and_is_made_by_its_yes() {
    let (core, server) = proposed();
    assert_eq!(holds(&core, BotMissionInput::Address).0, URL);
    assert_eq!(holds(&core, BotMissionInput::Question).0, "Two rooms");
    press(&core);
    let (key, _) = asked(&server, "bot.readList");
    server.replies(&core, &key, Ok(list(3)));
    press(&core);
    let (key, making) = asked(&server, "bot.makeMission");
    assert_eq!(making["id"], "0123456789abcdef");
    assert_eq!(making["most"], json!({"amount": 900, "currency": "CHF"}));
    assert_eq!(
        (&making["title"], &making["everyMinutes"]),
        (&json!("By the sea"), &json!(120))
    );
    says(&core, &server, with_made(&making));
    server.replies(&core, &key, Ok(json!({"id": making["id"]})));
    assert_eq!(core.bot_mission_form(), None);
    assert!(core.bot_view().asks.is_empty());
}

/// Another device said yes to it: a form where nothing was typed closes, and one where something was changes it.
#[test]
fn a_proposal_made_on_another_device_is_not_made_again() {
    for typed in [false, true] {
        let (core, server) = proposed();
        if typed {
            set(&core, BotMissionInput::Question, "Two rooms with a lift");
        }
        let mut made = asks();
        made["most"] = json!({"amount": 900, "currency": "CHF"});
        let line = line(json!({"id": "0123456789abcdef", "title": "By the sea"}));
        says(&core, &server, holding(json!([line])));
        serve_as(&core, &server, &made);
        if typed {
            let note = form(&core).note.expect("what became of it");
            assert!(note.contains("another device") && !note.contains("lost"));
            press(&core);
            let (_, change) = asked(&server, "bot.changeMission");
            assert_eq!(change["question"], "Two rooms with a lift");
        } else {
            assert_eq!(core.bot_mission_form(), None);
            assert!(core.take_bot_mission(true).is_some());
        }
    }
}

/// Its page would wait for ever for one that another device erased meanwhile.
#[test]
fn a_mission_opens_once_the_state_has_it() {
    let (core, server) = agreeing();
    press(&core);
    let (key, making) = asked(&server, "bot.makeMission");
    server.replies(&core, &key, Ok(json!({"id": making["id"]})));
    assert_eq!(core.take_bot_mission(false), None);
    assert_eq!(core.take_bot_mission(true), None);
    says(&core, &server, with_made(&making));
    assert_eq!(
        core.take_bot_mission(true).as_deref(),
        making["id"].as_str()
    );
    core.bot_mission_open("gone".into());
    assert_eq!(core.bot_mission("gone".into()), None);
}

#[test]
fn a_yes_whose_answer_is_lost_is_not_said_twice() {
    let (core, making) = lost_yes();
    let view = form(&core);
    assert!(view.problem.is_some() && !view.can_press);
    let server = back(&core, with_made(&making));
    assert_eq!(form(&core).button, "Loading\u{2026}");
    serve_as(&core, &server, &made(&making));
    assert_eq!(core.bot_mission_form(), None);
    assert_eq!(
        core.take_bot_mission(true).as_deref(),
        making["id"].as_str()
    );
}

/// The phone was in a pocket meanwhile: the form learns what became of its yes once it is back.
#[test]
fn what_was_typed_after_a_lost_yes_changes_the_mission() {
    let (core, making) = lost_yes();
    core.bot_mission_form_back();
    set(&core, BotMissionInput::Question, "Two rooms with a lift");
    core.set_foreground(false);
    let server = back(&core, with_made(&making));
    assert_eq!(serve(&core, &server), Vec::<&str>::new());
    core.set_foreground(true);
    serve_as(&core, &server, &made(&making));
    let view = form(&core);
    assert_eq!(
        (&*view.title, &*view.button),
        ("Change the mission", "Save")
    );
    assert!(view.note.unwrap().contains("whose answer was lost"));
    press(&core);
    let (key, input) = asked(&server, "bot.changeMission");
    let question = "Two rooms with a lift";
    assert_eq!(
        input,
        json!({"id": making["id"], "from": 1, "question": question})
    );
    server.replies(&core, &key, NOTHING);
    assert_eq!(core.bot_mission_form(), None);
}

/// The keyboard leaves the address as the button is pressed: the form becomes another one under the finger.
#[test]
fn a_press_is_for_the_step_that_was_shown() {
    let (core, making) = lost_yes();
    core.bot_mission_form_back();
    core.bot_mission_form_address(true);
    set(&core, BotMissionInput::Question, "Two rooms with a lift");
    let server = back(&core, with_made(&making));
    serve_as(&core, &server, &made(&making));
    let shown = form(&core);
    assert_eq!(shown.button, "Read the page");
    core.bot_mission_form_address(false);
    core.bot_mission_form_press(shown.asked);
    assert_eq!(server.requests(), [], "the change was not shown yet");
    let view = form(&core);
    assert_eq!(view.title, "Change the mission");
    assert!(view.note.is_some());
}

/// Its number would go with it, and the same yes said again would make a second mission.
#[test]
fn a_form_is_not_left_while_its_yes_is_on_its_way() {
    let (core, server) = agreeing();
    press(&core);
    let (key, _) = asked(&server, "bot.makeMission");
    assert!(core.bot_mission_form_back(), "it stays");
    server.replies(&core, &key, Err("The disk is full"));
    let view = form(&core);
    assert_eq!(view.problem.as_deref(), Some("The disk is full"));
    assert!(view.can_press && core.bot_mission_form_back());
    assert!(!core.bot_mission_form_back());
}

/// It was never heard: the same yes is said again, and makes one mission.
#[test]
fn a_yes_that_was_not_heard_is_said_again() {
    let (core, making) = lost_yes();
    let server = back(&core, holding(json!([])));
    serve(&core, &server);
    press(&core);
    let (_, again) = asked(&server, "bot.makeMission");
    assert_eq!(again["id"], making["id"]);
}

#[test]
fn an_address_being_typed_is_left_to_be_typed() {
    let (core, making) = lost_yes();
    core.bot_mission_form_back();
    core.bot_mission_form_address(true);
    set(&core, BotMissionInput::Address, "flats.example/lyon-and");
    let server = back(&core, with_made(&making));
    serve_as(&core, &server, &made(&making));
    assert!(form(&core).note.unwrap().contains("for another mission"));
    set(&core, BotMissionInput::Address, "flats.example/lyon");
    assert_eq!(form(&core).title, "New mission", "it may go on");
    press(&core);
    assert_eq!(
        core.bot_mission_form(),
        None,
        "it is the first one after all"
    );
    let sent = server.requests();
    assert!(sent.iter().all(|(_, method, _)| *method != "bot.readList"));
}

#[test]
fn a_change_made_elsewhere_is_not_undone() {
    let (core, server) = opened(line(json!({})));
    assert!(core.bot_mission_form_open(Some("m1".into())));
    serve(&core, &server);
    set(&core, BotMissionInput::Amount, "950");
    says(
        &core,
        &server,
        holding(json!([line(json!({"version": 2}))])),
    );
    let mut now = asks();
    now["version"] = json!(2);
    now["question"] = json!("Three rooms");
    serve_as(&core, &server, &now);
    assert!(form(&core).note.unwrap().contains("changed elsewhere"));
    // The screen is told to show what the core changed, and to leave what is being typed.
    assert_eq!(
        holds(&core, BotMissionInput::Question),
        ("Three rooms".into(), 1)
    );
    assert_eq!(holds(&core, BotMissionInput::Amount), ("950".into(), 0));
    press(&core);
    let (key, input) = asked(&server, "bot.changeMission");
    let most = json!({"amount": 950, "currency": "€"});
    assert_eq!(input, json!({"id": "m1", "from": 2, "most": most}));
    server.replies(&core, &key, Err("It was changed meanwhile."));
    let view = form(&core);
    assert_eq!(view.problem.as_deref(), Some("It was changed meanwhile."));
    // Erased elsewhere, its page is there no more, and what was typed is.
    says(&core, &server, holding(json!([])));
    assert_eq!(core.bot_mission("m1".into()), None);
    assert_eq!(holds(&core, BotMissionInput::Amount).0, "950");
    core.bot_mission_form_close();
    assert_eq!(core.take_bot_mission(true), None);
}

/// A form keeps its mission in sight once its page was left, and lets go of it as it closes.
#[test]
fn a_form_left_keeps_nothing_open() {
    let (core, server) = opened(line(json!({})));
    core.bot_mission_form_open(Some("m1".into()));
    serve(&core, &server);
    core.bot_mission_close("m1".into());
    says(
        &core,
        &server,
        holding(json!([line(json!({"version": 2}))])),
    );
    assert!(serve(&core, &server).contains(&"bot.mission"));
    core.bot_mission_form_close();
    says(
        &core,
        &server,
        holding(json!([line(json!({"version": 3}))])),
    );
    assert_eq!(server.requests(), []);
}

/// Its answer is told all the same.
#[test]
fn a_form_left_while_its_yes_is_on_its_way_says_what_came_of_it() {
    for (answer, says) in [
        (
            Ok(json!({"id": "x"})),
            "Moon follows: Flats to rent in Lyon",
        ),
        (
            Err("The disk is full"),
            "Could not make the mission. The disk is full.",
        ),
    ] {
        let (core, server) = agreeing();
        press(&core);
        let (key, _) = asked(&server, "bot.makeMission");
        core.bot_mission_form_close();
        server.replies(&core, &key, answer);
        assert_eq!(toast(&core), says);
        assert_eq!(core.take_bot_mission(true), None);
    }
}

#[test]
fn a_dropped_connection_leaves_what_is_known_and_asks_nothing() {
    let (core, server) = opened(line(json!({})));
    server.hangs_up(&core);
    let view = page(&core);
    assert!(!view.may && !view.listens && !view.can_change);
    assert_eq!(view.parts[0].items.len(), 1);
    core.bot_mission_do("m1".into(), BotMissionFinal::End);
    assert!(toast(&core).starts_with("Not connected: nothing was done."));
    // Another device paused it; another run of the server counts its versions from the start.
    let paused = holding(json!([line(json!({"state": "paused"}))]));
    let server = back(&core, paused);
    let sent = serve(&core, &server);
    assert!(
        !sent.contains(&"bot.setMission"),
        "nothing is asked again by itself"
    );
    assert_eq!(sent.len(), 4);
    let view = page(&core);
    assert_eq!((view.paused, &*view.stands), (Some(true), "Paused"));
    assert!(view.may);
}

/// The answer that comes for a page that was left and opened again is not for the new one.
#[test]
fn a_late_answer_is_not_taken_for_another() {
    let (core, server) = in_hand(json!([line(json!({}))]));
    core.bot_mission_open("m1".into());
    let late = server.requests();
    core.bot_mission_close("m1".into());
    core.bot_mission_open("m1".into());
    assert_eq!((late.len(), server.requests().len()), (4, 4));
    for (key, method, input) in late {
        server.replies(&core, &key, Ok(answer_to(method, &input)));
    }
    assert!(page(&core).parts[0].items.is_empty());
}

#[test]
fn an_alert_opens_the_mission_that_it_tells_of() {
    let telling = |missions: Value| {
        let mut state = holding(json!([line(json!({}))]));
        let notice = json!({"id": "n9", "seq": 9, "at": ago(1), "kind": "page", "title": "2 suit",
            "text": "Flat in Lyon", "missions": missions});
        state["notices"].as_array_mut().unwrap().push(notice);
        state
    };
    // The alert is there before what it tells of.
    let (core, server) = in_hand(json!([line(json!({}))]));
    core.bot_open_notice("bot:notice:n9".into());
    assert_eq!(core.take_bot_mission(true), None);
    says(&core, &server, telling(json!(["m1"])));
    let news = core.bot_view().news;
    assert_eq!(news[0].mission.as_deref(), Some("m1"));
    assert_eq!(core.take_bot_mission(true).as_deref(), Some("m1"));
    assert_eq!(core.take_bot_mission(true), None, "once");
    // Its page tells it: it is read.
    core.bot_mission_open("m1".into());
    serve(&core, &server);
    core.bot_mission_seen("m1".into());
    let (_, input) = asked(&server, "bot.markRead");
    assert_eq!(input["id"], "n9");
    // Of several missions, or of one that is there no more, the Bot's page tells enough.
    for missions in [json!(["m1", "m2"]), json!(["gone"]), json!([])] {
        says(&core, &server, telling(missions));
        core.bot_open_notice("bot:notice:n9".into());
        assert_eq!(core.take_bot_mission(true), None);
        assert_eq!(core.bot_view().news[0].mission, None);
    }
    // The owner went on to another page before the state came: it does not open once they are back.
    says(&core, &server, holding(json!([line(json!({}))])));
    core.bot_open_notice("bot:notice:n9".into());
    assert_eq!(core.take_bot_mission(false), None);
    says(&core, &server, telling(json!(["m1"])));
    assert_eq!(core.take_bot_mission(true), None);
    // Once the Bot's page was left, nothing opens over what is there.
    says(&core, &server, holding(json!([line(json!({}))])));
    core.bot_open_notice("bot:notice:n9".into());
    core.bot_page(false);
    says(&core, &server, telling(json!(["m1"])));
    assert_eq!(core.take_bot_mission(true), None);
}

#[test]
fn fifty_more_come_under_the_others() {
    let many = |from: u64| {
        let item = |id| json!({"id": id, "standing": "suits", "text": format!("Flat {id}")});
        let items: Vec<Value> = (from - 49..=from).rev().map(item).collect();
        json!({"items": items, "hasMore": true})
    };
    let (core, server) = in_hand(json!([line(json!({}))]));
    core.bot_mission_open("m1".into());
    for (key, method, input) in server.requests() {
        let answer = match input["standing"] == "suits" {
            true => many(1000),
            false => answer_to(method, &input),
        };
        server.replies(&core, &key, Ok(answer));
    }
    assert_eq!(page(&core).parts[0].more, Some(true));
    core.bot_mission_further("m1".into(), "suits".into());
    core.bot_mission_further("m1".into(), "suits".into());
    let (key, input) = asked(&server, "bot.missionItems");
    assert_eq!(input["before"], 951);
    server.replies(&core, &key, Ok(many(950)));
    assert_eq!(page(&core).parts[0].items.len(), 100);
}

#[test]
fn without_a_model_the_form_leads_to_the_settings() {
    let mut state = holding(json!([]));
    state["settings"]["wakes"] = Value::Null;
    let (core, server) = hearing(state);
    core.set_foreground(true);
    core.bot_mission_form_open(None);
    serve(&core, &server);
    let view = form(&core);
    assert!(view.settings && view.can_press);
    assert_eq!(view.button, "Choose a model");
    // It is chosen there: the form, which stayed under them, goes on.
    says(&core, &server, holding(json!([])));
    serve(&core, &server);
    assert_eq!(form(&core).button, "Read the page");
}

#[test]
fn what_is_picked_is_one_of_those_offered() {
    let (core, _server) = in_hand(json!([]));
    core.bot_mission_form_open(None);
    let found = core.bot_mission_form_choices(BotMissionInput::Currency, "swiss".into());
    assert_eq!((found.len(), &*found[0].value), (1, "CHF"));
    set(&core, BotMissionInput::Currency, "CHF");
    set(&core, BotMissionInput::Currency, "shells");
    set(&core, BotMissionInput::Every, "1");
    let chosen = |input| {
        let choices = core
            .bot_mission_form_choices(input, String::new())
            .into_iter();
        choices
            .filter(|one| one.chosen)
            .map(|one| one.value)
            .collect::<Vec<_>>()
    };
    assert_eq!(chosen(BotMissionInput::Currency), ["CHF"]);
    assert_eq!(chosen(BotMissionInput::Every), ["60"]);
}
