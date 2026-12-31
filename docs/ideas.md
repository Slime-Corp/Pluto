# Ideas

Ideas outside the current work, kept until the owner makes one a milestone, moves it to an
issue or drops it. The current work is in [`PLAN.md`](PLAN.md).

- **A plugin for SlimeEngine**, for all that is about games (owner, 2026-12-28), in place of files that the Library would make
  blind: sits in the [local plugins](rules/local-plugins.md) foundation (LB6), with a SlimeEngine project recognised, its tools for agents (its MCP server, `slime-mcp`) given to the thread by itself; the
  game or the editor seen in Pluto while the agent works; a scene, a game's interface and a motion for a game made in the
  engine; a change shown before it is applied, and undone. It begins with a framing session, once the engine's agents can run
  the editor's declared actions (its milestone M6d.9b2). Pluto connects to what the engine offers and builds no second way in.
- Going public with packages for other systems: out of the plan since 2026-12-24
  ([ADR-0087](adr/0087-pluto-follows-t3-code-with-its-own-client.md)).
- **The Bot's calendar and mail** (BT6 and BT7), set aside by the owner on 2026-12-31, who uses neither for now. Read by a program apart, under
  a user of its own, which cannot send. The calendar first: find a conflict and suggest a time; try a moved appointment and an expired
  connection; an invitation gives no access to mail. Then mail: in a mailbox that the person allows, find a promise, then a late reply,
  and show a draft; try two similar threads, a forwarded message, a revoked account and a reply that settles nothing. It begins with a framing session.
- For the Bot's missions, set aside as [BT4](bot-bt4.md) was framed: RSS and Atom feeds as sources, where an entry that drops off
  is not gone; a private text in PDF or Word; a few kept items compared by a model in a table, on a click; the shortlist
  exported as Markdown; a model that says whether two adverts are of one thing, if strict proofs unite too few.
- For the Bot's missions, set aside as [BT5](bot-bt5.md) was framed: scientific papers, with their preprints and withdrawals; open lists of
  events (OpenAgenda) and other sources of one field; a report put in the Library or exported; a search for new sites each month; the
  libraries of a project compared on the computer, for branches that GitHub does not see; the flaws of Nix's packages, which no
  public list names today.
- The code editor of [ADR-0019](adr/0019-a-code-editor-in-pluto.md), out of the plan since
  [ADR-0040](adr/0040-out-of-the-plan.md); the architecture must not rule it out.
