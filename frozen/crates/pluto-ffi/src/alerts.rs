//! The alerts that the server pushes to this phone (`pluto_core::phone_alerts`): what each one
//! shows, the answers given from a notification, and the page that says whether they arrive.
//!
//! The push app wakes Pluto for each alert, whether or not it runs, connected or not. What it had
//! is kept in a file until the server knows it: the server can then name those that never came.
//! While alerts arrive so, no connection is kept for the notifications (`keeps_connection`).

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Local, Utc};
use pluto_core::phone_alerts::{
    Alert, Alerts, CAPABILITY, FromBot, Kind, Push, Reply, Sending, Sent, named_missing,
};
use pluto_core::spaces::Space;
use pluto_core::timeline::parse_time;
use serde_json::{Value, json};

use crate::session::Session;
use crate::store::Store;
use crate::times::{chat_time, clock_time, took};
use crate::{Core, Hub};

const FILE: &str = "alerts.json";
/// The requests of this page, by key.
const KEYS: &str = "alerts:";
const OPEN: &str = "alerts:open";
/// The same, a while after: what is still missing is named.
const OPEN_AGAIN: &str = "alerts:open-again";
/// The same, for what the page shows alone.
const REFRESH: &str = "alerts:refresh";
const REGISTER: &str = "alerts:register";
const UNREGISTER: &str = "alerts:unregister";
const TEST: &str = "alerts:test";
const CHAT: &str = "alerts:chat:";
const ANSWER: &str = "alerts:answer:";

/// How long a phone that comes back leaves to what its push app still holds.
const LATE: Duration = Duration::from_secs(30);
/// How long a test may take before the page says that it did not come.
const TEST_WAIT: Duration = Duration::from_secs(60);
/// How many alerts are remembered, so that none shows twice: as many as the server keeps.
const KEPT: usize = 500;
/// How many notifications there are at once: Android shows no more than fifty of an app, and
/// drops the next ones without a word (`Notifications.kt` takes the oldest away).
const SHOWN: usize = 40;
/// How many alerts the page lists.
const LISTED: usize = 30;

const UNREACHABLE: &str = "Not sent: this phone cannot reach the computer.";
const UNSURE: &str =
    "The computer did not confirm it: check the conversation before you answer again.";
const SIGNED_OUT: &str = "Not sent: the server signed this phone out. Open Pluto to sign in again.";
const LOCKED: &str = "Not sent: unlock the phone, then answer again.";
const TEXT_KEPT: &str = "Your text is in the conversation's composer.";

/// The address of this phone at its push service, and what encrypts for it.
#[derive(Clone, Debug, PartialEq)]
struct Endpoint {
    url: String,
    p256dh: String,
    auth: String,
}

/// An alert that this phone had.
#[derive(Clone, Debug, PartialEq)]
struct Had {
    id: u64,
    at: DateTime<Utc>,
    /// The server knows.
    told: bool,
}

/// A notification that shows.
#[derive(Clone, Debug, PartialEq)]
struct Shown {
    /// Where it stands: its thread, or what the Bot says it about (`place_of`); none for what
    /// concerns Pluto.
    place: Option<String>,
    id: u64,
}

/// Where what the Bot says shows.
fn bot_place(bot: &FromBot) -> String {
    format!("bot:{}", bot.about)
}

/// What an alert shares its notification with.
fn place_of(alert: &Alert) -> Option<String> {
    match &alert.bot {
        Some(bot) => Some(bot_place(bot)),
        None => alert.thread.clone(),
    }
}

/// What the file holds.
#[derive(Clone, Debug, PartialEq)]
struct Kept {
    /// The phone's name on the server, chosen once.
    device: String,
    endpoint: Option<Endpoint>,
    /// The server that alerts it (`environmentId`), and whether it said that it does.
    server: Option<String>,
    registered: bool,
    /// The server gives this phone no more access: what a push service still held shows no more.
    signed_out: bool,
    had: Vec<Had>,
    /// The alerts whose absence was told.
    named: Vec<u64>,
    /// The oldest first.
    shown: Vec<Shown>,
}

impl Default for Kept {
    fn default() -> Self {
        Self {
            device: uuid::Uuid::new_v4().to_string(),
            endpoint: None,
            server: None,
            registered: false,
            signed_out: false,
            had: Vec::new(),
            named: Vec::new(),
            shown: Vec::new(),
        }
    }
}

impl Kept {
    /// Forgets the alerts of the server.
    fn forget(&mut self) {
        self.had.clear();
        self.named.clear();
        self.shown.clear();
    }

    fn text(&self) -> String {
        let endpoint = self.endpoint.as_ref();
        let had = self.had.iter();
        let shown = self.shown.iter();
        json!({
            "version": 1,
            "device": self.device,
            "endpoint": endpoint
                .map(|at| json!({"url": at.url, "p256dh": at.p256dh, "auth": at.auth})),
            "server": self.server,
            "registered": self.registered,
            "signedOut": self.signed_out,
            "had": had
                .map(|had| json!({"id": had.id, "at": had.at.to_rfc3339(), "told": had.told}))
                .collect::<Vec<_>>(),
            "named": self.named,
            "shown": shown
                // Under the name that it had when only threads had one.
                .map(|shown| json!({"thread": shown.place, "id": shown.id}))
                .collect::<Vec<_>>(),
        })
        .to_string()
    }

    /// None for a file that is empty, damaged or of another version.
    fn read(text: &str) -> Option<Self> {
        let file: Value = serde_json::from_str(text).ok()?;
        (file["version"] == 1).then_some(())?;
        let text = |value: &Value| value.as_str().map(str::to_owned);
        let list = |key: &str| file[key].as_array().into_iter().flatten();
        let endpoint = &file["endpoint"];
        Some(Self {
            device: text(&file["device"])?,
            endpoint: text(&endpoint["url"]).and_then(|url| {
                Some(Endpoint {
                    url,
                    p256dh: text(&endpoint["p256dh"])?,
                    auth: text(&endpoint["auth"])?,
                })
            }),
            server: text(&file["server"]),
            registered: file["registered"] == true,
            signed_out: file["signedOut"] == true,
            had: list("had")
                .filter_map(|had| {
                    Some(Had {
                        id: had["id"].as_u64()?,
                        at: parse_time(had["at"].as_str()?)?,
                        told: had["told"] == true,
                    })
                })
                .collect(),
            named: list("named").filter_map(Value::as_u64).collect(),
            shown: list("shown")
                .filter_map(|shown| {
                    Some(Shown {
                        place: text(&shown["thread"]),
                        id: shown["id"].as_u64()?,
                    })
                })
                .collect(),
        })
    }
}

/// An answer on its way.
struct Answering {
    answer: AlertAnswer,
    /// It left at least once: the server may have it.
    left: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Test {
    Asked,
    /// Sent by the server, under this number.
    Sent(u64),
    Came(u64),
    Late,
}

pub struct PhoneAlerts {
    kept: Kept,
    store: Store,
    /// What the server last said; none before.
    state: Option<Alerts>,
    /// Why alerts are off or do not come, by this phone or by the server's refusal.
    problem: Option<String>,
    test: Option<Test>,
    /// Tests asked since the start: a wait knows whether it is the last one's.
    tests: u64,
    answering: Vec<Answering>,
    ended: Vec<AnswerEnd>,
    /// What the Bot's notifications posted over the app say, which go once it is read there: one for
    /// each place, its newest.
    over_app: Vec<FromBot>,
}

/// A notification to post for an alert.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct AlertNotice {
    pub id: u64,
    /// The alerts of the same place replace each other; none for a test and what concerns Pluto.
    pub place: Option<String>,
    /// The conversation it opens.
    pub thread_id: Option<String>,
    /// The Bot's name, when it is the Bot that says it. Without a conversation, its page opens.
    pub bot: Option<String>,
    pub title: String,
    /// "Waits for your approval to run a command".
    pub say: String,
    /// The single line of a folded notification: `say`, or what a yes would allow, since its
    /// button shows there too.
    pub folded: String,
    /// The command, the question or the last lines of the answer.
    pub text: Option<String>,
    /// All that shows while the phone is locked.
    pub locked: String,
    /// It waits for the owner, rather than done.
    pub attention: bool,
    pub approve: bool,
    pub decline: bool,
    /// What the field of a typed answer says; none when none is taken.
    pub reply: Option<String>,
    /// A typed answer also declines.
    pub reply_declines: bool,
}

