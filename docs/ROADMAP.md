# Roadmap

Pluto's direction: what it is for, its quality bar, the decisions still open, and its stages in
order. The current work is in [`PLAN.md`](PLAN.md), the rules in [`rules/`](rules/README.md), the
milestones to come in [`plan/`](plan/README.md).

## 1. Vision

Pluto is a native client for coding agents, on T3 Code's server
([ADR-0087](adr/0087-pluto-follows-t3-code-with-its-own-client.md)). T3 Code follows the agents and
the ways of working with them, week after week; Pluto follows T3 Code, adds the few things its
owner uses and T3 lacks, and puts its effort into the client: native, frugal, smooth on a modest
laptop, in the owner's own taste.

It is made for its owner, who runs 5 to 15 threads on a busy day. Its desktop client is drawn with
egui today and moves to uwui, the owner's UI framework
([ADR-0001](adr/0001-a-native-client-on-egui-until-uwui.md)), whose first program it is
([ADR-0132](adr/0132-pluto-is-uwuis-first-program.md)).

The [Bot](bot.md) has a wider audience (owner, 2026-12-29). A person who never writes code should be
able to entrust it with work over time.
The [chat](chat-beyond.md) aims at general-purpose everyday use for every profile (developer or not) on Pluto's local
PC and Android architecture (owner, 2026-12-29); public distribution and hosting stay out of plan.

From 2026-11-15 to 2026-12-24 Pluto was to be a harness of its own. That work is archived
under the tag `archive/harness-2026-12-28`.

## 2. Principles

- **Follow, do not fork away.** The server is T3's latest stable release plus a thin layer; each
  addition earns its place again at each update.
- **The client is where Pluto is better.** What T3 does well enough on the server is left to it.
- **Fewer features, each done well.** A feature of T3's enters the client because the owner uses
  it, not because it exists.
- **Nothing runs, polls or draws while there is nothing to do**, in the client.
- **The owner's data is never lost**: a backup before each migration, atomic writes in the client.
- **Nothing leaves the machine of Pluto's own accord**: only the agents' own traffic, an
  answer's safe images and link icons, and the lists by which the server's browser blocks ads and
  dangerous files, asked of Brave.
- **No real provider turn in automated checks.**
- **Every step in daily use**: the owner works with Pluto at the end of each milestone.

## Quality bar

