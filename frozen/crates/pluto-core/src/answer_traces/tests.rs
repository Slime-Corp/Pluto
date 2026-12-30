use super::*;
use serde_json::json;

const THREAD: &str = "chat";

/// A thread's rows, each in its run.
fn detail(rows: Vec<Value>) -> Detail {
    let visible = rows.into_iter().enumerate().map(|(at, mut item)| {
        let object = item.as_object_mut().unwrap();
        for (field, value) in [
            ("id", json!(format!("i{at}"))),
            ("threadId", json!(THREAD)),
            ("runId", json!("r1")),
            ("status", json!("completed")),
            ("startedAt", json!("2026-12-29T10:00:00.000Z")),
        ] {
            object.entry(field).or_insert(value);
        }
        json!({"position": at, "visibility": "local", "sourceThreadId": THREAD,
            "sourceItemId": format!("i{at}"), "item": item})
    });
    let visible: Vec<Value> = visible.collect();
    serde_json::from_value(json!({"thread": {"id": THREAD}, "visibleTurnItems": visible})).unwrap()
}

fn asked(message: &str) -> Value {
    json!({"type": "user_message", "messageId": message, "text": "?"})
}

fn answered(text: &str) -> Value {
    json!({"type": "assistant_message", "messageId": "a", "text": text})
}

fn searched(query: &str, results: Value) -> Value {
    json!({"type": "web_search", "patterns": [query], "results": results})
}

fn called(tool: &str, input: Value, output: Value) -> Value {
    json!({"type": "dynamic_tool", "toolName": format!("mcp__t3-code__{tool}"), "input": input,
        "output": output})
}

fn with(mut item: Value, field: &str, value: Value) -> Value {
    item[field] = value;
    item
}

fn calculated(trace: Value) -> Value {
    called(
        "code_run",
        json!({"code": "print()"}),
        json!({"chatTool": trace}),
    )
}

fn trace_of(rows: Vec<Value>, memory: Option<&State>) -> Trace {
    let title = |thread: &str| (thread == "old").then(|| "Dinner\nideas".to_owned());
    Runs::of(&detail(rows)).trace("r1", memory, &[], title)
}

fn told(trace: &Trace) -> Vec<(&str, &str, bool)> {
    let steps = trace.steps.iter();
    steps
        .map(|step| (step.kind.word(), step.text.as_str(), step.undone))
        .collect()
}

fn urls(trace: &Trace) -> Vec<&str> {
    trace
        .sources
        .iter()
        .map(|source| source.url.as_str())
        .collect()
}

fn found() -> Value {
    json!([
        {"title": "One", "url": "https://www.one.example/a", "snippet": "The  first"},
        {"title": "Two", "url": "https://two.example/b"},
        {"title": "Three", "url": "https://three.example/c", "date": "2 days ago"},
    ])
}

#[test]
fn an_answer_that_only_answers_leaves_nothing() {
    let trace = trace_of(
        vec![asked("m1"), answered("Paris, see https://a.example.")],
        None,
    );
    assert!(trace.is_empty());
    assert_eq!((trace.sources_label(), trace.summary), (None, None));
    assert!(
        Runs::of(&detail(vec![]))
            .trace("r9", None, &[], |_| None)
            .is_empty()
    );
}

#[test]
fn the_sources_are_the_pages_linked_to_in_their_order_then_those_read() {
    let trace = trace_of(
        vec![
            searched("tea", found()),
            searched(
                "https://two.example/b",
                json!([{"url": "https://two.example/b", "snippet": "Text"}]),
            ),
            answered(
                "[Three](https://three.example/c/#x), then [one](https://one.example/a)\
                and [none](https://four.example/), and [three](https://three.example/c).",
            ),
        ],
        None,
    );
    let hosts: Vec<_> = trace
        .sources
        .iter()
        .map(|page| page.host.as_str())
        .collect();
    assert_eq!(hosts, ["three.example", "one.example", "two.example"]);
    let [three, one, two] = &trace.sources[..] else {
        panic!()
    };
    assert_eq!((three.cited, three.read, three.given), (true, false, true));
    assert_eq!(three.date.as_deref(), Some("2 days ago"));
    assert_eq!(one.extract.as_deref(), Some("The first"));
    assert_eq!(
        (two.title.as_str(), two.cited, two.read),
        ("Two", false, true)
    );
    assert_eq!(trace.sources_label().unwrap(), "3 sources");
}