/// What a push changes on the phone.
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum PushShown {
    Post {
        notice: Box<AlertNotice>,
    },
    /// The notification of this place no longer has to show.
    Cancel {
        place: Option<String>,
    },
    Nothing,
}

/// An answer given from a notification.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct AlertAnswer {
    pub id: u64,
    pub place: Option<String>,
    pub thread_id: Option<String>,
    pub title: String,
    /// Approves or declines; none for a text that answers.
    pub approve: Option<bool>,
    pub text: Option<String>,
}

/// What became of an answer.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct AnswerEnd {
    pub answer: AlertAnswer,
    /// A newer alert took the place of its notification since: that one stays.
    pub replaced: bool,
    /// Why the agent may not have it; none once it does.
    pub error: Option<String>,
}

/// An alert in the page's list.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct AlertRow {
    pub id: u64,
    pub thread_id: Option<String>,
    pub title: String,
    /// The Bot's page is what to open.
    pub opens_bot: bool,
    /// "Finished", and when.
    pub detail: String,
    /// "Arrived in 2s", "Did not arrive".
    pub outcome: String,
    pub lost: bool,
}

/// The page of the alerts.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct AlertsView {
    pub online: bool,
    /// The connected server can push.
    pub supported: bool,
    /// By which the push app is told who may push; none before the server said it.
    pub server_key: Option<String>,
    /// The push app gave an address.
    pub has_endpoint: bool,
    /// The server alerts this phone.
    pub registered: bool,
    pub problem: Option<String>,
    /// Where the test is; none before one.
    pub test: Option<String>,
    pub testing: bool,
    /// "12 sent, 12 arrived", over the last seven days; none without any.
    pub week: Option<String>,
    /// "Half within 1s, the slowest after 40s".
    pub delays: Option<String>,
    pub alerts: Vec<AlertRow>,
}

impl PhoneAlerts {
    /// `dir`: the app's private folder, none to keep nothing.
    pub fn load(dir: Option<&Path>) -> Self {
        let store = Store::new(dir, FILE, "The alerts of this phone");
        let kept = store
            .read()
            .and_then(|text| Kept::read(&text))
            .unwrap_or_default();
        Self {
            kept,
            store,
            state: None,
            problem: None,
            test: None,
            tests: 0,
            answering: Vec::new(),
            ended: Vec::new(),
            over_app: Vec::new(),
        }
    }

    pub fn report_to(&mut self, hub: &Arc<Hub>) {
        self.store.report_to(hub);
    }

    /// Whether alerts reach this phone by themselves.
    pub fn push(&self) -> bool {
        self.kept.registered && self.kept.endpoint.is_some()
    }

    fn change(&mut self, change: impl FnOnce(&mut Kept)) {
        let before = self.kept.clone();
        change(&mut self.kept);
        if self.kept != before {
            self.store.write(self.kept.text());
        }
    }

    /// The phone had the alert `id`; false when it had it before.
    fn had(&mut self, id: u64, told: bool) -> bool {
        if self.kept.had.iter().any(|had| had.id == id) {
            return false;
        }
        let at = Utc::now();
        self.change(|kept| push_within(&mut kept.had, Had { id, at, told }, KEPT));
        true
    }

    /// The notification of `place` is there no more.
    fn hid(&mut self, place: Option<&str>) {
        self.change(|kept| kept.shown.retain(|shown| shown.place.as_deref() != place));
        self.not_over_app(place);
    }

    /// The notification of `place` says nothing more that is read in the app.
    fn not_over_app(&mut self, place: Option<&str>) {
        self.over_app
            .retain(|bot| Some(bot_place(bot).as_str()) != place);
    }

    /// The app is on screen: it took every notification away.
    pub fn cleared(&mut self) {
        self.change(|kept| kept.shown.clear());
        self.over_app.clear();
    }

    /// Whether the notification of `place` is of an alert newer than `id`.
    fn is_replaced(&self, place: Option<&str>, id: u64) -> bool {
        let mut shown = self.kept.shown.iter();
        shown.any(|shown| shown.place.as_deref() == place && shown.id > id)
    }

    /// The alert as a notification; none when it is not to show.
    fn show(&mut self, alert: Alert, time: impl FnOnce(&str) -> String) -> Option<AlertNotice> {
        let place = place_of(&alert);
        // One that comes late does not take the place of a newer one.
        if self.is_replaced(place.as_deref(), alert.id) {
            return None;
        }
        let shown = Shown {
            place: place.clone(),
            id: alert.id,
        };
        self.change(|kept| {
            kept.shown.retain(|other| other.place != shown.place);
            push_within(&mut kept.shown, shown, SHOWN);
        });
        let until = alert.until.as_deref().map(time);
        let say = match until.filter(|until| !until.is_empty()) {
            Some(until) => format!("{}, until {until}", alert.say.trim_end_matches('.')),
            None => alert.say.clone(),
        };
        let folded = match &alert.text {
            Some(text) if alert.approve => to_approve(text),
            _ => say.clone(),
        };
        Some(AlertNotice {
            id: alert.id,
            place,
            locked: alert.locked().to_owned(),
            attention: matches!(alert.kind, Kind::Asks | Kind::Limit),
            say,
            folded,
            thread_id: alert.thread,
            bot: alert.bot.map(|bot| bot.name),
            title: alert.title,
            text: alert.text,
            approve: alert.approve,
            decline: alert.decline,
            reply: alert.reply.map(|reply| {
                match reply {
                    Reply::Answer => "Answer",
                    Reply::Instead => "What to do instead",
                    Reply::Message => "Message",
                }
                .to_owned()
            }),
            reply_declines: alert.reply == Some(Reply::Instead),
        })
    }
}

/// Adds `item`, and forgets the oldest beyond `most`.
fn push_within<T>(list: &mut Vec<T>, item: T, most: usize) {
    let excess = (list.len() + 1).saturating_sub(most);
    list.drain(..excess);
    list.push(item);
}

/// Says what stands in the way of the alerts: on screen at once, away by the notification given.
fn say_trouble(session: &mut Session, title: &str, why: String) -> Option<AlertNotice> {
    if session.notices.on_screen() {
        session.show_toast(why);
        None
    } else {
        Some(about_alerts(title, why))
    }
}

/// "Run: make install", the lines of `text` in one.
fn to_approve(text: &str) -> String {
    let text: Vec<_> = text.trim().lines().map(str::trim_end).collect();
    format!("Run: {}", text.join(" ↵ "))
}

/// A notification about the alerts themselves, which opens Pluto.
fn about_alerts(title: &str, say: String) -> AlertNotice {
    AlertNotice {
        id: 0,
        place: None,
        thread_id: None,
        bot: None,
        title: title.to_owned(),
        folded: say.clone(),
        say,
        text: None,
        locked: title.to_owned(),
        attention: true,
        approve: false,
        decline: false,
        reply: None,
        reply_declines: false,
    }
}

/// When a limit ends: the time, with its day when it is not today.
fn until_time(iso: &str, now: DateTime<Utc>, format: &str, clock_24h: bool) -> String {
    let Some(at) = parse_time(iso) else {
        return String::new();
    };
    let local = at.with_timezone(&Local);
    let time = clock_time(local, format, clock_24h);
    if local.date_naive() == now.with_timezone(&Local).date_naive() {
        time
    } else {
        format!("{} {time}", local.format("%a"))
    }
}

fn time_format(session: &Session) -> String {
    let format = session.prefs.get("timestampFormat").as_str();
    format.unwrap_or("locale").to_owned()
}

fn is_supported(session: &Session) -> bool {
    session.state.config["environment"]["capabilities"][CAPABILITY] == true
}

fn look(session: &mut Session, key: &str) {
    if !session.net.online() || !is_supported(session) {
        return;
    }
    let kept = &session.alerts.kept;
    let news: Vec<Value> = kept
        .had
        .iter()
        .filter(|had| !had.told)
        .map(|had| json!({"id": had.id, "at": had.at.to_rfc3339()}))
        .collect();
    let payload = json!({"deviceId": kept.device, "now": Utc::now().to_rfc3339(),
        "received": news});
    session.request(key, "phoneAlerts.open", payload);
}

