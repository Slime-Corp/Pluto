# Architecture

The code as it is now: its parts, what depends on what, and how the clients speak to the server.
Where Pluto is going is in [`ROADMAP.md`](ROADMAP.md) and [`plan/`](plan/README.md); this file changes when the
code does.

## The parts

Pluto is two clients over one shared Rust core. Both speak to one server, `pluto-server`, called
*the fork* here: T3 Code's server with Pluto's additions, in TypeScript, outside this repository
([its rules](rules/following-t3-code.md)).

The repository holds two Cargo workspaces
([ADR-0053](adr/0053-the-frozen-code-in-a-workspace-of-its-own.md)). `frozen/` holds the clients:
the desktop client, `pluto-core`, `pluto-ffi` and `uniffi-bindgen`, with its own lock file, `deny`
policy and fuzzing targets; the name dates from when they were frozen. The root's, in `crates/`,
holds the tools (the fake model, the recordings, the measures) and the durable write, which the core takes
[at Stage C](plan/c1-the-core-behind-one-door.md). The harness of 2026-11-15 to 2026-12-24 is whole under the tag
`archive/harness-2026-12-28`. Both build into the root's `target/`. The root never depends on the
clients' code: `cargo deny` refuses its crates there, and `scripts/dependency-direction.py` checks
the direction between the root's crates by the layers of `dependency-direction.toml`.

DeepSeek's, Mistral's and the local models are reached through OpenCode, by T3's own driver
([ADR-0112](adr/0112-deepseek-mistral-and-local-models-through-opencode.md)). The agents that Pluto
no longer drives are named in one list, `RETIRED_DRIVERS` in `pluto-core`: their threads are read,
and say why they cannot go on.

| Part | Where | What it is | Size |
|---|---|---|---|
| Desktop client | `frozen/src/` | The native client, on egui and eframe, for Linux | 310,000 lines of Rust |
| Shared core | `frozen/crates/pluto-core` | The connection to the server, the model of its state, and the timeline built from it. No UI | 77,000 lines |
| Android bindings | `frozen/crates/pluto-ffi` | The core wrapped for Kotlin with UniFFI, and the phone's screen data | 14,600 lines |
| Bindings generator | `frozen/crates/uniffi-bindgen` | UniFFI's command line, which Gradle runs to write the Kotlin bindings | 3 lines |
| Android app | `android/` | Kotlin and Compose over `pluto-ffi` ([ADR-0002](adr/0002-the-android-app-until-uwui.md)) | 10,500 lines of Kotlin |
| Fake model | `crates/pluto-fake-model` | A scripted model service over Anthropic's Messages, OpenAI's Responses and Chat Completions, and Ollama's APIs, for the rivals' bench ([ADR-0026](adr/0026-the-rivals-measured-how.md)), with a chat mode for chat applications ([ADR-0028](adr/0028-the-open-rivals-and-the-web-chats-measured.md)). Used by no client | 3,000 lines |
| Input tool | `crates/pluto-input` | The rivals' bench's one virtual keyboard and pointer for a whole run, on Wayland's virtual input protocols, driven through a pipe ([ADR-0028](adr/0028-the-open-rivals-and-the-web-chats-measured.md)). Used by no client | 600 lines |
| Measuring from outside | `crates/pluto-measure` | Samples a cgroup's processes and threads: memory, processor, wake-ups, for the rivals' bench. Used by no client | 1,100 lines |
| Durable write | `crates/pluto-platform` | The write of a whole file that survives a crash and a power loss, on Linux, macOS and Windows ([ADR-0066](adr/0066-the-durable-write-and-the-one-writer-lock.md)). Used by no client yet | 450 lines |
| Recordings | `crates/pluto-recording` | Agents' sessions recorded and replayed, for the drivers' tests; with a harness that replays them into the fork ([ADR-0025](adr/0025-agents-sessions-recorded-and-replayed.md)). No UI, used by no client | 5,100 lines of Rust, 2,000 of TypeScript in `fork-harness/` |

What depends on what:

```text
pluto (frozen/src/) ──────────────────┐
                                      ├──> pluto-core ──> WebSocket and HTTP ──> the fork
android/ ──(JNA)──> pluto-ffi ────────┘
```

`android/` loads `libpluto_ffi.so` through JNA; `pluto-ffi` depends on `pluto-core`.

`pluto-core` depends on no UI crate. It reaches the interface only through `Repaint`, a callback
each client gives it (`frozen/crates/pluto-core/src/lib.rs`).

## How the clients speak to the fork

The connection is in `frozen/crates/pluto-core/src/protocol.rs`, and the calls outside the socket in
`frozen/crates/pluto-core/src/http.rs`, both shared by the two clients. Only the desktop's view of
the server's browser tabs opens a socket of its own (`frozen/src/server_browser.rs`). It is T3's
protocol ([the rules](rules/following-t3-code.md#the-client)).

- **Transport.** One WebSocket, `ws(s)://<server>/ws?orchestrationProtocol=2` (`socket_url`),
  through tungstenite and rustls with the system's roots. Plain `ws://` is accepted only towards
  loopback, private and link-local addresses and 100.64.0.0/10; anything else needs TLS.
- **Messages.** Effect RPC's JSON envelopes, not JSON-RPC. The client sends `Request` (an id, a
  method, a payload), `Ack`, `Interrupt` and `Ping`. The server answers with `Chunk` (values of a
  stream, each acknowledged) and `Exit` (success or failure of a request).
- **Authentication.** A bearer token in the `Authorization` header of the WebSocket's upgrade and of
  every HTTP call. The owner issues it on the server (`pluto-server auth session issue`) and pastes
  it in the connection screen, or gives the desktop client a file with `--token-file`. The core
  holds it in a `Zeroizing` string; the desktop never writes it to disk, and the phone seals it with
  a key of the Android Keystore (`Secret.kt`).
- **Opening.** The client subscribes to `subscribeServerConfig`. The first snapshot must announce
  orchestration protocol 2, or the connection fails; it must arrive within 15 seconds. Then the
  client subscribes to the shell (`orchestration.subscribeShell`: projects and threads) and to the
  server's lifecycle. After a cut, the list goes on from the sequence held (`server_link/`,
  `listing.rs`), or comes whole when the server or its version changed. The phone asks for it without
  the settled threads, and for those a page at a time when they are looked for
  (`model/older_threads.rs`); the desktop asks for all, taking an absent thread for a deleted one.