#[test]
fn pages_neither_linked_to_nor_read_are_only_found() {
    let trace = trace_of(vec![searched("tea", found()), answered("Tea.")], None);
    assert_eq!(trace.sources.len(), 3);
    assert_eq!(trace.sources_label().unwrap(), "3 pages found");
}

/// Codex says what it looked for and what it opened, never what it was given.
#[test]
fn the_links_of_an_agent_that_does_not_say_what_it_found_count_as_not_given() {
    let trace = trace_of(
        vec![
            json!({"type": "web_search", "patterns": ["tea"]}),
            json!({"type": "web_search", "patterns": ["https://opened.example/x"]}),
            answered("See [A paper](https://linked.example/y) and `https://code.example`."),
        ],
        None,
    );
    assert_eq!(
        urls(&trace),
        ["https://linked.example/y", "https://opened.example/x"]
    );
    assert_eq!(trace.sources[0].title, "A paper");
    assert!(!trace.sources[0].given && trace.sources[1].given && trace.sources[1].read);
}

#[test]
fn plutos_own_web_tools_give_sources_too() {
    let pages = json!({"chatTool": {"pages": [{"url": "https://a.example/", "title": "A", "extract": "x"}]}});
    let rows = |tool: &str| vec![called(tool, json!({}), pages.clone()), answered("Said.")];
    let found = trace_of(rows("web_search"), None);
    assert_eq!(found.sources_label().unwrap(), "1 page found");
    let read = trace_of(rows("web_read"), None);
    assert_eq!(read.sources_label().unwrap(), "1 source");
    assert_eq!(read.sources[0].extract.as_deref(), Some("x"));
}

#[test]
fn a_dangerous_address_is_no_source() {
    let bad = json!([{"url": "javascript:alert(1)"}, {"url": "https://good.example@bad.example/"},
        {"url": 3}, {}, "x"]);
    assert!(trace_of(vec![searched("x", bad), answered("Said.")], None).is_empty());
}

#[test]
fn calculations_files_and_chats_are_told() {
    let read = json!({"threadId": "gone"});
    let trace = trace_of(
        vec![
            called("t3_thread_search", json!({"query": "dinner"}), json!({})),
            called(
                "t3_thread_read",
                json!({"threadId": "old"}),
                json!({"thread": {"threadId": "old", "title": "Was"}}),
            ),
            called(
                "t3_thread_read",
                read.clone(),
                json!({"thread": {"threadId": "gone", "title": "Then"}}),
            ),
            called("t3_thread_read", read, json!({})),
            called("t3_thread_read", json!({"threadId": THREAD}), json!({})),
            calculated(
                json!({"ran": true, "printed": "= 4.35", "files": ["/runs/a.png", "/runs/b.csv"]}),
            ),
            calculated(json!({"ran": true, "files": ["/runs/a.png"]})),
            answered("4.35"),
        ],
        None,
    );
    assert_eq!(
        told(&trace),
        [
            ("Read", "Dinner ideas", false),
            ("Read", "Then", false),
            ("Worked out", "= 4.35", false),
            ("Made", "a.png", false),
            ("Made", "b.csv", false),
        ]
    );
    assert_eq!(trace.steps[0].opens, Some(Opens::Chat("old".into())));
    assert_eq!(
        trace.steps[3].opens,
        Some(Opens::File("/runs/a.png".into()))
    );
    assert_eq!(trace.summary.unwrap(), "Read 2 older chats, made 2 files");
}

#[test]
fn chats_that_were_only_searched_are_told_so() {
    let search = called("t3_thread_search", json!({"query": "dinner"}), json!({}));
    let trace = trace_of(vec![search, answered("Nothing.")], None);
    assert_eq!(
        told(&trace),
        [("Read", "your older chats, for “dinner”", false)]
    );
}

