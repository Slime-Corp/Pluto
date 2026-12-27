# What Pluto asks of uwui

Pluto's desktop client is drawn with egui today. It will move to uwui, the owner's UI framework,
once uwui runs applications, at the ROADMAP's stage C
([ADR-0001](adr/0001-a-native-client-on-egui-until-uwui.md),
[ADR-0003](adr/0003-what-pluto-is-to-become.md)), and its Android app after it
([ADR-0094](adr/0094-the-android-app-moves-to-uwui-too.md)). Since 2026-12-24 the client aims at
what T3 Code's own client does ([ADR-0087](adr/0087-pluto-follows-t3-code-with-its-own-client.md)):
the needs follow the [inventory](parity/t3-v0.1.17.md), less what the owner cut. SlimeEngine's
M6d.1b3b chose how an application's state changes its interface, signals, from three lists like this
one: Opium's, Pluto's and a DAW's (SlimeEngine's ADR-0205). This file is Pluto's. SlimeEngine's M6d.9a
and M6d.9b design what agents may do in an application.

uwui reaches its 1.0 in stages, each ended by a program that runs on it. They run in the table's order, not in
that of their numbers, since the owner made Pluto its first program on 2026-12-27
([its roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#4-stages),
[ADR-0098](adr/0098-the-heavy-components-are-plutos-own-on-uwui.md),
[ADR-0132](adr/0132-pluto-is-uwuis-first-program.md)):

| uwui's stage | What it gives Pluto |
|---|---|
| 1. Writing an application | the common base: state, text, styles, focus and input; the virtual list; the one look |
| 4. Pluto on the desktop | what only a client like Pluto asks: see [the heavy components](#the-heavy-components); a sidebar, tabs, stacked screens, forms, a window's state kept. From Stages 2 and 3: text styled by ranges, images decoded aside, a texture updated at each frame, short motion, notifications, the tray, choosing files, one instance, the adapter for tokio |
| 5. Pluto on Android phones | the phone's host, keyboard, gestures and notifications |
| 5b. Pluto on the web | a host in a page, through WebGPU alone |
| 2. A game's interface | nothing more, once [five of its effects](adr/0133-plutos-whole-look-comes-with-its-port.md) come with Pluto |
| 3. The launcher Slatty, then 6. Opium | nothing that Pluto waits for |

It ships for Linux, Windows, Android phones and the web first. macOS comes after its 1.0. In the tables below, a stage
that a row names is the one that held the need when the row was read.

uwui takes an application's need only if it is general, never to win one benchmark (SlimeEngine's
ADR-0170). The needs are therefore split in two: the general ones, which uwui may take, and
Pluto's own, which stay here. **Read a row on a heavy component as a need of the component, which
Pluto builds**; uwui owes only the parts that [its section](#the-heavy-components) names. The third column of the table says whether uwui's requirements
(SlimeEngine's ADR-0190 and ADR-0199, uwui's ROADMAP) already hold the need, as read on 2026-11-06,
and again against SlimeEngine's ADR-0213 to ADR-0220 on 2026-11-07; the rows on bidirectional text
and on messages, against ADR-0190 and ADR-0284 on 2026-12-13. ADR-0353 to ADR-0357 superseded parts of ADR-0190 on
2026-12-24; the rows they change say so:

- *Yes*: they hold it.
- *Precision*: they hold it in general terms, and Pluto says what it needs exactly.
- *New*: they do not mention it.

Rows marked *New (parity)* came on 2026-12-24. Those marked *(design)* came on 2026-12-26 from the
[desktop's interface](desktop.md), those marked *(phone)* on 2026-12-27 from [the phone's](mobile-interface.md); each was read
against uwui's ROADMAP of its day. The needs come from the egui client as it is
(`frozen/src/`, `frozen/crates/pluto-core`) and from the requirements of 2026-11-06 (ADR-0003).
Module paths are under `frozen/src/` unless they name a crate.

## Pluto's state, for M6d.1b3

These are the changes Pluto makes to its interface, from the most frequent to the rarest. Each must
leave the interface's thread free, and draw nothing once it is over.

- **Every frame while agents work.** Several threads stream at once, up to 15 on a busy day. Each
  one appends text to the last block of a long timeline. The changes arrive from a network thread,
  per server, several times per frame. A terminal's grid changes under a running command. A
  browser tab's screencast replaces a texture 30 to 60 times a second. A spinner and a "Working
  for" timer move.
- **Every second.** Elapsed times and relative times ("2 min ago") in the sidebar and the
  timeline.
- **In bursts, from other threads.**
  - A thread's history loads, thousands of items, page by page.
  - A reconnection replays the events missed.
  - A diff of 200 files lists them all, then loads each patch when it opens
    (`ui/diff_panel.rs`).
  - Search results arrive while the user types (`ui/palette.rs`, `ui/content_search.rs`).
  - Scheduled tasks finish.
  - Several servers send at once.
- **From another device or server.**
  - A thread started or answered from the phone.
  - A thread's state on another machine.
  - A quota that drops.
- **By the user.**
  - Typing in the composer: rich text with inline chips (`ui/composer.rs`,
    `ui/prompt_editor.rs`).
  - Switching thread: the whole timeline replaced within a frame.
  - Filtering the sidebar, opening and closing panels, dragging tabs, selecting text across
    messages.
- **Rarely.** The theme, the density, the language, a setting.

In each case the screen changes in place. A timeline that follows the end stays at the end while
text streams in. A timeline the user scrolled up keeps the item they read in place when content
arrives below or above. The sidebar reorders threads as their state changes, animated, and keeps
the selection by identity.

Two cases are the most likely to separate the state models that M6d.1b compares:
- fifteen streams appending to fifteen timelines, only one of them visible, without building views
  again for the hidden ones;
- a timeline of 5,000 items of variable height that grows at its end while the user reads the
  middle.

SlimeEngine's ADR-0202 does not script either case yet.

## General needs

| Need | Pluto's use | In uwui's requirements |
|---|---|---|
| A virtual list of items of variable height (Markdown, code, images, cards), 5,000 and more, heights measured when first shown; appended at the end at stream rate; anchored to the end while following, to the item read otherwise; jumped to any item at once | The timeline (`ui/chat.rs`, `ui/minimap.rs`) | Yes: ADR-0355, one virtual list with rows of any height, in uwui's Stage 1 |
| Text that streams in: a block appended many times a second, at the cost of the appended part and not of the block; Markdown parsed incrementally, the open code block highlighted as it grows | Every agent's answer (`ui/markdown.rs`, `highlight.rs`) | Precision: ADR-0190 lists "text that streams in" and Markdown shown, not their incremental cost |
| Many streams changing state that is not on screen, at the cost of the change and with nothing built or drawn for hidden views | 15 threads at once, one visible | Precision: the state model |
| State changed from other threads in bursts (one network thread per server), gathered into the next frame, the interface's thread never waiting | Every server connection (`frozen/crates/pluto-core/src/protocol.rs`) | Precision: ADR-0190's two executors; the state model decides how |
| Timers bound to what is visible: a clock that ticks each second only while its text is on screen, and at the granularity it shows ("2 min ago" wakes once a minute) | Elapsed and relative times; today 46 `request_repaint_after` calls | New |
| A list changed in place by key: items reordered, inserted and removed, animated, the selection kept by identity | The sidebar | Precision: Opium asks the same of its table |
| Text selected and copied across many elements, including items of a virtual list that are not built, copied as Markdown or plain text | Selecting part of a conversation | Yes: ADR-0355, a selection that reaches the rows not built |
| Find in a long view: matches highlighted over virtualized content, next and previous, the count | Find in a thread, in a diff, in a file | Yes: uwui's Stage 4, text found across a long list's rows, built or not |
| A rich text input: inline atomic chips (a file, a thread, a skill), a popover of suggestions at the caret, IME, undo across chips, a paste of 100,000 characters without a freeze, images pasted and dropped | The composer | Pluto's own component, on uwui's text with elements within its lines and its popups anchored to a range of text |
| A view of code, read-mostly with light edits: syntax colours, line numbers, a gutter of comments, folding, a small edit saved; cheap in memory when many are open | The Files panel (`ui/file_editor.rs`) | Pluto's own component |
| A diff view: unified and side by side, colours, words changed within a line, thousands of lines, comments anchored to lines, files that load when opened | The diff panel, cross-agent review | Pluto's own component |
| A terminal fed by a stream of bytes from anywhere, not only from a local process: mouse reporting, wide characters, links, the Kitty keyboard; many open, only the visible ones drawn | Terminals whose process runs on a server, maybe another machine (`terminal.rs`) | Pluto's own component, on uwui's grid of glyphs drawn fast |
| A texture replaced at each frame from decoded images, decoded away from the interface's thread, input forwarded from the element | The browser on the server, seen through its screencast (`server_browser.rs`) | Yes: uwui's ROADMAP, "textures updated at each frame" |
| Docking of panels with tabs, splits and tab drag; their layout kept per context (per thread) and across restarts | The right panel: diff, files, terminal, browser | Precision: ADR-0190 has docking and restores panels, not per context |
| A palette of commands with fuzzy matching and results that arrive while typing | Ctrl+K, Go to file, search | Yes: ADR-0190 |
| Shortcuts remapped by the user, with chords, and bound to a context (active only in the composer, in the terminal, in a dialog); written with the primary modifier, which Pluto writes `Mod` | Keyboard first (`ui/keybindings.rs`) | Precision: ADR-0190 has remapping and chords, not contexts; the primary modifier, Ctrl or Cmd, comes with SlimeEngine's M6d.3 (ADR-0220) |
| An optional modal navigation of lists, timelines and panels (j/k, gg, /, a leader key), on the code editor's modal core | Keyboard first, modal navigation outside the editor ([ADR-0022](adr/0022-the-triage-row-by-row.md)) | New |
| Popovers, hover cards, context menus with submenus, toasts with actions, sheets and dialogs | Everywhere | Yes: ADR-0190 |
| Notifications with actions answered from the notification (approve, reply), an icon in the tray, a start with the session, one instance, deep links (`pluto://`), files dropped in and dragged out | The server works while the window is closed | Precision: ADR-0190 has all of it except actions in notifications |
| Charts, live ones | Usage over time, the server's resources | Precision: ADR-0355, one simple chart |
| Embedded web content: an HTML page or an MCP app shown inside a message, sandboxed, sized to its content, and whole in a panel; no network and no files by default | `html_render` pages, MCP apps (`ui/html_render.rs`, `ui/mcp_apps.rs`) | Pluto's own component, on uwui's image from outside; the web engine chosen by a trial |
| SVG, video and audio in place; a PDF in a panel | Mermaid diagrams, files of the workspace (`ui/media.rs`) | Yes: ADR-0190; the PDF is Pluto's own component, PDFium recommended. Video without a copy waits after uwui's 1.0 |
| Every writing system, colour emoji, fallback fonts | Agents answer in Chinese, Japanese, with emoji | Yes: ADR-0190 |
| Bidirectional text in a conversation: each paragraph's direction resolved on the whole paragraph and kept stable while it streams in; mixed directions in a rich text input with its chips; code and diffs laid out left to right, their bidirectional control characters shown and flagged (the Trojan Source attack); a message's arguments isolated from its text; copy in logical order; selection across a virtual list of mixed directions; a terminal's base direction left to right, with its implicit bidirectional text | Answers, the composer, code and diffs in Arabic, Hebrew or Persian ([ADR-0061](adr/0061-the-interfaces-languages.md)) | Precision: ADR-0190 has layouts mirrored for right-to-left, not streamed paragraphs, chips, control characters or a terminal |
| Text as a message or a literal, a locale, a pseudo-language for tests | Every text the client shows; English only until Pluto goes public ([ADR-0061](adr/0061-the-interfaces-languages.md)) | Yes: SlimeEngine's ADR-0284 |
| An element marked sensitive: never in an agent's capture or a screenshot taken by uwui, never in logs, readable by the user's screen reader only on request | Secrets shown masked ([ADR-0072](adr/0072-privacy-secrets-and-the-sandbox.md)) | Precision: ADR-0190 keeps secrets out of agents' captures; the mark on an element is new |
| Text that streams announced to screen readers politely, batched by sentence, never flooding | Accessibility of the timeline | New: ADR-0190 has screen readers, not live regions that stream |
| The window's state restored: the open thread, each list's scroll by the item shown, panels and tabs per thread | Pluto reopens where the user was | Precision: Opium asks the same |
| One interface's code for the desktop and the phone, with screens of one platform where needed | The Android app moves to uwui after the desktop client ([ADR-0094](adr/0094-the-android-app-moves-to-uwui-too.md)) | Yes: ADR-0190 |
| A whole Android application in Rust, with notifications pushed through UnifiedPush without Google's service, Android's live notifications answered in place, a widget, two panes on large screens | The phone app ([ADR-0018](adr/0018-the-markets-features-and-the-triage.md)) | Precision: ADR-0190 has whole Android applications; ADR-0213 gives uwui long work, but names neither UnifiedPush nor live notifications |
| Glass, motion interrupted without a jump, effects lightened on low tiers and on battery | Pluto's look (ADR-0003) | Yes: ADR-0190 |
| Themes in files, with a look and a density of Pluto's own; glass as a material on its panels | Pluto's look ([ADR-0098](adr/0098-the-heavy-components-are-plutos-own-on-uwui.md)) | Yes: ADR-0356, one sober look, every other its program's |
| Settings kept where the system keeps them, written atomically, versioned and migrated | Client settings | Yes: ADR-0190; ADR-0213's services of files and settings |
| Every control with a name, a role and its state (a switch on or off, a radio chosen, a toast read), a failing test for any control without them; the whole application by the keyboard, a focus ring drawn; contrasts checked | Today's client fails all four of the bar's needs: its text painted, unread by a screen reader; about 260 controls without a name, the composer's Stop among them; no focus ring; a thread renamed, archived or deleted only by the pointer; its primary button's label at 2.7:1 (Stage 1's audit, [`docs/audits/2026-11-18-stage-1.md`](audits/2026-11-18-stage-1.md#accessibility)) | Precision: uwui's ROADMAP holds WCAG 2.2 AA, the whole application by the keyboard and contrasts checked in CI; a test that fails on a control without its name or state is new |
| Accessibility that wakes nothing at rest | AccessKit's D-Bus thread wakes today's client twice a second, the largest of its wake-ups ([measured](measurements.md#the-client-at-rest)) | Precision: uwui's budget at rest, which AccessKit's adapter must keep too |
| Fonts held once in memory, each loaded when a text first needs it | Today's client holds 12.7 MiB of fonts, some of their bytes twice | Precision: uwui's ROADMAP loads fonts when first needed, and does not say they are held once |
| Microphone capture, and audio played from its first bytes and cut at once, with the microphone's level while it records | Dictation, answers read aloud | New |
| The same view shown twice at once, each with its own state, focus, scroll and shortcuts | A thread and a side chat or a subagent beside it, each with a composer (`app/panes.rs`) | Yes: uwui's Stage 4 |
| Mathematics in Markdown, inline and in blocks, streamed like the rest | Answers with formulas | New (parity) |
| Output with a terminal's colours inside an item of a list: bounded, following its end until scrolled up, resized by a handle | A running command's output in the timeline | New (parity) |
| Content from strangers: remote images that load only on a click, a link that shows where it goes | Issues and pull requests, beside agents' answers (`ui/markdown.rs`) | New (parity) |
| A secret field: masked, and its undo history keeps nothing of it | A provider's keys, an agent's request for a secret | New (parity) |
| Forms that fit any width by themselves: a control goes under its text, nothing is cut or overlaps, what is typed outlives a change of width, the page follows the keyboard | The settings, from 576 points to a 4K window (`ui/settings/layout.rs`) | New (parity) |
| A key's press and its release both seen by a shortcut, a modifier's included | Hold to dictate; a switcher of recent threads open while Ctrl is held | New (parity) |
| A notification that bears two or three actions and tells which was pressed, replaced in place, withdrawn once answered elsewhere *(design)* | What waits, while Pluto is behind other windows ([ADR-0125](adr/0125-how-a-request-is-answered-and-where-it-shows.md)) | Precision: its Stage 3 has notifications with an image, and does not say actions |
| A small surface above the other windows, on Linux's layer shell: it grows with its content, takes the pointer on its shape alone and the keyboard only when a field is entered *(design)* | The capsule | Later: the layer shell comes after its 1.0, with Hollow. The notification stands for it until then |
| To know that the window is behind, covered or hidden, and that a full-screen application or a game is in front, or that the system cannot say *(design)* | When to notify, when to stay silent, when to close the microphone | Precision: its host receives a covered window; nothing on another application |
| A control that takes no press for a moment after it came or moved under the pointer, nor the second press of a double click, nor a key held down *(design)* | A request that appears where the owner was about to press | New |
| To know that a line of a text has been on screen, however the text was scrolled *(design)* | A command is allowed once read whole | New |
| A view that leaves for a window of its own with its state, and comes back; both windows on one state *(design)* | The Dashboard on a second screen | Precision: each window has its own focus and frames; a view that moves is not named |
| A dense table that sorts, its header staying, its rows folding to show others under them *(design)* | The Dashboard's agents and their subagents | Precision: tables are in its Stage 6, after Pluto's port |
| A curve and bars over a time axis, whose last point changes four times a second and draws nothing else again *(design)* | Tokens per minute | Precision: its Stage 4 has one simple chart |
| A very dark radial gradient as large as a 4K window, without visible steps, with a fine grain, drawn once *(design)* | The ground of the window | Yes: dithered radial gradients, its Stage 2, to bring before the desktop (ADR-0133); the grain is an image |
| An element held under the finger: it lifts from where it is, drawn once and then only scaled, what is behind it blurred; the same finger slides to a line of the menu that came and lets go there; one that has not moved chooses nothing *(phone)* | A message or a row that is held ([ADR-0130](adr/0130-what-is-done-with-a-message-comes-by-holding-it.md)) | Precision: its Stage 1 has the long press; the blur and the groups kept as images are in its Stage 2, to bring before the phone (ADR-0133); a gesture that goes on from one element to another is not named |
| Actions of an element given to the screen reader, without a button on the screen *(phone)* | What the long press gives, by TalkBack | New |
| The user's size of text over a list's rows too, up to 200 %, a row growing with its text *(phone)* | Every list of the phone | Precision: SlimeEngine's ADR-0237 leaves out a list's rows |
| The system's keyboard followed in step by what stands on it; a menu opened over it without closing it; a press that makes it leave still reaches what was pressed, though that moves *(phone)* | The field, its model and its effort; Allow, after a word typed | Precision: its Stage 5 has the system's keyboard |
| The second press of a double tap that never falls on another control, come under the finger since the first *(phone)* | Requests that follow each other | New: beside the control that takes no press for a moment, above |
| A panel that follows the finger from the side of the screen and can be let go halfway, beside Android's own Back from both edges *(phone)* | The sidebar | Precision: Back is in its Stage 5; motion driven by gestures is in its Stage 2, to bring before the phone (ADR-0133); who takes the edge is not said |
| A list that fades out at its foot over a ground that is not one colour, without drawing the list apart at each frame *(phone)* | Every page, above the field | Precision: masks are in its Stage 2, to bring before the desktop, which fades its lists too (ADR-0133); their cost is not said |
| An effect that follows a level at a rate of its own, about 15 times a second, and stops with it *(phone)* | The bars of the voice; the sky of the fast effort | Precision: a rate capped for each animation is in its Stage 2, to bring before the desktop (ADR-0133) |
| Android's web view inside an application's tree: cut, scrolled and covered as any element; asleep, it is a still picture *(phone)* | Pages that agents write, and the Library's previews. CEF and WPE, the engines weighed for the desktop, do not serve here | Precision: its Stage 4 has an image from outside; Android's view is not named |
| From Android: the entry in the share sheet and the shortcuts, the camera's picture in place, a notification with another text on the locked screen, a store that the phone's lock protects *(phone)* | Sharing to Pluto, pairing, what waits, what is kept without the computer | Precision: its Stage 5 names notifications; the rest may stay in the little Kotlin that hosts it |

All are indispensable but the modal navigation and the capsule's surface: the
port would lose a function Pluto has or is
gaining, or an ADR asks for it. Three needs left the list on 2026-12-24, as nothing planned asks for
them: the whole code editor ([ADR-0040](adr/0040-out-of-the-plan.md)), the 3D viewport, and the
global shortcut's small window with its captures of the screen.

The phone's rows wait for the Android app's move, at uwui's Stage 5. The rest is needed before the egui client is
removed; these come first, since no screen is usable without them: the sidebar's list, the timeline,
the composer, panels with tabs, the palette and the shortcuts, dialogs and menus, accessibility.

## A first slice, on three platforms

Pluto is uwui's first program: the desktop, the phone, then the web. Pluto proposes to begin with one thin slice on
Linux, on a Pixel and in a browser: **the list of threads, one conversation read, one message sent**. It is a trial that
runs on the real server, not yet a client for every day. Whether it is made is left to uwui's planning (SlimeEngine's
M6d.10b). The stages are those of uwui, read on 2026-12-27.

| What the slice asks of uwui | Its stage today |
|---|---|
| One virtual list with rows of any height, keyed, its scroll anchored: threads that change places, a conversation that grows at its end | 1 |
| State changed from another thread, gathered into the next frame; in a browser, from the same thread's callbacks | 1; the browser's half is not said |
| A text field of several lines that grows, with an input method, copy, paste and undo; plain text, no chips | The engine's fields today, moved onto uwui's contract in 1 |
| Buttons, a menu, a dialog; focus, names and roles for the keyboard and the screen reader | 1 |
| Touch: scrolling with inertia, a press told from a scroll | 1 |
| Text styled by ranges: bold, code, links, and the colours of a block of code | 4 |
| A window on Linux | Done |
| A host on Android: Vulkan on the Pixel, its keyboard, Back, the edges of the screen | 5, which its trial on the Pixel opens |
| A host in a page: WebGPU, the keyboard and input methods, the clipboard, a wake when the network speaks | 5b |

Left out of the slice: images, code with line numbers, differences, the terminal, web pages, notifications, several panels,
all motion but a change of colour.

### What the web asks of Pluto

Read in the code on 2026-12-27; nothing was compiled for a browser nor tried in one. A page has no thread that may wait,
no socket, no file and no system clock as Rust's library gives them. What draws nothing is `pluto-core`: about 77,000
lines in 154 files, their tests included. Most of it only computes, and stays.

**The connection.** Seven files of `pluto-core` open sockets or threads (`protocol.rs`, `http.rs`, `http/stream.rs`,
`forge.rs`, `access/calls.rs`, `server_link/list_server.rs`, `wake.rs`) and hold a WebSocket and a TLS of their own. In a
page the browser holds both:

- its `WebSocket` and `fetch` take the place of these, and call back instead of waiting;
- a page cannot put a header on a WebSocket. The server already gives a short-lived ticket for this
  (`/api/auth/websocket-ticket`), and an `httpOnly` cookie for the session: the page never holds the token;
- 17 files read `Instant` and four `SystemTime`, which stop a program in a browser. A clock that works in both replaces them.

**The data.** Four files of `pluto-core` touch files, and the interface keeps its settings, drafts, stashed messages and layout in
files too. In a page they go to the browser's own store, whose answers come later, not at once. It can be emptied by the
browser: a draft there is less safe than on the desktop. Large images and fonts are fetched when first shown.

**The server.** It already serves T3's web client, compressed, from its own address. It serves Pluto's page from a path
beside it, so no foreign origin is opened, and no other site may frame it. Two limits:

- WebGPU exists only on `localhost` or over HTTPS. From another machine, the page needs Tailscale's HTTPS, which the
  server can set up; plain HTTP on the home network is not enough. The passage planned for the phone
  ([PH2](mobile.md)) carries a program's connection, not a browser's;
- a page over HTTPS may not speak to a server over plain HTTP: other profiles need HTTPS too.

**What a page cannot do as the desktop does:** show another site's pages in the browser panel (it shows the server's
screencast of them), start a program, sit in the tray, notify once its tab is closed without a push service, or take every shortcut: the browser
keeps `Ctrl+W`, `Ctrl+T` and `Ctrl+N`.

**The size**, a first guess, once uwui has its host in a page:

| Milestone | What it holds |
|---|---|
| 1 | The connection, the clock and the store behind one place in `pluto-core`, on the desktop first; done from the client's first milestone on uwui, it costs the web nothing |
| 2 | That place written for a page; the core's tests run in a browser |
| 3 | The page built, served and signed in; its size and start measured |
| 4 | What differs: shortcuts, files dropped and saved, the browser panel, notifications, the microphone |
| 5 | The web's budgets, its lowest machine, and the trial in Chrome, Safari and Firefox |

### What Pluto takes from uwui's Stage 2

Stage 2 is a game's interface, and comes after Pluto. Of its first half, Pluto needs four things to work, which Stage 4 now holds:

- **text styled by ranges**, from the slice on;
- **images read from files or received**, decoded away from the interface's thread, in a cache bounded by memory:
  projects' icons, attachments, agents' pictures;
- **a texture updated at each frame**, for the browser's panel and web pages;
- **short motion**: a place, a size or an opacity that moves for 110 to 300 ms and stops without a jump. A panel that
  follows the finger is needed on the phone.

It needs five more for its look, which the owner wants whole from the first client, on 2026-12-27: gradients, the fade at a
list's edge, a lasting motion at a capped rate, the blur behind a message held on the phone, and motion that follows the finger
([ADR-0133](adr/0133-plutos-whole-look-comes-with-its-port.md)). Their place in uwui's stages is asked of its planning. The thin
slice above does without them.

It needs no glass that bends light, no mask that moves, no shape that morphs, no blend mode, and nothing of the second half:
gamepads, focus by direction, several players, screens in files.

Of Stage 3, the desktop needs four things before it replaces today's client, which Stage 4 holds too: notifications, the tray, the choice of files,
and one instance with its links. The slice needs none.

## The heavy components

Pluto builds these itself, each in a crate of this repository, on uwui's public API alone and under
uwui's licences. One joins uwui when a second program asks it
([ADR-0098](adr/0098-the-heavy-components-are-plutos-own-on-uwui.md)).

| Pluto's component | What it takes from uwui |
|---|---|
| The terminal, with its emulation state | a grid of glyphs drawn fast |
| The view of code with small edits; differences | the virtual list; text styled by ranges |
| Markdown; conversations | the virtual list, its selection and its search; text styled by ranges, with elements within its lines |
| The composer with its chips | text with elements within its lines; popups anchored to a range of text; the same view shown twice |
| Web pages; PDF | an image from outside that takes the pointer, the keyboard and an input method, and gives its own tree of meaning |

On Wayland a web page can only come as an image. The engine is CEF, or WPE on Linux with WebView2 on
Windows: Pluto chooses by a trial.

## Pluto as an agent, and as an application driven

Pluto stands on both sides of uwui's core for agents (SlimeEngine's ADR-0213 and ADR-0218). The
agents it drives may attach to any application on uwui that the owner has open. And Pluto's client
on uwui is itself an application that agents may drive, including the agents running inside it.
Pluto's sandbox keeps uwui's applications closed to agents unless the owner opens them, and keeps
what only a person may do from every agent ([ADR-0016](adr/0016-uwuis-decisions-of-2026-11-07-taken-by-pluto.md)).

What Pluto asks of uwui's core for agents, for SlimeEngine's M6d.9a and M6d.9b. All are general
needs:

| Need | Pluto's use | In uwui's decisions |
|---|---|---|
| An action kept for a person: never offered to an agent, never run for one, whatever consent the agent holds | The actions [ADR-0073](adr/0073-permissions-approvals-and-provenance.md) keeps for a person (approving an agent's request, changing a sandbox, trusting a repository, revealing a masked secret, pairing a device, among others): an agent inside Pluto must never approve itself | New: ADR-0213 gives each action the permission it asks, not one that no agent may hold. A password manager or a bank's application needs it too |
| Consent scoped and revocable: given to one session of an agent, or for a time, and withdrawn at once | An overnight task must not inherit the consent given to a session the owner watched | Precision: ADR-0218 has consent agent by agent |
| An identity that names the harness and its session beside the agent, bound to the consent given rather than only declared by the agent | "Claude Code, in Pluto, thread X"; any program on the machine can call itself Claude Code | Precision: ADR-0218's first message names the agent |
| A way to find the applications on uwui that are open and accept agents, on Linux, where the system offers none | An agent in Pluto reaching Opium or SlimeEngine's editor | New: ADR-0213 notes that Linux has no such mechanism |

## Pluto's own

These stay in Pluto. uwui gives them only the general pieces above.

- The server, whole: it draws nothing and has no uwui at all. That covers the protocol, the
  agents' drivers, the storage, the relay, the sandbox, the server's own keyring access, the
  pseudo-terminals and the browser driven through CDP.
- The timeline's model: tool calls grouped into work folds, plans, approvals, questions, subagents,
  checkpoints (`frozen/crates/pluto-core`).
- The [heavy components](#the-heavy-components), Pluto's Markdown among them: thread links, alerts,
  footnotes, prompt links.
- Finding the secrets to mask, and the masking.
- What the usage pages show, and the model proposed when a quota is spent.
- On Android, the foreground service that keeps the connection, and the notifications through a
  push service without Google's, unless uwui's long work comes to cover them. Today both are in
  the Kotlin layer, which the system draws, not uwui.
- Pluto's look, its themes and its density.
