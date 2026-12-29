//! Drives the phone's core, without its screens, against a running fixture server
//! (`scripts/fixture-server.sh`), whose Claude calls no model: connects, lists the threads, sends a
//! prompt, approves a command, answers questions, reads a turn's diff, stops a turn, comes back
//! by itself after the network is cut, has a design made when the server keeps the Library. In Chat, it
//! makes the space of the chats and a project, adds a memory there, reads what an answer did with it,
//! and finds a message again. Last, it finds what was made and restores a version. Any step that does not
//! end within 20 seconds fails.
//!
//! usage: cargo run -p pluto-ffi --example against_server -- <port> <token-file>
//!
//! Never against a real server: it starts turns.
use std::io;
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use pluto_ffi::{AnswerLine, Core, DesignChoice, Item, Listener, MemoryText, Target, ThreadView};

const PATIENCE: Duration = Duration::from_secs(20);

struct Silent;

impl Listener for Silent {
    fn changed(&self) {}
}

/// The network between the phone and the server: a relay that can be cut.
struct Wire {
    port: u16,
    cut: Arc<AtomicBool>,
    open: Arc<Mutex<Vec<TcpStream>>>,
}

impl Wire {
    fn to(server: u16) -> io::Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let wire = Self {
            port: listener.local_addr()?.port(),
            cut: Arc::default(),
            open: Arc::default(),
        };
        let (cut, open) = (wire.cut.clone(), wire.open.clone());
        std::thread::spawn(move || {
            for phone in listener.incoming().flatten() {
                if cut.load(Ordering::SeqCst) {
                    continue;
                }
                let Ok(server) = TcpStream::connect(("127.0.0.1", server)) else {
                    continue;
                };
                relay(&phone, &server);
                relay(&server, &phone);
                if let Ok(mut open) = open.lock() {
                    open.extend([phone, server]);
                }
            }
        });
        Ok(wire)
    }

    fn cut(&self) {
        self.cut.store(true, Ordering::SeqCst);
        if let Ok(mut open) = self.open.lock() {
            for stream in open.drain(..) {
                let _ = stream.shutdown(Shutdown::Both);
            }
        }
    }

    fn mend(&self) {
        self.cut.store(false, Ordering::SeqCst);
    }
}

fn relay(from: &TcpStream, to: &TcpStream) {
    if let (Ok(mut from), Ok(mut to)) = (from.try_clone(), to.try_clone()) {
        std::thread::spawn(move || {
            let _ = io::copy(&mut from, &mut to);
            let _ = to.shutdown(Shutdown::Both);
        });
    }
}