fn register(session: &mut Session) {
    let kept = &session.alerts.kept;
    let Some(endpoint) = &kept.endpoint else {
        return;
    };
    if !session.net.online() || !is_supported(session) {
        return;
    }
    let payload = json!({"deviceId": kept.device, "endpoint": endpoint.url,
        "p256dh": endpoint.p256dh, "auth": endpoint.auth});
    // Known from now: a push may overtake the answer.
    let server = session.link.environment().map(str::to_owned);
    session.alerts.change(|kept| {
        if kept.server != server {
            // Another one numbers its alerts for itself.
            kept.forget();
            kept.server = server;
        }
    });
    session.request(REGISTER, "phoneAlerts.register", payload);
}

fn unregister(session: &mut Session) {
    if session.net.online() && is_supported(session) {
        let payload = json!({"deviceId": session.alerts.kept.device});
        session.request(UNREGISTER, "phoneAlerts.unregister", payload);
    }
}

/// Sends the answers that wait.
fn give_answers(session: &mut Session) {
    if !session.net.online() {
        return;
    }
    let device = session.alerts.kept.device.clone();
    let mut requests = Vec::new();
    for Answering { answer, left } in &mut session.alerts.answering {
        let key = format!("{ANSWER}{}", answer.id);
        let mut payload = json!({"deviceId": device, "id": answer.id});
        if let Some(approve) = answer.approve {
            payload["decision"] = json!(if approve { "approve" } else { "decline" });
        }
        if let Some(text) = &answer.text {
            payload["text"] = json!(text);
        }
        *left = true;
        requests.push((key, payload));
    }
    for (key, payload) in requests {
        if !session.waiting(&key) {
            session.request(key, "phoneAlerts.answer", payload);
        }
    }
}

/// The server is there, newly connected.
pub fn connected(session: &mut Session) {
    if !is_supported(session) {
        // One that no longer pushes, after an older version was put back.
        session.alerts.change(|kept| kept.registered = false);
        for waiting in std::mem::take(&mut session.alerts.answering) {
            let error = "This server is too old to take an answer from a notification.";
            session.alerts.end(waiting, Some(error.to_owned()));
        }
        return;
    }
    give_answers(session);
    look(session, OPEN);
}

/// The app came on screen.
pub fn on_screen(session: &mut Session) {
    session.alerts.cleared();
    look(session, OPEN);
}

/// The connection is gone: an answer on its way goes again with the next one.
pub fn lost(session: &mut Session) {
    session.ask_again(KEYS);
    if session.alerts.test == Some(Test::Asked) {
        session.alerts.test = None;
    }
}

/// The server refused the token.
pub fn signed_out(session: &mut Session) {
    session.alerts.lost_access();
    for waiting in std::mem::take(&mut session.alerts.answering) {
        session.alerts.end(waiting, Some(SIGNED_OUT.to_owned()));
    }
}

/// The phone leaves the server: no push of it shows any more, and it is told so if it can be.
pub fn leave(session: &mut Session) {
    if session.alerts.kept.endpoint.is_some() {
        unregister(session);
    }
    let alerts = &mut session.alerts;
    for waiting in std::mem::take(&mut alerts.answering) {
        alerts.end(waiting, Some(UNREACHABLE.to_owned()));
    }
    alerts.state = None;
    alerts.problem = None;
    alerts.test = None;
    alerts.change(|kept| {
        kept.endpoint = None;
        kept.registered = false;
        kept.signed_out = false;
        kept.server = None;
        kept.forget();
    });
}

impl PhoneAlerts {
    fn lost_access(&mut self) {
        self.change(|kept| {
            kept.registered = false;
            kept.signed_out = true;
        });
    }

    fn end(&mut self, Answering { answer, .. }: Answering, error: Option<String>) {
        let place = answer.place.as_deref();
        let replaced = self.is_replaced(place, answer.id);
        match (&error, replaced) {
            (None, false) => self.hid(place),
            // It says now that the answer was not sent, which is read nowhere else.
            (Some(_), false) => self.not_over_app(place),
            (_, true) => {}
        }
        let error = error.map(|error| match (&answer.text, &answer.thread_id) {
            (Some(_), Some(_)) => format!("{error} {TEXT_KEPT}"),
            _ => error,
        });
        self.ended.push(AnswerEnd {
            answer,
            replaced,
            error,
        });
    }
}

/// Whether `key` is a request of the alerts.
pub fn asked(key: &str) -> bool {
    key.starts_with(KEYS)
}

/// Takes the answer to a request of the alerts.
pub fn answered(session: &mut Session, hub: &Arc<Hub>, key: &str, result: Result<Value, String>) {
    if let Some(id) = key.strip_prefix(ANSWER) {
        let waiting = &mut session.alerts.answering;
        let at = waiting
            .iter()
            .position(|waiting| waiting.answer.id.to_string() == id);
        if let Some(at) = at {
            let waiting = waiting.remove(at);
            session.alerts.end(waiting, result.err());
        }
        return;
    }
    if key.starts_with(CHAT) {
        if let Err(error) = result {
            session.show_toast(error);
            // The switch goes back to what the server holds.
            look(session, REFRESH);
        }
        return;
    }
    match key {
        OPEN | OPEN_AGAIN | REFRESH => opened(session, hub, key, result),
        REGISTER => match result {
            Ok(_) => {
                session.alerts.problem = None;
                session.alerts.change(|kept| {
                    kept.registered = kept.endpoint.is_some();
                    kept.signed_out = false;
                });
                if let Some(state) = &mut session.alerts.state {
                    state.registered = true;
                    state.problem = None;
                }
            }
            Err(error) => {
                session.alerts.problem = Some(error);
                session.alerts.change(|kept| kept.registered = false);
            }
        },
        TEST => match result {
            Ok(value) => {
                let id = value["id"].as_u64().unwrap_or_default();
                // The push may overtake the answer.
                let came = session.alerts.kept.had.iter().any(|had| had.id == id);
                let test = if came { Test::Came(id) } else { Test::Sent(id) };
                session.alerts.test = Some(test);
                if came {
                    look(session, REFRESH);
                }
            }
            Err(error) => {
                session.alerts.test = None;
                session.show_toast(error);
            }
        },
        _ => {}
    }
}

fn opened(session: &mut Session, hub: &Arc<Hub>, key: &str, result: Result<Value, String>) {
    let state = match result {
        Ok(state) => Alerts::read(&state),
        Err(error) => {
            session.alerts.problem = Some(error);
            return;
        }
    };
    // One that came since the question is told the next time.
    session.alerts.change(|kept| {
        for had in &mut kept.had {
            had.told |= state.knows(had.id);
        }
    });
    let now = Utc::now();
    let has_endpoint = session.alerts.kept.endpoint.is_some();
    let missing = state.missing(&session.alerts.kept.named, now);
    let ids: Vec<u64> = missing.iter().map(|sent| sent.id).collect();
    let said = named_missing(&missing).filter(|_| has_endpoint && session.notices.on_screen());
    if key == OPEN {
        if has_endpoint {
            // At each connection: the server may have lost it, or the session is another one.
            register(session);
        } else if state.registered {
            unregister(session);
        }
        if said.is_some() {
            Hub::later(hub, LATE, |app, _| look(&mut app.session, OPEN_AGAIN));
        }
    } else if key == OPEN_AGAIN
        && let Some(said) = said
    {
        session.alerts.change(|kept| {
            for id in ids {
                push_within(&mut kept.named, id, KEPT);
            }
        });
        session.show_toast(said);
    }
    session.alerts.state = Some(state);
}

fn what(kind: &Kind) -> &'static str {
    match kind {
        Kind::Asks => "Needs you",
        Kind::Finished => "Finished",
        Kind::Failed => "Failed",
        Kind::Limit => "Usage limit",
        Kind::Test => "Test",
        Kind::Bot => "The Bot",
        Kind::Unknown(_) => "News",
    }
}

fn outcome(sent: &Sent, now: DateTime<Utc>) -> String {
    match (&sent.sending, sent.sent_at.zip(sent.received_at)) {
        (_, Some((left, came))) => {
            format!("Arrived in {}", took((came - left).num_seconds().max(1)))
        }
        _ if sent.is_missing(now) => match sent.sending {
            Sending::Failed => "Never left the server".into(),
            _ => "Did not arrive".into(),
        },
        (Sending::Held, _) => "Waits: you are at the computer".into(),
        (Sending::Dropped, _) => "Not needed any more".into(),
        _ if sent.over => "Answered before it arrived".into(),
        _ => "On its way".into(),
    }
}

