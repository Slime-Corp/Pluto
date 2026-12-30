//! The conversation with the Bot: its page opens it, its header leads back, and nothing else in the
//! client shows that it is there.

use serde_json::{Value, json};

use super::{STREAM, WIDE, ago, asked, opened, told, usable};
use crate::app::Page;
use crate::ui::palette::View;
use crate::ui::settings_parts::testing::{Client, Sent};

const TALK: &str = "Write to it";
const TITLE: &str = "Bot of the workshop";
/// The model of each thread.
pub(super) const MODEL: &str = "opus";
const OPEN: &str = "bot.openConversation";

fn talks(paused: bool) -> Value {
    let mut state = told();
    state["talks"] = json!(true);
    state["paused"] = json!(paused);
    state
}

/// The page of a Bot that one can write to, whose thread the server lists.
fn with_a_conversation() -> Client {
    let mut client = opened(WIDE, talks(false));
    let mut config = client.app().state.config.clone();
    config["scratchWorkspaceRoot"] = json!("/srv/pluto/scratch");
    client.app().state.config = config;
    let thread = |id: &str, project: &str, title: &str| {
        json!({"id": id, "projectId": project, "title": title, "createdAt": ago(90),
            "updatedAt": ago(5), "latestUserMessageAt": ago(5),
            "modelSelection": {"instanceId": "claude", "model": MODEL}})
    };
    let shell = json!({"kind": "snapshot", "snapshot": {"snapshotSequence": 3,
        "projects": [
            {"id": "p", "title": "uwui", "workspaceRoot": "/srv/uwui"},
            {"id": "c", "title": "Chats", "workspaceRoot": "/srv/pluto/chats"},
            {"id": "b", "title": "Bot", "workspaceRoot": "/srv/pluto/bot-space"}],
        "threads": [thread("t1", "p", "Fix the build"), thread("c1", "c", "Dinner ideas"),
            thread("bot", "b", TITLE)]}});
    client.app().state.shell(&shell).expect("the shell loads");
    client.steps(3);
    client
}

pub(super) fn talking() -> Client {
    let mut client = with_a_conversation();
    client.click_named(TALK);
    let (key, input) = asked(&mut client, OPEN);
    assert_eq!(input, json!({}));
    assert!(!usable(&client, TALK), "once is enough");
    client.answer(&key, Ok(json!({"projectId": "b", "threadId": "bot"})));
    client
}

#[test]
fn its_page_opens_it_and_its_header_leads_back() {
    let mut client = talking();
    assert_eq!(client.app().page, None);
    assert_eq!(client.app().selected.as_deref(), Some("bot"));
    // Under its name, whatever the thread is called.
    assert!(
        client.shows("Bot") && !client.shows(TITLE),
        "{:?}",
        client.texts()
    );
    client.picture("conversation");
    client.click_named("Pause the Bot");
    let (key, input) = asked(&mut client, "bot.setPaused");
    assert_eq!(input, json!({"paused": true}));
    client.answer(&key, Ok(Value::Null));
    client.answer(STREAM, Ok(talks(true)));
    assert_eq!(
        client.app().bot_prompt(),
        "The Bot is paused: resume it to write to it"
    );
    assert!(usable(&client, "Resume the Bot"));
    client.picture("conversation-paused");
    client.click_named("What it follows and says");
    assert_eq!(client.app().page, Some(Page::Bot));
}

#[test]
fn no_list_nor_search_shows_it() {
    let mut client = talking();
    client.app().open_bot();
    client.steps(3);
    for chat in [false, true] {
        client.app().set_chat_mode(chat);
        client.app().open_bot();
        client.steps(3);
        assert!(!client.mentions(TITLE), "{chat}: {:?}", client.texts());
        let other = if chat {
            "Dinner ideas"
        } else {
            "Fix the build"
        };
        assert!(client.mentions(other), "{chat}: {:?}", client.texts());
        let by_use = client.app().threads_by_use();
        assert!(by_use.iter().all(|thread| thread.id != "bot"), "{chat}");
    }
    let app = client.app();
    assert!(app.threads_named("workshop").is_empty());
    assert_eq!(app.searched_projects(), ["c"]);
}

