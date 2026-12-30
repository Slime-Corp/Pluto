//! The moment of a recording that an answer cites opens over the window, and its sound is heard
//! when the owner asks for it.

use super::*;
use crate::ui::read_aloud::testing::{Machine, until};

const LINK: &str = "talk-1-mp3.mp3#t=12:34,12:50";

fn cited() -> Desk {
    let mut asked = said("k", "r1", "u1", "When does the refund come?");
    asked["attachments"] = json!([{"type": "file", "id": "talk-1-mp3", "name": "Talk.mp3"}]);
    let answer = said("k", "r1", "a1", &format!("[12:34]({LINK})"));
    let mut desk = again::on(vec![asked, answer]);
    desk.app().state.config["environment"]["capabilities"]["chatsRecordingMoment"] = json!(true);
    desk.steps(3);
    desk.sent();
    desk
}

/// Presses the link, and gives the key of what the server was asked.
fn press(desk: &mut Desk) -> String {
    answer_traces::press_text(desk, "12:34");
    let mut requests = desk.requests();
    requests.retain(|(_, method, _)| *method == "chats.recordingMoment");
    assert_eq!(requests.len(), 1, "{requests:?}");
    let (key, _, payload) = requests.remove(0);
    let expected = json!({"threadId": "k", "path": "talk-1-mp3.mp3", "from": 754, "to": 770});
    assert_eq!(payload, expected);
    key
}

fn given(desk: &mut Desk, key: String, mp3: &[u8]) {
    use base64::Engine;
    let data = base64::engine::general_purpose::STANDARD.encode(mp3);
    let lines = json!([
        {"at": 741.2, "text": "Any question?", "cited": false},
        {"at": 754.1, "text": "The refund comes in May.", "cited": true},
    ]);
    let sound = json!({"type": "audio/mpeg", "data": data, "from": 752});
    let answer = json!({"lines": lines, "sound": sound});
    desk.receive(Event::Data(Route::Rpc(key), answer));
    desk.steps(3);
}

#[test]
fn a_moment_shows_what_is_said_and_plays_only_when_asked() {
    let mut desk = cited();
    let machine = Machine::new("moment");
    desk.app().read_aloud.play_with(&machine);
    let key = press(&mut desk);
    assert!(desk.shows("Opening Talk.mp3, 12:34"), "{:?}", desk.texts());
    // As samples, a second and a half.
    given(&mut desk, key, &[7; 60_000]);
    for shown in [
        "Talk.mp3, 12:34",
        "12:21",
        "Any question?",
        "The refund comes in May.",
    ] {
        assert!(desk.shows(shown), "{shown}: {:?}", desk.texts());
    }
    assert_eq!(machine.programs(), (0, 0), "no sound starts by itself");

    answer_traces::press_text(&mut desk, "Listen");
    until("its sound", || !machine.heard().is_empty());
    desk.steps(2);
    answer_traces::press_text(&mut desk, "Stop");
    until("the silence", || machine.programs().1 == 0);
    desk.steps(2);

    answer_traces::press_text(&mut desk, "Listen");
    until("its end", || {
        desk.steps(1);
        desk.shows("Listen")
    });
    assert!(machine.heard().len() >= 60_000);

    // Closed, it says no more.
    answer_traces::press_text(&mut desk, "Listen");
    until("its sound again", || machine.programs().1 > 0);
    answer_traces::press_text(&mut desk, "Close");
    until("the silence", || machine.programs().1 == 0);
    desk.steps(2);
    assert!(!desk.shows("Any question?"));
}

#[test]
fn a_moment_goes_with_its_sound_when_its_chat_is_left() {
    type Leave = fn(&mut Desk);
    let ways: [(&str, Leave); 3] = [
        ("another chat", |desk| desk.app().select_thread(None)),
        ("the settings", |desk| desk.app().settings_page = Some(0)),
        ("another server", |desk| desk.app().forget_server()),
    ];
    for (way, leave) in ways {
        let mut desk = cited();
        let machine = Machine::new("left");
        desk.app().read_aloud.play_with(&machine);
        let key = press(&mut desk);
        // As samples, longer than the test.
        given(&mut desk, key, &[7; 4_000_000]);
        answer_traces::press_text(&mut desk, "Listen");
        until("its sound", || machine.programs().1 > 0);
        leave(&mut desk);
        desk.steps(2);
        until(way, || machine.programs().1 == 0);
        assert!(!desk.shows("Any question?"), "{way}");
    }
}

#[test]
fn a_moment_covers_no_other_chat_and_says_why_it_cannot_be_shown() {
    let mut desk = cited();
    let key = press(&mut desk);
    let why = "This recording is no longer in the chat.";
    desk.receive(Event::Failed(Route::Rpc(key), why.into()));
    desk.steps(3);
    assert!(desk.shows("This moment cannot be shown"));
    assert!(desk.shows(why), "{:?}", desk.texts());
    let key = press(&mut desk);
    desk.app().select_thread(None);
    given(&mut desk, key, &[7; 100]);
    assert!(!desk.shows("Any question?"));
}
