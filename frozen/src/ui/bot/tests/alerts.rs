//! What the desktop is asked to tell, rule by rule: one event, one alert.

use std::time::Duration;

use eframe::egui::{Context, RawInput, ViewportId};
use egui_kittest::Harness;
use pluto_core::bot::teller::{GRACE, Opens};
use serde_json::{Value, json};

use super::STREAM;
use crate::app::{App, Page, offline_harness};
use crate::ui::thread_notifications::{Alert, News};
use crate::ui::toasts;

/// Pluto in front of the user, or behind another window.
const FRONT: bool = true;
const BEHIND: bool = false;

/// A client whose frames are never drawn, which would start the desktop's own program: it only
/// gives what the desktop would be asked.
struct Desk {
    harness: Harness<'static, App>,
    /// The window that asks: `harness` draws none.
    ctx: Context,
    threads: Vec<Value>,
    notices: Vec<Value>,
    read_through: u64,
    /// The server's.
    settings: Value,
    sequence: u32,
    /// How long after the last frame the next one is due, if it is.
    next_frame: Option<Duration>,
}

impl Desk {
    /// Nothing was said yet; the threads "a" and "b" are at work.
    fn new(mode: Value, in_app: bool) -> Self {
        let thread = |id: &str| {
            json!({"id": id, "projectId": "p", "title": format!("Thread {id}"),
                "status": "running", "createdAt": "2026-12-01T10:00:00Z",
                "updatedAt": "2026-12-01T10:00:00Z", "latestRunId": "r",
                "latestRunCompletedAt": null})
        };
        let mut desk = Self {
            harness: offline_harness(),
            ctx: Context::default(),
            threads: vec![thread("a"), thread("b")],
            notices: Vec::new(),
            read_through: 0,
            settings: json!({}),
            sequence: 0,
            next_frame: None,
        };
        let app = desk.app();
        app.client_settings["notificationMode"] = mode;
        app.client_settings["inAppNotificationsEnabled"] = json!(in_app);
        desk.threads_come();
        // A new window draws a few frames by itself.
        for _ in 0..3 {
            assert_eq!(desk.told(FRONT, 0.0), [""; 0], "a first look tells nothing");
        }
        desk
    }

    fn app(&mut self) -> &mut App {
        self.harness.state_mut()
    }

    /// The server sends its threads again.
    fn threads_come(&mut self) {
        self.sequence += 1;
        let config = json!({"type": "snapshot", "config": {"settings": self.settings,
            "providers": [],
            "environment": {"environmentId": "e", "capabilities": {"bot": true}}}});
        let shell = json!({"kind": "snapshot", "snapshot": {"snapshotSequence": self.sequence,
            "projects": [{"id": "p", "title": "App", "workspaceRoot": "/srv/app"},
                {"id": "q", "title": "Other", "workspaceRoot": "/srv/other"}],
            "threads": self.threads}});
        let app = self.app();
        app.load_offline(&config, &shell).expect("the shell loads");
    }

    fn thread(&mut self, id: &str) -> &mut Value {
        let row = self.threads.iter_mut().find(|row| row["id"] == id);
        row.expect("the thread")
    }

    /// The run of the thread `id` ends, and the list of threads says so.
    fn finishes(&mut self, id: &str) {
        let row = self.thread(id);
        row["status"] = json!("completed");
        row["latestRunCompletedAt"] = json!("2026-12-01T10:05:00Z");
        self.threads_come();
    }

    /// The Bot says something of `kind`: a thread by its id (this client does not know
    /// "elsewhere"), a web page, a failure.
    fn says(&mut self, kind: &str) {
        let seq = self.notices.len() + 1;
        let mut notice = json!({"id": format!("n{seq}"), "seq": seq, "at": super::ago(1),
            "kind": kind, "title": format!("Title {seq}"), "text": format!("Text {seq}"),
            "bad": kind == "tests"});
        if matches!(kind, "a" | "b" | "elsewhere") {
            notice["kind"] = json!("thread");
            notice["threadId"] = json!(kind);
        }
        self.notices.push(notice);
    }

    /// The server sends the Bot's state again.
    fn state_comes(&mut self) {
        let state = json!({"notices": self.notices, "readThrough": self.read_through});
        self.app().bot_result(STREAM, &Ok(state));
    }