#[uniffi::export]
impl Core {
    /// The push app gave this phone an address; `p256dh` and `auth` encrypt for it. Gives the
    /// notification to post for a new one that comes while Pluto is away: the connection that it
    /// left behind may be dead without knowing it, and the server learn the address only once Pluto
    /// opens. It goes once `alerts_view` says that the phone is registered.
    pub fn push_endpoint(&self, url: String, p256dh: String, auth: String) -> Option<AlertNotice> {
        let (store, notice) = self.update(|app, _| {
            let session = &mut app.session;
            let endpoint = Some(Endpoint { url, p256dh, auth });
            session.alerts.problem = None;
            let is_new = session.alerts.kept.endpoint != endpoint;
            if is_new {
                session.alerts.change(|kept| {
                    kept.endpoint = endpoint;
                    // The server knows the one before, where nothing arrives any more.
                    kept.registered = false;
                });
            }
            register(session);
            let unheard = is_new && !session.notices.on_screen();
            let notice = unheard.then(|| {
                let say = "The push app gave this phone a new address, which the server learns when Pluto opens. No alert comes until then.";
                about_alerts("Open Pluto to keep your alerts", say.to_owned())
            });
            (session.alerts.store.clone(), notice)
        });
        store.finish();
        notice
    }

    /// The push app gives no address any more: the owner turned alerts off, or it says `why`,
    /// and the notification to post then.
    pub fn push_stopped(&self, why: Option<String>) -> Option<AlertNotice> {
        let (store, notice) = self.update(|app, _| {
            let session = &mut app.session;
            let was = session.alerts.kept.endpoint.is_some();
            session.alerts.change(|kept| {
                kept.endpoint = None;
                kept.registered = false;
            });
            session.alerts.test = None;
            session.alerts.problem = why.clone();
            if was {
                unregister(session);
            }
            let notice = why
                .filter(|_| was)
                .and_then(|why| say_trouble(session, "Alerts have stopped", why));
            (session.alerts.store.clone(), notice)
        });
        store.finish();
        notice
    }

    /// The push app refused, for `why`: the notification to post when Pluto is away.
    pub fn push_refused(&self, why: String) -> Option<AlertNotice> {
        self.update(|app, _| say_trouble(&mut app.session, "Alerts may not come", why))
    }

    /// What a push says, decrypted, changes on the phone. `can_post`: Android lets Pluto show
    /// notifications; an alert that it hides did not reach its owner, and is not told to the server
    /// as one that came. It is kept once this returns: never called on the interface's thread.
    pub fn push_came(&self, text: String, can_post: bool) -> PushShown {
        let (store, shown) = self.update(|app, _| {
            let shown = push_came(app, &text, can_post);
            (app.session.alerts.store.clone(), shown)
        });
        store.finish();
        shown
    }

    /// The places of the notifications of what the Bot said while the app was on screen, once it was
    /// read: they go.
    pub fn take_read_alerts(&self) -> Vec<String> {
        let session = &mut self.hub.lock().session;
        let over_app = session.alerts.over_app.iter();
        let read = over_app.filter(|bot| crate::bot::has_read(session, bot));
        let places = read.map(bot_place).collect::<Vec<_>>();
        for place in &places {
            session.alerts.hid(Some(place));
        }
        places
    }

    /// Whether the app must keep its connection for the notifications: they are on, and no push
    /// service brings them.
    pub fn keeps_connection(&self) -> bool {
        self.read(|app| app.session.prefs.flag(crate::notices::PREF) && !app.session.alerts.push())
    }

    /// Gives an answer to the agent, now or once the server is there.
    pub fn answer_alert(&self, answer: AlertAnswer) {
        self.update(|app, _| {
            let waiting = &mut app.session.alerts.answering;
            waiting.retain(|waiting| waiting.answer.id != answer.id);
            waiting.push(Answering {
                answer,
                left: false,
            });
            give_answers(&mut app.session);
        });
    }

    /// Whether a newer alert took the place of the one that `answer` answers: the notification
    /// there is not its own.
    pub fn is_answer_replaced(&self, answer: AlertAnswer) -> bool {
        self.read(|app| {
            let place = answer.place.as_deref();
            app.session.alerts.is_replaced(place, answer.id)
        })
    }

    /// `answer` was given on a locked screen, where none is taken.
    pub fn refuse_locked_answer(&self, answer: AlertAnswer) {
        self.update(|app, _| {
            let left = false;
            let waiting = Answering { answer, left };
            app.session.alerts.end(waiting, Some(LOCKED.to_owned()));
        });
    }

    /// The answer to the alert `id` waited long enough: it is not sent later, when what it
    /// answers may have changed.
    pub fn give_up_answer(&self, id: u64) {
        self.update(|app, _| {
            let alerts = &mut app.session.alerts;
            let at = alerts.answering.iter().position(|w| w.answer.id == id);
            if let Some(at) = at {
                let waiting = alerts.answering.remove(at);
                let error = if waiting.left { UNSURE } else { UNREACHABLE };
                alerts.end(waiting, Some(error.to_owned()));
                app.session.ask_again(&format!("{ANSWER}{id}"));
            }
        });
    }

    /// The answers that ended, once.
    pub fn take_answers(&self) -> Vec<AnswerEnd> {
        std::mem::take(&mut self.hub.lock().session.alerts.ended)
    }

    /// Asks the server again: the page opens.
    pub fn refresh_alerts(&self) {
        self.update(|app, _| look(&mut app.session, REFRESH));
    }

    /// Asks the server for an alert that says nothing but that it came.
    pub fn test_alert(&self) {
        self.update(|app, hub| {
            let session = &mut app.session;
            if !session.net.online() {
                session.show_toast(crate::session::NOT_CONNECTED);
                return;
            }
            session.alerts.test = Some(Test::Asked);
            session.alerts.tests += 1;
            let test = session.alerts.tests;
            let payload = json!({"deviceId": session.alerts.kept.device});
            session.request(TEST, "phoneAlerts.test", payload);
            Hub::later(hub, TEST_WAIT, move |app, _| {
                let alerts = &mut app.session.alerts;
                if alerts.tests == test && matches!(alerts.test, Some(Test::Asked | Test::Sent(_)))
                {
                    alerts.test = Some(Test::Late);
                    look(&mut app.session, REFRESH);
                }
            });
        });
    }

    /// Whether the answers of the chat `thread` alert; none where there is no such choice.
    pub fn chat_alerts(&self, thread: String) -> Option<bool> {
        self.read(|app| {
            let session = &app.session;
            let state = session.alerts.state.as_ref()?;
            let space = session.space(&*session.thread(&thread)?);
            let is_chat = matches!(space, Space::Chats | Space::Bot);
            (is_chat && session.alerts.push()).then(|| state.chats.contains(&thread))
        })
    }

    pub fn set_chat_alerts(&self, thread: String, on: bool) {
        self.update(|app, _| {
            let session = &mut app.session;
            if !session.net.online() {
                session.show_toast(crate::session::NOT_CONNECTED);
                return;
            }
            if let Some(state) = &mut session.alerts.state {
                if on {
                    state.chats.insert(thread.clone());
                } else {
                    state.chats.remove(&thread);
                }
            }
            let payload = json!({"threadId": thread, "on": on});
            session.request(format!("{CHAT}{thread}"), "phoneAlerts.setChat", payload);
        });
    }

