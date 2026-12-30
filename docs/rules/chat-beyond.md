# The chat beyond CH5

Concerns: `frozen/crates/pluto-core/src/chat_tools.rs`, `frozen/src/ui/chat_mode.rs`,
`docs/chat-beyond.md`, `docs/plan/c8-what-the-drawings-add.md`

Rules for the chat milestones after CH5, framed on 2026-12-29. Nothing below is built yet but what says it is; [CH1 to CH5](../chat.md),
[what a chat's agent is given](a-chats-agent.md), [what the chats remember](memory.md) and
[what shows under a chat's answer](under-a-chats-answer.md) stay in force.

## Not built yet

- **General-purpose chat on the local PC and Android architecture** (owner, CH6–CH8). Every profile (developer or not)
  is supported on Pluto's local server and phone; public hosting, Windows/macOS/iOS, localized UI and ready-made cloud
  connectors stay out of plan and are listed plainly in [the framing](../chat-beyond.md#what-stays-out-of-a-single-user-local-build).
- **Keep T3's harnesses and OpenCode; re-baseline the 10 ms budget to Pluto's client** (owner, CH6). Pluto adds no
  custom direct-HTTP chat driver for models OpenCode reaches; OpenAI *Sign in with ChatGPT* is proposed upstream to T3
  and never impersonates T3. The 10 ms chat delay budget covers Pluto's client only, while T3's server and harnesses
  stay measured without a budget ([following T3 Code](following-t3-code.md)). Refused: a custom direct-HTTP driver in
  Pluto's layer, which duplicates OpenCode and widens monthly T3 updates.
- **Web search is always on, with no switch for it** (owner, CH6). Remove the `+` menu web-search toggle from the uwui
  mockups, rename `Research` to `Deep research`, and allow non-Brave search backends with a monthly query counter and
  warning. Refused: a per-chat Offline / No web search mode, which the owner finds useless.
- **Isolate each chat's workspace** (owner, CH6). Each thread gets its own folder (`chats/<thread-id>/`) so `code_run`
  and file reads cannot inspect another chat's documents or locked files.
- **A chat's usage is shown only to who asks for it, and honestly** (owner, CH6). A setting, off by default since most
  people do not want to see it, shows per-turn tokens and cost where known and *unknown* otherwise. A second setting,
  on by default, asks for confirmation before heavy runs such as Deep Research. Remove or gate ToS-violating
  credential probes and never read another program's credentials.
- **Rich Canvas editing waits for uwui; Typst and LB2 comments are built** (owner, LB6/uwui). Selection-targeted inline
  diffs wait for uwui rather than being built twice in egui; Typst is a sandboxed [local plugin](local-plugins.md)
  and LB2 comments cover interactive HTML pages.
- **Progressive local document pipeline, safe for 4 GB RAM** (owner, CH7). Reuse LB8's `poppler-utils` and run
  Tesseract 5 page by page inside `bwrap --unshare-all` for scanned pages only (optional PP-OCRv6 on ≥ 8 GiB hosts),
  timestamped local STT for audio/video, and SQLite FTS5 with Snowball French/English stemming in a separate
  Pluto-owned SQLite DB (zero T3 schema changes), with PNG page-crop citation previews until uwui's PDF viewer. A
  server-wide Heavy-Job Coordinator caps concurrent heavy workers to one; local embeddings (`sqlite-vec`) stay opt-in
  until measured on the 4 GB HP laptop. Refused: Docling as base (2.4–6.2 GB RAM) and bundling a second C++ PDF engine
  (PDFium) without a benchmark.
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