    /// What the desktop is asked by the frame at `time`, in seconds.
    fn asked(&mut self, focused: bool, time: f64) -> Vec<(News, Alert)> {
        let mut input = RawInput {
            time: Some(time),
            ..RawInput::default()
        };
        input.viewports.entry(ViewportId::ROOT).or_default().focused = Some(focused);
        let app = self.harness.state_mut();
        let mut asked = Vec::new();
        let mut frame = self
            .ctx
            .run_ui(input, |ui| asked.extend(app.desktop_alerts(ui.ctx())));
        frame.textures_delta.clear();
        let delay = frame.viewport_output[&ViewportId::ROOT].repaint_delay;
        self.next_frame = (delay < Duration::MAX).then_some(delay);
        asked
    }

    /// How many times it is asked to tell of the thread `id`, by the frames at `times`.
    fn told_of(&mut self, id: &str, times: &[f64]) -> usize {
        let of_it = Opens::Thread(id.to_owned());
        let mut count = 0;
        for time in times {
            let asked = self.asked(BEHIND, *time);
            count += asked.iter().filter(|(news, _)| news.opens == of_it).count();
        }
        count
    }

    /// The titles of what it is asked.
    fn told(&mut self, focused: bool, time: f64) -> Vec<String> {
        let asked = self.asked(focused, time).into_iter();
        asked.map(|(news, _)| news.title).collect()
    }

    fn toasts(&self) -> Vec<&str> {
        self.harness.state().toasts.titles()
    }
}

fn notifications() -> Desk {
    Desk::new(json!("notifications"), false)
}

/// The modes are the threads' own (`thread_notifications`).
#[test]
fn a_notice_is_told_as_the_mode_says() {
    let read = |lasting, sound| Some(Alert { lasting, sound });
    for (mode, kind, wanted) in [
        ("off", "page", None),
        ("notifications", "page", read(true, None)),
        ("sound", "page", read(false, Some("complete"))),
        (
            "notifications-and-sound",
            "page",
            read(true, Some("complete")),
        ),
        // What went wrong is heard as what needs the user.
        (
            "notifications-and-sound",
            "tests",
            read(true, Some("window-attention")),
        ),
    ] {
        for focused in [FRONT, BEHIND] {
            let mut desk = Desk::new(json!(mode), false);
            desk.says(kind);
            desk.state_comes();
            let asked = desk.asked(focused, 1.0);
            let alerts: Vec<Alert> = asked.iter().map(|(_, alert)| *alert).collect();
            assert_eq!(alerts, Vec::from_iter(wanted), "{mode}, {kind}");
            for (news, _) in asked {
                let words = (news.title.as_str(), news.body.as_str());
                assert_eq!((words, news.opens), (("Title 1", "Text 1"), Opens::Bot));
            }
            assert_eq!(desk.toasts(), [""; 0]);
            assert_eq!(desk.told(focused, 2.0), [""; 0], "once");
        }
    }
}

/// Pluto in front shows a toast by itself, when the owner has them.
#[test]
fn a_toast_stands_for_the_notification_while_pluto_is_in_front() {
    let mut desk = Desk::new(json!("notifications"), true);
    desk.says("tests");
    desk.state_comes();
    assert_eq!(desk.told(FRONT, 1.0), [""; 0]);
    assert_eq!(desk.toasts(), ["Title 1"]);
    let toast = desk.app().toasts.newest().expect("the toast").clone();
    let opens = Some((
        "Open the Bot".to_owned(),
        toasts::Action::OpenAlert(Opens::Bot),
    ));
    assert_eq!((toast.kind, toast.action), (toasts::Kind::Warning, opens));
    assert_eq!(toast.description.as_deref(), Some("Text 1"));
    desk.says("page");
    desk.state_comes();
    assert_eq!(desk.told(BEHIND, 2.0), ["Title 2"]);
    assert_eq!(desk.toasts(), ["Title 1"], "behind, the desktop says it");
}

#[test]
fn what_was_said_while_off_is_not_told_once_it_is_on() {
    let mut desk = Desk::new(json!("off"), false);
    desk.says("page");
    desk.says("price");
    desk.state_comes();
    assert_eq!(desk.told(BEHIND, 1.0), [""; 0]);
    desk.app().client_settings["notificationMode"] = json!("notifications");
    assert_eq!(desk.told(BEHIND, 2.0), [""; 0]);
    desk.says("page");
    desk.state_comes();
    assert_eq!(desk.told(BEHIND, 3.0), ["Title 3"]);
}