- Office editors: agents write documents as files, and Pluto previews them.
- Joining calls; actions on a smart home.
- OpenDesign's catalog of design systems.
- Old threads deleted by themselves, asked by the owner on 2026-12-25 to keep the database small: a
  setting, off at first, for threads without activity for some months, with their subagents'
  threads, which weigh twice the owner's own. Decided: after the switch (A3) and the reclaim, the
  database is measured again, and the rule is proposed with its figures if it still grows too fast
  ([what fills it](measurements.md#what-fills-the-database)). T3 has no such rule: it would be an
  addition of Pluto's.
- A Nix build without the web client.
- The agents' preview and page tools, needs met on 2026-12-25 while drawing a mock-up of about
  thirty screens. The tools are T3's, unchanged at v0.1.17, so each would be an addition of
  Pluto's, or a request to T3:
  - `preview_snapshot` shrinks its picture to 1,280 px wide (`MAX_SCREENSHOT_WIDTH`,
    `ServerBrowserPage.ts`), so small text and lines of 1 px cannot be judged at 1920 px, let alone
    in 4K. Wanted: the viewport's real size on request, or one region of the page at full size;
  - `preview_evaluate` stops at 15 s and takes no duration, as `preview_act` does. Wanted: one
    given by the caller, with a ceiling.
- For the chat's memory at Stage 6 ([ADR-0020](adr/0020-the-chat.md)), read on 2026-11-17:
  [Hindsight](https://github.com/vectorize-io/hindsight) (MIT) keeps facts, experiences and
  beliefs apart, each with its time and its evidence, and recalls by fusing keyword, semantic,
  graph and time searches. Its ideas fit; its server does not (Python and PostgreSQL, a model call
  at each memory kept, consolidation in the background). LongMemEval or LoCoMo in the bench would
  show whether a memory earns its place
  ([ADR-0082](adr/0082-what-the-bench-is-for.md)).
- A subset of Terminal-Bench as a public reference for Pluto's bench, run through Harbor: M2.4 until
  2026-12-14, left Stage 2 because it costs quota and serves neither the gate nor the routing
  ([ADR-0083](adr/0083-the-order-of-the-stages-from-stage-2.md)). M2.2's survey sized it:
  version 4.1's 63 tasks without a GPU, 3 runs. Worth taking again when Pluto's loop grows and needs a public figure.
- Dictation as good as Codex's, which the owner named as particularly good on 2026-12-14: Pluto's
  ([ADR-0095](adr/0095-dictation-follows-the-languages-spoken.md)) is to be measured beside it.
- Two weeks of local, private counts of which features the owner uses. Kept on the machine, never
  sent; ask before building.
- Features from other harnesses' add-ons that the owner left for later on 2026-11-17
  ([ADR-0045](adr/0045-features-from-other-harnesses-add-ons.md); those kept are in the
  [specification](https://github.com/Slime-Corp/Pluto/blob/archive/harness-2026-12-28/docs/specification.md#8-features-from-other-harnesses-add-ons)). Each would be built
  by Pluto itself, its source adapted only under MIT or Apache-2.0:
  - **the loop**: a map of the repository in a token budget (Aider); feedback after each edit
    (cargo check, clippy, tests and the language server, parsed); a hash-anchored edit format; a
    context compactor with no model call; terse or simple answer profiles, measured;
  - **the delegation**: a graph of tasks with waves, claims and a converge step (Kiro, Beads,
    spec-kit); a price limit before each call and a budget reserved for parallel children (Vibe,
    LiteLLM); the owner's rules in a few lines, proposed after a correction (hookify); hard tasks
    checked by fresh agents with a ledger (Claude's math-proof); a debug mode with a local log
    sink and a checked cleanup (Cursor); a filter of endpoints by their data policy (OpenRouter);
    "consult agent X" in the composer; a reminder before a quota resets (code-notify);
  - **the command line and sessions**: `pluto ask` and a shell key, and `cmd | pluto` (shell_gpt,
    aichat, llm); a worktree command (Worktrunk); cost by branch, task and pull request with a
    waste finder (CodeBurn); a session replayed as one file without secrets (claude-replay); a
    two-pass review with a simplify pass (Claude's code-review and code-simplifier); checkpoints
    linked to commits (Entire); the running app annotated from a code thread (Cursor); a
    repository wiki with evidence (openwiki); a learning mode;
  - **notifications and voice**: sounds per event and a spoken line (peon-ping); spoken approvals
    and dictation for a coding session; dictation into any app, offline (Handy);
  - **forges**: a ticket starts a thread; a pull request's template filled; issues triaged with a
    rationale and a confidence;
  - **the desktop and creative work**: LFS
    and Perforce, edits refused on unlocked files (p4mcp-server); Figma and Penpot read; audio,
    MIDI and score viewers in the files panel; MusicBrainz tag proposals and voice control for
    Opium;
  - **the chat and the assistant**: the library's chunks and a query console (Msty); a model
    matchmaker from the owner's bench; chat with the open page; saved actions on a selection;
    meeting notes without a bot (against ADR-0040's calls, the owner's call); related notes by
    meaning; a compiled wiki of notes (Karpathy's LLM wiki); an inbox of documents and links
    (Paperless-AI, Karakeep);
  - **outside the rules today, ideas only**: cloud sandboxes, optional and off by default; usage
    limits read from browser cookies, against ADR-0072; the smart home through Home Assistant's
    MCP server, out of the plan by ADR-0040.
- A code mode for Pluto's loop, read on 2026-11-19 in Claude Code's experimental
  [Code Mode](https://code.claude.com/docs/en/code-mode): the model writes a short script that
  makes several tool calls at once (in parallel, one result feeding the next) and returns only what
  it needs to read. Codex has a similar mode. It could save turns and context
  ([ADR-0079](adr/0079-pluto-drives-the-vendors-agents-first.md)), but Anthropic publishes no
  figures: it earns its place only on the bench ([ADR-0082](adr/0082-what-the-bench-is-for.md)).
  Its limits:
  - Pluto has no Node, so an interpreter embedded in Rust: a new dependency, the owner's call and
    an ADR.
  - Each call the script makes passes the sandbox's checks
    ([ADR-0072](adr/0072-privacy-secrets-and-the-sandbox.md)), not only the script: a review of the
    script cannot see values computed while it runs.
  - It is switched per model profile, since small local models write such scripts badly.
  - It does not reach the Claude Code engine ([ADR-0079](adr/0079-pluto-drives-the-vendors-agents-first.md)):
    Claude Code's Code Mode refuses `-p` and mods that check tool calls.
- **The agents' skills listed, and hidden one by one.** T3 v0.1.17 holds the setting
  (`disabledSkills`) and the call that lists them, without a screen for either. Settings → Tools is
  where it would go.
- **A design begun, and Blender's window used, from any session** (asked for from a session of code on a game, 2026-12-30; for the
  owner to place). An agent cannot begin a design: neither `t3_project_create` nor `t3_thread_launch` takes a kind, a use or an
  engine. `blender_live` answers only in a design's folder, and only the client opens the window (`localPlugins.openLive`). So the
  owner made the design by hand, and its session knew nothing of the scene that the first one had worked on. Three parts, each of use
  without the others:
  - an agent begins a design (kind, use, engine, folder, brief) as it launches a thread;
  - `blender_live` serves an ordinary session too, on a folder of design tied to it;
  - an agent asks for the window, which the owner opens in one press: this changes a [rule of the
    owner's](rules/local-plugins.md), "The window is one that Pluto opens".
  Two things to settle with it. A design made at the root of a repository of code puts `.pluto/design.json` there, untracked, and gives the window the
  whole repository but `.git` and `.pluto`: a folder of its own would be safer. And a design's instructions want a script (`.py`) as the source of a
  model, where the owner may want the `.blend` that they shape by hand.
- **Connectors and local plugins set aside on 2026-12-29**, to revisit after [CH6 to CH8](chat-beyond.md):
  - **RenderDoc (Vulkan debugging)**: optional lightweight helper (beside the future SlimeEngine plugin, or as a small
    local plugin for SlimeEngine, uwui and Yuna) capturing `.rdc` frames via `renderdoccmd` and inspecting passes,
    pipelines and exported render targets headlessly via the `renderdoc` Python API.
  - **DAW plugins (REAPER, Ardour, future Windows FL Studio)**: on the LB6 local-plugin foundation once the owner uses
    one (REAPER `.rpp` + ReaScript for MIDI/arrangement power; Ardour GPLv2 `arlua`/`ardour-export` for free headless
    Linux; FL Studio on Windows limited to Piano Roll scripts, MIDI/stems and `FL64.exe /R` renders).
  - **Online services connected in one press** (Notion, Slack, Google Drive, Stripe, SumUp), set aside again by the
    owner on 2026-12-29. If it returns, it comes after CH8, whose `ChatGuard` must first cover what they bring in; it
    reads by default, and money never moves without the user's word on that very call. The sign-in exists, in T3's MCP
    gateway and the desktop's Settings → Tools. Missing: the phone's screen; the browser's return, which the user pastes
    by hand today; asking for the reading scopes alone, where T3 asks for all that a service offers. What each wants,
    read that day in what their servers publish and their documentation, with no account connected:
    - [Notion](https://developers.notion.com/docs/get-started-with-mcp) registers a client by itself; it has no
      permission to read alone.
    - [Stripe](https://docs.stripe.com/mcp) registers one by itself, lets the user choose its rights, and asks again
      every 14 days.
    - [Slack](https://docs.slack.dev/ai/slack-mcp-server/connect-to-harnesses/) and
      [Google Drive](https://developers.google.com/workspace/drive/api/guides/configure-mcp-server) want an app that the
      user creates there; both have scopes that only read.
    - [SumUp](https://developer.sumup.com/tools/ai/mcp-server/) registers none by itself: it takes a client described on
      a public page, which T3 cannot present. Its one tool `execute` both reads and moves money.
  - **Other deferred connectors & plugins**: Discord (official bot/server API or export only, never user-token
    scraping); Inkscape (vector/print); FreeCAD and KiCad.