#[test]
fn what_failed_is_told_unless_it_worked_afterwards() {
    let page = |address: &str| json!({"type": "web_search", "patterns": [address]});
    let trace = trace_of(
        vec![
            with(
                page("https://www.paid.example/x"),
                "status",
                json!("failed"),
            ),
            with(page("https://slow.example/"), "status", json!("failed")),
            page("https://slow.example/"),
            with(page("tea"), "status", json!("failed")),
            called(
                "web_read",
                json!({"url": "https://b.example/"}),
                json!({"isError": true}),
            ),
            calculated(json!({"ran": false})),
            with(
                called("code_run", json!({}), json!({})),
                "status",
                json!("declined"),
            ),
            json!({"type": "dynamic_tool", "toolName": "github.list", "status": "failed"}),
            json!({"type": "command_execution", "status": "failed"}),
            answered("Sorry."),
        ],
        None,
    );
    assert_eq!(
        told(&trace),
        [
            ("Missed", "A page of paid.example could not be read", false),
            ("Missed", "A search of the web failed", false),
            ("Missed", "A page of b.example could not be read", false),
            ("Missed", "A calculation failed", false),
            ("Missed", "github.list failed", false),
        ]
    );
    assert_eq!(trace.summary.as_deref(), Some("Missed 5 things"));
    let again = vec![
        calculated(json!({"ran": false})),
        calculated(json!({"ran": true, "printed": "4"})),
        answered("4"),
    ];
    let again = trace_of(again, None);
    assert_eq!(told(&again), [("Worked out", "4", false)]);
    assert_eq!(again.summary.unwrap(), "Made a calculation");
}

#[test]
fn many_steps_of_a_kind_are_counted_and_the_line_counts_them_all() {
    let files = |count: usize| {
        let files: Vec<_> = (0..count).map(|n| format!("/runs/{n}.csv")).collect();
        trace_of(vec![calculated(json!({"ran": true, "files": files}))], None)
    };
    assert_eq!(files(6).steps.len(), 6);
    let many = files(9);
    assert_eq!(many.steps.len(), 6);
    assert_eq!(many.steps[5].text, "4 more");
    assert_eq!(many.summary.unwrap(), "Made 9 files");
}

fn entry(id: &str, text: &str, origin: Value) -> Value {
    json!({"id": id, "version": 1, "text": text, "origin": origin,
        "updatedAt": "2026-12-29T10:01:30.000Z"})
}

fn learned(message: Option<&str>) -> Value {
    match message {
        Some(message) => json!({"type": "learned", "threadId": THREAD, "messageId": message}),
        None => json!({"type": "learned", "threadId": THREAD}),
    }
}

fn change(id: &str, origin: Value, before: Option<&Value>, after: Option<&Value>) -> Value {
    let mut item = json!({});
    for (side, entry) in [("before", before), ("after", after)] {
        if let Some(entry) = entry {
            item[side] = entry.clone();
        }
    }
    json!({"id": id, "at": "2026-12-29T10:01:30.000Z", "kind": "added", "origin": origin,
        "items": [item]})
}

/// The newest change first, as the server sends them.
fn memory(entries: &[Value], changes: &[Value]) -> State {
    State::read(&json!({"enabled": true, "learn": true, "entries": entries, "changes": changes}))
        .unwrap()
}

#[test]
fn the_memories_that_an_answer_names_are_told_as_they_are_now() {
    let owner = json!({"type": "owner"});
    let state = memory(
        &[entry("a", "Lives in\nLyon", owner.clone())],
        &[change(
            "1",
            owner.clone(),
            Some(&entry("b", "Has a cat", owner)),
            None,
        )],
    );
    let rows = vec![
        asked("m1"),
        answered("In Lyon.\n\n[pluto-memories]: # (a.1 b.7 unknown.2 a)"),
    ];
    let trace = trace_of(rows.clone(), Some(&state));
    assert_eq!(
        told(&trace),
        [
            ("Remembered", "Lives in Lyon", false),
            ("Remembered", "Has a cat", true)
        ]
    );
    assert_eq!(trace.steps[0].memory.as_deref(), Some("a"));
    assert_eq!(trace.steps[1].memory, None);
    assert_eq!(trace.summary.as_deref(), Some("Used your memory"));
    assert!(trace_of(rows, None).is_empty());
}