#[test]
fn what_is_unread_at_the_start_makes_one_alert() {
    let mut desk = notifications();
    for kind in ["page", "price", "release", "tests", "reminder"] {
        desk.says(kind);
    }
    desk.read_through = 1;
    desk.state_comes();
    let asked = desk.asked(BEHIND, 1.0);
    let [(news, _)] = &asked[..] else {
        panic!("{asked:?}")
    };
    assert_eq!(news.title, "The Bot has 4 things to tell you");
    assert_eq!(news.body, "Title 5\nTitle 4\nTitle 3\nand 1 more");
    assert_eq!(news.opens, Opens::Bot);
    assert_eq!(news.sound, "window-attention", "one of them went wrong");
    assert_eq!(desk.told(BEHIND, 2.0), [""; 0]);
}

#[test]
fn several_that_come_together_make_one_alert() {
    let mut desk = notifications();
    desk.says("page");
    desk.state_comes();
    assert_eq!(desk.told(BEHIND, 1.0), ["Title 1"]);
    desk.says("page");
    desk.says("release");
    desk.state_comes();
    assert_eq!(desk.told(BEHIND, 2.0), ["The Bot has 2 things to tell you"]);
    // The state comes again whole at every change.
    desk.state_comes();
    assert_eq!(desk.told(BEHIND, 3.0), [""; 0]);
}

/// What was told before the cut is not told again, and the old state tells nothing meanwhile.
#[test]
fn what_came_during_a_cut_makes_one_alert() {
    let mut desk = notifications();
    desk.says("page");
    desk.state_comes();
    assert_eq!(desk.told(BEHIND, 1.0), ["Title 1"]);
    desk.says("page");
    desk.state_comes();
    desk.app().bot_lost();
    assert_eq!(desk.told(BEHIND, 2.0), [""; 0], "it may be read elsewhere");
    desk.says("price");
    desk.says("release");
    desk.state_comes();
    assert_eq!(
        desk.told(BEHIND, 90.0),
        ["The Bot has 3 things to tell you"]
    );
}

#[test]
fn what_was_read_elsewhere_is_not_told() {
    let mut desk = notifications();
    desk.says("page");
    desk.says("page");
    desk.read_through = 2;
    desk.state_comes();
    assert_eq!(desk.told(BEHIND, 1.0), [""; 0]);
}

/// The list of threads and the Bot's state come in any order: the client tells it once.
#[test]
fn a_thread_that_this_client_tells_is_told_once() {
    // The thread's end, then what the Bot says of it.
    let mut desk = notifications();
    desk.finishes("a");
    assert_eq!(desk.told(BEHIND, 1.0), ["Thread completed"]);
    desk.says("a");
    desk.state_comes();
    assert_eq!(desk.told(BEHIND, 1.2), [""; 0]);
    assert_eq!(desk.next_frame, None, "nothing waits");
    assert_eq!(desk.told(BEHIND, 60.0), [""; 0]);

    // The other way round, and both in one frame.
    for later in [0.0, 3.0] {
        let mut desk = notifications();
        desk.says("a");
        desk.state_comes();
        if later > 0.0 {
            assert_eq!(desk.told(BEHIND, 1.0), [""; 0]);
        }
        desk.finishes("a");
        assert_eq!(desk.told(BEHIND, 1.0 + later), ["Thread completed"]);
        assert_eq!(desk.told(BEHIND, 60.0), [""; 0], "{later}");
    }

    // It is on the screen, and nothing needs to be said of it.
    let mut desk = notifications();
    desk.app().selected = Some("a".into());
    desk.finishes("a");
    desk.says("a");
    desk.state_comes();
    assert_eq!(desk.told(FRONT, 1.0), [""; 0]);
    assert_eq!(desk.told(FRONT, 60.0), [""; 0]);
}