    pub fn alerts_view(&self) -> AlertsView {
        self.read(|app| {
            let session = &app.session;
            let alerts = &session.alerts;
            let now = Utc::now();
            let state = alerts.state.as_ref();
            let week = state.map(|state| state.week(now)).unwrap_or_default();
            let format = time_format(session);
            AlertsView {
                online: session.net.online(),
                supported: is_supported(session),
                server_key: state
                    .map(|state| state.server_key.clone())
                    .filter(|key| !key.is_empty()),
                has_endpoint: alerts.kept.endpoint.is_some(),
                registered: alerts.push(),
                problem: alerts.problem.clone().or_else(|| state?.problem.clone()),
                testing: matches!(alerts.test, Some(Test::Asked | Test::Sent(_))),
                test: alerts.test.map(|test| test_line(test, state)),
                week: (week.sent > 0).then(|| match week.missing {
                    0 => format!("{} sent, all arrived", week.sent),
                    lost => format!("{} sent, {} arrived, {lost} lost", week.sent, week.came),
                }),
                delays: week.half_within.zip(week.slowest).map(|(half, slowest)| {
                    let seconds = |delay: chrono::Duration| took(delay.num_seconds().max(1));
                    format!(
                        "Half within {}, the slowest after {}",
                        seconds(half),
                        seconds(slowest)
                    )
                }),
                alerts: state
                    .iter()
                    .flat_map(|state| state.sent.iter().rev())
                    .take(LISTED)
                    .map(|sent| AlertRow {
                        id: sent.id,
                        thread_id: sent.thread.clone(),
                        // Of what has no conversation, the Bot says all but the tests.
                        opens_bot: sent.thread.is_none() && sent.kind != Kind::Test,
                        title: sent.title.clone(),
                        detail: match sent.at {
                            Some(at) => format!(
                                "{}, {}",
                                what(&sent.kind),
                                chat_time(&at.to_rfc3339(), now, &format, app.clock_24h)
                            ),
                            None => what(&sent.kind).to_owned(),
                        },
                        outcome: outcome(sent, now),
                        lost: sent.is_missing(now),
                    })
                    .collect(),
            }
        })
    }
}

fn test_line(test: Test, state: Option<&Alerts>) -> String {
    match test {
        Test::Asked | Test::Sent(_) => "The test is on its way".into(),
        Test::Late => "The test did not come within a minute".into(),
        Test::Came(id) => {
            let sent = state.and_then(|state| state.sent.iter().find(|sent| sent.id == id));
            match sent.and_then(|sent| sent.sent_at.zip(sent.received_at)) {
                Some((left, came)) => {
                    let seconds = (came - left).num_seconds().max(1);
                    format!("The test arrived in {}", took(seconds))
                }
                None => "The test arrived".into(),
            }
        }
    }
}

fn push_came(app: &mut crate::App, text: &str, can_post: bool) -> PushShown {
    let session = &mut app.session;
    let is_ours = |session: &Session, environment: &str| {
        session.alerts.kept.endpoint.is_some()
            && session.alerts.kept.server.as_deref() == Some(environment)
    };
    let alert = match Push::read(text) {
        None => return PushShown::Nothing,
        Some(Push::SignedOut { environment }) => {
            if !is_ours(session, &environment) {
                return PushShown::Nothing;
            }
            // The server says it again when it does not know that it came.
            if session.alerts.kept.signed_out {
                return PushShown::Nothing;
            }
            session.alerts.lost_access();
            let say = "The server gives this phone no more access, so alerts have stopped. Open Pluto to sign in again.";
            let notice = about_alerts("Pluto was signed out", say.to_owned());
            return PushShown::Post {
                notice: Box::new(notice),
            };
        }
        Some(Push::Over(id)) => {
            // Told late, the alert itself shows no more.
            session.alerts.had(id, true);
            let mut shown = session.alerts.kept.shown.iter();
            let Some(shown) = shown.find(|shown| shown.id == id).cloned() else {
                return PushShown::Nothing;
            };
            session.alerts.hid(shown.place.as_deref());
            return PushShown::Cancel { place: shown.place };
        }
        Some(Push::Alert(alert)) => *alert,
    };
    if !is_ours(session, &alert.environment) || session.alerts.kept.signed_out {
        return PushShown::Nothing;
    }
    let is_test = alert.kind == Kind::Test;
    // On screen and connected, the app shows it already; of the Bot's, only once it was read there,
    // since another page says no more than their number.
    let in_app = session.notices.on_screen() && session.net.online();
    let on_screen =
        in_app && (alert.bot.as_ref()).is_none_or(|bot| crate::bot::has_read(session, bot));
    let is_seen = can_post || (on_screen && !is_test);
    if !is_seen || !session.alerts.had(alert.id, false) {
        return PushShown::Nothing;
    }
    if is_test
        && matches!(
            session.alerts.test,
            Some(Test::Asked | Test::Sent(_) | Test::Late)
        )
    {
        session.alerts.test = Some(Test::Came(alert.id));
    }
    if in_app {
        look(session, REFRESH);
    }
    let format = time_format(session);
    let clock_24h = app.clock_24h;
    let time = |iso: &str| until_time(iso, Utc::now(), &format, clock_24h);
    let bot = alert.bot.clone();
    match session.alerts.show(alert, time) {
        // Left unanswered there, it becomes a notification of the app's own (`notices.rs`): kept as
        // shown, it goes once it is over.
        Some(_) if on_screen && !is_test => PushShown::Nothing,
        Some(notice) => {
            // Without a connection too: it is read there once the app has it again.
            if let Some(bot) = bot.filter(|_| session.notices.on_screen()) {
                session.alerts.not_over_app(notice.place.as_deref());
                push_within(&mut session.alerts.over_app, bot, SHOWN);
            }
            PushShown::Post {
                notice: Box::new(notice),
            }
        }
        None => PushShown::Nothing,
    }
}

#[cfg(test)]
mod tests {
    use pluto_core::protocol::{Event, Route};

    use super::*;
    use crate::session::fake_server::{Server, core, online_with};

    fn config() -> Value {
        json!({"settings": {}, "scratchWorkspaceRoot": "/fixture/chats",
            "environment": {"environmentId": "here", "capabilities": {CAPABILITY: true, "bot": true}}})
    }
    fn endpoint(core: &Core) {
        core.push_endpoint(
            "https://push.example/a".into(),
            "public".into(),
            "auth".into(),
        );
    }

    /// The state that `phoneAlerts.open` answers, with `alerts`.
    fn state(registered: bool, alerts: Value) -> Value {
        json!({"serverKey": "key", "registered": registered, "chats": [], "alerts": alerts})
    }

    /// The requests' keys since the last look, and their payloads by key.
    fn asked(server: &Server) -> Vec<(String, Value)> {
        let requests = server.requests().into_iter();
        requests
            .filter(|(key, ..)| super::asked(key))
            .map(|(key, _, payload)| (key, payload))
            .collect()
    }
    fn keys(server: &Server) -> Vec<String> {
        asked(server).into_iter().map(|(key, _)| key).collect()
    }

    /// A phone that the server alerts, away from the screen.
    fn alerted() -> (Arc<Core>, Server) {
        let core = core();
        endpoint(&core);
        let server = online_with(&core, config());
        assert_eq!(keys(&server), [OPEN]);
        server.replies(&core, OPEN, Ok(state(false, json!([]))));
        assert_eq!(keys(&server), [REGISTER]);
        assert!(core.alerts_view().server_key.is_some());
        assert!(!core.alerts_view().registered);
        server.replies(&core, REGISTER, Ok(Value::Null));
        assert!(core.alerts_view().registered);
        (core, server)
    }

    fn push(id: u64, more: Value) -> String {
        let mut push = json!({"v": 1, "type": "alert", "id": id, "kind": "asks",
            "at": "2026-12-28T12:00:00.000Z", "environmentId": "here", "threadId": "a",
            "title": "Fix the build", "say": "Waits for your approval to run a command",
            "text": "ls", "answers": {"approve": true, "decline": true, "reply": "instead"}});
        for (key, value) in more.as_object().unwrap() {
            push[key] = value.clone();
        }
        push.to_string()
    }
    /// What a push changes where Android shows the notifications.
    fn came(core: &Core, push: String) -> PushShown {
        core.push_came(push, true)
    }
    fn posted(core: &Core, push: String) -> Option<AlertNotice> {
        match came(core, push) {
            PushShown::Post { notice } => Some(*notice),
            _ => None,
        }
    }

    fn answer(id: u64, approve: Option<bool>, text: Option<&str>) -> AlertAnswer {
        AlertAnswer {
            id,
            place: Some("a".into()),
            thread_id: Some("a".into()),
            title: "Fix the build".into(),
            approve,
            text: text.map(str::to_owned),
        }
    }

