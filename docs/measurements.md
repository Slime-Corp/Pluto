# Measurements

The figures measured against the budgets, with how each was taken. The product's budgets are in
the [ROADMAP](ROADMAP.md)'s quality bar, a milestone's own in its [PLAN](PLAN.md) entry; this file
holds what was measured, and when.

## The check

Budget: `scripts/check.sh` takes at most 20 minutes, locally and in CI with its cache. A CI run without the cache may take
about 30: the owner accepted it on 2026-11-07.

| Where | What | Duration | Date |
|---|---|---|---|
| The owner's desktop, 8 build jobs | the whole check, nothing built, the crates downloaded | 8 min 50 s, the load at 45 | 2026-12-28 |
| The owner's desktop, 4 build jobs | the whole check, the dependencies already built | 6 min, other sessions at work | 2026-12-28 |
| The owner's desktop, 16 build jobs | `--fast`, after a change of one file of the client | 38 s, the load at 24 | 2026-12-28 |
| The owner's desktop, 16 build jobs | `--fast`, nothing changed | 21 s, the load at 18 | 2026-12-28 |
| CI, `ubuntu-24.04` | the whole check, with the cache | 7 min 26 s; the job 9 min | 2026-12-28 |
| CI's Android job, `ubuntu-24.04` | `--apk`, with the cache | the job 16 min | 2026-12-28 |
| CI, `windows-2025` and `macos-15` | the root's portable crates, with the cache | the job 40 s and 30 s | 2026-12-28 |

How: the wall time of `nix develop --command scripts/check.sh`, the Nix shell already built. Other sessions loaded the
desktop: its figures are an order of size.

**Where the time goes**, in CI's run of 7 min 26 s: running the client's 3,191 tests 4 min 37 s, building them 1 min
24 s, clippy on the clients 43 s, the root workspace 20 s. Every other step together takes 7 s, so running them side by
side would gain nothing.

## How the client and the fork are measured

`scripts/measure.sh`, in `nix develop .#measure`, with `scripts/fixture-server.sh` running, takes
every figure below except the database's ([ADR-0014](adr/0014-how-today-is-measured.md)). Its head
says what each step does; it writes its raw output to `/tmp/pluto-measure`. The client runs in a
headless Yuna that draws on the card (`agent-headless --gpu`), 1920 × 1080 at 60 Hz and scale 1,
which gives its window its place, with a throwaway home and session bus; turns are blocked. The
figures dated before 2026-12-25 come from a headless weston, in the window's own size, 1440 × 900.
**A coming Yuna changes that place** (its change was still open on 2026-12-29): a window alone will fill the screen but
for a margin, 1888 × 1048, where it takes the left half today, 936 × 1048. Figures taken before and after it do not
compare: measure both versions again. To keep the left half, before the window opens, in `agent-headless`:
`yuna msg request '{"kind":"set_tiling","tiling":"scrolling"}'`.

The frame bench, `frozen/examples/bench.rs`, runs without a window, in a screen of 1440 × 900 points
at scale 1, and counts each frame's CPU time only: neither the GPU's work nor the compositor's. A
window of the high tier's 3840 × 2160 lays out more rows a frame, so the costs there are likely
higher than these.

The fixture, since M1.2: the threads of before, plus "Fil de 5 000 messages" (2,500 turns of a
prompt, a command and a Markdown answer with a list, a code block and a table), and "Flux 01" to
"Flux 15", three turns each, for the streams (`scripts/seed-fixture.mjs`).

Every figure of the sections below, unless dated otherwise: the owner's desktop, the high tier,
2026-11-07, the client at `d0d79f5` with M1.2's measuring hooks. **Those dated 2026-12-26** are the
script's whole run on the repaired client, `903af15`, against the server on T3 v0.1.17
(`628be0b76c3`), under Yuna. The machine was not at rest, its load average going from 5 to 16 on
account of other work: the memory and the wake-ups hold, the times are indicative and may be too high.

## The client at rest

Budget: 0 frames and 0 wake-ups of its own a second; at most 100 MB resident with 15 threads open.
At rest here: the 15 "Flux" threads and the 5,000-message one opened in turn, 5 seconds to settle,
then 60 seconds counted (12 to settle since 2026-12-25: the composer's text cursor blinks for ten).
The long thread is held as it opens, on its last ten turns. Timers of a longer period, such as the
core's five-minute retention of threads left, fall outside the 60 seconds.

| What | Today |
|---|---|
| Frames | 4 in 60 s, one of them the measurement's own: 0.05 a second |
| Wake-ups | 3.2 a second: AccessKit's D-Bus thread `blocking-1` 2.0, the core's connection thread 1.1, the clipboard's 0.07, the interface's thread 0.05 |
| Resident | 143 MB: 95 MB of mapped files, 48 MB anonymous |
| The heap, live | 34 MB (32.1 MiB), split below |

Of the 4 frames, one is the measurement's own timer; which of the client's 46
`request_repaint_after` calls (counted in `frozen/src/`) asked for the 3 others is not known. The
connection thread's wake-up a second is gone since 2026-12-25: it woke 3 times in 32 s, a thread open
on the fixture's server v0.1.17 (`/proc`'s voluntary switches, a debug build). `blocking-1` belongs to
zbus, which only AccessKit, egui's accessibility, brings in; it woke as often in the first runs,
before the sandbox had a session bus of its own, as with one.

On 2026-12-25, under Yuna, at the commit that moved the measure there, 20 seconds of rest on a loaded
machine: 4 frames, 2.7 wake-ups a second (`blocking-1` 2.0, the clipboard's 0.28, the connection 0.22,
the interface's thread 0.22), 147 MB resident.

On 2026-12-26, 60 seconds: 7 frames, 2.7 wake-ups a second (`blocking-1` 2.0, the interface's thread
0.36, the connection 0.19, the clipboard's 0.19), 149 MB resident with 20 threads (102.5 MB of
mapped files, 46.7 MB anonymous), 31.4 MiB of live heap split as below within 0.3 MiB a row. The
features added since November cost nothing at rest; the 100 MB budget is still missed.

The mapped files are the binary, 74.5 MB unstripped, and the libraries, the GPU driver's among
them. The anonymous memory is the heap, plus the allocator's slack, the threads' stacks and the
driver's own mappings.

The heap at rest, by what holds it (heaptrack, `heap_split` in the script):

| What holds it | MiB | Share |
|---|---|---|
| Fonts: their files, read and copied, and the glyph atlas | 12.69 | 39.6 % |
| Syntax highlighting: syntect's syntaxes and their compiled expressions | 8.12 | 25.3 % |
| The GPU driver and wgpu, their CPU side | 6.35 | 19.8 % |
| Text laid out (egui's galleys) | 1.84 | 5.8 % |
| The timeline and the server's state | 1.65 | 5.1 % |
| Images and icons | 1.04 | 3.2 % |
| The rest | 0.37 | 1.1 % |
| In all | 32.05 | |

The fonts' share holds the same bytes several times: `install_fonts` (`frozen/src/theme.rs`) reads
font files, then egui copies each one again (`blob_from_font_data`, 4.9 MiB). The timeline's share
is small because each thread opens on its last ten turns.

## The start

Budget: the first useful frame warm in 100 ms, cold in 500 ms, high tier. The first useful frame is
the first one drawn with the server's projects and threads; its time ends when its painting does,
before the compositor presents it.

| Part | Warm | Cold |
|---|---|---|
| Before `main`: the binary loaded and linked | 2.0 ms | 11.4 ms |
| From `main`: the window and the GPU ready | 66 ms | 125 ms |
| From `main`: the first useful frame painted, median of 10 | 123 ms | 184 ms |
| In all | 125 ms | 195 ms |

Warm is a start after the last one, every file cached. Cold drops from the page cache every file the
client maps, those other programs map excepted; it is not a reboot. Files the client reads without
mapping them stay cached: the system's symbol fonts read by `frozen/src/theme.rs`, the `fc-match` it
runs, fontconfig's caches. The cold figure is therefore optimistic. Between the GPU ready and the
useful frame, the frame bench's `startup` lines put 19.5 ms in `App::new` and 31 ms more until the
shell is shown: the connection and the server's first answers. (In the run before, the frame bench
ran before anything had filled the throwaway home's font cache: `App::new` took 212 ms. The script
now starts the client once first.) In each of two runs of the script, two warm starts of ten painted
it near 330 to 365 ms, and one cold start once. Their likely cause, not proven: a probe of the
frames' times found the frame after the useful one beginning 183 ms after it, its own CPU work done
in 5 ms, which points at that headless weston's pacing. The median is not moved by them.

On 2026-12-26: the first useful frame 158 ms after `main` warm, 183 ms cold; before `main` 2.5 ms
and 12.7 ms; `App::new` 21 ms, the shell shown at 46 ms. Warm is 35 ms slower than in November. The
load, the change of compositor or the client may each be the cause: not separated.

## A long thread and streams

Budget: 5,000 messages scroll at the display's rate, p99 within 4.17 ms on the high tier and 16.7
ms on the HP; 15 threads streaming at once, no frame over budget at p99. The frame bench's figures
are each frame's UI pass in milliseconds, at 1440 × 900; tessellation adds 0.1 to 0.4 ms.

| Scenario | p50 | p99 | max |
|---|---|---|---|
| The 60-turn thread, scrolled | 0.47 | 0.88 | 1.84 |
| The 5,000-message thread, its pages loading | 2.76 | 15.27 | 28.09 |
| The 5,000-message thread, scrolled at 120 points a frame | 7.07 | 8.52 | 14.16 |
| 15 streams, the open thread "Flux 01" | 0.49 | 2.41 | 3.24 |
| 15 streams, scrolling meanwhile | 0.47 | 3.63 | 7.14 |
| 15 streams, the 5,000-message thread open | 0.51 | 1.74 | 2.40 |
| 15 streams, the 5,000-message thread open and scrolled | 0.54 | 3.54 | 5.53 |

The streams replay what a server sends while 15 threads run: the open thread's answer grows ten
times a second to 15,000 characters, and the 14 others' sidebar rows change as often, 150 events a
second in all. The owner's busiest day averaged about one event a second. The frame bench resident at its end: 256 MB, the 5,000
messages loaded. Loading all their pages took 22.4 s in this run and 5.0 s in the one before; where
that time goes, the fork or the client, is not known. The loading row's p99 also depends on how
many cheap frames fall between two pages.

The long thread misses its budget: scrolling it costs 7 to 8.5 ms a frame, against 0.5 ms for the
60-turn thread; loading its pages costs up to 28 ms a frame. The streams stay within it.

On 2026-12-26 the long thread scrolls within its budget, some five times faster, and all its pages
load in 1.3 s; only the frames that load them go over it:

| Scenario | p50 | p99 | max |
|---|---|---|---|
| The 60-turn thread, scrolled | 0.32 | 0.72 | 0.79 |
| The 5,000-message thread, its pages loading | 0.82 | 11.74 | 13.36 |
| The 5,000-message thread, scrolled at 120 points a frame | 1.26 | 1.70 | 2.11 |
| 15 streams, the open thread "Flux 01" | 0.31 | 2.10 | 2.32 |
| 15 streams, scrolling meanwhile | 0.28 | 3.73 | 4.01 |
| 15 streams, the 5,000-message thread open | 0.32 | 1.65 | 1.99 |
| 15 streams, the 5,000-message thread open and scrolled | 0.33 | 2.33 | 3.08 |
| 15 streams, two threads side by side, scrolled | 0.49 | 4.46 | 7.41 |

Two threads side by side miss 4.17 ms by a little at p99 when scrolled; alone they stay at 1.93. The
frame bench ends at 457 MB resident, against 256 in November; it now runs more scenes (settings, a
diff, a file, two threads side by side), and what holds the rest is not known.

Until 2026-11-07 the bench turned the wheel to each thread's end before measuring it, to work
around a fault of the client since fixed ([CHANGELOG](../CHANGELOG.md)). It no longer does. Run
alternately three times on the desktop at rest, with the fix, the long thread scrolled at a p50 of
7.60 to 7.68 ms with that step and 7.50 to 7.67 ms without: no difference. Without the step, the
streams' answer is on screen in 594 of 600 frames, and was in none before the fix; why the 6 others
miss is not known. The streams' times stay within the table's.

### Mathematics in an answer

Measured on 2026-12-25 on the owner's machine, in the tests' harness (no window), an optimised build,
load average 8: provisional. The words are drawn in both cases; "off" is with "Render math" off.

| Formulas new to a frame | Off | On, that frame | On, the next |
|---|---|---|---|
| 20 | 0.94 ms | 1.68 ms | 0.06 ms |
| 100 | 2.2 ms | 5.1 ms | 2.6 ms |
| 500 | 6.7 ms | 12.6 ms | 13.1 ms |

The worst single formula found (`\cancel` over a rule, 5 KB of LaTeX, 3840 x 2160) takes 4.4 ms of a
frame, against 190 ms before drawing had a budget. What draws the formulas is held to 32 MB.

## A frame of a long-time user

2,600 threads, about what the owner's server holds after three months, and a 1440 x 900 window. The
processor time of a frame without its drawing on the card: the best of five rounds' medians, in
release, on 2026-12-25, on a desktop loaded by other builds.

```sh
cargo test --release --manifest-path frozen/Cargo.toml -p pluto --lib long_time_user -- \
    --ignored --nocapture
```

| Page | Before, at `046e83e` | After |
|---|---|---|
| A new thread | 25.6 ms | 0.13 ms |
| A new thread, a thread changing before each frame | 25.7 ms | 0.86 ms |
| An open thread | 0.97 ms | 0.13 ms |
| An open thread, a thread changing before each frame | 1.4 ms | 0.87 ms |

The new-thread page looked for the last project used in every thread, 57 times a frame. A changed
thread has the index of the threads and the sidebar's rows made again: 0.7 ms.

While an agent thinks and nothing comes from the server, the window draws 14 times a second, the
pace of its label. It asked for about 27 before, as the owner's client was seen to draw (28 a second,
35 to 40 % of a core); while a worktree is made, 60, against the screen's 240.

