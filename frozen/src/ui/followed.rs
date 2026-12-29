//! A state that the server tells whole, again at each change: its stream, for as long as the client
//! is connected.
//!
//! What was heard stays when the connection drops, and is old until the server says it again: a
//! page shows it, and asks nothing from it. A stream that ends on its own is asked for again, less
//! and less often (`pluto_core::server_link::retry_delay`), and at once on a new connection. A
//! server that does not know the request is asked again only then.

use eframe::egui;
use pluto_core::server_link::{STABLE, retry_delay};
use serde_json::{Value, json};

use crate::protocol::{Action, UNKNOWN_REQUEST};
use crate::ui::widgets::draw_again_in;

pub(crate) struct Followed {
    /// The key of the stream, and the request that opens it.
    key: String,
    method: &'static str,
    payload: Value,
    stream: Stream,
    /// How many times in a row the stream ended soon after it was asked for.
    failures: u32,
    /// Since when the stream says something, on egui's clock.
    heard_since: Option<f64>,
    /// It was heard on the connection that stands.
    fresh: bool,
    /// Why nothing is heard, or could not be read.
    failure: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Stream {
    /// To be asked for as soon as there is a connection.
    #[default]
    Wanted,
    /// Asked for. A connection that comes back opens it again by itself.
    Open,
    /// The server ended it.
    Ended,
    /// To be asked for again at this time, on egui's clock.
    Later(f64),
    /// The server does not know the request.
    Refused,
}

impl Followed {
    pub(crate) fn new(key: &'static str, method: &'static str) -> Self {
        Self::of(key.into(), method, json!({}))
    }

    /// A state of which the server keeps several: `payload` names the one that is followed.
    pub(crate) fn of(key: String, method: &'static str, payload: Value) -> Self {
        Self {
            key,
            method,
            payload,
            stream: Stream::default(),
            failures: 0,
            heard_since: None,
            fresh: false,
            failure: None,
        }
    }

    pub(crate) fn is_fresh(&self) -> bool {
        self.fresh
    }

    pub(crate) fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }

    /// Whether the server was ever asked, and is not forgotten since.
    pub(crate) fn is_followed(&self) -> bool {
        self.stream != Stream::Wanted
    }

    /// At each frame while there is a connection: what to send for the state to be heard.
    pub(crate) fn watch(&mut self, ctx: &egui::Context) -> Option<Action> {
        let now = ctx.input(|input| input.time);
        if self.fresh {
            self.heard_since.get_or_insert(now);
        }
        if self.stream == Stream::Ended {
            let since = self.heard_since.take();
            let lasted = since.is_some_and(|since| now - since >= STABLE.as_secs_f64());
            self.failures = if lasted { 1 } else { self.failures + 1 };
            self.stream = Stream::Later(now + retry_delay(self.failures).as_secs_f64());
        }
        match self.stream {
            Stream::Wanted => {}
            Stream::Later(at) if at <= now => {}
            Stream::Later(at) => {
                draw_again_in(ctx, (at - now) as f32);
                return None;
            }
            Stream::Open | Stream::Ended | Stream::Refused => return None,
        }
        self.stream = Stream::Open;
        Some(Action::Stream {
            key: self.key.clone(),
            method: self.method,
            payload: self.payload.clone(),
        })
    }

    /// What the server said, as `read` makes it out. What was heard before stands when there is
    /// nothing to read, with the reason in [`Self::failure`].
    pub(crate) fn hear<T>(
        &mut self,
        result: &Result<Value, String>,
        read: impl Fn(&Value) -> Option<T>,
    ) -> Option<T> {
        let ended = "The server stopped telling it.";
        match result.as_ref().map_err(String::as_str) {
            // A stream ends with nothing.
            Ok(Value::Null) => self.end(Stream::Ended, ended),
            Err(UNKNOWN_REQUEST) => {
                self.end(Stream::Refused, "This version of the server cannot say.");
            }
            Err(error) => self.end(Stream::Ended, error),
            Ok(value) => match read(value) {
                Some(state) => {
                    self.fresh = true;
                    self.failure = None;
                    return Some(state);
                }
                None => {
                    let why = "The server's answer is in a form that Pluto cannot read.";
                    self.failure = Some(why.into());
                }
            },
        }
        None
    }

    /// The server ended the stream, for the reason `why`.
    fn end(&mut self, stream: Stream, why: &str) {
        self.fresh = false;
        self.stream = stream;
        self.failure = Some(why.to_owned());
    }

    /// The stream is over, and is not to be opened again with the next connection.
    pub(crate) fn is_over(&self) -> bool {
        matches!(self.stream, Stream::Ended | Stream::Refused)
    }

    /// The connection dropped.
    pub(crate) fn lose(&mut self) {
        self.fresh = false;
        if self.stream != Stream::Open {
            self.stream = Stream::Wanted;
        }
        self.failures = 0;
        self.heard_since = None;
        self.failure = None;
    }

    /// Asks again at once; what to send first.
    pub(crate) fn retry(&mut self) -> Option<Action> {
        self.failure = None;
        let was_open = std::mem::take(&mut self.stream) == Stream::Open;
        was_open.then(|| Action::StopStream(self.key.clone()))
    }

    /// Another server, or one that tells it no more; what to send to the one that did.
    pub(crate) fn forget(&mut self) -> Action {
        *self = Self::of(self.key.clone(), self.method, self.payload.clone());
        Action::StopStream(self.key.clone())
    }
}
