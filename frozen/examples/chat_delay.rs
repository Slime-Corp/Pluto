//! Measures the delay that the client adds to a chat, in a real window: from Enter to the message on
//! the socket, and from the answer's first word on the socket to the end of the painting of the
//! frame that shows it. A relay between the client and the server notes when each passes. How long
//! the compositor then takes to show the frame is not counted, as for the start (`live.rs`).
//!
//! It sends messages, so it runs only where the agents have nothing but the fake model:
//! `scripts/chat-agents.mjs --client=<this program>` starts it there, with answers of its own.
//!
//! usage: chat_delay <host:port> <token-file> <thread-title-prefix> <messages>
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui;
use pluto::app::{App, Options};
use zeroize::Zeroizing;

/// The message of a turn, by which the fake model knows it, and how its answer begins.
fn message(turn: usize) -> String {
    format!("[turn {turn}] What is a good name for a cat?")
}
fn answer(turn: usize) -> String {
    format!("W{turn:03}")
}

/// What the relay looks for, and when it passed.
#[derive(Default)]
struct Watched {
    sent: String,
    sent_at: Option<Instant>,
    heard: String,
    heard_at: Option<Instant>,
}

/// The start of a frame of the client's, whole or not: its text without its mask.
fn unmasked(buffer: &mut Vec<u8>) -> Option<Vec<u8>> {
    let length = usize::from(*buffer.get(1)? & 0x7f);
    let (length, at) = match length {
        126 => (
            usize::from(u16::from_be_bytes(buffer.get(2..4)?.try_into().ok()?)),
            4,
        ),
        127 => (
            u64::from_be_bytes(buffer.get(2..10)?.try_into().ok()?) as usize,
            10,
        ),
        short => (short, 2),
    };
    let mask: [u8; 4] = buffer.get(at..at + 4)?.try_into().ok()?;
    let body = buffer.get(at + 4..at + 4 + length)?;
    let text = body
        .iter()
        .zip(mask.iter().cycle())
        .map(|(byte, key)| byte ^ key)
        .collect();
    buffer.drain(..at + 4 + length);
    Some(text)
}

fn holds(bytes: &[u8], words: &str) -> bool {
    !words.is_empty()
        && bytes
            .windows(words.len())
            .any(|part| part == words.as_bytes())
}

/// Passes on what the client says to the server, and notes the message watched for.
fn pass_up(mut client: TcpStream, mut server: TcpStream, watched: &Mutex<Watched>) {
    let mut bytes = vec![0; 1 << 16];
    let mut frames = Vec::new();
    let mut is_socket = false;
    while let Ok(count @ 1..) = client.read(&mut bytes) {
        let at = Instant::now();
        if server.write_all(&bytes[..count]).is_err() {
            break;
        }
        if !is_socket {
            // The handshake is a request of its own, which the client's frames follow.
            is_socket = holds(&bytes[..count], "Upgrade: websocket");
            continue;
        }
        frames.extend_from_slice(&bytes[..count]);
        while let Some(text) = unmasked(&mut frames) {
            let mut watched = watched.lock().unwrap();
            if watched.sent_at.is_none() && holds(&text, &watched.sent) {
                watched.sent_at = Some(at);
            }
        }
    }
    let _ = server.shutdown(std::net::Shutdown::Both);
}

/// Passes on what the server says to the client, and notes the answer watched for.
fn pass_down(mut server: TcpStream, mut client: TcpStream, watched: &Mutex<Watched>) {
    let mut bytes = vec![0; 1 << 20];
    while let Ok(count @ 1..) = server.read(&mut bytes) {
        {
            let mut watched = watched.lock().unwrap();
            if watched.heard_at.is_none() && holds(&bytes[..count], &watched.heard) {
                watched.heard_at = Some(Instant::now());
            }
        }
        if client.write_all(&bytes[..count]).is_err() {
            break;
        }
    }
    let _ = client.shutdown(std::net::Shutdown::Both);
}

/// Listens in the server's place, and gives the address.
fn relay(server: String, watched: Arc<Mutex<Watched>>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
    let address = format!("http://{}", listener.local_addr().expect("its address"));
    std::thread::spawn(move || {
        for client in listener.incoming().flatten() {
            let onward = TcpStream::connect(&server).expect("the server");
            for stream in [&client, &onward] {
                stream.set_nodelay(true).expect("no delay");
            }
            let (from, to) = (client.try_clone().unwrap(), onward.try_clone().unwrap());
            let up = watched.clone();
            std::thread::spawn(move || pass_up(from, to, &up));
            let down = watched.clone();
            std::thread::spawn(move || pass_down(onward, client, &down));
        }
    });
    address
}

fn draws(shape: &egui::Shape, needle: &str) -> bool {
    match shape {
        egui::Shape::Text(text) => text.galley.text().contains(needle),
        egui::Shape::Vec(shapes) => shapes.iter().any(|shape| draws(shape, needle)),
        _ => false,
    }
}

/// Whether the frame being drawn shows these words.
fn is_drawn(ctx: &egui::Context, words: &str) -> bool {
    let layers: Vec<egui::LayerId> = ctx.memory(|memory| memory.layer_ids().collect());
    ctx.graphics(|graphics| {
        layers
            .iter()
            .filter_map(|layer| graphics.get(*layer))
            .flat_map(egui::layers::PaintList::all_entries)
            .any(|entry| draws(&entry.shape, words))
    })
}

enum Phase {
    /// Waiting for the threads, then for the chat.
    Opening,
    /// Its text typed, waiting for a moment without a frame.
    Typed,
    /// Enter was pressed at this moment, and the next frame has it.
    Pressed(Instant),
    /// Waiting for the answer to be drawn.
    Asked(Instant),
    /// Drawn by the frame that began then, whose painting eframe tells in the next one.
    Drawn { asked: Instant, began: Instant },
    /// The answer goes on: the next message waits for its end.
    Resting(Instant),
}