- **A thread.** Selecting one subscribes to `orchestration.subscribeThread`: a snapshot first, then
  events in sequence, applied to the model (`model.rs`). Older history is fetched over HTTP
  (`GET /api/orchestration/threads/<id>/history`, `http.rs`).
- **Commands.** A message, a new thread or any change goes out as
  `orchestration.dispatchCommand` (builders in `commands.rs`). Other calls are one-shot requests or
  streams (`Action` in `protocol.rs`). A stream the server needs only to keep measuring is held
  (`Action::Hold`): its values are dropped, and it ends 15 seconds after its last renewal.
- **Sent once.** What starts or feeds a turn (a message, a new thread, an answer, an approval) is kept
  by `ServerLink` until its receipt, in memory and 32 at most (`server_link/deliveries.rs`), with the
  steps that a message goes after: its images, the fork of its thread, the approvals it declines.
  Without a receipt it goes again under the same ids, which the server does once. What it would do
  twice if asked twice at once (storing images, copying files, making a new thread) goes again only
  after a cut, however slow. What a thread sends next stays behind what waits there, but for the
  owner's answer to its agent. Nothing goes to another server, nor does an answer to a thread that
  asks nothing any more. It comes back to its writer only when refused or taken back
  (`app/waiting.rs` on the desktop, `waiting.rs` in `pluto-ffi`).
- **Liveness.** A ping every 15 seconds; 45 seconds without a word from the server is a lost
  connection. When the window or the app comes back to the front, a ping must be answered within 6
  seconds. A request without an answer after its threshold is reported as slow (`Event::Slow`),
  so the interface can say a command may have been accepted.
- **The link to a server.** The desktop's `App` and the phone's `Session` each hold one
  `ServerLink` (`frozen/crates/pluto-core/src/server_link.rs`): the server's address, its key in
  memory, its own id (`environmentId`), the connection, whether its first snapshot came, and when a
  lost server is tried again. The delays are T3's, up to five minutes; none runs without a network.
  Coming back to the front, the network's return and the owner each try at once. A key refused
  (HTTP 401) is tried only on those three, never on a timer, and the desktop's notice says so ahead
  of the thread's activity. The link says when; the client waits: a frame on the desktop,
  `CoreTimer.kt` on Android. The desktop finds that the machine slept by the wall clock, and
  tries again at its next frame. It does not watch the network.
- **Several servers.** `frozen/crates/pluto-core/src/merged_threads.rs` merges their lists of
  threads and names those that do not answer. No client uses it before uwui
  ([ADR-0110](adr/0110-several-servers-wait-for-uwui.md)).

### The threads of the core

`Connection::open` starts one thread, `t3-connection`, which owns the socket. It sleeps in `poll()`
on the socket and on an `eventfd` that the interface writes to when it has something to send. It
hands each event to the interface on a channel of 128 entries, then calls `Repaint`. If the
interface falls behind, the channel fills and the worker waits; it does not mistake that wait for a
silent server. Two short-lived threads make the HTTP calls: `t3-auth-session` and `t3-history`.

## The desktop client

- **Start.** `frozen/src/main.rs` reads the arguments (`--server`, `--token-file`,
  `--settings-file`, `pluto://` links), hands a link to an instance already running over a Unix socket
  (`frozen/src/ui/prompt_links.rs`), and starts eframe on wgpu.
- **State.** One `App` struct (`frozen/src/app.rs`) holds the server's state as
  `pluto_core::model::State` and every screen's own state. Each file of `frozen/src/ui/` adds an
  `impl App` block for its screen: there is no layer between the screens and the state.
- **Replies.** `App::send` notes which composer asked for each request and command
  (`frozen/src/app/replies.rs`); its reply is handled on that composer's behalf, whichever thread is
  open by then. The core follows one thread or several (`State::select`, `State::follow`), each with
  its own subscription; the desktop follows the open one.
- **The keyboard.** egui's focus is its only owner: the composer (`composer_focus.rs`), a field, or a
  terminal (`terminal_surface/focus.rs`). A key that acts on the thread first asks that no one holds
  it.
- **One deciding key for each frame.** A slow frame receives several presses at once. What follows a
  shortcut, Enter, Escape or Tab waits for the next frame (`ui/key_order.rs`), where the keyboard is
  where that press put it: words typed after Ctrl+K never reach the composer.
- **A request that has just come.** What asks the owner something takes no press for its first 0.6
  seconds, nor before the press under way is let go (`ui/request_wait.rs`): the second click of a
  double click, or a key held, would answer what nobody read. Every card whose answer leaves the
  client asks `takes_presses`, with its place on screen and what there is to read in it. So does
  whatever else comes or changes by itself and sends, gives an access or writes a setting: the
  question on agents' usage, a notice, a toast, the voice dialog, the button that takes a page or
  hands it over. A screen reader is told that their buttons are disabled meanwhile. The requests of
  a thread are settled once a frame, before they are drawn (`App::settle_requests`).
- **Two threads on screen.** A tab of the right panel may show a subagent, a side chat or another
  thread beside the main one (`frozen/src/app/panes.rs`), each with its own composer. `App` has one set of fields for the thread it draws; the
  panel's wait aside and are exchanged with them for the time it is drawn, so both threads share the
  same code. What runs outside that time (an answer of the server, a dialog, a menu) names its
  thread, and never reads the open one's fields for it. The last thread pressed alone reads the keys, and never one that the
  panel covers: `app/layout.rs` lays the window out before the keys are handed out.
  When both change at once, one lays out its answer in this frame and the other in the next. The
  panel's thread is followed only while its tab is shown.
- **An agent set up from its page** (`ui/providers/`). A sign-in that needs a terminal runs in one lent
  by `terminal_surface.rs`; what is typed there is wiped, as is its screen, when the step or the page
  ends. An installation shows its source and its command first: no server tells them, so
  `pluto-core`'s `provider_setup.rs` holds those of T3's scripts, by server version. An agent of the
  ACP registry is found, installed and named in the "Add provider instance" dialog; a page it asks to
  open shows its site, and opens on a press.
- **A screen reader.** `ui/announcer.rs` says, through accesskit, what changed without the keyboard
  moving: an answer that ends or fails, a request that waits, a toast. An event said by the announcer
  is not said again by its toast. Nothing is followed while no screen reader listens.