#[test]
fn what_was_kept_is_told_under_the_answer_to_the_message_behind_it() {
    let tea = entry("t", "Likes tea", learned(Some("m1")));
    let lyon = entry("l", "Lives in Lyon", learned(Some("m1")));
    let paris = entry("l", "Lives in Paris", json!({"type": "owner"}));
    let cat = entry("c", "Has a cat", json!({"type": "owner"}));
    let dog = entry("d", "Has a dog", learned(Some("m2")));
    let state = memory(
        &[tea.clone(), lyon.clone(), dog.clone()],
        &[
            change("4", learned(Some("m2")), None, Some(&dog)),
            change("3", learned(Some("m1")), Some(&cat), None),
            change("2", learned(Some("m1")), Some(&paris), Some(&lyon)),
            change("1", learned(Some("m1")), None, Some(&tea)),
        ],
    );
    let rows = vec![
        asked("m1"),
        answered("Noted.\n\n[pluto-memories]: # (t.1)"),
        with(asked("m2"), "runId", json!("r2")),
    ];
    let trace = trace_of(rows, Some(&state));
    assert_eq!(
        told(&trace),
        [
            ("Kept", "Likes tea", false),
            ("Corrected", "Lives in Lyon", false),
            ("Forgot", "Has a cat", false),
        ]
    );
    let changes: Vec<_> = trace
        .steps
        .iter()
        .map(|step| step.undo.as_deref())
        .collect();
    assert_eq!(changes, [Some("1"), Some("2"), Some("3")]);
    assert_eq!(
        trace.summary.unwrap(),
        "Kept one thing, corrected a memory, forgot one thing"
    );
}

#[test]
fn a_memory_forgotten_is_brought_back_then_forgotten_again() {
    let cat = entry("c", "Has a cat", json!({"type": "owner"}));
    let made = change("1", learned(Some("m1")), Some(&cat), None);
    let rows = || vec![asked("m1"), answered("Forgotten.")];
    let trace = trace_of(rows(), Some(&memory(&[], std::slice::from_ref(&made))));
    let step = &trace.steps[0];
    assert_eq!((step.undone, step.undo_label()), (false, "Bring back"));

    let made = with(made, "undoneBy", json!("2"));
    let undoing = change("2", json!({"type": "owner"}), None, Some(&cat));
    let state = memory(std::slice::from_ref(&cat), &[undoing, made]);
    let trace = trace_of(rows(), Some(&state));
    let step = &trace.steps[0];
    assert_eq!((step.undone, step.undo_label()), (true, "Forget again"));
    assert_eq!(step.undo.as_deref(), Some("2"));
}

#[test]
fn what_was_undone_stays_with_a_way_back() {
    let owner = json!({"type": "owner"});
    let tea = entry("t", "Likes tea", learned(Some("m1")));
    let made = with(
        change("1", learned(Some("m1")), None, Some(&tea)),
        "undoneBy",
        json!("2"),
    );
    let undoing = change("2", owner.clone(), Some(&tea), None);
    let rows = || vec![asked("m1"), answered("Noted.")];

    let trace = trace_of(rows(), Some(&memory(&[], &[undoing.clone(), made.clone()])));
    assert_eq!(told(&trace), [("Kept", "Likes tea", true)]);
    let step = &trace.steps[0];
    assert_eq!(
        (step.undo.as_deref(), step.memory.as_deref()),
        (Some("2"), None)
    );
    assert_eq!(
        trace.summary.as_deref(),
        Some("What it changed in the memory was undone")
    );

    // Brought back, it can be undone again.
    let undoing = with(undoing, "undoneBy", json!("3"));
    let back = change("3", owner.clone(), None, Some(&tea));
    let state = memory(std::slice::from_ref(&tea), &[back, undoing, made]);
    let trace = trace_of(rows(), Some(&state));
    assert_eq!(told(&trace), [("Kept", "Likes tea", false)]);
    assert_eq!(trace.steps[0].undo.as_deref(), Some("3"));

    // Forgotten or corrected by another change, this one can no longer be undone.
    let made = change("1", learned(Some("m1")), None, Some(&tea));
    let forgotten = change("4", owner.clone(), Some(&tea), None);
    let trace = trace_of(rows(), Some(&memory(&[], &[forgotten, made.clone()])));
    assert_eq!((trace.steps[0].undone, &trace.steps[0].undo), (true, &None));
    let coffee = entry("t", "Likes coffee", owner);
    let trace = trace_of(rows(), Some(&memory(&[coffee], &[made])));
    assert_eq!(told(&trace), [("Kept", "Likes coffee", false)]);
    assert_eq!(trace.steps[0].undo, None);
    assert_eq!(trace.steps[0].memory.as_deref(), Some("t"));
}