/// The client is silent on a project that its list leaves out: the owner asked the Bot for it.
#[test]
fn a_thread_that_this_client_leaves_out_is_told_by_the_bot() {
    let mut desk = notifications();
    desk.app().project_scope = Some("q".into());
    desk.finishes("a");
    desk.says("a");
    desk.state_comes();
    assert_eq!(desk.told(BEHIND, 1.0), [""; 0]);
    let left = desk.next_frame.expect("a frame to tell it");
    assert!(left.abs_diff(GRACE) < Duration::from_millis(50), "{left:?}");
    let asked = desk.asked(BEHIND, 1.0 + GRACE.as_secs_f64());
    let [(news, _)] = &asked[..] else {
        panic!("{asked:?}")
    };
    assert_eq!(news.title, "Title 1");
    assert_eq!(news.opens, Opens::Thread("a".into()));
    assert_eq!(desk.next_frame, None, "nothing waits any more");
}

/// Whatever keeps this client quiet about a thread that is out of sight, the owner asked the Bot
/// for it: hidden by its tag, or asleep.
#[test]
fn a_thread_that_this_client_keeps_quiet_about_is_told_by_the_bot() {
    let hidden: fn(&mut Desk) = |desk| {
        desk.settings = json!({"hideTaggedThreads": true, "hiddenThreadTags": ["later"]});
        desk.thread("a")["tags"] = json!(["later"]);
    };
    let asleep: fn(&mut Desk) = |desk| {
        desk.thread("a")["snoozedAt"] = json!("2026-12-01T10:02:00Z");
        desk.thread("a")["snoozedUntil"] = json!("2126-12-01T10:02:00Z");
    };
    for quiet in [hidden, asleep] {
        let mut desk = notifications();
        quiet(&mut desk);
        desk.finishes("a");
        desk.says("a");
        desk.state_comes();
        assert_eq!(desk.told(BEHIND, 1.0), [""; 0]);
        assert_eq!(desk.told(BEHIND, 1.0 + GRACE.as_secs_f64()), ["Title 1"]);
        // Before the eyes of the owner, it needs no word.
        let mut desk = notifications();
        quiet(&mut desk);
        desk.app().selected = Some("a".into());
        desk.finishes("a");
        desk.says("a");
        desk.state_comes();
        for time in [1.0, 8.0] {
            assert_eq!(desk.told(FRONT, time), [""; 0]);
        }
    }
}

/// The thread is before the eyes of the owner, and its project is out of the list.
#[test]
fn a_thread_in_sight_is_not_told_whatever_the_list_shows() {
    let opened = || {
        let mut desk = notifications();
        desk.app().project_scope = Some("q".into());
        desk.app().selected = Some("a".into());
        desk
    };
    let mut desk = opened();
    desk.finishes("a");
    desk.says("a");
    desk.state_comes();
    for time in [1.0, 8.0, 60.0] {
        assert_eq!(desk.told(FRONT, time), [""; 0]);
    }
    // It ended in sight, and the Bot says so once the owner has left.
    let mut desk = opened();
    desk.finishes("a");
    assert_eq!(desk.told(FRONT, 1.0), [""; 0]);
    desk.says("a");
    desk.state_comes();
    assert_eq!(desk.told_of("a", &[1.2, 8.0, 60.0]), 0);
    // The Bot alone has something to say of it, and says it no later.
    let mut desk = opened();
    desk.says("a");
    desk.state_comes();
    assert_eq!(desk.told(FRONT, 1.0), [""; 0]);
    assert_eq!(desk.told_of("a", &[1.2, 8.0, 60.0]), 0);
    // Behind another window, nobody looks at it.
    let mut desk = opened();
    desk.finishes("a");
    desk.says("a");
    desk.state_comes();
    assert_eq!(desk.told_of("a", &[1.0, 8.0, 60.0]), 1);
}

/// A second thread's notice does not have what is left of the first one's wait.
#[test]
fn each_threads_notice_waits_its_own_time() {
    let mut desk = notifications();
    desk.says("elsewhere");
    desk.state_comes();
    assert_eq!(desk.told(BEHIND, 1.0), [""; 0]);
    // Its end was begun by a monitor: the client itself tells it five seconds later.
    desk.thread("b")["latestRunBackgroundWake"] = json!(true);
    desk.finishes("b");
    desk.says("b");
    desk.state_comes();
    let mut told = Vec::new();
    for time in [4.0, 7.0, 7.1, 9.0, 9.1, 13.0, 30.0] {
        told.extend(desk.told(BEHIND, time));
    }
    assert_eq!(told, ["Title 1", "Thread completed"]);
}