The client is judged against the market criterion by criterion
([ADR-0017](adr/0017-pluto-measured-against-the-market.md)): the best rival measured sets the bar,
and the bar is the stricter of that figure, with its family's margin, and the budget below. At rest
and in memory, twice better than the best rival; so too from input to photon. The rivals are Claude
Code's and Codex's desktop applications, T3 Code's own clients, Zed, Warp, OpenCode Desktop, Emdash
and Nimbalyst. How a rival is measured is in
[ADR-0026](adr/0026-the-rivals-measured-how.md). Only provisional figures exist
([measurements](measurements.md#the-rivals-bench-m16b1-provisional)).

The server's memory and wake-ups are T3's. They are measured at each update and reported, without
a budget: Pluto does not patch T3 to change them.

Hardware:

- **High tier**: the owner's desktop since 2026-12-18, a Ryzen 7 7800X3D (8 cores), an RX 9070 XT
  (16 GB), 32 GB, 3840 × 2160 at 240 Hz, so 4.17 ms a frame. Figures taken before that date were
  on a Ryzen 7 5800X and an RX 6900 XT: they do not compare with later ones.
- **Lowest tier**: the owner's HP Laptop 17-ca2xxx, an Athlon Silver 3050U with 2 cores and 4 GB of
  RAM, 3.25 GiB of it left to programs, which uwui measures first too. It runs the client and a
  server with two or three agents. Its display and storage are not yet measured.
- **Phone**: the owner's Pixel, under GrapheneOS.

Budgets, validated by the owner from 2026-11-06 to 2026-11-08
([ADR-0015](adr/0015-the-budgets-set-from-todays-figures.md) to [ADR-0020](adr/0020-the-chat.md)).
Most are not met yet, and each gap is known debt.

| Budget | Target | Today | Measured by | Checked |
|---|---|---|---|---|
| Client at rest: no input, no turn running | 0 frames, 0 wake-ups of its own a second; at most 100 MB with 15 threads open, counted as private, swap and GPU memory ([ADR-0026](adr/0026-the-rivals-measured-how.md)) | 0.05 frames and 3.2 wake-ups a second, 143 MB resident ([measured](measurements.md#the-client-at-rest)); about 405 MiB as ADR-0026 counts, 340 of it GPU memory ([provisional](measurements.md#the-rivals-bench-m16b1-provisional)) | `scripts/measure.sh` | each stage's end |
| Start | first useful frame, the first with the server's projects and threads, warm in 100 ms, cold in 500 ms, high tier | 125 ms warm, 195 ms cold, to its painting ([measured](measurements.md#the-start)) | `frozen/examples/live.rs`, `hyperfine` | each stage's end |
| Frames | 99.9 % of frames on time at the display's rate, none over 1.5 times the frame, in every scenario: a long thread of 5,000 messages, 15 threads streaming, scrolling, opening a thread; the HP at 60 Hz | long thread p99 8.5 ms (UI pass, 1440 × 900); 15 replayed streams p99 3.6 ms ([measured](measurements.md#a-long-thread-and-streams)) | `frozen/examples/bench.rs` | each milestone that touches the timeline or the sidebar |
| Input to photon | at most one frame at p99 | not measured: needs the light sensor | the light sensor; the compositor's presentation times | stage C, on uwui |
| Long sessions | after 24 hours and after 7 days with 15 threads open, the client's memory and wake-ups within 10 % of a fresh start | not measured | a long session on the fake model, accelerated | each stage's end |
| Energy | at rest and over an hour of 15 threads streaming, at most half the best rival's | not measured | the HP's battery; the desktop's processor counters | each stage's end |
| The chat's own delay | at most 10 ms added by Pluto's client from input to socket and socket to first pixel (re-baselined owner, 2026-12-29; T3's server and harnesses are measured without a budget per [following T3 Code](rules/following-t3-code.md)) | 4.3 ms, 5.8 at p95, at 240 Hz ([measured](measurements.md#the-clients-own-delay-in-a-chat)); T3's server alone is 42 to 53 ms ([2026-12-28](measurements.md#a-chats-agent)) | `frozen/examples/chat_delay.rs`, through `scripts/chat-agents.mjs --client` | each milestone that touches the chat |
| The HP | the client, a server and three agents without swap | not measured ([its commands](measurements.md#the-hp)) | `/proc/meminfo`, `vmstat` | each stage's end |
| The binary's size | the client at most 30 MB stripped | the client, 59.0 MB stripped, on 2026-11-10 | the stripped binary's size | each stage's end |
| A thread opened | a thread visited before shows whole in the next frame; one never opened, within 50 ms from a server on the same machine, to confirm by measure | not measured | the frame bench | stage B |
| Hours without a crash | at least 99.9 % of hours of use without a crash; no work lost after one, a draft in the composer included | not measured | hours and crashes, counted on the machine | from stage A |

Guarantees, each with its check:

- **A new server version**: Pluto's client opens, lists and reads threads, sends, approves and
  answers against it, on a copy of the owner's data, before the owner receives it.
- **A migration**: it finishes on a copy of the owner's database first, timed; the owner's database
  is backed up before the switch.
- **An unknown message from the server**: the client shows that something is there and never
  destroys what it does not understand.
- **The connection dropped**: the client recovers without losing a draft or sending twice.
- **Bad input** from agents, models or servers never crashes the client.
- **The Bot follows through** on [different people's goals](bot-missions.md#cases-to-pass), including one
  the builders did not anticipate. [Measure](bot-missions.md#what-to-measure) missed and unwanted alerts
  separately. Test that pausing or withdrawing access stops new work and that a lost answer cannot cause
  a second delivery.
- **The chat's connectors and heavy workers stay bounded**: external or connector text taints `ChatGuard` and blocks
  unapproved private reads or outbound search queries; heavy OCR/STT/indexing runs one job at a time inside `bwrap` so
  the 4 GB HP laptop stays zero-swap ([the chat beyond CH5](chat-beyond.md)).

Also held, without a figure: no telemetry of Pluto's; secrets never in a log or a capture; Linux
first-rank (Wayland, sharp fractional scales). The client on uwui meets WCAG 2.2 AA.

## 3. Decisions

The decisions taken are on the [pages of rules](rules/README.md); for a topic without a page, in the
[ADRs that its row names](adr/README.md#topics-without-a-page).

Open, each decided when it becomes necessary:

| Topic | Candidates | Decide at |
|---|---|---|
| [Bot missions](bot-missions.md) | Calendar and mail providers, what is stored beyond [BT3](rules/what-a-mission-keeps.md), and what works away from home | Before each integration, storage format or promise of continuous coverage |
| An addition outside the fork | proposed to T3; written as an ACP agent | when each is next touched |
| The provider of cryptography under rustls, and the reader of certificates | ring, as today; aws-lc-rs, which rustls recommends and which could hold the phone's key; rustls-platform-verifier | the phone's stage, or sooner if ring is no longer maintained |
| Going public | packages, each provider's terms ([ADR-0020](adr/0020-the-chat.md)) | the owner's go |

## 4. Stages

The stages carry letters: the numbered ones, in ADRs written before 2026-12-24, are the harness's.

### Stage A — On T3's current release

**Goal.** The owner works every day on T3's current stable server, through Pluto's client, and the
next update is a small job.

- The fork's additions moved onto v0.1.17, thin.
- The client repaired where the newer server changes the meaning of what it shows.
- The owner's server switched, its database migrated.
- The update written down as a procedure, then used once more for the next stable release.

**Exit.** A week of daily use without a loss, and one more update done by the procedure.

### Stage B — The client caught up with T3

**Goal.** The owner misses nothing of T3's own client. It is not a copy: what they do not want stays
out, and Pluto keeps what T3 lacks.

- Every row of groups 2, 3 and 4 of the [inventory](parity/t3-v0.1.17.md), in lots. Lots that touch
  different parts of the client are built side by side:
  1. threads and subagents in the right panel, two threads live at once, then side chats,
     which stand on them (done);
  2. the day's work in a thread: a command's live output, how much tool activity shows, local
     servers, `/clear` and the other commands, the suggested prompt, files in answers, the
     fallback model, the switch between recent threads (done);
  3. the pull request in the right panel
     ([ADR-0089](adr/0089-the-pull-request-in-the-right-panel.md)): reading it, acting on it, its code
     (done);
  4. threads: groups and tags, snooze times (done);
  5. repositories: several in one project (done);
  6. pasted keys kept out of the conversation (done);
  7. workflows and webhook tasks (done), issues: reading them, linking them to a thread and writing
     to them (done);
  8. dictation (done), answers read aloud
     ([ADR-0113](adr/0113-answers-are-read-aloud-by-the-systems-programs.md)) (done), mathematics
     ([ADR-0104](adr/0104-mathematics-are-drawn-through-ratex.md)) (done), what the core
     needs for several servers, whose screen waits for uwui
     ([ADR-0110](adr/0110-several-servers-wait-for-uwui.md)), a QR code to pair a phone
     ([ADR-0105](adr/0105-the-phone-scans-the-pairing-code-itself.md)) (done), and the minor rows
     (done);
  9. the essentials of Design and Web
     ([ADR-0107](adr/0107-the-essentials-of-design-and-web-before-uwui.md)): the browser and the
     safety of pages ([DW1 and DW2](design-and-web.md));
  10. the chat's foundations ([ADR-0114](adr/0114-the-chats-foundations-before-uwui.md)): small
     repairs ([CH1](chat.md)) (done);
  11. what makes the phone work everywhere
     ([ADR-0119](adr/0119-what-the-phone-gains-before-uwui.md)): a message sent once, a light
     opening ([PH1](mobile.md)) (done);
  12. the Bot's first step ([ADR-0126](adr/0126-the-bot-in-two-steps.md)): threads
     followed, watches, reminders, without a model ([BT1](bot.md)) (built).
- The rows the owner cut since are in the inventory's group 5 with their ADRs: 1Password, guest
  links, the interface's language, the issues of Linear and Jira. No other waits for uwui, but several servers on screen
  ([ADR-0092](adr/0092-workflows-issues-and-webhooks-before-uwui.md)).
- What the inventory marks as cut stays cut, unless the owner says otherwise.

**Exit.** No row of the inventory waits: each is done, or cut by the owner; DW1, DW2, CH1, PH1 and BT1 are done. Then the stage audit
([ADR-0102](adr/0102-stage-b-ends-when-the-inventory-is-empty.md),
[ADR-0128](adr/0128-the-pause-comes-after-the-bots-first-step.md)), which the owner stopped on 2026-12-28 ([why](plan/README.md#the-order)).

**Then the pause**, until uwui can draw the client: the server takes T3's stable releases, and the clients fixes only,
but for the chat (including [CH6 to CH8 and the Typst plugin](chat-beyond.md#milestones-after-ch5)), the Bot
(including [all eight milestones after BT2](bot-missions.md#milestones-after-bt2)) and the Library, built meanwhile on
today's desktop and Android clients ([the plan](PLAN.md#the-chat-the-bot-and-the-library)). The owner accepts drawing
those screens again to have the complete Bot before uwui.

### Stage C — The client on uwui

**Goal.** The client moves to uwui and the egui one is removed.

- It is uwui's Stage 4, begun as soon as uwui has its common base, its Stage 1: Pluto is its first program
  ([ADR-0132](adr/0132-pluto-is-uwuis-first-program.md)). The Android app follows, then the web.
- Its milestones, C1 to C8, and why they come in that order, are in [`plan/`](plan/README.md): the core first, what
  the owner needs to work in it next, the rest and egui's removal, the Library drawn, then what the drawings add.
- Built beside the egui client, on the same core and protocol. The egui client's figures are measured
  first.
- The heavy components are Pluto's own crates on uwui: the terminal, code, differences, Markdown,
  conversations, the composer, web pages, PDF
  ([ADR-0098](adr/0098-the-heavy-components-are-plutos-own-on-uwui.md)). A trial chooses the web engine:
  CEF, or WPE on Linux with WebView2 on Windows.
- What of its base Pluto writes itself, and when, is in [the plan](plan/README.md#what-pluto-writes-itself-and-when): the dates at C1,
  almost all the rest after C8, so that the client comes first.
- Its interface is designed: [The desktop](desktop.md)
  ([ADR-0124](adr/0124-the-desktops-interface-on-uwui.md)). With it come profiles, each a server of its own
  ([ADR-0123](adr/0123-a-profile-is-a-server-of-its-own.md)), and what Pluto's layer on the server must
  send for it ([the list](desktop.md#what-the-server-does-not-send-yet)).
- What the client asks of uwui is in [`uwui-needs.md`](uwui-needs.md).

**Exit.** Nothing waits of what the owner kept in the [parity list](plan/c4-the-parity-list.md). The client holds no egui and is at least as good as the egui one on each figure; a
conversation of 5,000 messages scrolls within the display's rate at p99. The client's budgets are met on the high tier and measured on the HP; the owner works in
the client on uwui only.

The Android app moves to uwui after the desktop client, at uwui's Stage 5
([ADR-0094](adr/0094-the-android-app-moves-to-uwui-too.md)); its stage is written when this one
ends. Its interface is designed: [The phone's interface](mobile-interface.md)
([ADR-0129](adr/0129-the-phones-interface-one-thing-at-a-time.md)). The Kotlin app's start, frames, memory and power are measured before its port. Until then the Kotlin app takes fixes, and what the owner asks
([ADR-0119](adr/0119-what-the-phone-gains-before-uwui.md)).

The web client comes next, at uwui's Stage 5b: the desktop's interface in a browser, served by Pluto's
server. Its stage is written when the phone's ends, from
[what the web asks](uwui-needs.md#what-the-web-asks-of-pluto). T3's own web client stays served until then.

### Stage D — On the screen

**Goal.** The owner speaks to an assistant that sees what they show it, answers aloud, points, works
beside them, and acts in the applications they entrusted to it.

- It opens once Yuna is the owner's desktop and Hollow draws its surfaces.
  What it is, what it needs and its first milestones are in [On the screen](on-screen.md)
  ([ADR-0120](adr/0120-the-assistant-on-the-screen-waits-for-yuna-and-hollow.md) to
  [ADR-0122](adr/0122-an-agent-beside-the-owner-has-a-lasting-space-of-its-own.md)).
- It begins with ten real sentences of the owner's and a trial of the delay.

**Exit.** Written when it opens.

### After

Once the client is on uwui: what the phone still lacks ([PH2, PH4 and PH5](mobile.md)). Its order is the owner's, asked
when that work opens.

Not planned, kept in [`ideas.md`](ideas.md): going public.

The server is updated during every stage, about once a month; a release that repairs a security
fault, or an agent the owner uses, is taken at once
([ADR-0112](adr/0112-deepseek-mistral-and-local-models-through-opencode.md)).

## Open

Decisions left to the owner, taken when a stage needs them:

- Going public: the terms of each provider
  ([ADR-0003](adr/0003-what-pluto-is-to-become.md#consequences)).

What the archived harness left open (its protocol's wire format, the vault without a graphical
session, DeepSeek Harness as an engine) is closed with it.