#[test]
fn what_was_kept_is_told_after_its_change_is_gone_and_without_a_message() {
    let old = entry("o", "Kept long ago", learned(Some("m1")));
    let trace = trace_of(
        vec![asked("m1"), answered("Yes.")],
        Some(&memory(&[old], &[])),
    );
    assert_eq!(told(&trace), [("Kept", "Kept long ago", false)]);
    assert_eq!(trace.steps[0].undo, None);

    // It then goes with the answer that was the last at that moment.
    let tea = entry("t", "Likes tea", learned(None));
    let state = memory(
        std::slice::from_ref(&tea),
        &[change("1", learned(None), None, Some(&tea))],
    );
    let at = |item: Value, run: &str, at: &str| {
        let item = with(item, "runId", json!(run));
        with(
            item,
            "startedAt",
            json!(format!("2026-12-29T10:0{at}:00.000Z")),
        )
    };
    let detail = detail(vec![
        at(asked("m0"), "r0", "0"),
        at(asked("m1"), "r1", "1"),
        at(asked("m2"), "r2", "2"),
    ]);
    let runs = Runs::of(&detail);
    let kept =
        ["r0", "r1", "r2"].map(|run| runs.trace(run, Some(&state), &[], |_| None).steps.len());
    assert_eq!(kept, [0, 1, 0]);
}

#[test]
fn an_undoing_that_names_itself_does_not_hang() {
    let tea = entry("t", "Likes tea", learned(Some("m1")));
    let made = with(
        change("1", learned(Some("m1")), None, Some(&tea)),
        "undoneBy",
        json!("1"),
    );
    trace_of(vec![asked("m1")], Some(&memory(&[tea], &[made])));
}

#[test]
fn a_trace_stays_while_what_it_comes_from_does() {
    let second = |text: &str| {
        with(
            with(answered(text), "runId", json!("r2")),
            "id",
            json!("two"),
        )
    };
    let mut thread = detail(vec![asked("u"), answered("One [memory](x)."), second("Tw")]);
    let from = || Known {
        memory: Some(Arc::new(memory(&[], &[]))),
        ..Known::default()
    };
    let known = from();
    let mut traces = Traces::default();
    traces.follow(&thread, &known);
    let (first, growing) = (traces.of("r1", |_| None), traces.of("r2", |_| None));
    // The second answer grows.
    let grown = TurnItem::clone(&thread.visible[2].item);
    thread.visible[2].item = Arc::new(grown);
    assert!(traces.follows(THREAD, &known));
    traces.follow(&thread, &known);
    assert!(Arc::ptr_eq(&first, &traces.of("r1", |_| None)));
    assert!(!Arc::ptr_eq(&growing, &traces.of("r2", |_| None)));
    // The memory changed.
    let since = from();
    assert!(!traces.follows(THREAD, &since) && !traces.follows("another", &known));
    traces.follow(&thread, &since);
    assert!(!Arc::ptr_eq(&first, &traces.of("r1", |_| None)));
    assert!(traces.of("gone", |_| None).is_empty());
}

#[test]
fn what_an_answer_used_is_told_where_it_was_asked_for() {
    let thread = detail(vec![asked("m1"), answered("Two.")]);
    let told = json!([{"runId": "r1", "costUsd": 0.04,
        "tokens": {"input": 900, "cached": 0, "output": 30, "isPartial": false}}]);
    let known = Known {
        usages: crate::chat_usage::read(&told).map(Arc::new),
        ..Known::default()
    };
    let mut traces = Traces::default();
    traces.follow(&thread, &Known::default());
    assert!(traces.of("r1", |_| None).is_empty());
    assert!(!traces.follows(THREAD, &known));
    traces.follow(&thread, &known);
    let trace = traces.of("r1", |_| None);
    // An answer that did nothing else has its line all the same.
    assert_eq!(trace.line().as_deref(), Some("930 tokens, about $0.04"));
    let [step] = &trace.steps[..] else {
        panic!("one step: {trace:?}");
    };
    assert_eq!((step.kind, step.kind.word()), (Kind::Used, "Used"));
    assert!(step.text.starts_with("900 tokens read, 30 written"));
}