/// Waits until `look` finds something, and says how long it took.
fn until<T>(what: &str, look: impl Fn() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(found) = look() {
            println!("ok  {what} ({} ms)", start.elapsed().as_millis());
            return found;
        }
        assert!(start.elapsed() < PATIENCE, "not seen: {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Android's part in reconnecting (`CoreTimer.kt`): it waits, the core does not.
fn try_again_in_time(core: &Core) {
    if let Some(wait) = core.take_retry_wait() {
        std::thread::sleep(Duration::from_millis(wait));
        core.try_again();
    }
}

/// The text of the thread's answers.
fn answers(core: &Core, view: &ThreadView) -> String {
    let mut text = String::new();
    for item in &view.items {
        if let Item::Answer { key, .. } = item {
            for block in core.answer_blocks(key.clone()) {
                text.push_str(&format!("{block:?}\n"));
            }
        }
    }
    text
}

/// Sends `prompt` in the thread `id`, opened first.
fn say(core: &Core, id: &str, prompt: &str) {
    let sent = core.send(Target::Thread { id: id.to_owned() }, prompt.to_owned());
    assert_eq!(sent.error, None, "sending {prompt:?}");
}

fn main() {
    let mut args = std::env::args().skip(1);
    let (Some(port), Some(token)) = (args.next(), args.next()) else {
        eprintln!("usage: against_server <port> <token-file>");
        std::process::exit(2);
    };
    let port = port.parse().expect("a port");
    let token = std::fs::read_to_string(token).expect("the token's file");
    let wire = Wire::to(port).expect("a local port");
    let core = Core::new(String::new(), true, Arc::new(Silent));
    core.set_network(Some(1));

    core.connect(
        format!("http://127.0.0.1:{}", wire.port),
        token.trim().to_owned(),
        false,
    );
    until("connected", || core.online().then_some(()));
    core.set_chat(false);
    let threads = until("the threads are listed", || {
        let drawer = core.drawer(String::new());
        (!drawer.active.is_empty()).then_some(drawer.active.len())
    });
    println!("    {threads} active threads");

    // The one of the last thread, a design when this ran before, has no history of changes.
    let projects = core.projects().into_iter().map(|row| row.badge);
    let mut projects = projects.filter(|project| project.title == "T3 Code Rust");
    core.pick_project(projects.next().expect("the fixture's").project_id);
    let sent = core.send(Target::Code, "approve the first thing".to_owned());
    assert_eq!(sent.error, None);
    let id = sent.created.expect("a new thread");
    core.select(Some(id.clone()));
    let thread = || core.thread(id.clone());

    let approval = until("an approval shows", || thread().approvals.pop());
    if approval.detail.is_empty() {
        until("the approval names its command", || {
            let card = thread().approvals.pop()?;
            (!card.detail.is_empty()).then_some(())
        });
    }
    println!("    {approval:#?}");
    let approve = approval.pair.last().expect("Approve");
    core.respond(
        id.clone(),
        approval.request_id.clone(),
        approve.decision.clone(),
    );
    until("the command ran", || {
        answers(&core, &thread())
            .contains("cleaned and installed")
            .then_some(())
    });
    until("the turn ended", || (!thread().running).then_some(()));

    say(&core, &id, "ask me now");
    let card = until("the questions show", || thread().questions.pop());
    println!("    {card:#?}");
    let pick = |question: usize, option: usize| {
        let question = &card.questions[question];
        let value = question.options[option].value.clone();
        core.pick_answer(
            id.clone(),
            card.request_id.clone(),
            question.id.clone(),
            value,
        );
    };
    pick(0, 1);
    pick(1, 0);
    pick(1, 2);
    assert!(
        core.submit_answers(id.clone(), card.request_id.clone())
            .is_some()
    );
    until("the answers arrived", || {
        let text = answers(&core, &thread());
        ["blue", "server", "docs"]
            .iter()
            .all(|word| text.contains(word))
            .then_some(())
    });
    until("the turn ended", || (!thread().running).then_some(()));

    say(&core, &id, "edit the notes");
    let changes = until("the changed files show", || {
        thread().items.into_iter().find_map(|item| match item {
            Item::Answer { changes, .. } => changes,
            _ => None,
        })
    });
    println!("    {changes:?}");
    let files = until("the diff loads", || {
        core.ask_diff(id.clone(), None);
        let files = core.diff_files(core.diff(id.clone(), None).key?);
        (!files.is_empty()).then_some(files)
    });
    assert_eq!(files[0].name, "notes.md");

    say(&core, &id, "slow work");
    until("the work streams", || {
        answers(&core, &thread()).contains("Step 1").then_some(())
    });
    wire.cut();
    until("the cut is noticed", || (!core.online()).then_some(()));
    wire.mend();
    until("connected again by itself", || {
        try_again_in_time(&core);
        core.online().then_some(())
    });
    until("the work goes on", || {
        answers(&core, &thread()).contains("Step 5").then_some(())
    });
    core.stop(id.clone());
    until("the turn stopped", || (!thread().running).then_some(()));

    if core.drawer(String::new()).library {
        asks_for_a_design(&core);
    }
    chats(&core);
    finds_what_was_made(&core);
    println!("all seen");
}

/// Sends `prompt` as a new chat, once its place is ready, and waits for its answer.
fn new_chat(core: &Core, prompt: &str) -> String {
    let id = until("the chat started", || {
        core.send(Target::Chat, prompt.to_owned()).created
    });
    core.select(Some(id.clone()));
    until("the chat is answered", || {
        let view = core.thread(id.clone());
        (!view.running && !answers(core, &view).is_empty()).then_some(())
    });
    id
}

/// The line under the answer of the chat `id`.
fn answer_line(core: &Core, id: &str) -> Option<AnswerLine> {
    let mut items = core.thread(id.to_owned()).items.into_iter();
    items.find_map(|item| match item {
        Item::Answer { did, .. } => did,
        _ => None,
    })
}

/// A chat on a server that may have no space for them yet, one in a project, and what they remember.
fn chats(core: &Core) {
    core.set_chat(true);
    core.open_draft();
    let word = format!("w{}", std::process::id());
    let plain = new_chat(core, &format!("trains to {word}"));
    assert_eq!(answer_line(core, &plain), None);

    let new = core.new_chat_project(format!("Garden {word}"));
    let new = new.expect("a server with a Scratch folder");
    until("the project is made", || {
        let state = core.reply_state(new.key.clone());
        assert_eq!(state.error, None);
        state.done.then_some(())
    });
    let project = || core.chat_project(new.id.clone());
    until("the project shows", project);
    core.watch_memory();
    if core.remembered().is_none() {
        return println!("    this server keeps no memory");
    }
    until("its memories show", || project()?.memories);
    core.open_memory_text();
    let added = MemoryText::Added {
        project: Some(new.id.clone()),
    };
    core.write_memory(added, format!("Tulips of {word}"));
    until("the memory is kept", || {
        project()?.memories.filter(|memories| memories.len() == 1)
    });
    core.new_chat_in(Some(new.id.clone()));
    let chat = new_chat(core, "recall what you know");
    let line = until("a line shows under the answer", || answer_line(core, &chat));
    println!("    {}", line.text);
    let trace = core.answer_trace(chat.clone(), line.run).expect("open");
    println!("    {trace:#?}");
    assert!(trace.steps.iter().any(|step| step.text.contains(&word)));
    let text = answers(core, &core.thread(chat));
    assert!(text.contains(&word) && !text.contains("pluto-memories"));

    // Said, and in no title.
    core.search_older("said: trains".to_owned());
    let found = until("the message is found", || {
        let said = core.drawer("said: trains".to_owned()).said;
        said.into_iter().find(|row| row.id == plain)
    });
    println!("    {found:?}");
    core.select(Some(plain.clone()));
    core.show_message(plain.clone(), found.message.expect("which one"));
    until("it opens at the message", || {
        core.take_shown_message(plain.clone())
    });
}

/// The second size of a kind, with the look of a project.
fn asks_for_a_design(core: &Core) {
    core.watch_library();
    let kinds = until("the kinds are listed", || core.library().kinds);
    let website = kinds.iter().find(|kind| kind.id == "website");
    core.open_design(website.expect("a website").id.clone());
    core.choose_design(DesignChoice::Size, 1);
    core.choose_design(DesignChoice::Look, 1);
    println!("    {}", core.design().expect("the page").sentence);
    let sent = core.send(Target::Design, "a page for the release".to_owned());
    assert_eq!(sent.error, None);
    let id = until("its thread started", || core.take_design());
    core.select(Some(id.clone()));
    until("the design is answered", || {
        answers(core, &core.thread(id.clone()))
            .contains("a page for the release")
            .then_some(())
    });
}

/// The first design that has an earlier version: its picture, its page, its files, a restore.
fn finds_what_was_made(core: &Core) {
    core.show_made(true);
    if core.made().is_none() {
        return println!("    this server does not list what was made");
    }
    let rows = until("what was made is listed", || {
        let list = core.made()?;
        (!list.rows.is_empty() || list.nothing.is_some()).then_some(list.rows)
    });
    let folder = std::env::temp_dir().join(format!("pluto-made-{}", std::process::id()));
    let folder = folder.to_string_lossy().into_owned();
    let has_versions = |id: &str| {
        core.open_made(id.to_owned(), folder.clone());
        until("one is read", || {
            core.made_open().filter(|view| !view.saves.is_empty())
        });
        // They come apart, and one that has none says nothing.
        std::thread::sleep(Duration::from_millis(500));
        core.made_open()
            .is_some_and(|view| !view.versions.is_empty())
    };
    let Some(row) = rows.iter().find(|row| has_versions(&row.id)) else {
        return println!("    none has an earlier version");
    };
    println!("    {}: {}", row.title, row.about);
    let picture = row.picture.clone().expect("a design with a page has one");
    until("its picture came", || {
        core.made_picture(row.id.clone(), picture.clone())
    });
    let open = || core.made_open().expect("it is open");
    let before = open().versions.len();
    // After "Now" and the last one, which is most often the same: the one before differs, however
    // many times this has run.
    core.choose_made_version(2.min(before as u32 - 1));
    until("the version is read", || {
        (!open().saves.is_empty()).then_some(())
    });
    core.show_made_page();
    let page = until("its page has an address", || core.take_made_page());
    assert!(page.contains("/api/library/"), "{page}");
    for (place, save) in open().saves.iter().enumerate() {
        core.save_made(place as u32);
        let file = until("a file was brought", || core.take_made_file());
        let bytes = std::fs::metadata(&file.path).expect("the file").len();
        println!("    {save}: {} ({}), {bytes} bytes", file.name, file.mime);
        assert!(bytes > 0);
    }
    core.restore_made();
    until("it is restored as a new version", || {
        (open().versions.len() > before).then_some(())
    });
    core.show_made(false);
    std::fs::remove_dir_all(folder).expect("its own folder");
}