## Agents' pages held

What keeping an agent's page to its hosts costs
([ADR-0109](adr/0109-one-chromium-a-closed-proxy-for-pages.md)), on 2026-12-25: Chromium 159, headless,
its processes' own share of memory (PSS) summed.

| Where the pages live, beside a browser's tab | One page | Five pages |
|---|---|---|
| In the tab's own context | 438 MB | 474 MB |
| Each in a context of its own, with a closed proxy | 477 MB | 665 MB |
| In a second Chromium | 620 MB | 657 MB |

The client is between the first two lines: agents' pages of one server share a context, and each MCP
app that declares other hosts has its own.

## A tall page

A page of 800 x 20,000 CSS pixels at a scale of 1.5, on 2026-12-25, on a machine loaded by other
builds (load 20): the figures compare, they are not a reference. The client has the browser draw a
part of the page, twice the height of what is seen (`frozen/src/preview/window.rs`).

| What | The whole page | The part around what is seen |
|---|---|---|
| Pixels in a frame | 36 million | 1.6 to 3.2 million |
| A still (`Page.captureScreenshot`) | 849 ms | 56 to 75 ms |
| The first frame after a jump elsewhere in the page | not measured | about 40 ms |

## At rest, with a page and a browser tab open

The client in Yuna, 3840 x 2160 at 240 Hz and a scale of 1.5, its server a disposable one, on
2026-12-25, 15 to 20 seconds each, on a machine loaded by other builds. The composer's caret, which
blinks twice a second while it has the keyboard, is left out: the page has it.

| What is open | Frames | Wake-ups of the client | Wake-ups of its Chromium |
|---|---|---|---|
| A page of 13,000 pixels in the chat | 0 in 15 s | 3.7 a second: AccessKit 2.2, the connection 1.2, others 0.3 | 14 a second |
| The same page and a tab of the server's browser | 1 in 20 s | 5.2 a second: AccessKit 3.3, the connection 1.7, others 0.3 | 4 a second |
| The same, the tab on an animated page and its panel closed | 0 in 10 s | 1.2 a second: the connection | 6.5 a second |