    #[test]
    fn an_alert_shows_once_and_goes_when_it_is_answered_elsewhere() {
        let (core, _server) = alerted();
        let notice = posted(&core, push(5, json!({}))).expect("a notification");
        assert_eq!(notice.locked, "An agent needs you");
        assert!(notice.approve && notice.reply_declines && notice.attention);
        assert_eq!(came(&core, push(5, json!({}))), PushShown::Nothing);
        // A newer one takes its place; an older one that comes late does not.
        assert!(posted(&core, push(7, json!({}))).is_some());
        assert!(posted(&core, push(6, json!({}))).is_none());
        let over = |id: u64| json!({"v": 1, "type": "over", "id": id}).to_string();
        assert_eq!(came(&core, over(5)), PushShown::Nothing);
        let place = Some("a".to_owned());
        assert_eq!(came(&core, over(7)), PushShown::Cancel { place });
        // Told that it is over before it came.
        assert_eq!(came(&core, over(8)), PushShown::Nothing);
        assert_eq!(came(&core, push(8, json!({}))), PushShown::Nothing);
        for push in ["", "{}", &push(9, json!({"environmentId": "elsewhere"}))] {
            assert_eq!(came(&core, push.to_owned()), PushShown::Nothing);
        }
    }

    #[test]
    fn what_came_on_screen_and_was_left_unanswered_goes_when_it_is_answered_elsewhere() {
        let (core, _server) = alerted();
        core.set_foreground(true);
        assert_eq!(came(&core, push(5, json!({}))), PushShown::Nothing);
        core.set_foreground(false);
        let over = json!({"v": 1, "type": "over", "id": 5}).to_string();
        let place = Some("a".to_owned());
        assert_eq!(came(&core, over), PushShown::Cancel { place });
    }

    #[test]
    fn what_the_bot_says_has_its_own_places_under_its_name() {
        let (core, server) = alerted();
        let says = |id: u64, about: &str, more: Value| {
            let mut push: Value = serde_json::from_str(&push(id, more)).unwrap();
            push["bot"] = json!({"name": "Io", "about": about});
            push.to_string()
        };
        // A thread's own request stays beside what the Bot says of that thread.
        assert!(posted(&core, push(5, json!({}))).is_some());
        let of_a = json!({"kind": "bot", "say": "It has finished", "answers": {}});
        let notice = posted(&core, says(6, "follow:a", of_a)).unwrap();
        assert_eq!(notice.bot.as_deref(), Some("Io"));
        assert_eq!(notice.place.as_deref(), Some("bot:follow:a"));
        assert_eq!(notice.thread_id.as_deref(), Some("a"));
        assert!(!notice.attention);
        let asks = json!({"threadId": null, "answers": {"approve": true, "decline": true}});
        let notice = posted(&core, says(7, "ask:1", asks.clone())).unwrap();
        assert!(notice.attention && notice.decline && !notice.approve);
        assert_eq!(notice.folded, notice.say);
        assert_eq!(core.hub.lock().session.alerts.kept.shown.len(), 3);

        // Refused from there, its notification goes alone.
        let refusal = |id: u64| AlertAnswer {
            place: Some("bot:ask:1".into()),
            thread_id: None,
            ..answer(id, Some(false), None)
        };
        core.answer_alert(refusal(7));
        server.replies(&core, "alerts:answer:7", Ok(Value::Null));
        let ended = core.take_answers().remove(0);
        assert_eq!((ended.replaced, ended.error), (false, None));
        assert_eq!(core.hub.lock().session.alerts.kept.shown.len(), 2);
        // Another ask, answered on the computer.
        assert!(posted(&core, says(8, "ask:2", asks)).is_some());
        let over = json!({"v": 1, "type": "over", "id": 8}).to_string();
        let place = Some("bot:ask:2".to_owned());
        assert_eq!(came(&core, over), PushShown::Cancel { place });

        let row = |id: u64, kind: &str, thread: Option<&str>| {
            json!({"id": id, "kind": kind, "title": "x", "threadId": thread,
                "state": "sent", "at": "2026-12-28T12:00:00.000Z"})
        };
        core.refresh_alerts();
        let rows = json!([
            row(1, "asks", None),
            row(2, "bot", Some("a")),
            row(3, "test", None)
        ]);
        server.replies(&core, REFRESH, Ok(state(true, rows)));
        let rows = core.alerts_view().alerts;
        let opens: Vec<bool> = rows.iter().map(|row| row.opens_bot).collect();
        assert_eq!(opens, [false, false, true]);
    }

    /// Android shows the buttons under a folded notification too, which has a single line.
    #[test]
    fn a_yes_is_never_offered_without_what_it_allows() {
        let (core, _server) = alerted();
        let notice = posted(
            &core,
            push(5, json!({"text": "make install\nWhy: to try it"})),
        )
        .unwrap();
        assert!(notice.approve);
        assert_eq!(notice.folded, "Run: make install ↵ Why: to try it");
        let more = json!({"text": "make install", "answers": {"decline": true}});
        let notice = posted(&core, push(6, more)).unwrap();
        assert_eq!(notice.folded, notice.say);
    }

    #[test]
    fn a_limit_says_when_it_ends() {
        let (core, _server) = alerted();
        let until = (Utc::now() + chrono::Duration::days(2)).to_rfc3339();
        let more = json!({"kind": "limit", "say": "Stopped by a usage limit", "until": until});
        let say = posted(&core, push(5, more)).unwrap().say;
        assert!(say.starts_with("Stopped by a usage limit, until "), "{say}");
        let local = (Local::now() + chrono::Duration::days(2))
            .format("%a")
            .to_string();
        assert!(say.contains(&local) && say.contains(':'), "{say}");
    }

    #[test]
    fn on_screen_only_a_test_is_posted_and_the_server_hears_that_both_came() {
        let (core, server) = alerted();
        core.set_foreground(true);
        server.requests();
        assert_eq!(came(&core, push(5, json!({}))), PushShown::Nothing);
        let (key, payload) = asked(&server).remove(0);
        assert_eq!(key, REFRESH);
        assert_eq!(payload["received"][0]["id"], 5);
        core.test_alert();
        server.replies(&core, TEST, Ok(json!({"id": 6})));
        assert!(core.alerts_view().testing);
        let more = json!({"kind": "test", "threadId": null, "answers": {}});
        assert!(posted(&core, push(6, more)).is_some());
        assert_eq!(core.alerts_view().test.as_deref(), Some("The test arrived"));
        // Out of the server's reach, the screens do not show what happens there.
        server.hangs_up(&core);
        assert!(posted(&core, push(9, json!({}))).is_some());
    }

    #[test]
    fn on_screen_the_bots_news_are_posted_unless_they_were_read_there() {
        let (core, server) = alerted();
        core.set_foreground(true);
        let shows_at = |id: u64, about: &str, at: Value| {
            let bot = json!({"name": "Io", "about": about});
            let news =
                json!({"kind": "bot", "threadId": null, "answers": {}, "bot": bot, "at": at});
            posted(&core, push(id, news)).is_some()
        };
        let shows = |id, about| shows_at(id, about, json!("2026-12-28T12:00:00.000Z"));
        assert!(shows(5, "follow:f2"), "it came before the Bot's state");
        let notice = |seq: u64, follow: &str| {
            json!({"id": seq.to_string(), "seq": seq, "at": "2026-12-28T12:00:00.000Z",
                "kind": "page", "followId": follow, "title": "A page", "text": "It changed"})
        };
        let said = json!({"paused": false, "follows": [], "journal": [], "readThrough": 1,
            "notices": [notice(1, "f1"), notice(2, "f2")]});
        server.replies(&core, crate::bot::LIVE, Ok(said));
        assert!(!shows(6, "follow:f1"), "read on another screen");
        assert!(shows(7, "follow:f2"));
        core.bot_seen();
        assert!(
            !shows(8, "follow:f2"),
            "read here, before the server says so"
        );
        let later = json!("2026-12-28T12:05:00.000Z");
        assert!(shows_at(9, "follow:f2", later), "said since, unknown yet");
        assert!(shows_at(10, "follow:f1", Value::Null), "no one knows when");
    }