fn researched(states: &[&str], checking: bool) -> Vec<Research> {
    let quotes = states.iter().map(
        |state| json!({"id": "q", "url": "https://one.example/", "text": "One", "state": state}),
    );
    let quotes: Vec<Value> = quotes.collect();
    crate::research::read(
        &json!([{"id": "bees", "threadId": THREAD, "revision": 1, "title": "Bees",
        "steps": ["How many?"], "state": "done", "at": "", "runIds": ["r0", "r1"],
        "report": {"at": "", "checking": checking, "quotes": quotes,
            "madeId": (!checking).then_some("published:bees")}}]),
    )
    .unwrap()
}

#[test]
fn a_research_leaves_its_report_and_what_is_left_to_do_for_its_quotes() {
    let of = |rows: &[Research], run: &str| {
        let mut thread = detail(vec![asked("m1"), answered("Done.")]);
        thread.visible.push(
            detail(vec![with(asked("m0"), "runId", json!("r0"))])
                .visible
                .remove(0),
        );
        Runs::of(&thread).trace(run, None, rows, |_| None)
    };
    let trace = of(
        &researched(&["found", "missing", "unreadable", "waits", "waits"], false),
        "r1",
    );
    assert_eq!(
        told(&trace),
        [
            (
                "Wrote",
                "Bees \u{b7} 1 of 5 quotes has its words on the page",
                false
            ),
            ("Missed", "1 quote: the words are not on the page", false),
            (
                "Missed",
                "1 quote: the page could not be read. Look again",
                false
            ),
            (
                "Missed",
                "2 quotes: the page waits for you to open it",
                false
            ),
        ]
    );
    let opens: Vec<_> = trace.steps.iter().map(|step| step.opens.clone()).collect();
    assert_eq!(
        opens,
        [
            Some(Opens::Made("published:bees".into())),
            Some(Opens::Made("published:bees".into())),
            Some(Opens::LookAgain("bees".into())),
            Some(Opens::Pages("bees".into())),
        ]
    );
    assert!(
        trace
            .summary
            .unwrap()
            .to_lowercase()
            .contains("wrote a report")
    );
    let mut unwritten = researched(&["found"], false);
    let report = unwritten[0].report.as_mut().unwrap();
    (report.made, report.unwritten) = (None, true);
    let steps = of(&unwritten, "r1").steps;
    let opens: Vec<_> = steps.into_iter().map(|step| step.opens).collect();
    assert_eq!(opens, [None, Some(Opens::LookAgain("bees".into()))]);
    // Nothing is said of the quotes before the server looked for all of them, nor under the runs
    // that came before the last.
    let checking = of(&researched(&["found", "checking"], true), "r1");
    assert_eq!(told(&checking), [("Wrote", "Bees", false)]);
    assert_eq!(checking.steps[0].opens, None);
    assert!(of(&researched(&["found"], false), "r0").steps.is_empty());
}

#[test]
fn what_a_research_looked_at_is_counted_over_its_runs() {
    let search = |id: &str, patterns: Value| {
        json!({"id": id, "runId": "r1", "ordinal": 1, "type": "web_search", "status": "completed",
            "title": "", "startedAt": null, "completedAt": null, "updatedAt": "",
            "patterns": patterns})
    };
    let thread = detail(vec![
        search("a", json!(["bees in winter"])),
        search("b", json!(["https://one.example/bees"])),
        called("web_search", json!({}), json!({})),
        called("web_read", json!({}), json!({})),
        called("code_run", json!({}), json!({})),
    ]);
    let of = |run: &str| looked(&thread, &[run.to_owned()]);
    assert_eq!(
        of("r1"),
        Looked {
            searches: 2,
            pages: 2
        }
    );
    assert_eq!(of("r2"), Looked::default());
}