- **A rewind on its way.** The prompt comes back once the thread says that the rewind is over, and no
  turn starts in that thread before: `may_start_turn_in` is asked wherever one starts.
- **The settings' width.** `ui/settings/layout.rs` gives every page its width and says how a text and
  its controls share a line, or go one under the other. A page draws in the width it is given. What
  measures a row draws it too. `settings/width_tests.rs` opens each page of `PAGES` from the
  narrowest window to a 4K one, with the pointer and with the keyboard.
- **Each frame.** `App::ui` drains the connection's channel (`poll_events`), applies the events,
  then draws. egui redraws only when an input or a `request_repaint` asks it to.
- **Work off the interface's thread.** Network, disk and slow work run on threads that send their
  result back and call `request_repaint`: the core's connection, syntax highlighting
  (`frozen/src/highlight.rs`, a worker thread; code shows uncoloured until its colours arrive), the
  preview browser, the writer of the client's own files (`frozen/src/persist.rs`, a thread named
  `pluto-files` that lives as long as the app), and short threads started across `frozen/src/ui/`
  (attachments, images, favicons, diagrams, search).
- **Other programs.** The client starts some of the machine's own: a Chromium-family browser for
  previews, `ffmpeg` and `ffprobe` for videos, `wl-copy`, `wl-paste` or `xclip` for the clipboard's
  images, `pw-record`, or `ffmpeg` without it, for the microphone, `notify-send`, `xdg-open`, and
  `fc-match` and `fc-list` for fonts.
- **Terminal.** `frozen/src/terminal.rs` uses `alacritty_terminal` as an emulator only. The shell
  runs on the server; its input and size go out as `terminal.write` and `terminal.resize`.