    #[test]
    fn what_the_bot_said_over_the_app_goes_once_it_is_read_there() {
        let (core, server) = alerted();
        core.set_foreground(true);
        let minute = |minute: u64| format!("2026-12-28T12:0{minute}:00.000Z");
        let says = |id: u64, about: &str, at: u64| {
            let bot = json!({"name": "Io", "about": about});
            let news = json!({"kind": "bot", "threadId": null, "answers": {}, "bot": bot,
                "at": minute(at)});
            assert!(posted(&core, push(id, news)).is_some());
        };
        let read_through = |seq: u64| {
            let notice = |seq: u64, follow: &str| {
                json!({"id": seq.to_string(), "seq": seq, "at": minute(seq), "kind": "page",
                    "followId": follow, "title": "A page", "text": "It changed"})
            };
            let said = json!({"paused": false, "follows": [], "journal": [], "readThrough": seq,
                "notices": [notice(1, "f1"), notice(2, "f2"), notice(3, "f1")]});
            server.replies(&core, crate::bot::LIVE, Ok(said));
        };
        says(5, "follow:f1", 1);
        says(6, "follow:f2", 2);
        says(7, "follow:f1", 3);
        assert!(core.take_read_alerts().is_empty(), "nothing is read yet");
        read_through(2);
        // The first word of f1 is read; the one that took its place is not.
        assert_eq!(core.take_read_alerts(), ["bot:follow:f2"]);
        assert!(core.take_read_alerts().is_empty(), "it went already");
        read_through(3);
        assert_eq!(core.take_read_alerts(), ["bot:follow:f1"]);
    }

    #[test]
    fn an_answer_that_did_not_leave_is_not_taken_away_with_the_news() {
        let (core, _server) = alerted();
        let session = &mut core.hub.lock().session;
        let bot = json!({"name": "Io", "about": "follow:f1"});
        let push = push(5, json!({"kind": "bot", "bot": bot}));
        let Some(Push::Alert(alert)) = Push::read(&push) else {
            panic!("an alert")
        };
        session.alerts.over_app.extend(alert.bot);
        let answer = AlertAnswer {
            place: Some("bot:follow:f1".into()),
            ..answer(5, None, Some("Yes"))
        };
        let answering = Answering { answer, left: true };
        let refused = "The Bot is paused.".to_owned();
        session.alerts.end(answering, Some(refused));
        assert!(session.alerts.over_app.is_empty());
    }

    #[test]
    fn what_the_bot_said_while_the_app_was_connecting_goes_once_read_too() {
        let (core, server) = alerted();
        core.set_foreground(true);
        server.hangs_up(&core);
        let news = json!({"kind": "bot", "threadId": null, "answers": {},
            "bot": {"name": "Io", "about": "follow:f1"}, "at": "2026-12-28T12:01:00.000Z"});
        assert!(posted(&core, push(5, news)).is_some());
        let over_app = core.hub.lock().session.alerts.over_app.clone();
        assert_eq!(over_app.len(), 1);
        assert_eq!(over_app[0].about, "follow:f1");
    }

    #[test]
    fn what_came_is_told_until_the_server_knows_it() {
        let (core, server) = alerted();
        came(&core, push(5, json!({})));
        core.refresh_alerts();
        assert_eq!(asked(&server)[0].1["received"].as_array().unwrap().len(), 1);
        let row = |received: Option<&str>| {
            json!([{"id": 5, "kind": "asks", "title": "Fix", "state": "sent",
                "at": "2026-12-28T12:00:00.000Z", "sentAt": "2026-12-28T12:00:00.000Z",
                "receivedAt": received}])
        };
        // The server answered before it sent this one.
        server.replies(&core, REFRESH, Ok(state(true, json!([]))));
        core.refresh_alerts();
        assert_eq!(asked(&server)[0].1["received"].as_array().unwrap().len(), 1);
        // It came after the server answered.
        server.replies(&core, REFRESH, Ok(state(true, row(None))));
        core.refresh_alerts();
        assert_eq!(asked(&server)[0].1["received"].as_array().unwrap().len(), 1);
        let known = row(Some("2026-12-28T12:00:02.000Z"));
        server.replies(&core, REFRESH, Ok(state(true, known)));
        assert_eq!(core.alerts_view().alerts[0].outcome, "Arrived in 2s");
        core.refresh_alerts();
        assert_eq!(asked(&server)[0].1["received"], json!([]));
    }

    #[test]
    fn what_never_came_is_named_once_after_a_while() {
        let (core, server) = alerted();
        core.set_foreground(true);
        let lost = |id: u64| {
            let at = (Utc::now() - chrono::Duration::hours(1)).to_rfc3339();
            json!([{"id": id, "kind": "finished", "title": "Lost", "threadId": "a",
                "state": "sent", "at": at, "sentAt": at}])
        };
        let toast = || core.hub.lock().session.toast.clone().map(|(text, _)| text);
        server.replies(&core, OPEN, Ok(state(true, lost(5))));
        assert_eq!(toast(), None);
        let again = || core.update(|app, _| look(&mut app.session, OPEN_AGAIN));
        again();
        server.replies(&core, OPEN_AGAIN, Ok(state(true, lost(5))));
        assert_eq!(
            toast().as_deref(),
            Some("An alert did not reach this phone: “Lost”.")
        );
        core.update(|app, _| app.session.toast = None);
        again();
        server.replies(&core, OPEN_AGAIN, Ok(state(true, lost(5))));
        assert_eq!(toast(), None);
        // An older one, that the push service took later.
        again();
        server.replies(&core, OPEN_AGAIN, Ok(state(true, lost(4))));
        assert!(toast().is_some());
    }

    #[test]
    fn an_answer_goes_at_once_or_with_the_next_connection_and_never_after_that() {
        let (core, server) = alerted();
        posted(&core, push(5, json!({})));
        core.answer_alert(answer(5, Some(true), None));
        let (key, payload) = asked(&server).remove(0);
        assert_eq!(payload["decision"], "approve");
        // Cut before the answer, it goes again, the same.
        server.hangs_up(&core);
        assert_eq!(core.take_answers(), []);
        let server = online_with(&core, config());
        assert_eq!(asked(&server)[0], (key.clone(), payload));
        server.replies(&core, &key, Ok(Value::Null));
        let ended = core.take_answers();
        assert_eq!((ended.len(), &ended[0].error), (1, &None));
        assert!(core.hub.lock().session.alerts.kept.shown.is_empty());

        core.answer_alert(answer(6, None, Some("the second one")));
        server.requests();
        core.give_up_answer(6);
        let error = core.take_answers().remove(0).error.unwrap();
        assert!(
            error.starts_with(UNSURE) && error.ends_with(TEXT_KEPT),
            "{error}"
        );
        server.replies(&core, "alerts:answer:6", Ok(Value::Null));
        assert_eq!(core.take_answers(), []);

        server.hangs_up(&core);
        core.answer_alert(answer(7, Some(true), None));
        core.give_up_answer(7);
        let error = core.take_answers().remove(0).error;
        assert_eq!(error.as_deref(), Some(UNREACHABLE));
        let server = online_with(&core, config());
        assert!(!keys(&server).iter().any(|key| key.starts_with(ANSWER)));
    }

    #[test]
    fn the_end_of_an_answer_leaves_a_newer_alert_of_the_thread_alone() {
        let (core, server) = alerted();
        for result in [Ok(Value::Null), Err("This was answered already.")] {
            posted(&core, push(5, json!({})));
            core.answer_alert(answer(5, Some(true), None));
            posted(&core, push(7, json!({})));
            assert!(!core.is_answer_replaced(answer(7, Some(true), None)));
            assert!(core.is_answer_replaced(answer(5, Some(true), None)));
            server.replies(&core, "alerts:answer:5", result);
            assert!(core.take_answers().remove(0).replaced);
            assert_eq!(core.hub.lock().session.alerts.kept.shown[0].id, 7);
        }
        core.answer_alert(answer(7, Some(true), None));
        server.replies(&core, "alerts:answer:7", Ok(Value::Null));
        assert!(!core.take_answers().remove(0).replaced);
    }

    #[test]
    fn an_answer_given_on_a_locked_screen_is_refused_and_its_text_kept() {
        let (core, server) = alerted();
        core.refuse_locked_answer(answer(5, None, Some("the second one")));
        let error = core.take_answers().remove(0).error.unwrap();
        assert!(
            error.starts_with(LOCKED) && error.ends_with(TEXT_KEPT),
            "{error}"
        );
        assert_eq!(keys(&server), [""; 0]);
    }

