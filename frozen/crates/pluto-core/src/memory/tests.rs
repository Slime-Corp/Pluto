use super::*;

fn entry(id: &str, text: &str, origin: Value) -> Value {
    json!({"id": id, "version": 2, "text": text, "origin": origin,
        "createdAt": "2026-12-01T10:00:00.000Z", "updatedAt": "2026-12-02T10:00:00.000Z"})
}

fn with(mut entry: Value, field: &str, value: Value) -> Value {
    entry[field] = value;
    entry
}

/// As the contract writes it.
fn told() -> Value {
    let owner = json!({"type": "owner"});
    let learned = json!({"type": "learned", "threadId": "t1", "messageId": "m"});
    let lyon = entry("a", "Lives in Lyon", owner.clone());
    let paris = with(lyon.clone(), "text", json!("Lives in Paris"));
    let tea = with(entry("b", "Likes tea", learned), "subject", json!("tastes"));
    let tea = with(tea, "guessed", json!(true));
    let coffee = entry("c", "Drinks no coffee", json!({"type": "import"}));
    let coffee = with(coffee, "subject", json!("Tastes"));
    let project = entry(
        "d",
        "Write in the present",
        json!({"type": "chat", "threadId": "gone"}),
    );
    let project = with(project, "projectId", json!("p1"));
    let change = |id: &str, kind: &str, item: Value| {
        json!({"id": id, "at": "2026-12-02T10:00:00.000Z", "kind": kind, "origin": owner,
            "items": [item]})
    };
    let undone = change("3", "added", json!({"after": tea}));
    json!({
        "enabled": true, "learn": true, "sensitive": false,
        "entries": [lyon, tea, coffee, project],
        "changes": [
            change("5", "undone", json!({"before": tea})),
            change("4", "edited", json!({"before": paris, "after": lyon})),
            with(undone, "undoneBy", json!("5")),
            change("2", "deleted", json!({"before": entry("x", "Has a cat", owner.clone())})),
        ],
        "withheldFrom": ["codex"], "privateProjects": ["p2"],
        "readings": {"chats": 12, "tokens": 48_400},
    })
}

fn state() -> State {
    State::read(&told()).expect("a state")
}

fn title(thread: &str) -> Option<String> {
    (thread == "t1").then(|| "Dinner\nideas".to_owned())
}

#[test]
fn the_state_is_read_as_the_contract_writes_it() {
    let state = state();
    assert!(state.enabled && state.learn && !state.sensitive);
    assert_eq!(state.withheld_from, ["codex"]);
    assert_eq!(state.private_projects, ["p2"]);
    assert_eq!(state.problem, None);
    let read = "12 chats read in the last 30 days, for about 48,000 tokens.";
    assert_eq!(state.readings().as_deref(), Some(read));
    assert_eq!(State::default().readings(), None);
    let project: Vec<_> = state
        .of(Some("p1"))
        .map(|entry| entry.id.as_str())
        .collect();
    assert_eq!(project, ["d"]);
}

#[test]
fn what_cannot_be_read_is_left_out() {
    assert_eq!(State::read(&json!({"enabled": true})), None);
    let mut told = told();
    let entries = told["entries"].as_array_mut().expect("a list");
    entries.push(json!({"id": "broken"}));
    entries.push(json!(null));
    told["entries"][0]["origin"] = json!({"type": "later"});
    told["changes"][1]["kind"] = json!("later");
    let state = State::read(&told).expect("a state");
    assert_eq!(state.entries.len(), 4);
    assert_eq!(state.entries[0].origin, Origin::Unknown);
    assert_eq!(
        state.undoable().count(),
        1,
        "a change of a later kind is undone"
    );
}

#[test]
fn memories_are_grouped_by_subject_whatever_the_case() {
    let state = state();
    let subjects = state.subjects();
    let subjects = subjects.iter().map(|(name, entries)| {
        let ids: Vec<_> = entries.iter().map(|entry| entry.id.as_str()).collect();
        (name.as_str(), ids)
    });
    let expected = [("About you", vec!["a"]), ("Tastes", vec!["c", "b"])];
    assert_eq!(subjects.collect::<Vec<_>>(), expected);
}

#[test]
fn a_memory_says_where_it_comes_from() {
    let state = state();
    let told: Vec<_> = state.entries.iter().map(|e| e.told_by(title)).collect();
    let expected = [
        "Told by you",
        "Guessed, from \u{201c}Dinner ideas\u{201d}",
        "From another assistant",
        "From a chat that is gone",
    ];
    assert_eq!(told, expected);
}

#[test]
fn what_was_undone_is_offered_no_more_but_the_undoing_is() {
    let state = state();
    let ids = |changes: Vec<&Change>| -> Vec<String> {
        changes.iter().map(|change| change.id.clone()).collect()
    };
    // "5" took back what "3" had added.
    assert_eq!(ids(state.forgotten().collect()), ["5", "2"]);
    assert_eq!(ids(state.undoable().collect()), ["4"]);
    let mut back = told();
    back["changes"] = json!([{"id": "6", "kind": "undone", "origin": {"type": "owner"},
        "items": [{"after": back["entries"][0]}]}]);
    let back = State::read(&back).expect("a state");
    let lines: Vec<_> = back.undoable().flat_map(Change::lines).collect();
    assert_eq!(lines, ["Brought back: Lives in Lyon"]);
    assert_eq!(state.changes[3].gone(), ["Has a cat"]);
    let corrected = "Corrected: Lives in Paris \u{2192} Lives in Lyon";
    assert_eq!(state.changes[1].lines(), [corrected]);
}