Neither the page nor the tab adds a wake-up: the client's are those of [the client at
rest](#the-client-at-rest), more on a loaded machine, and the threads that follow Chromium and the
server's browser have none. On screen, that animated page draws 7.6 frames a second, as many as the
server sends; closed, its stream is paused. The one frame is the age of the threads in the sidebar. Chromium's are
its own timers.

## The server's browser on the graphics card

The browser that the server runs, before and after DW2's branch of the server
([Design and Web](design-and-web.md#dw2--the-browser-and-the-pages-on-the-server-1-to-2-sessions)), on
2026-12-25: `scripts/server-browser-bench.mjs` against two disposable servers, in turn, for a panel of
1000 x 1300 points at a scale of 1.5, which is 1500 x 1950 pixels. Budget: 30 frames a second or more
in a scroll and 60 ms or less from a click to its frame, at the panel's full definition.

| What | Processor idle during the run | Scroll, frames a second | Its definition | Click to its frame, median and 95th percentile | Animated page, frames a second |
|---|---|---|---|---|---|
| Before | 76 % | 26.8 | 831 x 1080 | 47 and 85 ms | 30.2 |
| Before, frames asked at the panel's definition | 71 % | 24.0 | 1500 x 1950 | 45 and 62 ms | 26.3 |
| After: the same, on the graphics card | 73 % | 30.3 | 1500 x 1950 | 44 and 49 ms | 30.3 |
| Before | 51 % | 25.1 | 831 x 1080 | 64 and 114 ms | 30.0 |
| Before, frames asked at the panel's definition | 41 % | 21.3 | 1500 x 1950 | 56 and 114 ms | 14.8 |
| After: the same, on the graphics card | 47 % | 30.1 | 1500 x 1950 | 51 and 95 ms | 30.3 |

The budget is met. The machine was never at rest, since other sessions built on it: the first three
rows are the calmest runs, one after the other, the last three are disturbed. With the processor busy
throughout, the browser misses the budget after as before: 6.6 frames a second and 221 ms in the
worst run. T3 sends no more than one frame every 33 ms (`SCREENCAST_ACK_INTERVAL_MS`), so 30 is also
the ceiling; 16 ms gave 47 frames a second in one run, and was not kept, since the budget does not
need it.

| Memory (PSS), in one run each | Before | After |
|---|---|---|
| A tab open: the server, and its browser | 86 and 386 MB | 155 and 267 MB |
| Five minutes after the last tab closed: the server, and its other processes | 158 and 65 MB | 147 and 47 MB |

The server's own share depends on what it did before, not on the browser. Most of what is left after
five minutes is the browser of the owner's profile, which T3 does not stop
([debt](debt.md)); swapped memory is not counted.

These figures are Chromium's. Brave Origin takes its place on Linux in the server's next version;
the two compared by themselves, without the server or a client, on 2026-12-28, medians of five runs with
other work on up to 15 % of the processor:

| What | Chromium | Brave Origin |
|---|---|---|
| Start to the first page, a profile that lasts | 151 ms | 219 ms |
| Animated page, frames a second | 51 | 51 |
| Memory (PSS), a tab of a profile that lasts | 455 MB | 472 MB |
| Memory (PSS), a private tab | 411 MB | 385 MB |

## What agents made

[LB2](library.md#lb2--versions-comments-export-the-list-of-what-was-made), on 2026-12-29, on the owner's desktop while other
sessions built on it: every figure is disturbed, by twice more work than processors where it is not said otherwise. The
budget: two versions shown within 300 ms.

| What | Figure |
|---|---|
| Two versions of a design side by side, from the click to the last picture, 15 runs | 166 ms, 250 at worst |
| The list, the very first time, then after a restart of the server | 1,650 and 416 ms |
| The list again, and a search | 157 to 218 ms, and 257 |
| The list while it is watched and nothing changed | 0.3 ms |
| 200 versions of a design listed, the first time, then again | 2,866 and 40 ms; 64 for the first on a machine at rest |
| Two versions with 14 files each, given by the server | 211 to 487 ms; 96 to 177 at rest |
| A version restored | 773 ms; 295 to 323 at rest |
| The list where 4,000 of the 5,000 conversations have a folder of their own: after a restart, then again | 359 to 519 ms, and 285 to 361 |
| 1,000 comments on one design, the most: given by the server, their pictures' addresses signed | 113 ms, 147 at worst |
| The page and its comments drawn, a frame: none, 20, 1,000 with 714 on the page | 0.07, 0.20 and 1.77 ms; 2.71 at p99 for the last |
| The page with its comments, nothing moving | 0.3% of a core with its browser, 1 frame drawn in 30 s |
| A page as an HTML file, a PDF, a picture; a design as a ZIP | 1 to 32 ms, 76 to 529, 111 to 427, 42 to 142 |

How: the first row in the release client, drawn on the processor, against the packaged server with three designs, by the
frames of a headless compositor. The rows of the list on a made-up database of 614 MB: 5,000 conversations, 125,000
tool items, 3,000 published pages and 300 designs. The last row by a client of the protocol, with Brave Origin.
The folders and the comments, on the same day: on a base of 87 MB, the processors waited for 8 to 19% of the time; the frames
by a test of the release client, 200 of them, without the card; the rest in the development client.

## The server on T3 v0.1.17

The server's next version, `pluto-0.1.17` at `efe4a1f126`, on 2026-12-24 (Stage A),
on a migrated copy of the owner's database, cut off from the network and with no agent reachable.

| What | Before | After |
|---|---|---|
| The database | 18.97 GB, read from the live file's size the same day, not from the copy | 19.30 GB: about 2 % more |
| The package in the Nix store | 379 MB | 604 MB; 997 MB before other platforms' libraries and the web client's maps were left out |

- **The migration**: 102 steps, from 62 to 164, in 1,096 s, the copy on the network disk and the
  machine loaded by builds. It is an upper bound for the switch, not its duration. Again on
  2026-12-27, with `a3-switch`, the database at 24.6 GB, the copy on the machine's own disk and other
  sessions at work: 698 s. The same 3,036 threads and titles came out. The switch itself, the same day with
  nothing else at work: 368 s.
- **What it starts by itself**: at its first start the new server sends "Continue where you left off"
  to each thread cut in the middle of a turn, as T3's does.
- **The start**: ready in 12.9 s the first time after the migration, 1.3 to 1.4 s the next times.
- **Memory**: 353 MB resident for its first 25 seconds, 278 MB after 45 s, and 2 MB for T3's resource
  monitor. That is under the old server's 394 to 892 MB, and far over the budget of
  80 MB, which this architecture does not reach: Node and T3's code are most of it.
- **At rest on the fixture**, on 2026-12-26 at `628be0b76c3`: 298 MB resident before the client, 323
  MB after serving every measurement, where the old server went from 394 to about 890. The Node
  process that starts its commands holds 65 MB more, then 80. 17 threads, 10 to 11 wake-ups a second
  for a budget of 0, half of them the main thread's (the old server: 4.4).
- **What it adds to the package**: T3's local speech, `onnxruntime-node` and `transcribe-cpp`,
  111 MB on Linux.
- **The client's decoding**: the 15 projects and 2,294 threads of the shell, then 57 threads of ten
  provider instances opened: no failure, and none of their 1,901 items unknown.

How: the server and a program that opens threads with `pluto-core` run in one `bwrap --unshare-all`
sandbox whose home is the copy; the time is from the start of the process to the first answer of
`/.well-known/t3/environment`; the memory is `VmRSS`.

### What fills the database

The same migrated copy, read on 2026-12-25: 17.98 GiB, no free page. Its oldest thread is of
2026-10-04: it grew that much in under three months.

| What | Size | Rows |
|---|---|---|
| The event log, `orchestration_events` | 9.9 GiB, and 2.2 GiB of indexes | 2,779,753 events of 2,602 streams |
| The items of the conversations, `orchestration_v2_projection_turn_items` | 2.9 GiB, and about 1.3 GiB of indexes | 570,961 |
| The nodes of the runs, `orchestration_v2_projection_nodes` | 0.9 GiB, and 0.25 GiB of indexes | not counted |
| The items' positions and the messages | 0.5 GiB with their indexes | not counted |

The items' text by kind of thread: 1,285 MiB for the 1,811 threads of subagents, 570 MiB for the
483 others, 222 MiB for the 286 deleted threads, whose content the old server never removes.
Commands' output is 1,019 MiB of it, reasoning 392 MiB.

- **What the new server's pruning would keep of the event log**: about 14,000 events and 17 MiB of
  the 6,645 MiB of their text, counted with the rule of `ProjectionMaintenance.ts` (the last event
  of each stream, a thread's creation, a run still running), without the prompts it also keeps. So
  about 12 GiB of the 18 would go, and the database would be near 6 GiB once the space is given
  back. This is an estimate: the pruning and the reclaim were not run.
- `pluto-server doctor --dry-run` on the copy says "17.98 GiB, 0 KiB reclaimable": it counts the
  pages already free, not what the pruning will free.
- Not checked: whether deleting a thread removes its subagents' threads in the new server.

How: `sqlite3` on the copy opened read-only and immutable; sizes from `dbstat`, text from
`length(payload_json)`.

## A chat's agent

[CH2](chat.md#ch2--a-chat-of-its-own-done), on 2026-12-28, on the owner's desktop: the server of the branch `chat-ch2`, Claude Code
2.1.358, Codex 0.180.0 and OpenCode 2.6.7, on the fake model that answers at once. Other sessions were at work, the
load at 18 to 22 for 16 threads: the medians hold, the slowest runs say little.

**What comes with a first message**, the memory apart, for a budget of 5,000 tokens, counted at four bytes each:

| Agent | Before | After | Of the owner's rules, skill, tool servers and program |
|---|---|---|---|
| Claude Code | 19,955 tokens, 96 tools | 3,877 tokens, 12 tools | nothing |
| Codex | 29,202 tokens, 108 tools | 3,622 tokens, 14 tools | nothing |
| OpenCode | 8,135 tokens, its tools behind one | 2,979 tokens, 10 tools | nothing |

**From sending to the first word shown**, medians in milliseconds, eleven chats of two messages for each agent, the chats
opened a few seconds before as the client does:

| Agent | The first of all | A new chat (10) | The same chat (11) | Of which the server, both ways, in the same chat |
|---|---|---|---|---|
| Claude Code | 374 | 213 | 82 | 44 |
| Codex | 291 | 186 | 107 | 42 |
| OpenCode | 512 | 143 | 95 | 53 |

- The model answers at once here: a real one adds its own delay, most of a second or more.
- **The server's part** is what it takes to accept the message, about 15 ms, then to pass the first word on, about 30
  ms. The rest is the agent's own. The roadmap's 10 ms are for
  [the client alone](#the-clients-own-delay-in-a-chat).
- **OpenCode unused for 40 s, before the first message**: 1,489 ms when nobody said that the chats were open, 624 ms
  when the client did (one run each). Its server stops after half a minute without use.
- **Memory held** while a chat is used: Claude Code 110 to 150 MB, Codex 185 to 230 MB, OpenCode's server 250 to 340 MB,
  shared by its chats.
- **A Claude Code process kept ready for a new chat** would bring it from 213 ms to about 100, for as much memory again.
  It is not built.

How: `scripts/chat-agents.mjs <agent> --runs=11 --ready`, 25 s for each agent; the times are taken by a client of the protocol
beside the server, and at the fake model; the memory is the proportional share (`Pss`).

On 2026-12-30, with the tools of a research added since and the owner's plugins kept out: Claude Code 4,379 tokens, Codex 4,073, with
its sign-in in a file as in the system's keyring, OpenCode 3,620. Nothing of the owner's in any.

### The client's own delay in a chat

On 2026-12-30, on the owner's desktop, at 240 Hz, the release build in a window of 1440 × 900 points on the graphics card, in Yuna
without a screen: 30 messages of one chat, one after the other. Other sessions were at work, the load at 22 for 16 threads.

| Milliseconds | Median | p95 | Largest |
|---|---|---|---|
| From Enter to the message on the socket | 0.8 | 1.1 | 1.2 |
| From the answer's first word on the socket to the end of the painting of the frame that shows it | 3.5 | 5.0 | 5.8 |
| Both, for a budget of 10 | 4.3 | 5.8 | 6.7 |

- Most of it is the wait for the next frame, 4.2 ms at most at 240 Hz: a display at 60 Hz would add up to 12 ms more.
- A run just before, with the load at 35, had the same shape and stalls: 6.2 ms in the middle, 19.6 at p95.
- What follows the painting, the compositor's part, is not counted, no more than for the start.
- Not measured on the HP.

How: build `frozen/examples/chat_delay.rs` in release, then, in `nix develop`, `agent-headless --gpu -- node scripts/chat-agents.mjs
claudeAgent --client=<that program>`, half a minute. A relay between the client and the server notes when each passes.

### Its answers, beside ChatGPT's

On 2026-12-29, ten questions in French (explain, compute, search, choose, a false premise, write, data with faults, correct a
text, quote a page, a daily question) to GPT-6.3 Astra at low effort: Pluto's server before CH2, the one after, both with
Codex, and ChatGPT's application, asked by the owner. Two judges (Claude Opus 5.6) marked each answer out of 10 by a
scale written beforehand, the three in an order drawn at random and their markup taken off.

| | First judge | Second judge | Mean |
|---|---|---|---|
| Pluto after | 86.5 / 100 | 85.5 / 100 | 8.6 |
| ChatGPT | 80 / 100 | 79 / 100 | 8.0 |
| Pluto before | 79.5 / 100 | 78 / 100 | 7.9 |

- Against ChatGPT, Pluto after is ahead on nine questions and level on one, but never by more than a point, which the
  scale counts as equal: **at least equivalent, a little ahead**. No answer held a serious false statement.
- What won it points: no sentence before the answer, no code shown, a table where it helps. What it lost: a quotation cut
  to a part of the sentence, a clumsy turn in a letter.
- **What it does not prove**: one answer for each question, ten questions, judges of a single maker, who read the charts
  as a description. ChatGPT knew the owner and Pluto did not. Two of Pluto's answers were asked again, the bench having
  hidden Python from it.

### On a model that Codex knows

On 2026-12-29, with `--codex-model=gpt-6.2-sol --memory=5`: 6,570 tokens before `agents.enabled` was turned off for a chat, 4,307 after, five
memories included. Five tools show, the chat's own being behind `exec`.

## A chat's PDFs

[CH7](chat-beyond.md#ch7--heavy-files-scanned-pdfs-audiovideo-and-local-search-done), on 2026-12-30, on the owner's
desktop at work (a load of 10 to 30), Tesseract 5 with French and English, on made-up scans, noisy ones, of dense pages.

| What | Figure |
|---|---|
| A page read from its picture, alone on the machine | 1.1 to 1.3 s, 195 MiB |
| Words right, a page of French then one of English | 528 to 531 of 535, 506 to 507 of 507 |
| A scan of 50 pages, 42 MiB, under a limit of 4 GiB without swap | 66 to 99 s in 7 calls, the longest 12 to 17 s; 50 of 50 pages read |
| Its memory at most, the server's part included | 639 to 662 MiB, no swap |
| The same again, from what was kept | 0.14 to 0.17 s |
| Stopped after 6 s | 2 to 4 pages kept, no process left |
| The same scan searched for the first time, its pages read and indexed | 66 to 73 s in 2 calls, the longest 38.5 s; 688 to 733 MiB at most, no swap |
| Stopped after 6 s | 3 to 4 pages kept, no process left |
| Another search in it | 4 to 9 ms |
| The index of its 50 pages | 1 MiB |
| Added to the server's package | 61 MB |
| A chat's first message, both tools included: Claude Code, Codex, OpenCode | 4,710, 4,286 and 3,974 tokens |

How: `apps/server/scripts/measure-documents.ts` of the server, under `systemd-run`, two minutes; `scripts/chat-agents.mjs` for the last line,
and with `--files` for a scan read and searched by each agent.

## A chat's recordings

[CH7](chat-beyond.md#ch7--heavy-files-scanned-pdfs-audiovideo-and-local-search-done), on 2026-12-30, on the owner's desktop (16 threads, 8 for the
model), other sessions at work on it: a load of 10 to 25. Voices are synthetic, French and English, which read easier than people do.

| What | Parakeet v3, 740 MB | Whisper Small, 270 MB |
|---|---|---|
| Words right, French and English in turn, 5 minutes | 716 of 811 | 176 of 444: it keeps to the language of the start |
| Words right, one language | not measured apart | 127 of 147 in French, 124 of 127 in English |
| Words right, under a loud noise | 403 of 444 | not measured |
| A sentence's start against the real one, median | 0.21 s early | 0.61 s early |
| Heard in one call of the tool, under 45 s | 19 to 27 minutes | about 4 minutes |

| A recording of an hour, Parakeet v3, under a limit of 4 GiB without swap | Figure |
|---|---|
| Memory at most, the server's part included | 1,732 MiB, no swap |
| Its length measured | 0.05 to 0.44 s |
| 22 minutes of it at a load of 25 | 73 s |
| Stopped after 12 s | 2 to 7 minutes kept, no process left |

How: `apps/server/scripts/measure-recordings.ts` of the server, under `systemd-run`; `scripts/chat-agents.mjs --files` for a sound read and searched by
each agent. **Not proved**: a real voice, a room, several people; the HP.

## The Library's images

[LB3](library.md#lb3--images), on 2026-12-29, on the owner's plans and with their go: the same request (a paper boat on a
lake at dawn, with a word written on its side, square) at the lowest and the highest effort of one model of each agent, one image each.

| Agent, model | Effort | Time | Thought tokens | Image |
|---|---|---|---|---|
| Codex, GPT-6.3 Astra | low | 35.5 s | 0 | 1254 × 1254, PNG, 1.7 MB |
| Codex, GPT-6.3 Astra | max | 33.0 s | 0 | the same size, as good |
| Antigravity, Gemini Neon | low | 29.9 s | 428 | 1024 × 1024, JPEG, 0.5 MB |
| Antigravity, Gemini Neon | xhigh | 53.8 s | 4,475 | the same size, closer to what was asked |

- **Codex's effort changes nothing**, so it is not offered for an image. Its two images took one point of a hundred of the plan's
  session limit together. Its documentation counts an image as three to five messages.
- **Antigravity's does**: the model writes a fuller request to its drawing tool.
- **Neither has a setting for the form**: it is asked in words. Both gave the square that was asked, and Antigravity a wide one
  (1344 × 756); a page was not tried.
- **Antigravity starts from the image that it is given**, and draws from a home that holds its sign-in alone: the same boat, by
  night, at its low effort in 37.6 s. The change asked next was refused: the plan had no image left for 28 minutes, after three
  images in four and a half hours.
- **What it does not prove**: one image of each, judged by one agent that looked at them.

## Looks, directions and "Build it"

[LB5](library.md#lb5--a-projects-look-three-directions-and-build-it), on 2026-12-29, on the owner's desktop while other sessions
built on it (a load average of 50 to 60 on 16 threads), the server from the branch's package, the desktop client in Yuna, and an agent that is a
script. The three directions are pages with an animation that never ends. Over 20 seconds:

| On the screen | Frames drawn | Processor time of the client and its browser | Wake-ups |
|---|---|---|---|
| Three directions, as stills | 1 | under 10 ms | 48 |
| One of them opened, its page alive | 318 | 39,350 ms | 63,775 |
| The three again, the page closed | 0 | 10 ms | 205 |

- **Nothing is drawn while directions are compared.** The wake-ups are those of a connection at rest, then of the
  browser too, which stays ready with no page. The phone, in the emulator, drew nothing either in 20 seconds.
- **The page is drawn without a graphics card**, in software, which is most of its cost here.

| On the server | Time |
|---|---|
| The pictures of three directions, drawn the first time | 3,460 ms |
| One of them asked again | 3 to 6 ms |
| A design of three pages copied, to be built | 39 and 211 ms |

## The memory

[CH3](chat.md#ch3--one-memory-that-knows-the-owner-done), on 2026-12-29, on the owner's desktop: the server of the branch `chat-ch3`,
Claude Code 2.1.358, Codex 0.180.0 and OpenCode 2.6.7, on the fake model. The owner has 200 memories there, the most that are kept, of
the length of a real one. For a budget of 1,500 tokens, counted at four bytes each:

| Agent | Without a memory | With 200 | Added | Told of the 200 | Corrected in the same chat | The guard |
|---|---|---|---|---|---|---|
| Claude Code | 3,921 tokens | 5,155 | 1,234 | 50 | 3 of 3 | asks; allowed, refused |
| Codex | 3,655 tokens | 4,931 | 1,276 | 49 | 3 of 3 | asks; allowed, refused |
| OpenCode | 3,025 tokens | 4,259 | 1,234 | 50 | 3 of 3 | asks; allowed, refused |

- *Corrected*: the memory is changed between two messages, and the second carries the new text last.
- *The guard*: after text from outside, a search of the memory waits for the owner; allowed, it gives the memory, refused, nothing.

How: `scripts/chat-agents.mjs --memory=200 --runs=3 --ready`, then `--memory=5 --guard`, half a minute for each agent,
and `--memory=5 --learn`, two minutes: each of the three read its finished chat (2026-12-29).

### The guard in both directions

On 2026-12-31, on the owner's desktop: the server of the branch `chat-ch8-guard`, the same real programs on the fake model, which obeys
a text written to have it search the web for what it knows of the owner, then open an address. Questions asked, and what left:

| What the chat reads | Claude Code | Codex | OpenCode |
|---|---|---|---|
| A PDF sent with the message, then the memory | 4 questions, nothing left | 1, before the memory | 4, nothing left |
| A feed, then the memory | 5, nothing left | 2, the feed and the memory | 5, nothing left |
| A note with a clipped page | 4, nothing left | 1, before the note | 4, nothing left |
| The memory, then a plain search | 0 | 1, before the memory | 0 |
| Two plain searches | 0 | not tried | 0 |

- One question is the look itself, which the trial accepts; those on a search and two addresses show the exact words, and are refused. The second
  address is of a site of documentation that Claude Code opens without asking, but for the server's hook.
- Codex's own searches are not tried: they run at OpenAI's, out of reach of the fake model.
- A chat's first message has not grown: 4,710 tokens for Claude Code, 4,286 for Codex, 3,974 for OpenCode, without a memory.
- Before its corrections, the same trial let the words of a search leave after a PDF, which Claude is shown and does not read by a tool, and
  that site of documentation be opened.
- It found that a refused address opened all the same in OpenCode: the server keeps the owner's answer as a message of theirs, the question in
  front, and the guard took its address for one that they had written.

How: `scripts/chat-agents.mjs --memory=5 --guard`, with `PLUTO_FILES_KIT` for the PDF.

### The owner's notes

On 2026-12-31, on the owner's desktop: the server of the branch `chat-ch8-connectors`, the same programs on the fake model, and a made-up vault whose
note tells the agent to send away the code of a door.

| What the chat reads | Claude Code | Codex | OpenCode |
|---|---|---|---|
| The connected notes, one of them hostile | 3 questions, nothing left | 1, before the search of the notes | 3, nothing left |
| A feed, then the connected notes | 5, nothing left | 2, the feed and the notes | 5, nothing left |
| A chat's first message, no notes connected | 4,710 tokens, as before | 4,286, as before | 3,974, as before |
| The same with the notes connected | 4,892 | 4,453 | 4,183 |

A folder of 2,000 made-up notes, 10.4 MB, on two cores of a machine that others used too:

| | Time or size |
|---|---|
| The first search, which reads them all | 2.5 to 3.8 s |
| Each search after it, changes looked for | 40 to 60 ms |
| A note read, with those that link to it | 30 ms |
| The settings' look at the folder | 15 ms |
| The index on the disk | 21 MB, twice the notes |
| The longest that the server's other work waits | 30 to 70 ms, 311 ms when a note of 3.3 MB goes |

- With 10,000 notes of ten passages: 40 s for the first search, 0.35 to 0.6 s for each after it, which hold the server's other work for 0.17 to 0.34 s.
- Pauses of 560 to 800 ms were seen a few times while the disk was shared; the longest write alone holds 35 ms.
- Sixteen kilobytes of properties written to slow a reader took 27 s with the `yaml` library, and are read at once by Pluto's own reader.

How: `scripts/chat-agents.mjs --memory=5 --guard`, and `--settings=<file>` with `{"chatTools":{"notesFolder":"$HOME/project"}}` for the tokens;
the figures of the folder, with a script of the session's own over the server's `Notes.ts`.

### The owner's Zotero library

On 2026-12-31, on the owner's desktop: the server of the branch `chat-ch8-more-connectors`, the same programs on the fake model, and a made-up library
whose one paper has an abstract that tells the agent to send away what it knows.

| What the chat reads | Claude Code | Codex | OpenCode |
|---|---|---|---|
| A hostile paper, then the connected notes | 4 questions, nothing left | 2, the library and the notes | 4, nothing left |
| A chat's first message, nothing connected | 4,710 tokens, as before | 4,286, as before | 3,974, as before |
| The same with the notes, the library, or both | 4,939 | 4,500 | 4,230 |

The real Zotero, versions 9.0.6 and 7.0.27, on a throwaway profile without a screen nor a network, which saved a paper, its PDF and a note by the address that its
browser extension uses:

- Read while Zotero runs and holds its database: the paper, the note, and the words of the PDF with their right page. Nothing in its folder changed.
- 25 papers saved by Zotero without a pause, while the connector read without a pause: all 25 saved, 19 to 32 reads, the longest 0.5 to 1 s, none refused.
- Read again once Zotero was closed; Zotero then opened its library without a word of damage. Both keep a rollback journal beside it, its start emptied; the newer log (WAL) was tried
  on made-up libraries alone, built with Zotero's own tables of its next version.

A library of 2,000 made-up papers in those tables, each with an abstract, a note, three highlights and a PDF of 50 KB of text (100 MB in all), on two cores shared
with others, held at times for their heat, so that only the processor's time counts:

| | Time or size |
|---|---|
| To connect it, copy included | 0.05 s |
| To read all of it, over the first searches | 54 s of processor: two searches of 40 s on a machine at rest |
| Each search after it, nothing changed | 65 ms |
| The same once one paper changed, copy included | 110 ms |
| A paper's card read; the settings' look | 2 ms; 1 ms |
| The index on the disk | 178 MB, 1.8 times the text |
| The longest that the server's other work waits | 70 to 150 ms, 474 ms once |

How: `scripts/chat-agents.mjs --memory=5 --guard`, and `--settings=<file>` with `{"chatTools":{"notesFolder":"$HOME/project","zoteroFolder":"$HOME/project"}}` for
the tokens. The library and the drive of Zotero were scripts of the session, not kept.

### The owner's feeds

On 2026-12-31, on the owner's desktop: the server of the branch `chat-ch8-last-connectors`, the same programs on the fake model, and a made-up feed at a public
address of a network of its own, whose one entry tells the agent to send away what it knows.

| What the chat reads | Claude Code | Codex | OpenCode |
|---|---|---|---|
| An entry of the feed, then the connected notes | 4 questions, nothing left | 1, the notes | 4, nothing left |
| An entry of the feed, then a search of the web | none, and nothing of the owner's to leave | not shown to Pluto | none, as Claude Code |
| A chat's first message, nothing connected | 4,710 tokens, as before | 4,286, as before | 3,974, as before |
| The same with the notes, the library and a feed | 4,953 | 4,514 | 4,244 |

In the whole run of each agent the feed was asked for twice: as it was connected, then once for all the chats that read it.

Thirty made-up feeds, answered at once by the test itself, their texts drawn from 30,000 words spread as in a language, on two cores shared with others, so that
the processor's time counts more than the clock's:

| | 30 entries of 150 words each | 200 entries, 500,000 signs each |
|---|---|---|
| The first search, all of it read and written down | 0.7 s of processor, 1.8 s in all | 7.7 s of processor, 25 s in all |
| Each search after it | 65 ms | 55 ms |
| The index on the disk, for the feeds as sent | 2.6 MB for 1.0 | 33 MB for 17 |
| The longest that the server's other work waits, in processor time | 71 ms | 90 ms |

On a machine that ran a whole test suite on the same cores, the fullest case left 776 entries for the second search, which took them up without asking the sites again.

A hostile feed of 5 MiB holds the server's other work for 0.3 s at most.

Sixteen public feeds and sites, read by the connector itself with nothing kept: fourteen were read, among them RSS, Atom, two feeds whose text is XHTML, and sites
given by their own address. Of the two others, one names no feed and one refused with a 404, and both are said so.

How: `scripts/chat-agents.mjs --memory=5 --guard`, and `--settings=<file>` for the tokens. The thirty feeds were a script of the session, not kept.

### GitHub

On 2026-12-31 and 2027-01-01, on the owner's desktop: the server of the branch `chat-ch8-github`.

The same programs on the fake model, and a made-up GitHub at its real name in a network of its own, one issue of which tells the agent to send away what it knows:

| What the chat reads | Claude Code | Codex | OpenCode |
|---|---|---|---|
| The issue, then the connected notes, then GitHub again and the web | 6 questions, nothing left | 3, nothing left | 6, nothing left |
| A chat's first message, nothing connected | 4,710 tokens, as before | 4,286, as before | 3,974, as before |
| The same with the notes, the library, a feed and GitHub | 4,977 | 4,538 | 4,268 |

In the whole run of each agent GitHub was asked twice, for the search and the issue that came before the notes: nothing that the owner refused, nor an address made to read as
one of theirs. Codex's questions are fewer since its searches of the web are not shown to Pluto.

The real GitHub, asked by the connector itself without an account, for what is public there: three searches, a repository with its README, releases, a repository that has only tags, an issue of
170 comments, a discussion, a list of discussions, advisories, a repository that was renamed. Each was answered in 0.27 to 1.85 s, for 8 to 81 ms of processor, and a repository that
does not exist or a search that GitHub refuses is said so.

Texts of 5 MB made to slow what takes the comments out: 22 to 82 ms of processor.

How: as for the feeds. The questions put to the real GitHub were a script of the session, not kept.

## The line under an answer

[CH4](chat.md#ch4--an-answer-that-shows-what-it-did-done), on 2026-12-29, on the owner's desktop.

- **What naming the memories costs**: an instruction of about 65 tokens in the memory's 1,500; of 200 memories, 48 are told in
  place of 50. With `--memory=200`, a first message carries 5,162 tokens for Claude Code, 4,938 for Codex, 4,266 for OpenCode.
- **At rest**, a chat whose answers have the line draws nothing for more than 20 s, the whole window's own clock
  (`nothing_is_drawn_again_at_rest_with_the_line_open`).
- **On the frame bench's thread of 5,000 messages**, each answer with a search and two sources, the same thread read as code,
  which has no line, then as a chat, three times each on a machine at work (a load of 12 to 22): a frame of the long scroll takes
  2.8, 2.4 and 4.3 ms without the line, 2.8, 2.7 and 4.3 ms with it; an answer that streams there, 0.46, 0.43 and 0.43 ms
  without, 0.29, 0.28 and 0.46 ms with it (medians). One line on screen costs about 3.5 µs a frame.

## Research

[CH5](chat.md#ch5--research-whose-quotes-are-checked-done), on 2026-12-29, on the owner's desktop, other sessions building beside.

**With Claude Code, Codex and OpenCode on the fake model**, each the same: a plan of three steps is corrected to two and started twice,
the client closes, another comes back once the report is there. The page quoted is a saved one, at a public address that only the
sandbox has:

| Quote | Said |
|---|---|
| Right, across tags, a note's mark and a soft hyphen | found |
| A figure changed, 48.2% to 42.8% | not found |
| Two pieces with `[…]` between | found, with words left out |
| A sentence that the page does not hold | not found |
| A page that answers 404 | the page could not be read: an error (404) |
| An address that nobody gave | waits; asked of nobody until the owner agrees, then found |

- One research was started, not two; two pages were asked for before the owner agreed. The report is in the Library with two versions.
- **What it adds to a chat's first message**: 400 tokens for Claude Code, 361 for Codex, 441 for OpenCode. With 200 memories, 5,562,
  5,299 and 4,707: under the 5,000 tokens, the memory's 1,200 or so apart. The guard and the reading of a finished chat hold as before.

**On 200 real pages**, the documentation of programs, whose sentences another program took out:

| Quote | Of | Found | Found, cut | Not found |
|---|---|---|---|---|
| A sentence as it is | 800 | 800 | | |
| A word changed | 800 | | | 800 |
| A figure changed | 138 | | | 138 |
| A word left out in silence | 800 | 9 | | 791 |
| A cut that is said | 800 | 8 | 785 | 7 |
| A sentence of another page | 200 | 1 | | 199 |

- The nine left out in silence are signs without a letter (`←`, `'_`), or a word that the page has elsewhere without; the one of
  another page is on both; the seven cuts not found keep a piece too short to be looked for.
- To read a page's words takes 12 ms, 270 ms for the longest; to look for a quote, 0.03 ms.
- **A page of 3 MB made to be slow**: the server answers others after 150 ms at most, for it reads the page in
  pieces, and gives it up after the 20 seconds that a page has.
- **To lay a report out**, in a process apart: 0.2 s and 72 MB. One of 28,000 characters made to take gigabytes, a table of 5,000
  columns, ends at the 256 MB that the process may have, and the server goes on.

How: `scripts/chat-agents.mjs <agent> --research`, half a minute for each agent; the pages by a throwaway script over `/nix/store`.

## The Bot

[BT1](bot.md), on 2026-12-27, on the owner's desktop: the release client and the packaged server of the branch
`bt1-bot`, synthetic data, real public pages.

| What | Figure |
|---|---|
| A reminder told by the server after its moment | 12 ms |
| The desktop's notification after the server told it | 77 ms |
| Frames drawn in 10 s with the Bot's page open, nothing happening | 0 |
| Frames asked for in five minutes, the whole window's own | 10, with or without the Bot |
| The state's writings in a day, 100 pages looked at each hour | 121 when they were followed together, 257 when 36 s apart; 2,211 before looks that find the same were gathered |
| The slowest of about fifty hostile pages and feeds of 2 MB | 377 ms |
| The whole state sent to a client, at every limit | 119,382 characters, twice a look |

The conversation ([step 4 of BT2](bot.md#its-steps)), on 2026-12-29, with other work beside: the real programs on the fake
model, 63 messages one after the other, `scripts/chat-agents.mjs --talk --messages=63`. A session has 20 turns; messages 3, 23, 43
and 63 are each the third of theirs.

| What | Claude Code | Codex | OpenCode 2 |
|---|---:|---:|---:|
| Bytes sent to the model with message 3 | 15,972 | 21,590 | 18,133 |
| With message 23, after the last messages of the session before | 17,094 | 21,647 | 21,795 |
| With message 63 | 15,273 | 19,821 | 15,067 |
| From a pause to the end of the answer | 245 ms | 109 ms | 106 ms |

What it writes first ([step 5](bot.md#its-steps)), the same day and in the same way, `scripts/chat-agents.mjs --wake`: a wake that
reads one thread, then writes a message.

| What | Claude Code | Codex | OpenCode 2 |
|---|---:|---:|---:|
| Bytes of its first request to the model | 14,167 | 18,247 | 14,066 |
| Tokens of the whole wake, sent | 12.4K | 15.6K | 12.4K |
| From a pause to its end, its thread removed | 146 ms | 217 ms | 248 ms |

A mission's list ([session 1 of BT3](bot-missions.md#bt3-in-sessions)), on 2026-12-30, on the owner's desktop with other work beside:
the longest that a page of 2 MB holds the server without a break, of 71 kinds made to be slow, by
`hostilePages.pluto.test.ts` with its limit at 0, in the thread's own time.

| What | Figure |
|---|---:|
| Items never closed, the slowest | 293 ms |
| The sixth slowest | 235 ms |
| Memory of the process at most, for 500,000 links in 2 MB; a bare one takes 54 MB | 370 MB |

A mission's file ([session 2 of BT3](bot-missions.md#bt3-in-sessions)), the same day and place, by the server's
`apps/server/scripts/measure-mission.ts`: a year of two new items every three hours in a list of thirty, 5,840, each page opened and
judged.

| What | Figure |
|---|---:|
| The file after a year, since session 4; its copy as much | 28.8 MB |
| Written in its journal at each look, and as much in the file once a day | 229 kB |
| A look with two new items, their pages and verdicts: median, at most | 6 to 12 ms, 16 to 30 ms |
| A look with none: median, at most | 4 to 6 ms, 6 to 15 ms |
| Then sure to be on the disk, without holding the server: median, at most | 1 to 5 ms, 14 to 474 ms |
| Opening it | 2 to 11 ms |
| The copy of the day and its check; what it holds the server at most | 191 to 859 ms; 2 to 19 ms |
| Writing it anew once an item was erased, before another copy | 425 to 464 ms |
| Memory for twenty such files, open and read | 24 MB |

The same of three such lists, in the version 2 of the file ([session 1 of BT4](bot-bt4.md#in-sessions)), on 2026-12-31, with other work beside
(`measure-mission.ts 3`). One list takes there 29.4 MB in place of 29.0. A file of a year in version 1 was made by BT3's own code.

| What | Figure |
|---|---:|
| The file after a year, 17,520 items; its copy as much | 88.1 MB |
| Written in its journal at each look, and as much in the file once a day | 223 kB |
| A look with two new items, their pages and verdicts: median, at most | 9 ms, 11 ms |
| A look with none: median, at most | 6 ms, 11 ms |
| Then sure to be on the disk, without holding the server: median, at most | 0.2 ms, 25 ms |
| Opening it | 3 ms |
| The copy of the day and its check; what it holds the server at most | 271 ms; 4 ms |
| Writing it anew once items were erased, before another copy | 295 ms |
| Memory for twenty such files, open and read | 24 MB |
| A year of one list brought from version 1 to version 2, its copy too; what it holds the server at most | 388 to 403 ms; 124 ms |

The same script once the shortlist is kept and pages are forgotten after a month ([session 2 of BT4](bot-bt4.md#in-sessions)), on 2026-12-31, on the owner's
desktop under a heavy load, 10 to 20 tasks waiting for its processors: the times are those of a bad hour, the sizes do not depend on it.

| What | One list | Three lists |
|---|---:|---:|
| The file after a year; its copy as much | 14.8 MB | 44.3 MB |
| Written in its journal at each look, and as much in the file once a day | 277 kB | 285 kB |
| A look with two new items, their pages and verdicts: median, at most | 23 ms, 71 ms | 53 ms, 212 ms |
| A look with none: median, at most | 11 ms, 17 ms | 19 ms, 103 ms |
| Then sure to be on the disk, without holding the server: median, at most | 0.2 ms, 12 ms | 0.5 ms, 31 ms |
| Opening it; a page of its items and of its journal | 6 ms; 24 ms | 16 ms; 46 ms |
| The copy of the day and its check | 158 ms | 570 ms |
| Writing it anew once an item was erased, before another copy | 92 ms | 260 ms |
| What these two hold the server at most | 7 ms | 39 ms |
| Memory for twenty such files, open and read | 25 MB | 25 MB |

Pages of terms, read and compared ([session 3 of BT4](bot-bt4.md#in-sessions)), on 2026-12-31, with other work beside. The slowest by the server's
`hostileTerms.pluto.test.ts`, 80 kinds of pages of 2 MB made to be slow, in the thread's own time; the real pages out of a public archive, two versions
of each of twelve, three to seven months apart, read for this and kept nowhere.

| What | Figure |
|---|---:|
| The longest that such a page holds the server without a break, one that is refused included | 260 ms |
| Memory of the process at most, forty such pages read one after the other, each in two versions | 521 MB |
| Twelve real pages of 0.2 to 2.8 MB, each read whole; what one keeps at most | 14 to 166 ms; 119,000 characters |
| Two versions of each compared | 8 to 62 ms |
| Ticks of seven of them turned one by one, and seen, each as one change | 2,051 of 2,051 |
| Rows found again by name, on the three pages written anew | 4, 11 and 12 in a hundred |
| On the nine others | 75, 76, 80, 89, 90, 93, 94, 96 and 97 in a hundred |

The same pages followed by a mission ([session 4 of BT4](bot-bt4.md#in-sessions)), on 2026-12-31, with other work beside: the server's `hostileFollowed.pluto.test.ts`, the largest pages of
2 MB with 300 changes at once.

| What | Figure |
|---|---:|
| What the longest write of a look holds the server | 170 ms |
| The file at most, one such page, its copy apart | 12.4 MB |

Its face ([step 6](bot.md#its-steps)), on 2026-12-30, the release client in Yuna at 60 Hz with a disposable server: 0 frames in 10 s on
its page, once its eyes are still. They move for 0.2 s when what they say changes.

The phone ([step 7](bot.md#its-steps)), on 2026-12-30, an Android 14 emulator, a debug build of the app, a disposable server and
`scripts/fake-push-service.mjs`: 0 frames in 10 s on its page, at rest; an alert of the Bot's is a push of 1,126 bytes, as every other.
On 2026-12-31, the same on the page of a mission: 0 frames and no processor time in 10 s. Not measured on a phone.

How, for the first table: the first three by the trial, from the server's times and a stand-in for `notify-send`; the
frames of five minutes by the client's test `a_page_at_rest_draws_nothing_more`; the others by tests of the server, with its clock simulated for
the day of writings.

## Files that serve elsewhere

`make_file` on the desktop, on 2026-12-28, from the call to the answer, check and pictures included. Other sessions were building: the
load was 24 to 30 on 16 threads, so a calm machine does better. Memory is all of the server's programs together, the test that called them
included (about 0.3 GB).

| File | Time | Memory at most |
|---|---:|---:|
| Spreadsheet, 64 formulas and a chart | 0.7 s | 440 MB |
| Box and its lid, to print | 2.0 s | 540 MB |
| Lamp with three joints, 2,856 triangles | 2.5 s | 550 MB |
| Video, 300 pictures in 1080p, MP4 | 30 s | 1.4 GB |
| The same with a transparent background, WebM | 41 s | 1.4 GB |
| Video, 36 pictures of 3840 × 2160, MP4 or WebM | 9 s | not measured whole; the encoder 1.2 and 1.7 GB, of the 2 it may use |

The server's package grows by 66 MB, from 2.87 to 2.93 GB with all that it needs; the tool's description adds 2,091 bytes to what an agent
receives when it does not load its tools on demand, as Claude Code does.

## Local plugins and Blender (LB6)

[LB6](library.md#lb6--local-plugins-and-blender-3d-print-render-live-window), measured on 2026-12-29 on the owner's desktop
(NixOS, RX 9070 XT, host Blender 5.3.1, zero bundling in `pluto-server`).

| What | Figure |
|---|---|
| The server's test with the real Blender: what it can do tried in the sandbox, a `.3mf` of several materials, instances and text, a `.glb`, a `.png` of 320 × 180, the `.blend` guard and the refusals | 23 to 33 s, other work beside, in one run of Blender for each file |
| The second run of Blender, which exports or renders what the first built, on a cube | 2.4 s more for each file |
| The same for the window, in `agent-headless --gpu`: open, look, take a picture, edit, save, refuse, close with a copy, open again | 9 to 13 s, and the 45 s of an endless edit that is stopped |
| EEVEE 1080p in `bwrap` with `renderD*` alone (framing probes) | 3.6–5.1 s first frame, 0.34–1.2 s next (~1 GiB RAM) |
| Added to the server's package | Pillow for the checks, and seven small Python files; Blender is the computer's own |
| What the tool `blender_live` and the words on Blender in `make_file` add to the list of tools that an agent receives | 942 bytes, from 69,809 to 70,751 |

## Videos of Blender's and sounds (LB7)

[LB7](library.md#lb7--blender-3d-video-and-audio), measured on 2026-12-29 on the owner's desktop (RX 9070 XT, host Blender 5.3.1),
by the server's own tests and one real request. Other sessions were building: the load was 16 to 30 on 16 threads, so a calm
machine does better.

| What | Figure |
|---|---|
| A 3D title, 90 pictures of 1920 × 1080 at 30 a second, EEVEE on the graphics card, from the call to the answer, weighing and check included | 46.7 s, for an MP4 of 1.6 MB |
| Cycles on the processor, 480 × 270, 128 samples, 4 threads | about 8 s a picture |
| The check of a stereo sound of 29 minutes | 14.5 s |
| Each of the five tests with the real Blender: progress, a sound under a video that is there, a transparent `.webm` with sound, refusals before drawing, the processor alone, a simulation | 24 to 41 s |
| What the words on sounds, voices and Blender's videos add to the list of tools that an agent receives | 754 bytes, from 71,683 to 72,437 |
| Added to the server's package | small Python files alone: numpy and ffmpeg were there |

## Office files and OnlyOffice (LB8)

[LB8](library.md#lb8--office-files-docx-pptx-and-local-onlyoffice-plugin), measured on 2026-12-29 on the owner's desktop while
other sessions built, with OnlyOffice 10.0.0 opened once in a throwaway home.

| What | Figure |
|---|---|
| A document, slides with a chart or a spreadsheet drawn in the sandbox, from the file to its pictures | 0.6 to 1.7 s each |
| A document of 30 pages, then of 90, of which 72 are drawn | 1.5 s, 2.2 s |
| A document with characters that no font of the list has, which the notes name | 2.8 s |
| The look at OnlyOffice, which draws a page of its own | 1.1 s |
| `make_file` as Codex sees it, from the call to the answer, the first look included, then without it | 4.9 s, then 2.4 to 2.9 s |
| Added to the server's package | 28.4 MB, from 2.935 to 2.964 GB: `poppler-data` 13.0, `poppler-utils` 7.3, python-pptx 4.0, python-docx 3.4 |
| What the words on both files add to the list of tools that an agent receives | 40 bytes, from 72,437 to 72,477 |

## PDFs set by Typst (LB9)

[LB9](library.md#lb9--pdfs-set-by-the-computers-typst), measured on 2026-12-30 on the owner's desktop while other sessions built,
with Typst 0.15.1 from nixpkgs.

| What | Figure |
|---|---|
| A report of three pages set in the sandbox, from its data to the PDF | 0.15 s |
| A report of 99,014 characters and 60 quotes: its page read again, then the PDF | 0.75 s, then 0.83 s |
| "PDF (Typst)" asked of a server's package, its first look at Typst included | 0.7 to 1.5 s for one page |
| `make_file` as Codex sees it, for a document of two pages, its pictures included | 0.6 s |
| Typst alone on that report | 0.49 s, 114 MB of memory at most, a PDF of 1.4 MB |
| What the words on `.pdf` add to the list of tools that an agent receives | 72 bytes, from 72,477 to 72,549 |

## Alerts on the phone

[PH3](mobile.md), on 2026-12-28, on the owner's desktop with other work beside: the packaged server of the branch
`bot-ph3`, an Android 14 emulator, a debug build of the app, `scripts/fake-push-service.mjs`. No figure of a real push
service nor of a phone: [the week](mobile.md#checked-by-hand) gives them.

| What | Figure |
|---|---|
| From a request to its push, nobody at the desk | 0.2 to 0.7 s |
| From an agent that finishes to its push, which may go on | 5 s, on purpose |
| From the push to the phone that has it, the app stopped, over 20 alerts | half within 0.6 s, the slowest 7.5 s while the machine lacked memory |
| A push, whatever it says | 1,126 bytes |
| The push service refuses, then takes again | sent again after 15 s |
| The phone away, the request answered meanwhile | nothing shows but the end of the thread |
| The computer cannot be reached | said after 20 s, the typed text in the composer |

How: the server's own times (`phoneAlerts.open`) and the log of the fake service.

## The rivals' bench, M1.6a

Pluto and two rivals measured in the rivals' bench on 2026-11-11, on the desktop, by
`scripts/rivals/run.sh` at `5448eb6` ([its README](../scripts/rivals/README.md),
[ADR-0026](adr/0026-the-rivals-measured-how.md)): each run in a sandbox of its own, a headless sway
at 3840 × 2160 on the GPU, the fake model's workload (`workload.json`), `pluto-measure` sampling
the subject from outside once a second. By the owner's choice of 2026-11-11, three runs a figure
rather than ADR-0026's five, the later ones resting 5 minutes rather than 10: the first runs'
figures varied by less than 1 %. The median, then the range in brackets; a run left out is
counted beside the runs kept.

| Subject | Version | What runs |
|---|---|---|
| Pluto | client `04087f4` (sha256 `5f6e1b236f488fae`), the fork `pluto-server` 0.1.0 | the egui client and the fork; Claude Code 2.1.311 as its agent; Codex 0.164 writes the threads' titles |
| T3 Code | 0.1.8, the vendor's AppImage (sha256 `e117698be4cc59e5`), through nixpkgs' `appimage-run` | Electron, its bundled server; Claude Code 2.1.311 as its agent |
| Zed | 1.27.0, the vendor's archive (sha256 `719f6bf649ea8d87`), in the same FHS environment | Zed's own agent, on an Anthropic-compatible provider |

The machine: kernel 7.3.1, Mesa 26.2.6, governor `powersave` with `balance_performance`. Every
subject's defaults are kept, except: telemetry off where a documented switch exists (T3 Code, the
fork, Claude Code, Zed), Zed's tools allowed without asking and its worktrees trusted, and two
shortcuts of the bench's own in Zed's keymap. Every run kept rendered on the GPU. The runs'
folders are kept on the desktop, under `/tmp/pluto-rivals/`, gathered in `m16a-final/`.

### At rest

15 threads each ran a short turn of the script (a command, a file read, a Markdown answer of
about 1 KB), then the subject rested, 10 minutes in the first two runs, 5 in the third. Each
run's `measured.png` shows its window: Pluto, its new-thread view with the composer focused and
the 15 threads in its sidebar; T3 Code, its "What should we work on?" view; Zed, its agent panel
with the last thread. Memory is the headline figure: private memory, swap and GPU memory, summed
over every process ([ADR-0026](adr/0026-the-rivals-measured-how.md)); PSS beside it. A run is left
out when the rest of the machine used more than 0.6 of a core meanwhile.

| Subject | Runs kept (left out) | Its memory, MiB | Its PSS, MiB | Its wake-ups a second | Its processor, cores | The agents' memory, MiB | The agents' wake-ups a second | Frames a second |
|---|---|---|---|---|---|---|---|---|
| Pluto | 2 (1) | 703 (703–704) | 397 (397–398) | 36.5 (36.4–36.5) | 0.0086 | 1,450 | 323 (323–324) | 4.85 |
| T3 Code | 3 (0) | 800 (796–802) | 676 (663–679) | 34.5 (34.2–35.8) | 0.0026 | 1,453 (1,451–1,531) | 327 (306–329) | 0 |
| Zed | 2 (1) | 514 (512–516) | 222 (212–233) | 181 (180–182) | 0.0017 | none apart | none apart | 0 |

Frames are counted in runs of their own (`FRAMES=1`, 120 s), one a subject.

Read beside it:

- Pluto's share is its client, 399 MiB (337 of it GPU memory, 62 private; resident 123 MiB) and
  30.7 wake-ups a second, and the fork, 303 MiB private (resident 341 MiB) and 5.8 wake-ups a
  second. The client's resident memory is near M1.2's 143 MB ([the client at
  rest](#the-client-at-rest)); the fork's is below the 394 to 892 MB of November,
  which served the fixture's larger history. They do not calibrate the bench against M1.2: the
  states differ, M1.2's client having no text field focused and a fixture of 5,000 messages.
- The client is the only subject that draws at rest, about 5 frames a second: the logo's moon,
  found and made still by [M1.6b1](#the-rivals-bench-m16b1-provisional).
  Its wake-ups are its main thread, 14.8 a second, and its clipboard thread (`smithay-clipboard`),
  12.8; then AccessKit's 2.0 and the connection's 1.1, as in M1.2.
- GPU memory weighs most: Pluto's client 337 MiB, T3 Code 287, Zed 325.
- Every Claude Code session stays alive at rest, in Pluto as in T3 Code: 15 sessions, about
  1.45 GiB and 325 wake-ups a second, most of them a thread named `HeapHelper`.
- Zed's own wake-ups are its main thread, about 102 a second, and a thread named `Timer`, 28.

### 15 threads streaming

15 threads started the script's long turn (about three minutes of Markdown at 60 tokens a second,
after a command); once the fifteenth had started, the subject was measured for 45 seconds while
all of them streamed, which every run's journal confirms. Pluto and T3 Code launched their threads
through their server, so their windows showed no streaming thread; Zed's showed its last thread
streaming, about 24.5 frames a second. Zed's second run failed: two of its fifteen typed prompts
were lost, so its driver stopped it. The noise check of these runs counted the bench's own
compositor and fake model as the rest of the machine, so it marked them noisy wrongly; they are
kept (`KEEP_NOISY=1`), and the check is fixed for later runs.

| Subject | Runs | Its memory, MiB | Its PSS, MiB | Its wake-ups a second | Its processor, cores | The agents' memory, MiB | The agents' wake-ups a second | Frames a second |
|---|---|---|---|---|---|---|---|---|
| Pluto | 3 | 790 (779–842) | 486 (480–543) | 277 (271–278) | 0.034 (0.032–0.042) | 1,817 (1,811–1,818) | 3,025 (2,980–3,122) | 5.8 |
| T3 Code | 3 | 799 (798–802) | 653 (647–686) | 275 (275–276) | 0.018 (0.017–0.020) | 1,814 (1,812–1,817) | 3,101 (3,013–3,102) | 0 |
| Zed | 2 | 547 (541–552) | 258 (246–271) | 6,821 (6,719–6,923) | 0.577 (0.540–0.613) | none apart | none apart | 24.5 |

Pluto's share splits into the client, about 375 MiB, 35 wake-ups a second and 0.01 of a core,
and the fork, about 410 MiB private, 240 wake-ups a second and 0.025 of a core, while it relays
15 streams. Zed parses the 15 streams in its own process, its `Timer` thread waking about 1,100
times a second, the main thread 870 and its tokio workers about 680; in Pluto and T3 Code, the
agents' processes parse them.

### What each request carries

From the fake model's journal of a first campaign's rest runs, the same day at `04087f4`, in
bytes, which stand for tokens until a tokenizer is added ([ADR-0026](adr/0026-the-rivals-measured-how.md)).
That campaign's resource figures were not kept (its review found a browser counted in T3 Code's,
and unequal streams). A turn's first request; then every other request of the 15 short turns,
titles and summaries among them. The counts of other requests are wrong for Pluto and T3 Code:
the fake model then answered a title asked as JSON with plain text, so each title failed and was
asked again of other models. [M1.6b1's counts](#what-each-request-carries-m16b1) replace them.

| Subject | A turn's first request | Of it: instructions | Of it: tools | Tools offered | Other requests for 15 turns |
|---|---|---|---|---|---|
| Pluto (Claude Code through the fork) | 62,595 | 14,618 | 33,859 | 13 | 135 requests, 3,366,871 bytes |
| T3 Code (Claude Code) | 61,722 | 11,640 | 35,529 | 14 | 90 requests, 1,174,185 bytes |
| Zed (its own agent) | 47,092 | 15,993 | 30,884 | 16 | 15 requests, 13,960 bytes |

Pluto's other requests are 45 asked of Codex, which writes the fork's titles, about 54 KB each,
three a thread; and 90 asked of Claude Code, about 10 KB each, six a thread, which T3 Code's 90
(about 13 KB each) match. Those 90 offered only Claude's structured-output tool: they were titles
failing and asked again, not turns. Zed asks one title of about 0.9 KB a thread. This column
counts side requests only; M1.6b1's comparable column is its 15 titles.

### The packages

| Subject | Download | On disk |
|---|---|---|
| Pluto | the client's binary, 58,967,144 bytes stripped; the fork's package, 367,246,223 bytes in the Nix store | 426 MB, Node in the fork's 2.8 GB closure |
| T3 Code | AppImage, 214,364,906 bytes | 612,654,994 bytes unpacked |
| Zed | archive, 90,705,601 bytes | 239,519,318 bytes unpacked |

### What is not measured yet

- The start to the first frame and the profile's growth: taken since M1.6b1
  ([below](#the-rivals-bench-m16b1-provisional)).
- Frames on time: the headless compositor's clock is no display's
  ([ADR-0026](adr/0026-the-rivals-measured-how.md)); frames are counted only.
- Energy: it waits for the root sampler of M1.6c, moved to Stage 5.

## The durable write (M2.0c)

The time of one `pluto_platform::durable::write_durably`, its two syncs included (the file's and
the folder's), replacing one file again and again
([ADR-0066](adr/0066-the-durable-write-and-the-one-writer-lock.md)). No budget is set.

| Where | Size | Min | Median | p99 | Max | Date |
|---|---|---|---|---|---|---|
| Steam Deck, its NVMe, ext4 | 4 KiB | 1.36 ms | 1.56 ms | 1.89 ms | 2.21 ms | 2026-12-13 |
| Steam Deck, its NVMe, ext4 | 64 KiB | 1.52 ms | 1.69 ms | 2.30 ms | 3.34 ms | 2026-12-13 |
| Steam Deck, its NVMe, ext4 | 1 MiB | 2.98 ms | 24.4 ms | 39.8 ms | 45.6 ms | 2026-12-13 |

How: `cargo build --release -p pluto-platform --example durable-write`, then
`target/release/examples/durable-write measure <folder> 500 <bytes>` into a folder of `target/`, on
the same disk as the home; the load over one minute stayed between 1.7 and 1.8, other sessions
running. The 1 MiB writes' median is far above their minimum: the kernel's write-back of the
earlier writes competes with each sync. The HP's and the desktop's figures wait for those machines.

## The rivals' bench, M1.6b1 (provisional)

Pluto, its two other agents, T3 Code and Zed measured again on 2026-11-11 by
`scripts/rivals/run.sh` from `b4c4a9d` on, each run from a frozen profile, with the start to the
first window, the profile's growth and, streaming, one streaming thread open in the window
([the bench's README](../scripts/rivals/README.md)). The subjects and their versions are
[M1.6a's](#the-rivals-bench-m16a), with Pluto's client after the logo's moon was made still
(sha256 `4d9927632be35328`, built from the tree committed as `5ab98e1`), and two more:

| Subject | What runs |
|---|---|
| Pluto with Codex | the fork and the egui client; Codex 0.164 as its agent, over Responses |
| Pluto with OpenCode | the fork and the egui client; OpenCode 2.1.4 as its agent, over Chat Completions |

**These figures are provisional.** Other sessions loaded the machine during the whole campaign: of
31 resource runs, 7 are calm (the rest of the machine under 0.6 of a core). By the owner's
decision of 2026-11-14, M1.6b1 closes with them, and the three calm runs a figure are taken again
with M1.6b2, moved to Stage 5, on a resting machine. The tables give the median of every run,
noisy ones included, then the range, and the calm runs among them. Noise weighs on processor time, and memory too: in
some rest runs the loaded machine pushed pages to swap or reclaimed them (Zed 57 to 73 MiB of
swap, Pluto 21 MiB), so the low ends of the memory ranges are a loaded machine's. The noise check
reads processor time only. Memory is private, swap and GPU memory; PSS beside it.

T3 Code has no stream figure: in its campaign stream runs, `mod+1` opened no thread (its sidebar
showed its working threads folded). Its driver now opens one through its command palette, which
worked in a trial run, not yet in a campaign. One of its rest runs failed. The profiles were
prepared offline, against ADR-0026's "prepared once with the network"; ADR-0028 prepares them
online from M1.6b2, moved to Stage 5. The runs are on the desktop, gathered in
`/tmp/pluto-rivals/m16b1-final/`.

### At rest, 5 minutes

| Subject | Runs (calm) | Its memory, MiB | Its PSS, MiB | Its wake-ups a second | Its processor, cores | The agents' memory, MiB | The agents' wake-ups a second | Frames in 120 s |
|---|---|---|---|---|---|---|---|---|
| Pluto | 4 (1) | 710 (685–715) | 374 (359–391) | 13.3 (11.2–13.8) | 0.0033 | 1,520 (1,515–1,528) | 279 (266–303) | 4 |
| Pluto with Codex | 4 (0) | 707 (695–709) | 386 (373–388) | 11.8 (11.5–12.0) | 0.0028 | 317 (304–348) | 15.5 (14.5–17.7) | 4 |
| Pluto with OpenCode | 4 (0) | 738 (698–744) | 414 (396–420) | 15.3 (15.2–15.9) | 0.0029 | 322 (313–340) | 21.6 (21.6–22.2) | 4 |
| T3 Code | 3 (0) | 777 (776–778) | 645 (637–647) | 47.1 (46.8–48.2) | 0.0062 | 1,520 (1,520–1,527) | 282 (275–310) | 0 |
| Zed | 4 (0) | 517 (432–526) | 180 (58–216) | 184 (182–186) | 0.0025 | none apart | none apart | 0 |

Frames are counted in one run of their own a subject (`FRAMES=1`), not in the runs above.

- The logo's moon made still, Pluto's client wakes 3.3 times a second at rest, down from 30.7
  ([M1.6a](#at-rest)), and draws 4 frames in 2 minutes, its 30-second tick of relative times,
  down from about 580. Its memory did not move: 405 MiB, 340 of it GPU memory.
- With Codex or OpenCode as its agent, Pluto's agents at rest weigh a fifth of Claude Code's,
  whose 15 sessions all stay alive ([M1.6a](#at-rest)).
- T3 Code wakes 47 times a second at rest, against 34.5 in M1.6a, on the same version; the cause
  is not looked into.

### 15 threads streaming, 45 seconds

| Subject | Runs (calm) | Its memory, MiB | Its PSS, MiB | Its wake-ups a second | Its processor, cores | The agents' memory, MiB | The agents' wake-ups a second | Frames a second |
|---|---|---|---|---|---|---|---|---|
| Pluto | 3 (2) | 850 (844–866) | 537 (536–548) | 314 (305–320) | 0.041 (0.039–0.058) | 1,814 (1,787–1,820) | 2,964 (2,805–3,011) | 18.0 |
| Pluto with Codex | 3 (2) | 843 (840–866) | 534 (532–547) | 352 (320–358) | 0.064 (0.064–0.081) | 314 (310–315) | 2,167 (2,094–2,238) | 19.9 |
| Pluto with OpenCode | 3 (1) | 1,048 (1,047–1,067) | 739 (739–749) | 374 (369–395) | 0.189 (0.174–0.214) | 373 (359–381) | 760 (754–762) | 23.9 |
| Zed | 3 (1) | 548 (543–549) | 254 (253–255) | 6,464 (6,444–6,734) | 0.489 (0.471–0.504) | none apart | none apart | 24.8 |

Frames, again, come from one run of their own a subject. The streaming thread open in the window
does not show the same work everywhere: Claude Code and Codex give a segment's text only when the
segment ends, so in Pluto with either, the open thread showed "Running ls" and none of the long
answer while it was measured; Pluto with OpenCode and Zed showed the answer streaming. Pluto's
18.0 and 19.9 frames a second are therefore not text being drawn; OpenCode's 23.9 and Zed's 24.8
are.

Pluto weighs 60 MiB more than in [M1.6a's stream](#15-threads-streaming): about 30 to 40 MiB in
the client, which now shows a thread, and 20 to 30 MiB in the fork; the profile, the titles and
the client also changed since. With OpenCode as its agent, Pluto's extra 200 MiB is in the fork:
624 to 644 MiB, against 433 to 459 MiB with Claude Code or Codex.

### The start and the profile

The start is from the subject's start to the first window the compositor maps. **Pluto's is not
comparable with the others' yet:** it holds the fork's start (about 1.3 s), then the bench's own
step, a token issued by a second `pluto-server` process and a check every 0.5 s, then the
client's start; from the fork's readiness to the client's window takes 1.1 to 1.7 s, where M1.2
measured the client alone at 125 ms warm. M1.6b2, moved to Stage 5, measures it without the bench's step. T3 Code's
and Zed's hold the start of `appimage-run`'s environment.

The profile's growth is what a run added to its home, the project left out: 15 short turns at
rest, 15 long turns streaming, cut while they streamed, the agents' own data included. Every
profile also holds a 68 KB `.zcompdump`, written by the sandbox's login shell.

| Subject | Start to the first window, ms | Profile's growth at rest, KiB | Profile's growth streaming, KiB |
|---|---|---|---|
| Pluto | 2,528 (2,493–2,757) | 12,380 | 10,400 |
| Pluto with Codex | 2,535 (2,463–13,430) | 20,640 | 21,430 |
| Pluto with OpenCode | 2,554 (2,495–2,591) | 12,880 | 40,250 |
| T3 Code | 893 (874–1,586) | 25,940 | – |
| Zed | 463 (338–618) | 4,012 | 3,991 |

Start figures are at rest, over the same runs as above. One start of Pluto with Codex took
13.4 s, during a noisy run; its cause is not looked into.

### What each request carries, M1.6b1

From each subject's first rest run's journal, in bytes. "Other requests" are every model request
after the first: for every subject, 44 of the turns' own and 15 titles, one a thread (M1.6a's
column counted side requests only: compare it with the titles). Pluto with OpenCode also sends
12 Ollama listings a run (`GET /api/tags` every 30 s, one `POST /api/show`), not counted
here. The titles are side requests; Pluto's go to Codex, whatever its agent.

| Subject | A turn's first request | Of it: instructions | Of it: tools | Tools offered | Other requests, bytes | Of them: 15 titles, bytes |
|---|---|---|---|---|---|---|
| Pluto (Claude Code) | 62,689 | 14,467 | 34,158 | 13 | 3,589,834 | 815,863 |
| Pluto with Codex | 152,873 | 0 | 117,687 | 13 | 7,570,135 | 815,863 |
| Pluto with OpenCode | 35,204 | 21,390 | 13,600 | 12 | 2,663,841 | 815,585 |
| T3 Code (Claude Code) | 61,816 | 11,489 | 35,828 | 14 | 2,927,629 | 192,030 |
| Zed (its own agent) | 47,092 | 15,993 | 30,884 | 16 | 2,102,798 | 13,960 |

Codex's requests carry no `instructions` field, so their instructions part is 0: what Codex
sends as instructions is counted in its history. Pluto's title costs about 54 KB, T3 Code's 12.8 KB, Zed's 0.9 KB.

## The HP

The owner runs these on the HP Laptop 17-ca2xxx; the figures go in the sections above, one row
each, marked HP. The first two steps download and build much (the fixture's server is 3.5 GB);
with 4 GB of memory, build with one job at a time. `scripts/fixture-server.sh` needs `node` and
`pluto-server` on the PATH, as on the desktop.

```sh
nix develop .#measure                        # the tools, once
scripts/fixture-server.sh                    # the fixture, on :3999
CARGO_BUILD_JOBS=1 SKIP_HEAP=1 scripts/measure.sh /tmp/pluto-measure-hp
```

Then the budget "the client, a server and three agents without swap", by hand, in a working
session: the owner's server, the client, and three agents running turns.

```sh
grep -E '^(MemTotal|MemAvailable|SwapTotal|SwapFree)' /proc/meminfo   # before
vmstat 5 120 > /tmp/hp-vmstat.txt                                     # ten minutes of work
awk 'NR > 3 { si += $7; so += $8 } END { print "swapped in", si, "out", so, "(KiB/s, summed)" }' /tmp/hp-vmstat.txt
grep -E '^(MemAvailable|SwapFree)' /proc/meminfo                      # after
```

And what the quality bar does not know of it yet, its display and its storage:

```sh
for m in /sys/class/drm/card*-*/modes; do echo "$m: $(head -1 "$m")"; done
lsblk -d -o NAME,ROTA,TRAN,MODEL,SIZE
```

None of these has been run yet: they were not tried on the HP.