    #[test]
    fn what_android_does_not_show_did_not_arrive() {
        let (core, server) = alerted();
        core.refresh_alerts();
        server.requests();
        server.replies(&core, REFRESH, Ok(state(true, json!([]))));
        assert_eq!(
            core.push_came(push(5, json!({})), false),
            PushShown::Nothing
        );
        core.refresh_alerts();
        assert_eq!(asked(&server)[0].1["received"], json!([]));
        // Allowed again, the same alert shows; the app itself needs no notification.
        assert!(posted(&core, push(5, json!({}))).is_some());
        core.set_foreground(true);
        core.push_came(push(6, json!({})), false);
        assert_eq!(core.hub.lock().session.alerts.kept.had.len(), 2);
        let test = json!({"kind": "test", "threadId": null, "answers": {}});
        assert_eq!(core.push_came(push(7, test), false), PushShown::Nothing);
        assert_eq!(core.hub.lock().session.alerts.kept.had.len(), 2);
    }

    #[test]
    fn a_new_address_is_no_registration_until_the_server_has_it() {
        let (core, server) = alerted();
        let gives = |url: &str| core.push_endpoint(url.into(), "public".into(), "auth".into());
        assert_eq!(gives("https://push.example/a"), None);
        assert!(core.alerts_view().registered);
        server.replies(&core, REGISTER, Ok(Value::Null));
        // The connection left behind may be dead without knowing it.
        let notice = gives("https://push.example/b").unwrap();
        assert_eq!(notice.title, "Open Pluto to keep your alerts");
        assert!(!core.alerts_view().registered);
        server.replies(&core, REGISTER, Ok(Value::Null));
        assert!(core.alerts_view().registered);
        server.hangs_up(&core);
        assert_eq!(gives("https://push.example/b"), None);
        assert!(gives("https://push.example/c").is_some());
        core.set_foreground(true);
        assert_eq!(gives("https://push.example/d"), None);
    }

    #[test]
    fn many_threads_keep_the_latest_notifications() {
        let (core, _server) = alerted();
        for id in 1..=SHOWN as u64 + 1 {
            let more = json!({"threadId": format!("thread {id}")});
            assert!(posted(&core, push(id, more)).is_some());
        }
        let hub = core.hub.lock();
        let shown = &hub.session.alerts.kept.shown;
        assert_eq!((shown.len(), shown[0].id), (SHOWN, 2));
    }

    #[test]
    fn a_refused_answer_says_why() {
        let (core, server) = alerted();
        core.answer_alert(answer(5, Some(false), Some("use rg")));
        let (key, payload) = asked(&server).remove(0);
        assert_eq!(payload["decision"], "decline");
        assert_eq!(payload["text"], "use rg");
        server.replies(&core, &key, Err("This was answered already."));
        let ended = core.take_answers().remove(0);
        assert_eq!(
            ended.error.as_deref(),
            Some("This was answered already. Your text is in the conversation's composer.")
        );
    }

    #[test]
    fn without_a_push_service_nothing_is_registered_and_the_connection_is_kept() {
        let core = core();
        core.set_notifications(true);
        let server = online_with(&core, config());
        assert_eq!(keys(&server), [OPEN]);
        assert!(core.keeps_connection());
        // Turned off while the server was out of reach: it still alerts this phone.
        server.replies(&core, OPEN, Ok(state(true, json!([]))));
        assert_eq!(keys(&server), [UNREGISTER]);
        endpoint(&core);
        assert_eq!(keys(&server), [REGISTER]);
        server.replies(&core, REGISTER, Ok(Value::Null));
        assert!(!core.keeps_connection());
        let notice = core.push_stopped(Some("The push app was removed.".into()));
        assert_eq!(notice.unwrap().say, "The push app was removed.");
        assert_eq!(keys(&server), [UNREGISTER]);
        assert!(core.keeps_connection());
        assert_eq!(core.push_stopped(Some("Again.".into())), None);
        // On screen it is said there.
        endpoint(&core);
        core.set_foreground(true);
        let toast = || core.hub.lock().session.toast.clone().map(|(text, _)| text);
        assert_eq!(core.push_stopped(Some("The keys are lost.".into())), None);
        assert_eq!(toast().as_deref(), Some("The keys are lost."));
        assert_eq!(core.push_refused("ntfy refuses.".into()), None);
        assert_eq!(toast().as_deref(), Some("ntfy refuses."));
        core.set_foreground(false);
        let notice = core.push_refused("ntfy refuses.".into()).unwrap();
        assert_eq!(notice.say, "ntfy refuses.");
    }

    #[test]
    fn an_older_server_is_asked_nothing() {
        let core = core();
        endpoint(&core);
        let server = online_with(&core, json!({"settings": {}}));
        core.refresh_alerts();
        core.set_foreground(true);
        assert_eq!(keys(&server), [""; 0]);
        assert!(!core.alerts_view().supported);
        core.answer_alert(answer(5, Some(true), None));
        server.requests();
    }

    #[test]
    fn a_phone_signed_out_or_that_left_is_alerted_no_more() {
        let (core, server) = alerted();
        let out = json!({"v": 1, "type": "signedOut", "environmentId": "here"}).to_string();
        let notice = posted(&core, out.clone()).unwrap();
        assert_eq!(notice.title, "Pluto was signed out");
        assert_eq!(came(&core, out), PushShown::Nothing);
        assert!(!core.alerts_view().registered);
        // What the push service still held.
        assert_eq!(came(&core, push(4, json!({}))), PushShown::Nothing);
        endpoint(&core);
        server.replies(&core, REGISTER, Ok(Value::Null));
        assert!(posted(&core, push(4, json!({}))).is_some());
        core.disconnect();
        assert!(!core.alerts_view().has_endpoint);
        let kept = core.hub.lock().session.alerts.kept.clone();
        assert!(kept.had.is_empty() && kept.shown.is_empty());
        assert_eq!(came(&core, push(5, json!({}))), PushShown::Nothing);
        drop(server);
    }

    #[test]
    fn a_chat_alerts_when_its_owner_asks_for_it() {
        let (core, server) = alerted();
        let list = json!({"kind": "snapshot", "snapshot": {"snapshotSequence": 1,
            "projects": [{"id": "c", "title": "Chats", "workspaceRoot": "/fixture/chats"},
                {"id": "p", "title": "Demo", "workspaceRoot": "/fixture/demo"}],
            "threads": [{"id": "a", "title": "A", "projectId": "c", "status": "idle"},
                {"id": "b", "title": "B", "projectId": "p", "status": "idle"}]}});
        server.says(&core, Event::Data(Route::Shell, list));
        assert_eq!(core.chat_alerts("a".into()), Some(false));
        assert_eq!(core.chat_alerts("b".into()), None);
        core.set_chat_alerts("a".into(), true);
        assert_eq!(core.chat_alerts("a".into()), Some(true));
        let (key, payload) = asked(&server).remove(0);
        assert_eq!(payload, json!({"threadId": "a", "on": true}));
        server.replies(&core, &key, Err("The server could not save this."));
        server.replies(&core, REFRESH, Ok(state(true, json!([]))));
        assert_eq!(core.chat_alerts("a".into()), Some(false));
    }

    #[test]
    fn the_file_holds_what_the_phone_must_not_forget() {
        let dir = std::env::temp_dir().join(format!("pluto-alerts-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut alerts = PhoneAlerts::load(Some(&dir));
        alerts.change(|kept| {
            kept.endpoint = Some(Endpoint {
                url: "https://push.example/a".into(),
                p256dh: "public".into(),
                auth: "auth".into(),
            });
            kept.server = Some("here".into());
            kept.registered = true;
            kept.signed_out = true;
            kept.named = vec![3, 5];
            kept.shown = vec![Shown { place: None, id: 4 }];
        });
        for id in 0..=KEPT as u64 {
            assert!(alerts.had(id, id % 2 == 0));
        }
        alerts.store.finish();
        let again = PhoneAlerts::load(Some(&dir));
        assert_eq!(again.kept, alerts.kept);
        assert_eq!(again.kept.had.len(), KEPT);
        assert!(again.push());
        // Damaged, it starts over with a name of its own.
        std::fs::write(dir.join(FILE), "{").unwrap();
        let over = PhoneAlerts::load(Some(&dir));
        assert_ne!(over.kept.device, alerts.kept.device);
        assert!(!over.push());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