/// A reading of a document, as the server leaves it, with the pages read from their pictures.
fn document(path: &str, first: u64, last: u64, pictures: impl IntoIterator<Item = u64>) -> Value {
    let pictures: Vec<u64> = pictures.into_iter().collect();
    called(
        "document_read",
        json!({"path": path}),
        json!({"chatTool": {"read": {"first": first, "last": last, "fromPictures": pictures}}}),
    )
}

#[test]
fn a_document_is_told_by_the_name_that_its_owner_gave_it() {
    let sent = "/server/userdata/attachments/chat-1-pdf.pdf";
    let attached = with(
        asked("m"),
        "attachments",
        json!([{"type": "file", "id": "chat-1-pdf", "name": "Lease 2024.pdf"}, {"id": 3}]),
    );
    // Attached in an earlier message.
    let trace = trace_of(
        vec![
            with(attached, "runId", json!("r0")),
            document(sent, 1, 12, 1..=12),
            document(sent, 13, 20, 14..=20),
            // Read again.
            document(sent, 13, 20, 14..=20),
            document("files/rules.pdf", 9, 10, []),
            // The same file, by its whole path.
            document("/server/chats/work/files/rules.pdf", 4, 4, [4]),
            document("./files/rules.pdf", 4, 4, [4]),
            document("files/old/files/rules.pdf", 1, 1, []),
            document("/server/userdata/attachments/other-2-pdf.pdf", 1, 1, [1]),
            answered("So."),
        ],
        None,
    );
    let read = |text| ("Read", text, false);
    assert_eq!(
        told(&trace),
        [
            read("Lease 2024.pdf, pages 1\u{2013}20, 19 of them from their pictures"),
            read("rules.pdf, pages 4, 9\u{2013}10, 1 of them from its picture"),
            read("rules.pdf, page 1"),
            read("a document, page 1, from its picture"),
        ]
    );
    assert_eq!(trace.line().as_deref(), Some("Read 4 documents"));
}

#[test]
fn a_document_that_gave_no_page_is_not_told_as_read() {
    let sent = "files/a.pdf";
    let waited = called("document_read", json!({"path": sent}), json!({}));
    let odd = document(sent, 5, 2, []);
    let endless = document(sent, 1, u64::MAX, []);
    assert!(trace_of(vec![waited, odd, endless, answered("So.")], None).is_empty());
    // By its name alone, which leads nowhere.
    let refused = with(document("a.pdf", 1, 1, []), "status", json!("failed"));
    let trace = trace_of(vec![refused.clone(), answered("So.")], None);
    assert_eq!(
        told(&trace),
        [("Missed", "A document could not be read", false)]
    );
    // Tried again, it was read.
    let trace = trace_of(
        vec![refused, document(sent, 1, 1, []), answered("So.")],
        None,
    );
    assert_eq!(told(&trace), [("Read", "a.pdf, page 1", false)]);
}

#[test]
fn the_pages_of_a_document_that_were_missed_are_said() {
    let missing = |first: u64, last: u64, missed: &[u64]| {
        called(
            "document_read",
            json!({"path": "files/a.pdf"}),
            json!({"chatTool": {"read": {"first": first, "last": last, "fromPictures": [], "missed": missed}}}),
        )
    };
    let trace = trace_of(vec![missing(1, 1, &[1]), answered("So.")], None);
    assert_eq!(
        told(&trace),
        [("Missed", "A document could not be read", false)]
    );
    let trace = trace_of(
        vec![
            missing(1, 4, &[1, 3, 4]),
            document("files/a.pdf", 1, 1, [1]),
            answered("So."),
        ],
        None,
    );
    assert_eq!(
        told(&trace),
        [(
            "Read",
            "a.pdf, pages 1\u{2013}2, 1 of them from its picture; 2 pages could not be read",
            false
        )]
    );
}