- **Preview.** `frozen/src/preview.rs` drives a local headless Chromium-family browser over the
  DevTools protocol and paints its screencast frames. A tab that shows an agent's page or an MCP app
  is held (`frozen/src/preview/guard.rs`,
  [ADR-0109](adr/0109-one-chromium-a-closed-proxy-for-pages.md)): it lives in a browser context
  whose proxy leads nowhere but for the hosts it may reach, each of its requests is checked before
  it leaves (DevTools' `Fetch` domain), and each document it loads is handed over with a
  Content-Security-Policy header. A page reaches its own folder on the server, and scripts, styles
  and fonts of a short list of hosts (`html_render::page_policy`, `page_may_load`); an app, the
  origins it declares (`mcp_app::content_security_policy`, `app_may_load`). Neither opens a window or
  a tab: a link that the owner clicks in one shows its address before it opens in their browser
  (`ui/page_links.rs`). A change of server closes them (`leave_pages`). A page in
  the chat is laid out at its whole height, up to 20,000 pixels, and past 2,000 the browser draws
  only a window of it around what is seen (`frozen/src/preview/window.rs`); a taller page scrolls
  inside its frame once the frame's end is in view (`scroll_page`). A page's size and its
  window change once the browser has shown the last change, and never while it takes a still, after
  which Chromium gives the page back its former size (`follow` in `preview.rs`). In the studio, a page
  wider than its panel is laid out at the width it needs and drawn smaller (`ui/design/fit.rs`).
- **The server's browser.** `frozen/src/server_browser.rs` shows the server's own browser tabs,
  streamed as JPEG frames over a second WebSocket (`/api/preview-stream/ws`), one thread a tab,
  asleep until a frame comes or the owner does something (`pluto_core::wake`). A tab that is not on
  screen asks the server to pause its stream; one that is cut starts anew, without what was left to
  send. The page's drop-down lists, file choosers and downloads come as messages
  (`server_browser/asks.rs`) that the client draws and answers itself
  (`ui/server_browser/asks.rs`), and so do its questions (`ui/server_browser/dialog.rs`). The client keeps each tab's address with
  the panel, and opens it again when a server that restarted has lost it. It asks for frames of
  the panel's own pixels (`fit_frames`). A tab of the owner's has their one profile
  ([ADR-0108](adr/0108-one-browser-profile-for-the-owner.md)): `ui/server_browser/profile.rs` clears
  it, and says so when the tab is handed to the agents. On Linux the server's next version starts Brave
  Origin, which blocks ads and trackers; `PLUTO.md` in `pluto-server` says how.
- **Keys on a page.** Each key goes to a page pressed and let go (`ui/preview/keys.rs`). While a
  page has the keyboard, only the browser's own shortcuts run, and Ctrl+Q; Shift+Escape gives it
  back, which a notice says when another shortcut is tried.
- **Theme.** `frozen/src/theme.rs` holds Pluto's palette, one constant: the client has no light
  theme. Fonts and icons are in `assets/`; their licenses in [`NOTICE.md`](../NOTICE.md).
  `frozen/src/ui/motion.rs` asks the desktop once, at start, whether its animations are off (GTK's
  setting): the client's then arrive at once.
- **Local files.** Settings, window size, drafts (with the side
  chats that were starting) and the interface's state are JSON files in
  `$XDG_CONFIG_HOME/pluto/`, written durably by one thread (`frozen/src/persist.rs`); a write that
  fails shows as a toast, and one that does not parse is set aside beside itself, as
  `<name>.unreadable-<seconds>`, before a write replaces it. Pluto writes no secret of its own there, but a browser tab's address is
  kept whole, with whatever it carries. Besides
  them: the notifications' icon in `$XDG_CACHE_HOME/pluto/`, the socket that receives `pluto://`
  links in `$XDG_RUNTIME_DIR`, and in the temporary directory the preview browser's throwaway
  profile. A pasted image stays in memory.
- **One model outside `frozen/src/ui/`.** `frozen/src/snooze.rs` holds the rules of snoozed threads.

- **The sidebar's rows are worked out once.** `sidebar_layout.rs` turns the threads, their groups,
  the filters and what is folded into a list of rows with their places, kept until one of them
  changes; a frame draws only the rows in view, so a thousand threads cost what fifteen do. Dragging,
  sweeping, selecting and the keyboard read that same list: an action never reaches a thread that
  the list does not show.
- **A frame never walks the list of threads.** A long-time user's holds thousands. `model::Threads`
  finds a thread by its id or its project, and gives the newest one and those that wait on the user,
  from an index made once after a change; its stamp says whether something worked out from the list
  still holds. `ui/frame_reads.rs` opens each page and fails when a frame where nothing changed
  reads the whole list.
- **What moves sets the pace.** Every frame draws the whole window. An animation asks for its next
  step with `widgets::draw_again_in`, never for a frame at once, which would draw at the screen's
  own rate. `app/reply_tests/frame_rate.rs` counts the frames of a working agent.

- **Links between machines belong to the servers.** Two servers talk to each other; the client asks
  its own to link one, to move a thread or to call the move off, and never connects to the other. A
  thread that left stays readable: `App::start_turn` and `App::send` let nothing more be sent from
  it, whatever button or key asks.

- **The keyboard in a list.** A line of the sidebar holds the keyboard by its identity
  (`ui/sidebar_keys.rs`), so that it stays the same line when the list moves; it takes the arrows only
  while it has the focus and nothing is open over it.
- **One page at a time in the workspace.** `App::page` says which page stands in place of the open
  thread: usage, pull requests, the Library, a new design, the workflows or the Bot. While one does,
  `is_out_of_sight` (`ui/shortcuts.rs`) stops every shortcut that acts on the thread it hides.
- **A pull request in the right panel.** Every read goes through the server, which asks the forge
  with its own sign-in: the client holds no forge's token. `pluto-core`'s `pull_requests/cache.rs`
  keeps what was read, bounded, and the server's signal that it changed is what reads it again, while
  the tab shows and the window has the focus. "Ask a question" and "Explain" fill the composer and
  never send. What the reader does to it (`pluto-core`'s `pull_requests/writes.rs`) is sent once,
  one write at a time for a pull request; the next waits until the page was read again. When an
  answer is lost nobody knows whether it was done: the page says so and reads the forge again. A
  merge, an update that rewrites the branch and the end of a branch ask first, in a dialog that
  answers for what it showed. Its text is a stranger's: which images load by themselves is decided in
  `pluto-core`'s `forge.rs`, at each redirect too
  ([ADR-0096](adr/0096-the-images-of-a-pull-request.md)).
- **The code of a pull request.** Its diff comes from the server in pages, over HTTP, each read and
  taken apart on a thread of its own. `pluto-core`'s `pull_requests/changes.rs` says what to ask
  for and keeps what came, within bounds of bytes, files and pages; `diff/effort.rs` bounds the work
  that a hostile patch may ask. The files kept are of the commit they came for: while those of a
  newer one are on their way, no line can be chosen and no review is sent. A comment that waits
  (`pull_requests/remarks.rs`) is kept with the lines it was written on. It follows them to new
  commits only when their place is certain; otherwise it is held and the page says why. The files
  marked as viewed leave together once the presses pause. The page and the diff panel draw their
  files with the same code (`ui/diff_panel.rs`).
- **The issues.** The page and an issue's tab (`ui/issues/`) read through the server too, only when it
  says that it has the `issues` capability; without it nothing is asked and one line says why.
  `pluto-core`'s `issues/list.rs` holds the list, its filters and each project's failures,
  `issues/cache.rs` the issues that were read, bounded. The list is read when it shows, when the
  server says that it changed, and never because time passes. What the user writes
  (`issues/writes.rs`) is sent once, one write at a time for an issue; when an answer is lost, the
  page says that nobody knows and reads the issue again. Labels and people are sent whole, so a
  change of them is applied to an issue read just before. A new issue is marked as sent on the disk
  before it leaves, so that a client that stops does not send it twice. What a tracker or the account
  does not allow (`issues/rights.rs`) has no control. A link lives in the thread, and one to a tracker
  that Pluto does not read (Linear, Jira) is kept as it came. The pages of issues and of pull requests
  share their fields, pickers, menus and the words of an outcome (`ui/forge/`).
- **Workflows run on the server**, from files in its folder. The client follows the runs only while
  their page shows. An answer names the run, the question and when it was asked: a question asked
  again is another one. After a lost connection nothing is answered, saved or deleted before the page
  has been read again.
- **[The Bot](bot.md) runs on the server** and looks at things there. The client follows its state for
  as long as it is connected, whatever page shows (`bot.subscribe`, the whole state at each change): the
  sidebar's row counts what is new, and its alerts come from it. A server without the `bot` capability
  shows none of it. What it tells goes through `ui/thread_notifications.rs`, in the threads' own mode.
  `pluto-core`'s `bot/teller.rs` keeps one event to one alert. A thread's notice waits up to 6 seconds
  of its own for the client's own alert of that thread and is dropped when it comes; a cut makes the
  wait start over. What the client told is known by its time: a notice that the server wrote before,
  or up to 10 seconds after for clocks that differ, is the same news. A thread on the screen is never
  told; one that the client keeps quiet about (another project is listed, its tag is hidden, it is
  snoozed) is, since the owner asked the Bot for it. The last notice that was told, and those that
  still waited, are kept for each server in `ui-state.json`: what came while Pluto was closed, or
  during a cut, makes one alert, and what was told is not told again at the next start. When the
  server starts its numbers again (its data was put back, its Bot is off, its list could not be read),
  what is new is known by the server's time. While the window has the focus, what the page shows is
  marked as read all together, and what was said of a thread or of a mission on the screen one by one; an alert that is
  opened, and the button of a notice, mark theirs too. Nothing is marked twice on one connection. When
  the state stops coming, the row says "Not heard" and the client asks for it again after a second or two,
  then less and less often, up to every five minutes; at once on a new connection, and only then of a
  server that does not know the request. After a cut, what is known stays on the page and nothing is
  asked before the state comes again, Undo and "Try again" included; a request cut on its way is said,
  and never sent twice by itself.
- **The conversation with the Bot is a thread like another** in a project that the server makes (`bot.openConversation`), and that
  both clients leave out of their lists by its folder (`pluto-core`'s `spaces.rs`). Its page alone opens it, and on the
  phone its alerts and what waits there for the owner ([the rules](rules/the-bots-conversation.md)).
- **A mission's work is the server's**, whatever client is open ([its rules](rules/bot-missions.md)):
  - *A turn*: the Bot's one clock wakes it, it [reads the list](rules/a-mission-reads-a-list.md) through the guard of
    the web tools, writes what is new or changed in [the mission's own file](rules/what-a-mission-keeps.md), compares the amounts itself, then
    has [the model that the person allowed](rules/a-mission-judges.md), without a tool, judge the rest. [A report](rules/a-mission-tells.md) is written there first,
    then the notice that names it goes the way of the Bot's others, down to the alerts.
  - *A client* has one line for each mission in the Bot's state. The page of one asks for the rest, some items and journal lines
    at a time, each time that its `version` moves (`pluto-core`'s `bot/mission_page.rs`). Both clients share the
    sentences, the limits and the form (`bot/mission.rs`, `bot/mission_draft.rs`).
  - *To begin one*: the form is typed, or filled by what the Bot proposes in its conversation; `bot.readList` shows what the page
    has; the person's yes to that is `bot.makeMission`, and nothing else is. The client draws the mission's id, a proposal has its own, so
    a yes that is sent again finds the mission that it made.
  - *What it found* reaches the Bot's conversation by a tool alone, as [a text from outside](rules/the-bots-rights.md#the-missions):
    from then on, all that its agent does waits for a yes.
- **On the phone, the Bot is `pluto-ffi`'s `bot.rs`** ([the rules](rules/the-bot-on-the-phone.md)): it follows the same state while
  the phone is connected. Its alerts do not come from it but from the server's pushes, as those of the threads
  (`phoneAlerts/phoneBot.ts` there). `ShareActivity` hands a page that another application shares to the core, which opens
  the form on it.
- **[The Library](library.md)'s kinds are the server's** ([the rules](rules/the-librarys-kinds.md)). The desktop follows them
  while it is connected (`libraryKinds.subscribe`, the whole state at each change, `ui/followed.rs`), the phone once
  its Library was opened. A design is asked in three steps: the server prepares its folder and its project
  (`libraryKinds.prepare`), what is attached is uploaded, then the thread starts as any other, in that folder. The server
  reads the folder's `.pluto/design.json` when the session starts, and gives the agent the kind, its rule, the size and
  the look. An image goes the same way ([its rules](rules/the-librarys-images.md)): the state says who can draw, the thread is
  started with the one chosen, and the server keeps what they drew in the folder, then says so on the thread's item.
- **The look of a project, directions and hand-offs** ([the rules](rules/looks-and-directions.md)) are asked for one design at a
  time (`libraryDesign.*`), when its page opens and when the Library says that it changed. "Build it" is answered by a message, which
  the client puts in the composer of a new thread.
- **An hour kept on the server goes with the name of its time zone** (a reminder of the Bot, the days
  of the usage page). `chrono` reads the hours, by `TZ` first; `pluto-core`'s `time_zone.rs` finds the
  name of that zone where `chrono` looks: in `TZ`, else in the system's setting. A `TZ` that names no
  zone of the tz database gives none, and a reminder is refused with words. A reminder's hour and zone
  are read together, when it is sent.

- **A webhook task's secrets.** Its URL holds its token, and its signature a secret: the client keeps
  neither on disk nor in a log, and forgets a typed secret when the connection drops. An older server
  does not tell the agent to distrust what a request says: the form says so. Pluto opens no way in
  from the Internet; a tunnel or a proxy is the owner's own.
- **Keys pasted in a message.** `pluto-core`'s `pasted_secrets.rs` recognises a key as it is pasted, alone on
  its line or as `NAME=key`;
  the composer keeps it out of the draft, in a chip named after it, in memory only
  (`ui/composer/pasted_keys.rs`). "Secure key" sends it to the server (`secrets.storePasted`), which
  keeps it in a private file for 24 hours, and the message then names that file. Nothing is sent
  while a key waits. A paste above 384 KiB is searched off the interface's thread
  (`pasted_keys/large.rs`). `ui/key_order.rs` keeps the modifiers of a paste with it: egui's event
  carries none, and Ctrl+Shift+V pastes as is. An older server keeps no pasted key: the paste is
  then ordinary, except into the card of a secret that an agent asked for.
- **Dictation.** The client records, the server turns the sound into text (`POST /api/voice/…`, on
  threads of its own), and the text goes into the draft it was spoken for, whichever thread is open
  by then. The recorder is a program: it dies with its recording, and with the client. Where the
  sound may go, and which model is proposed:
  [ADR-0095](adr/0095-dictation-follows-the-languages-spoken.md).
- **An answer read aloud.** The other way round: `pluto-core`'s `read_aloud` chooses what is said of an
  answer and asks the server for its sound, one request per 32,000 characters at most, taken as it is
  made (`http/stream.rs`). `ui/read_aloud/player.rs` decodes and plays it with the system's programs,
  counts the samples that went out, and so knows the word being heard, which the conversation marks
  and follows. The programs run only while something is heard, and die with the client. Nothing is
  asked until a service is chosen. Why it is made so:
  [ADR-0113](adr/0113-answers-are-read-aloud-by-the-systems-programs.md).

The screens of `frozen/src/ui/`, by group:

| Group | Files |
|---|---|
| Connection | `connect` (the connection screen), `requests_panel` (approvals and questions above the composer), `request_wait` (a request takes no press before it can be read), `secret_request`, `agent_requests`, `thread_handoff` (a thread that goes to another machine), `prompt_links` (`pluto://` links), `quit_hold`, `mod` (the modules and shared helpers) |
| The conversation | `chat`, `chat_export`, `composer*` (and `composer/`: its commands, the fresh session, the suggested prompt, the message that declines an approval, the keys pasted in it), `composer_fold` (the composer folded to a line while the conversation is scrolled), `fallback_model`, `drafts`, `attachments` (and `attachments/`: `incoming` reads the files off the interface's thread, within bounds; `reduce` makes large images smaller), `mentions`, `pickers`, `prompt_editor`, `prompt_history`, `typing_guard`, `tasks`, `context_meter`, `timeline_view`, `live_activity`, `minimap`, `markdown`, `md_*`, `math` (and `math/`: finds the formulas of a text, has RaTeX typeset them behind limits, draws them and keeps the last ones), `cite*`, `citations`, `plan_card`, `side_chat` (a side chat's start, its tab and what becomes of it), `queue`, `rewind` (and `rewind/`: its dialog, the repositories that go back), `question_answers` (with their files), `question_previews`, `inspector`, `command_output` (and `command_output/`: a running command's output, live), `tool_images`, `tool_icons`, `proactive_panels`, `deleted_threads` (what is left of a thread deleted elsewhere: its words are kept, its panel goes), `thread_*` |
| Navigation | `sidebar*`, `palette`, `command_menu` (the composer's `/`, `@`, `$` and `:`; `command_menu/workspace_catalog` asks the server for a folder's skills and commands, which it looks for only when asked), `content_search`, `recent_threads` (the switcher of the threads used last), `keybindings`, `shortcuts`, `toasts`, `lifecycle`, `park`, `undo`, `session_restart` (an agent's session taken out, to start again with the next message), `organize*` (groups, tags, order), `group_*`, `tags_dialog`, `snooze_*`, `context_menu`, `text_menu` |
| Projects | `projects_page`, `project_folders` (a project's repositories, in its settings), `new_worktree` (what a new thread's worktree is made of), `worktree_layout` (a project's own commands for them, and their approval), `project_requests`, `project_removal` (its threads counted, and counted again when one joined), `project_move`, `project_missing`, `project_actions`, `project_grouping`, `project_icon`, `project_scope`, `favicon`, `scratch`, `open_in` |
| Code and Git | `diff_panel`, `diff_review`, `changed_files`, `files`, `file_*`, `branch_picker`, `git_actions` (each action bound to the folder it was opened for, `Place`), `thread_repositories` (those of a thread, in its details card), `source_control`, `stash`, `pull_requests` (their page, and in `pull_requests/` one of them in the right panel), `linked_pull_requests`, `issues` (their page, and in `issues/` one of them in the right panel and those of a thread), `worktree_setup`, `publish` |
| Panels | `surfaces` (the right panel's launcher), `subagents`, `terminal_drawer`, `terminal_surface`, `preview`, `server_browser`, `thread_servers` (the local servers of a thread, and how to stop one), `html_render`, `mcp_apps`, `video`, `media`, `lightbox` |
| Settings | `settings*`, `plugins_settings` (and `plugins_settings/`: the programs of the server's computer, Blender first, and its window on a design), `shown_items` (what the sidebar's rows and a thread's details show), `setting_inheritance`, `providers*` (and `providers/`), `server_settings` (and `server_settings/`), `access_settings`, `qr_code` (a pairing link drawn as a code), `links_settings`, `diagnostics_settings` (and their folders), `settings_parts`, `usage*`, `scheduled_tasks`, `custom_model_editor`, `action_editor` |
| Workflows | `workflows` (and `workflows/`): the runs, the questions that wait, the files and their editor |
| The Bot | `bot` (and `bot/`): its page, what it follows and its journal (`lists.rs`), the form that has it follow something, a mission's page (`mission.rs`) and its form (`mission_form.rs`), what it asks (`asks.rs`), its notebook, its settings, its alerts, its face (`face.rs`), the first meeting (`meeting.rs`), why it wrote first (`wrote.rs`), and what its conversation (`conversation.rs`) changes in the threads' own page |
| The Library | `library` (and `library/`): its page and the changes to its row; `library/made` (and `library/made/`): what agents made, one of them with its versions, its export, the comments on it and what there is beside it (directions, a look, what was built); `design_home` (and `design_home/`): the sheet that asks for a design; `followed`: a state that the server tells whole, kept through a cut |
| Dictation | `voice` (and `voice/`): the recording, its keys and its first use; `voice_settings` (and `voice_settings/`): the page |
| The memory | `memory` (and `memory/`): what the server remembers of the owner, its part of the Personalization page and the form that changes it; `memory_settings`: that page, and the files of a server that has no memory of its own |
| Reading aloud | `read_aloud` (and `read_aloud/`): the reading, its player and its bar; `markdown/read_aloud`: the word marked in the text; `voice_settings/page/read_aloud`: its settings |
| Chats | `chat_mode`, `chat_setup` (which agents can answer, how to begin), `chat_tools` (what chats may use, show and ask), `connectors` (what they may read of the owner's), `chat_files` (the space's files read and changed), `chat_projects`, `chat_research` (what asks for one), `research` (its plan, where it is, the pages that wait), `chat_image`, `chat_versions` |
| Shared widgets | `widgets`, `typography`, `design*`, `lucide`, `emoji`, `icon_picker`, `accent_picker`, `backdrop`, `logo` |

## The shared core, `pluto-core`

| Module | What it does |
|---|---|
| `protocol.rs` | The connection, its worker thread and the RPC envelopes (above) |
| `wake.rs` | How a thread that sleeps on a socket is woken by another |
| `http.rs` | A small blocking HTTP/1.1 client over rustls, for the calls outside the socket; `http/stream.rs` takes a body as it is made |
| `read_aloud.rs` | What is said of an answer, the services and their requests, and which word is heard at which second |
| `model.rs` (and `model/`) | `State`: the shell (projects, threads) and the open thread's detail, updated by events; `waits.rs`: what a thread waits for, the user, an agent below it or work in the background |
| `timeline.rs` (and `timeline/`) | The rows of a conversation, built from its turns: folds and the replies that no fold hides (`kept_replies.rs`), tool groups, the texts an agent sends with a tool (`notices.rs`), the tool calls that a setting hides (`visibility.rs`) |
| `command_output.rs`, `terminal_output.rs` | A running command's output as it comes, bounded, and its terminal's colours and line edits as text |
| `tool_presentation.rs` | How a tool call is named and classed |
| `diff.rs` | A unified diff parser, with word-level emphasis |
| `chat_files.rs` | The chat space's files: read again before each change; a damaged one is replaced only once copied, a later version's never |
| `context.rs`, `requests.rs`, `commands.rs`, `chat_requests.rs` | The composer's context records, pending approvals and questions, the commands sent |
| `chat_setup.rs`, `chat_tools.rs`, `connectors.rs`, `chat_templates.rs`, `chat_usage.rs` | Which agents can answer a chat, what chats may use, show and ask, what they may read of the owner's, the words to begin with, what each answer used |
| `pasted_secrets.rs` | Finds the keys in a pasted text, and writes and reads the references to their files |
| `spaces.rs` | The split between code projects and the chat space |
| `workflows.rs` (and `workflows/`) | The workflow files, their runs, step by step, and the questions they ask |
| `bot.rs` (and `bot/`) | The Bot's state as the server says it and what is asked of it; the form that has it follow something (`draft.rs`); a mission and what is asked of it (`mission.rs`), what its page keeps of the items and the journal (`mission_page.rs`), its form, as it is open (`mission_form.rs`) and as it is typed (`mission_draft.rs`); its quiet hours and the projects entrusted to it (`settings.rs`); its settings as both clients change them (`settings_form.rs`); what waits for a yes (`asks.rs`); its notebook (`notebook.rs`); the model that it wakes and when it writes first (`wakes.rs`); why it wrote (`wrote.rs`); its name, its colour and how its eyes are (`face.rs`); what is still to tell the desktop (`teller.rs`) |
| `memory.rs` (and `memory/`) | What the chats remember of the owner as the server says it, and what is asked of it: what the form writes (`written.rs`), what another assistant said (`brought.rs`), the files it is taken away in (`taken.rs`) |
| `library_kinds.rs` (and `library_kinds/`) | The Library's kinds as the server says them and what is asked of it; the sentence that asks for a design (`sheet.rs`); who draws an image (`drawers.rs`); a kind of the owner's own (`draft.rs`) |
| `library_drawn.rs` | What came of an image: its file, who drew it, or why there is none |
| `local_plugins.rs` | The server's plugins, what the computer can do with them and what is asked of them; which backend really renders |
| `library_made.rs` (and `library_made/`) | What agents made, its files and versions as the server says them, and what is asked of it; the list as it is searched and scrolled (`shelf.rs`); the owner's comments and the message that takes them (`comments.rs`) |
| `model_options.rs` | The options of a model, as a selection keeps them and as they are sent |
| `time_zone.rs` | The name of the time zone that this computer's hours are read in |
| `local_servers.rs` | Which of the machine's local servers belong to a thread |
| `repositories.rs` | A project's repositories and a thread's: what the server says of them, what may be shown, chosen and added |
| `worktree_layout.rs` | A project's own worktree commands, and the exact text that is approved |
| `pull_requests.rs` (and `pull_requests/`), `forge.rs` | A pull request, its checks and its conversation as the server reads them, what is kept of them, and each forge's addresses |
| `issues.rs` (and `issues/`) | The issues of the projects' trackers through the server: the list and its filters, what is kept of each, what is written to them and what the account may write, the links between issues and threads |
| `peer_links.rs`, `thread_handoff.rs` | The machines linked to the server, what agents here may do there, and the states of a thread that goes to one of them |
| `thread_groups.rs`, `order_keys.rs`, `thread_tags.rs`, `snooze_presets.rs` | Groups of threads and their order in the list, the threads a tag hides, the user's snooze times |
| `notifications.rs` | A thread's status, whether it is unread, which of its events deserve a notification, and when |
| `background_tasks.rs`, `scheduled_tasks.rs`, `agent_names.rs` | The work an agent left running, what a scheduled task's last run is at, and the name of each agent |
| `change_request.rs`, `worktree_setup.rs`, `html_render.rs`, `mcp_app.rs`, `generated_images.rs`, `media.rs` | Smaller pieces each one screen needs: pull request links, worktree setup, published pages, MCP apps, Codex's generated images, image sources |

The desktop client re-exports most of these modules under its own name (`frozen/src/lib.rs`).

## The Android app

- **The bindings.** `pluto-ffi` exports one object, `Core`, and about 90 records and enums, with
  UniFFI's macros (no UDL file). It is built as `libpluto_ffi.so` for each ABI by `cargo ndk`;
  Gradle then runs `uniffi-bindgen` on the library to write the Kotlin bindings
  (`android/app/build.gradle.kts`).
- **The state lives in Rust.** `Core` holds the session and every screen's data behind a mutex. A
  thread of its own, `pluto-session`, applies the core's events; every change calls
  `Listener::changed`, a Kotlin callback.
- **The Kotlin side holds no state.** `Model.kt` coalesces `changed()` onto the main thread and bumps
  a revision; Compose screens read it and ask `Core` for their data again. Screens are in
  `android/app/src/main/kotlin/app/pluto/mobile/ui/`.
- **A request that has just come** takes no tap, as on the desktop. `ui/RequestWait.kt` holds one
  wait for all the cards of a thread, which move together, and each card is given its result. The
  question on agents' usage has its own.
- **Alerts.** The server's pushes come to `PushReceiver`, are decrypted (`PushKeys.kt`), and the core says what to show
  (`alerts.rs`); `AnswerService` sends an answer given in a notification
  ([the rules](rules/phone-alerts.md)). They need no kept connection.
- **In the background, without them.** `ConnectionService` is a foreground service that keeps the connection, and
  so notifications, alive when the setting asks it (`Notifications.kt`). Android may stop the app:
  what was notified (`notices.json`) and the composers' texts (`drafts.json`) are in the app's
  private files, and the service starts again by itself, with the phone too (`StartReceiver`).
- **Pairing by a QR code**
  ([ADR-0105](adr/0105-the-phone-scans-the-pairing-code-itself.md)). The desktop client draws a
  pairing link as a code (`ui/qr_code.rs`, from Settings → Connections). The app scans it with a
  scanner of its own: `Lens.kt` holds the camera (CameraX) while the scan page shows,
  `QrReader.kt` reads a frame (ZXing), and `Scanner.kt` decides what a text read is: only a pairing
  link to an address the app may connect to is taken, through the core's link parser
  (`pluto-ffi`'s `session/pairing.rs`). `ui/ConnectForm.kt` decides what each text put in a field
  is: a pairing link is taken as one however it comes, and its code stays in no field, no saved
  state and never leaves as a token. The link fills the address; nothing is sent before
  Connect, which trades the link's code for a token (`pluto-core`'s `access::pair`).
- **Building.** `scripts/android-apk.sh` builds the APK in `nix develop .#mobile`; the
  [README](../README.md#android-app-android) has the details.

## Agents' sessions recorded

`crates/pluto-recording` keeps real agents' traffic so that drivers are tested without a real
turn ([ADR-0025](adr/0025-agents-sessions-recorded-and-replayed.md)). It is used by no client.

```text
recording:  fork's adapter ──stdio──> pluto-record ──stdio──> claude
                                          └──> recordings/<agent>/<scenario>.jsonl (masked)
replay:     fork's adapter ──stdio──> pluto-replay-agent <── the recording
```

- **Recording.** A scenario's script drives the fork's real adapter. The agent's executable is a
  small wrapper that starts `pluto-record`, which starts the real CLI. Each line is masked
  (`src/mask.rs`), written, then forwarded. The live run's thread, as a person would see it,
  becomes the scenario's reference (`<scenario>.thread.json`).
- **Replay.** The same script drives the same adapter, with `pluto-replay-agent` in the CLI's
  place (`src/replay.rs`). The thread must equal the reference.
- **Checks.** CI reads every recording, scans it (`src/scan.rs`) and replays it with a client of
  its own. The replay into the fork runs only on the owner's machine (`scripts/check.sh --fork`)
  and leaves a stamp that CI compares.

## Checks, tests, examples and scripts

- `scripts/check.sh` runs every automated check, over both workspaces in turn; CI runs it on every
  push and pull request, runs `--apk` when what the Android app is built from changes, and
  weekly, builds and tests the root workspace's portable crates on Windows and macOS, and checks
  the sign-off of a contributor's pull request (`scripts/sign-off.py`) ([ADR-0056](adr/0056-the-checks-and-ci.md)).
- Tests: in the modules of each crate, and `frozen/tests/ui.rs`, which drives the desktop's
  screens with `egui_kittest` without rendering them, so without a GPU. The Android app has
  Kotlin unit tests (`android/app/src/test/`), which `scripts/check.sh --apk` runs. The
  scripts that check the repository have their own tests, `scripts/test_*.py`.
- `frozen/examples/bench.rs` measures the cost of each frame against a server, the 5,000-message
  thread and 15 replayed streams among its scenarios; `frozen/examples/live.rs` runs the client in
  a real window for the start and the rest; `frozen/examples/chat_delay.rs` measures there what the
  client adds to a chat, on the fake model; `frozen/examples/probe.rs` prints what a server sends
  at connection. The examples drive `App` through a few public methods marked for benches
  (`open_thread_titled`, `load_earlier_turns`, `load_offline_shell` and their kin, in
  `frozen/src/app.rs`); the client itself never calls them.
- `frozen/fuzz/`, a crate of its own with its own lock, holds the cargo-fuzz targets over the
  client's and the core's readers of outside text; `scripts/fuzz.sh` runs them, in
  `nix develop .#fuzz` ([ADR-0048](adr/0048-fuzzing-with-cargo-fuzz-replayed-as-tests.md)). The
  inputs that found a defect stay in `frozen/fuzz/regressions/`, which the client's and the core's
  tests replay (`frozen/src/fuzzing.rs`, `pluto_core::fuzzing`); no fuzzing runs in CI.
- `scripts/durable-write-order.py` checks the durable write's system calls under strace
  ([ADR-0066](adr/0066-the-durable-write-and-the-one-writer-lock.md)).
- `scripts/measure.sh`, in `nix develop .#measure`, takes the figures of
  [`measurements.md`](measurements.md) ([ADR-0014](adr/0014-how-today-is-measured.md)).
- `scripts/rivals/` is the rivals' bench: Pluto or a rival in a sandbox of its own, on the fake
  model's workload, measured by `pluto-measure` ([its README](../scripts/rivals/README.md),
  [ADR-0026](adr/0026-the-rivals-measured-how.md)). `frozen/crates/pluto-core/examples/drive.rs`
  launches its threads on a server that speaks the fork's protocol; `crates/pluto-input` types and
  clicks for the subjects driven by the keyboard; the web rivals' servers run from their vendors'
  images, in bubblewrap, and their pages in Chromium
  ([ADR-0028](adr/0028-the-open-rivals-and-the-web-chats-measured.md)).
- `scripts/fork-replay.sh` replays the recordings through the fork and writes their stamp
  (`scripts/check.sh --fork`); `scripts/record-session.sh` is the owner's recording of real
  sessions ([the crate's README](../crates/pluto-recording/README.md)).
- `scripts/chat-agents.mjs` runs the real Claude Code, Codex and OpenCode behind the server and on
  the fake model, in one sandbox without a network, and says what a chat's agent is given, its
  delays and its memory ([the rules](rules/a-chats-agent.md)); or, with `--bot`, what a model that
  the Bot wakes is given ([the rules](rules/the-bot.md)); or, with `--judge`, what it is given to judge
  a mission's items ([the rules](rules/a-mission-judges.md)); or, with `--rights`, what the Bot's own agent
  is refused ([the rules](rules/the-bots-rights.md)); or, with `--talk`, what sixty messages to the Bot cost,
  or, with `--wake`, what a wake is given and what it leaves ([the rules](rules/the-bots-conversation.md)).
- `scripts/fixture-server.sh` starts a disposable server with synthetic threads
  (`scripts/seed-fixture.mjs`), seeded through T3 Code v0.0.45's server, the flake's `fixture-t3`,
  and a Claude that calls no model (`scripts/fixture-agent.mjs`);
  `scripts/gen-*.mjs` generate the icons' sources.

## Limits of the code as it is

- The core uses `eventfd` and `poll()`: it builds for Linux and Android only.
- The connection's thread sleeps until its socket, a command or its next deadline: at rest that is
  the ping, every 15 seconds.
- The interface, the core's errors and the server's routes keep T3's names, and many comments cite
  the T3 file a piece was ported from: Pluto was a port until
  [ADR-0003](adr/0003-what-pluto-is-to-become.md).
- An answer's remote images, its links' icons and its tools' icons load by themselves only from
  the hosts of the pages its turn's completed web searches and fetches returned, or of an MCP
  tool's website, over HTTPS, without a query string, and never from a
  local or private address, checked on the address connected to and at every redirect
  ([ADR-0022](adr/0022-the-triage-row-by-row.md)). Nothing an agent writes counts as a source:
  not a message, a command's output or a tool's arguments. The rule is `pluto_core::media` with
  `http::try_get_public`, shared by the desktop and the phone; any other image loads on a click.
  An image the rule refuses while loading (a redirect the rule rejects, a name that
  resolves to a private address) is not a failure: it waits behind the same click or tap. Only a
  real failure shows "Image unavailable".
  The egui client has no sandbox, so the rule's "under the thread's sandbox network rule" waits for
  the client on uwui. Agents' pages and MCP apps are outside the rule: they load in the client's
  Chromium, held as *Preview* above says.
- The desktop and `pluto-ffi` each draw their own presentation from the core: the desktop in
  `frozen/src/ui/`, the phone in `frozen/crates/pluto-ffi/src/views.rs` and Compose. Reconnecting is
  the core's (`ServerLink`); each client only waits in its own way.
