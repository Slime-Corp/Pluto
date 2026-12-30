# The chat beyond CH5

Concerns: `frozen/crates/pluto-core/src/chat_tools.rs`, `frozen/src/ui/chat_mode.rs`,
`docs/chat-beyond.md`, `docs/plan/c8-what-the-drawings-add.md`

Rules for the chat milestones after CH5, framed on 2026-12-29. [CH1 to CH5](../chat.md),
[what a chat's agent is given](a-chats-agent.md), [what the chats remember](memory.md) and
[what shows under a chat's answer](under-a-chats-answer.md) stay in force.

- **The delay of a chat that Pluto answers for is its client's: 10 ms** (owner, CH6), from the key to the socket and from the
  socket to the first frame ([the figures](../measurements.md)). T3's server and the agents' programs are measured without a budget.
  Refused: a driver of Pluto's own that would speak to the models directly, which does again what OpenCode does and widens
  each month's update. *Sign in with ChatGPT* is T3's, for the Codex that it manages; Pluto offers none of its own and never passes for T3.
- **The setup says what each agent lacks, and sends the owner to its maker's own program** (owner, CH6). It never offers a
  sign-in of its own, says *unknown* rather than guess, and its test sends nothing by itself: it opens a chat with a first
  message ready. An agent is installed and signed in to on the computer; the phone shows where it stands.
- **The ways to begin a chat are few, and in the open**: words put in the composer, which the owner reads, completes and sends.
  Refused: hidden instructions behind a mode, that nobody can correct.

- **One heavy job at a time on the server** (owner, CH7): a page read from its picture, a file, a scene or a video being made. Whoever
  asks waits for its turn; a long scan gives its own back after each page. It gives way to the rest of the computer, and
  a page is not read when less than 600 MiB of memory is free: the agent says so rather than the computer swap. New work of that
  weight takes its turn in the same queue on the server, never in one of its own.

## Not built yet

- **General-purpose chat on the local PC and Android architecture** (owner, CH6–CH8). Every profile (developer or not)
  is supported on Pluto's local server and phone; public hosting, Windows/macOS/iOS, localized UI and ready-made cloud
  connectors stay out of plan and are listed plainly in [the framing](../chat-beyond.md#what-stays-out-of-a-single-user-local-build).
- **Rich Canvas editing waits for uwui; Typst and LB2 comments are built** (owner, LB6/uwui). Selection-targeted inline
  diffs wait for uwui rather than being built twice in egui; Typst is a sandboxed [local plugin](local-plugins.md)
  and LB2 comments cover interactive HTML pages.
- **The rest of the local document pipeline, safe for 4 GB RAM** (owner, CH7), after [the reading of PDFs](a-chats-files.md):
  timestamped local STT for audio/video, and SQLite FTS5 with Snowball French/English stemming in a separate
  Pluto-owned SQLite DB (zero T3 schema changes), with PNG page-crop citation previews until uwui's PDF viewer.
  Local embeddings (`sqlite-vec`) stay opt-in until measured on the 4 GB HP laptop.
- **Bidirectional `ChatGuard` before any connector** (owner, CH8). Reading any external, connector, search or imported
  text taints the chat and requires explicit owner approval with the exact payload before private reads (memory, other
  threads, Obsidian) or outbound `web_search` / network calls, closing prompt-injection exfiltration.
- **Standalone read-only local MCP connectors** (owner, CH8). Obsidian, Zotero, RSS/Atom and read-only GitHub run
  outside T3's files with no write path in v1: Obsidian blocks `.obsidian/`, `.git/` and `.trash/` for both reads and
  writes and confines symlinks (falling back to plain Markdown folders); Zotero reads via its local HTTP API or an
  atomic read-only snapshot, never locking live `zotero.sqlite`; RSS/Atom pins validated non-private IPs across
  redirects, disables XML entities and never polls at rest; GitHub uses public reads or a dedicated read-only token,
  leaving Code PRs, issues and CI to T3.
- **Live voice starts with a one-day measured trial; duplex voice waits for uwui and PH5** (owner). Listen to
  `read_aloud` and measure real end-to-end latency on desktop and HP first; keep echo-cancelled barge-in (preserving
  tool traces) and Android voice for uwui/PH5, with an optional metered vendor realtime API under an explicit spend cap
  if the local chain exceeds 2 s.
- **Multi-model compare and true at-rest encrypted locked chats live in C8** (owner, C8). Compare runs read-only until
  a winner is chosen and sequentially on the HP and phone; mid-chat switching obeys `memory.receives` and taint. Locked
  chats use real encryption at rest in a separate storage/profile covering SQLite, FTS5, backups, logs, CLI
  transcripts, memory, notifications and Android `FLAG_SECURE`, not mere UI hiding.
- **Bulk history import stays decided later** (owner). When built, it writes to a separate `imported-chats.sqlite`
  (lazy promotion into T3 only when continued), streams inside `bwrap`, strips vendor auth/billing files and reviews
  memories line by line.