/// The frame that tells one asks for the one that tells the next.
#[test]
fn a_notice_that_still_waits_has_its_frame() {
    let mut desk = notifications();
    desk.says("elsewhere");
    desk.state_comes();
    assert_eq!(desk.told(BEHIND, 1.0), [""; 0]);
    desk.says("a");
    desk.state_comes();
    assert_eq!(desk.told(BEHIND, 4.0), [""; 0]);
    let left = |desk: &Desk| desk.next_frame.expect("a frame to tell it").as_secs_f64();
    assert!((left(&desk) - 3.0).abs() < 0.05, "{}", left(&desk));
    assert_eq!(desk.told(BEHIND, 7.0), ["Title 1"]);
    assert!((left(&desk) - 3.0).abs() < 0.05, "{}", left(&desk));
    assert_eq!(desk.told(BEHIND, 10.0), ["Title 2"]);
    assert_eq!(desk.next_frame, None);
}

/// The wait that began before a cut is a whole one after it.
#[test]
fn a_wait_starts_over_after_a_cut() {
    let cuts: [fn(&mut Desk); 2] = [
        |desk| desk.app().bot_lost(),
        // The stream alone ended.
        |desk| {
            let ended = Err("The Bot's file could not be read".to_owned());
            desk.app().bot_result(STREAM, &ended);
        },
    ];
    for cut in cuts {
        let mut desk = notifications();
        desk.says("a");
        desk.state_comes();
        assert_eq!(desk.told(BEHIND, 1.0), [""; 0]);
        cut(&mut desk);
        assert_eq!(desk.told(BEHIND, 2.0), [""; 0]);
        // The connection is back: the Bot's state comes a moment before the threads.
        desk.state_comes();
        let mut told = desk.told(BEHIND, 90.0);
        desk.finishes("a");
        told.extend(desk.told(BEHIND, 90.2));
        told.extend(desk.told(BEHIND, 120.0));
        assert_eq!(told, ["Thread completed"]);
    }
}

/// Told by the client just before a cut, and by the Bot after it, however long it lasted.
#[test]
fn what_the_client_told_before_a_cut_is_not_told_after_it() {
    let mut desk = notifications();
    desk.finishes("a");
    assert_eq!(desk.told(BEHIND, 1.0), ["Thread completed"]);
    desk.app().bot_lost();
    desk.says("a");
    desk.state_comes();
    for time in [60.0, 67.0, 80.0] {
        assert_eq!(desk.told(BEHIND, time), [""; 0]);
    }
    // What the thread did during the cut is something else.
    desk.app().bot_lost();
    desk.says("a");
    let later = chrono::Utc::now() + chrono::Duration::minutes(5);
    desk.notices[1]["at"] = json!(later.to_rfc3339());
    desk.state_comes();
    assert_eq!(desk.told_of("a", &[400.0, 407.0, 460.0]), 1);
}

/// Under the eyes of the owner, the page itself tells.
#[test]
fn the_page_in_sight_tells_nothing_more() {
    let mut desk = notifications();
    desk.app().open_bot();
    desk.says("page");
    desk.state_comes();
    assert_eq!(desk.told(FRONT, 1.0), [""; 0]);
    assert_eq!(desk.told(BEHIND, 2.0), [""; 0], "it was seen");
    desk.says("page");
    desk.state_comes();
    assert_eq!(desk.told(BEHIND, 3.0), ["Title 2"], "nobody looks");
    desk.says("page");
    desk.state_comes();
    desk.app().page = Some(Page::Workflows);
    assert_eq!(desk.told(FRONT, 4.0), ["Title 3"]);
    desk.app().page = Some(Page::Bot);
    desk.app().settings_page = Some(0);
    desk.says("page");
    desk.state_comes();
    assert_eq!(desk.told(FRONT, 5.0), ["Title 4"], "the settings cover it");
}

/// Its alerts belong to its server: the next one's start again.
#[test]
fn another_servers_bot_starts_anew() {
    let mut desk = notifications();
    desk.says("page");
    desk.says("page");
    desk.state_comes();
    assert_eq!(desk.told(BEHIND, 1.0), ["The Bot has 2 things to tell you"]);
    desk.app().bot.forget_server();
    assert_eq!(desk.told(BEHIND, 2.0), [""; 0]);
    desk.notices.clear();
    desk.says("page");
    desk.state_comes();
    assert_eq!(desk.told(BEHIND, 3.0), ["Title 1"]);
}