struct Delay {
    app: App,
    watched: Arc<Mutex<Watched>>,
    title: String,
    messages: usize,
    turn: usize,
    phase: Phase,
    began: Instant,
    events: Vec<egui::Event>,
    to_socket: Vec<f64>,
    to_pixel: Vec<f64>,
}

/// Lets nothing else be drawn meanwhile, then wakes the client as a key does.
const PAUSE: Duration = Duration::from_millis(400);

fn milliseconds(from: Instant, to: Instant) -> f64 {
    to.saturating_duration_since(from).as_secs_f64() * 1000.0
}

fn say(name: &str, values: &[f64]) {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let at = |part: f64| sorted[((sorted.len() - 1) as f64 * part).round() as usize];
    println!(
        "{name}: median {:.2} ms, p95 {:.2}, largest {:.2} ({} messages)",
        at(0.5),
        at(0.95),
        at(1.0),
        sorted.len()
    );
}

impl eframe::App for Delay {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, input: &mut egui::RawInput) {
        input.focused = true;
        input.events.append(&mut self.events);
        if let Phase::Pressed(at) = self.phase {
            if at > Instant::now() {
                return;
            }
            let key = |pressed| egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            };
            input.events.extend([key(true), key(false)]);
            self.phase = Phase::Asked(at);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let began = Instant::now();
        self.app.ui(ui, frame);
        assert!(
            self.began.elapsed() < Duration::from_secs(100),
            "stuck at message {}",
            self.turn
        );
        match self.phase {
            Phase::Opening => {
                let is_open = self.app.selected_thread_id().is_some() && self.app.is_loaded();
                if is_open {
                    self.type_next(&ctx);
                } else if self.app.selected_thread_id().is_none() {
                    self.app.open_thread_titled(&self.title);
                }
                ctx.request_repaint_after(Duration::from_millis(50));
            }
            Phase::Typed => {
                let pressed = Instant::now() + PAUSE;
                self.phase = Phase::Pressed(pressed);
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(pressed.saturating_duration_since(Instant::now()));
                    ctx.request_repaint();
                });
            }
            Phase::Asked(asked) if is_drawn(&ctx, &answer(self.turn)) => {
                self.phase = Phase::Drawn { asked, began };
                ctx.request_repaint();
            }
            Phase::Drawn { asked, began } => {
                let painted =
                    began + Duration::from_secs_f32(frame.info().cpu_usage.unwrap_or(0.0));
                let watched = self.watched.lock().unwrap();
                let sent = watched.sent_at.expect("the message went through the relay");
                let heard = watched.heard_at.expect("so did the answer");
                self.to_socket.push(milliseconds(asked, sent));
                self.to_pixel.push(milliseconds(heard, painted));
                self.phase = Phase::Resting(Instant::now() + Duration::from_millis(600));
                ctx.request_repaint_after(Duration::from_millis(610));
            }
            Phase::Resting(until) if Instant::now() >= until => {
                self.turn += 1;
                if self.turn < self.messages {
                    self.type_next(&ctx);
                    return;
                }
                // The first message also starts the agent and lays the chat out for the first time.
                say("from Enter to the socket", &self.to_socket[1..]);
                say(
                    "from the socket to the first word painted",
                    &self.to_pixel[1..],
                );
                let both: Vec<f64> = self
                    .to_socket
                    .iter()
                    .zip(&self.to_pixel)
                    .map(|(a, b)| a + b)
                    .collect();
                say("both", &both[1..]);
                println!(
                    "the first message of all: {:.2} and {:.2} ms",
                    self.to_socket[0], self.to_pixel[0]
                );
                std::process::exit(0);
            }
            _ => {}
        }
    }
}

impl Delay {
    fn type_next(&mut self, ctx: &egui::Context) {
        let text = message(self.turn);
        *self.watched.lock().unwrap() = Watched {
            sent: text.clone(),
            heard: answer(self.turn),
            ..Default::default()
        };
        self.events.push(egui::Event::Text(text));
        self.phase = Phase::Typed;
        ctx.request_repaint();
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 5 || std::env::var_os("CHAT_AGENTS_ROOT").is_none() {
        eprintln!("run by scripts/chat-agents.mjs --client, which has no agent of the owner's");
        std::process::exit(2);
    }
    let token = std::fs::read_to_string(&args[2]).expect("token file");
    let watched = Arc::new(Mutex::new(Watched::default()));
    let options = Options {
        server: Some(relay(args[1].clone(), watched.clone())),
        token: Some(Zeroizing::new(token.trim().to_owned())),
        client_settings_path: None,
        block_turn_starts: false,
    };
    let (title, messages) = (
        args[3].clone(),
        args[4].parse().expect("a number of messages"),
    );
    eframe::run_native(
        "pluto-measure",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_title("Pluto")
                .with_app_id("pluto-measure")
                .with_inner_size([1440.0, 900.0]),
            wgpu_options: eframe::egui_wgpu::WgpuConfiguration {
                surface: eframe::egui_wgpu::SurfaceConfig::LOW_LATENCY,
                ..Default::default()
            },
            ..Default::default()
        },
        Box::new(move |cc| {
            Ok(Box::new(Delay {
                app: App::new(cc, options),
                watched,
                title,
                messages,
                turn: 0,
                phase: Phase::Opening,
                began: Instant::now(),
                events: Vec::new(),
                to_socket: Vec::new(),
                to_pixel: Vec::new(),
            }))
        }),
    )
}