#[test]
fn a_change_names_the_version_it_replaces() {
    let state = state();
    let lyon = state.entry("a").expect("it");
    let edit = lyon.edit(" Lives in Nantes ");
    assert_eq!(edit.method(), "memory.change");
    let text = json!({"type": "edit", "id": "a", "version": 2, "text": "Lives in Nantes"});
    assert_eq!(edit.payload(), text);
    let all = state.forget_all(Some("p1")).expect("one");
    let expected = json!({"type": "delete", "entries": [{"id": "d", "version": 2}]});
    assert_eq!(all.payload(), expected);
    assert_eq!(state.forget_all(Some("none")), None);
    // What an undoing could not put back is said; else what shows says it.
    let undo = Call::Undo { change: "c".into() };
    let made = |left| Made {
        change: Some("u".into()),
        left,
    };
    assert_eq!(undo.said(&made(0)), None);
    assert!(undo.said(&made(1)).is_some());
    let known = Call::add(None, Addition::new("Lives in Lyon")).said(&Made::default());
    assert_eq!(known, Some("It was remembered already"));
}

#[test]
fn the_other_requests_are_written_as_the_contract_says() {
    let new = Addition {
        id: "n".into(),
        text: "Runs".into(),
    };
    let entries = json!([{"id": "n", "text": "Runs"}]);
    let add = Call::add(Some("p1"), new.clone()).payload();
    assert_eq!(
        add,
        json!({"type": "add", "projectId": "p1", "entries": entries})
    );
    let brought = Call::Add {
        project: None,
        entries: vec![new],
        imported: true,
    };
    let imported = json!({"type": "add", "entries": entries, "imported": true});
    assert_eq!(brought.payload(), imported);
    let say = Call::Say {
        sentence: "I moved".into(),
    };
    assert_eq!(
        (say.method(), say.payload()),
        ("memory.say", json!({"sentence": "I moved"}))
    );
    let agent = Call::Set(Setting::Agent("codex".into(), false));
    let expected = json!({"type": "agent", "instanceId": "codex", "on": false});
    assert_eq!((agent.method(), agent.payload()), ("memory.set", expected));
    let made = Made::read(&json!({"changeId": "c", "left": ["a"]}));
    assert_eq!(
        made,
        Made {
            change: Some("c".into()),
            left: 1
        }
    );
    assert_eq!(Made::read(&json!({"left": []})), Made::default());
}

#[test]
fn an_answer_is_cut_into_what_it_says_of_the_owner() {
    let answer = "Here is what I know about you:\n\n## Work\n**Preferences**\n**Tone:**\n\
        - [2026-03-01] - Lives in Lyon\n* [unknown] Prefers short answers\n1. Has two cats\n\
        12) Runs on Sundays\n---\n```\n> Born in 1990\nLives in Lyon\n\u{2022} **Name**: Sam\n\
        [draft] is how the folder is called\n3.5 km is their usual run\n   \n";
    let expected = [
        "Lives in Lyon",
        "Prefers short answers",
        "Has two cats",
        "Runs on Sundays",
        "Born in 1990",
        "**Name**: Sam",
        "[draft] is how the folder is called",
        "3.5 km is their usual run",
    ];
    assert_eq!(brought::lines(answer), expected);
    assert!(brought::lines("").is_empty());
}

#[test]
fn a_long_paragraph_is_cut_after_a_sentence() {
    let sentences = ["a", "b", "\u{e9}"].map(|end| format!("{}{end}.", "word ".repeat(100)));
    assert_eq!(brought::lines(&sentences.join(" ")), sentences);
    let letters = "\u{e9}t\u{e8}abcd".chars().cycle();
    let one_word: String = letters.take(2 * brought::LONGEST + 1).collect();
    let lengths: Vec<_> = brought::lines(&one_word)
        .iter()
        .map(|line| line.chars().count())
        .collect();
    assert_eq!(lengths, [1000, 1000, 1]);
    // The server counts two for each of these.
    let cats = format!("a{}", "\u{1f408}".repeat(brought::LONGEST));
    let lengths: Vec<_> = brought::lines(&cats)
        .iter()
        .map(|line| line.encode_utf16().count())
        .collect();
    assert_eq!(lengths, [999, 1000, 2]);
}

#[test]
fn the_whole_is_written_a_file_for_each_subject() {
    let mut told = told();
    told["entries"][0]["subject"] = json!("a/b");
    told["entries"][1]["subject"] = json!("a:b");
    told["entries"][2]["text"] = json!("One\ntwo");
    let state = State::read(&told).expect("a state");
    let files = taken::files(&state, |_| Some("Novel".into()));
    let names: Vec<_> = files.iter().map(|file| file.name.as_str()).collect();
    assert_eq!(
        names,
        ["a b.md", "a b 2.md", "Tastes.md", "Project Novel.md"]
    );
    assert_eq!(files[2].text, "# Tastes\n\n- One\n  two\n");
    assert_eq!(files[3].text, "# Project Novel\n\n- Write in the present\n");
}