/// Another mode does not come back to it, and it has no versions, side chats nor images.
#[test]
fn it_is_no_ordinary_chat() {
    let mut client = talking();
    let app = client.app();
    app.chat_mode.image = true;
    app.chat_mode.research = true;
    assert!(!app.image_on(false) && !app.research_on(false));
    assert!(!app.side_chat_offered());
    assert!(app.side_chat_blocked().is_some());
    assert_eq!(app.chat_family("bot"), ["bot"]);
    app.set_chat_mode(true);
    app.set_chat_mode(false);
    assert_ne!(client.app().selected.as_deref(), Some("bot"));
}

/// A new thread asked for while it is open goes where one's own threads are, never beside it.
#[test]
fn a_new_thread_never_starts_in_its_folder() {
    for asked in [None, Some("b".to_owned())] {
        let mut client = talking();
        client.app().start_draft(asked);
        let project = client.app().draft_project().map(|project| project.id);
        assert_eq!(project.as_deref(), Some("p"));
    }
    let mut client = talking();
    client.app().toggle_palette(View::Root);
    client.steps(3);
    assert!(!client.shows("New thread in Bot"), "{:?}", client.texts());
    let offered = client.app().pickable_projects().len();
    assert_eq!(offered, 2, "the project and the chats");
}

#[test]
fn neither_the_recent_threads_nor_the_keys_lead_to_it() {
    let mut client = talking();
    client.app().select_thread(Some("t1".into()));
    client.app().select_thread(Some("c1".into()));
    client.steps(3);
    let (recent, _) = client.app().recent_order();
    assert!(recent.contains(&"t1".to_owned()), "{recent:?}");
    assert!(!recent.contains(&"bot".to_owned()), "{recent:?}");
    let ordered = client.app().ordered_sidebar_threads();
    assert!(ordered.contains(&"c1".to_owned()), "{ordered:?}");
    assert!(!ordered.contains(&"bot".to_owned()), "{ordered:?}");
}

/// Whoever has only written to the Bot still has no project.
#[test]
fn it_is_no_project_of_ones_own() {
    let mut client = with_a_conversation();
    let shell = json!({"kind": "snapshot", "snapshot": {"snapshotSequence": 4,
        "projects": [{"id": "b", "title": "Bot", "workspaceRoot": "/srv/pluto/bot-space"}],
        "threads": []}});
    client.app().state.shell(&shell).expect("the shell loads");
    client.steps(3);
    assert!(client.shows("No projects yet"), "{:?}", client.texts());
}

#[test]
fn it_does_not_open_over_what_the_owner_went_to() {
    let mut client = with_a_conversation();
    client.click_named(TALK);
    let (key, _) = asked(&mut client, OPEN);
    client.app().select_thread(Some("t1".into()));
    client.answer(&key, Ok(json!({"projectId": "b", "threadId": "bot"})));
    assert_eq!(client.app().selected.as_deref(), Some("t1"));
}

#[test]
fn what_stops_it_is_said_and_an_older_server_offers_none() {
    let mut client = with_a_conversation();
    client.click_named(TALK);
    let (key, _) = asked(&mut client, OPEN);
    client.answer(&key, Err("No agent of yours can be the Bot."));
    let toast = client.app().toasts.newest().expect("a notice");
    assert_eq!(toast.title, "Could not open the conversation with the Bot");
    assert_eq!(
        toast.description.as_deref(),
        Some("No agent of yours can be the Bot.")
    );
    assert!(usable(&client, TALK));
    let mut client = opened(WIDE, told());
    assert!(!client.has_named(TALK));
    assert_eq!(client.sent(), Vec::<Sent>::new());
}