#[test]
fn the_passages_that_an_answer_cites_are_told_with_their_pages() {
    let sent = "chat-1-pdf.pdf";
    let passage = |page: u32, lines: &str, extract: &str| {
        json!({"document": sent, "page": page, "link": format!("{sent}#page={page}&lines={lines}"),
            "extract": extract})
    };
    let found = [
        passage(3, "4-9", "The notice is one month."),
        passage(3, "10-14", "The rent is due."),
        passage(5, "1-2", "The keys."),
        passage(7, "1-2", "The keys."),
        json!({"document": "files/notes.md", "extract": "Ask for the keys."}),
        json!({"document": "files/notes.md"}),
    ];
    let search = || {
        called(
            "document_search",
            json!({"query": "notice"}),
            json!({"chatTool": {"found": found}}),
        )
    };
    let attached = || {
        let files = json!([{"id": "chat-1-pdf", "name": "Lease.pdf"}]);
        with(asked("m"), "attachments", files)
    };
    let of = |answer: &str| {
        let trace = trace_of(vec![attached(), search(), search(), answered(answer)], None);
        let texts: Vec<_> = trace.steps.iter().map(|step| step.text.clone()).collect();
        (texts, trace)
    };
    let notice = "Lease.pdf, page 3: \u{201c}The notice is one month.\u{201d}";
    let rent = "Lease.pdf, page 3: \u{201c}The rent is due.\u{201d}";
    let (texts, trace) = of("One month, see [page 3](chat-1-pdf.pdf#page=3&lines=4-9).");
    assert_eq!(texts, [notice]);
    assert_eq!(trace.line().as_deref(), Some("Found a passage"));
    let opens = document_links::place_link("chat-1-pdf.pdf#page=3&lines=4-9").map(Opens::Place);
    assert_eq!(trace.steps[0].opens, opens);
    // Without its lines, or by its whole path.
    let (texts, _) = of("See [page 3](/srv/attachments/chat-1-pdf.pdf#page=3).");
    assert_eq!(texts, [notice, rent]);
    // The same words stand on two pages: the one that is cited shows.
    let (_, trace) = of("See [page 7](chat-1-pdf.pdf#page=7).");
    let opens = document_links::place_link("chat-1-pdf.pdf#page=7&lines=1-2").map(Opens::Place);
    assert_eq!(trace.steps.len(), 1);
    assert_eq!(trace.steps[0].opens, opens);
    // It cites none: what was found, once each. Only a PDF has a page to show.
    let (texts, trace) = of("One month.");
    assert_eq!(texts.len(), 5);
    assert_eq!(texts[4], "notes.md: \u{201c}Ask for the keys.\u{201d}");
    assert_eq!(trace.steps[4].opens, None);
    assert_eq!(trace.line().as_deref(), Some("Found 5 passages"));

    let failed = with(search(), "status", json!("failed"));
    let trace = trace_of(vec![failed, answered("So.")], None);
    let missed = "The documents could not be searched";
    assert_eq!(told(&trace), [("Missed", missed, false)]);
}

#[test]
fn a_recording_is_told_by_its_minutes_and_a_cited_moment_by_its_passage() {
    let read = called(
        "document_read",
        json!({"path": "files/talk.mp3"}),
        json!({"chatTool": {"read": {"first": 1, "last": 4, "fromPictures": [], "missed": [2]}}}),
    );
    let trace = trace_of(vec![read, answered("So.")], None);
    let minutes = "talk.mp3, minutes 1, 3\u{2013}4; 1 minute could not be read";
    assert_eq!(told(&trace), [("Read", minutes, false)]);

    let passage = |t: &str, extract: &str| {
        let link = format!("files/talk.mp3#t={t}");
        json!({"document": "files/talk.mp3", "link": link, "extract": extract})
    };
    let found = [
        passage("1:05,1:40", "[1:05] The refund."),
        passage("3:10,3:30", "[3:10] The notice."),
    ];
    let search = called(
        "document_search",
        json!({"query": "refund"}),
        json!({"chatTool": {"found": found}}),
    );
    // The agent names the sentence, inside of the passage.
    let answer = answered("In May, at [1:21](files/talk.mp3#t=1:21).");
    let trace = trace_of(vec![search, answer], None);
    let refund = "talk.mp3: \u{201c}[1:05] The refund.\u{201d}";
    assert_eq!(told(&trace), [("Found", refund, false)]);
    let opens = document_links::place_link("files/talk.mp3#t=1:05,1:40").map(Opens::Place);
    assert_eq!(trace.steps[0].opens, opens);
}
