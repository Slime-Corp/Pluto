# The chat beyond CH5

Framing, 2026-12-29. [CH1 through CH5](chat.md#milestones) stay in place (all done).

Someone coming from ChatGPT, Claude, Grok, Gemini, Perplexity or Mistral Vibe should find a general-purpose chat
assistant for everyday work, research, writing and files — whether or not they write code — while gaining what none
of those products offers together: one local memory and history across every model, checked citations, real verified
files and zero telemetry.

This is built on Pluto's local PC and Android architecture (owner, 2026-12-29). Public distribution, hosting and
other platforms stay out of plan ([ideas](ideas.md)); what still waits for a public product is listed plainly below.

## What stays out of a single-user local build

Even after CH6 through CH8 and C8, a regular user switching from a hosted assistant does not yet get:

| Gap | Why |
|---|---|
| Standalone phone away from home | The phone talks to the owner's computer; a remote relay waits for [PH2](mobile.md) and an always-on host ([independence](rules/independence.md)). |
| Windows, macOS and iOS apps | Linux and Android come first; other platforms wait for uwui and public packaging. |
| Localized interface | Interface language was cut ([parity](parity/t3-v0.1.17.md)); the interface is in English while chats work in any language. |
| Ready-made cloud connectors | A remote MCP server that signs in with OAuth can already be added by its address, on the desktop: Settings → Tools, with the MCP gateway on, then ticked for chats in Personalization. What waits in [ideas](ideas.md) is a list of services to connect in one press (Google Drive, Notion, Slack), and the sign-in on the phone; Calendar and Mail follow [the Bot's later step](bot.md#later). |
| Rich side-by-side Canvas editing and live duplex voice | Both wait for uwui (and [PH5](mobile.md) on the phone); voice starts with a one-day measured trial first. |
| Bulk history import from other vendors | Kept as *decided later* by the owner on 2026-12-29 (architecture recorded below). |
| Exact vendor subscription percentages | Providers hide plan headroom; Pluto shows only observable counts and never scrapes another program's credentials. |

## Milestones after CH5

Three Chat milestones (CH6 to CH8) plus one Library local plugin (**Typst**, on the [LB6](rules/local-plugins.md)
foundation) come before uwui, on desktop and Android together where plain screens suffice. Everything stays isolated
in Pluto-owned packages, standalone local MCP servers and separate Pluto SQLite files so monthly T3 Code updates stay
thin ([following T3 Code](rules/following-t3-code.md)).

### CH6 — Clean-up, guided setup, honest usage and search clarity (1 to 2 sessions, both clients)

- **Delivers.**
  - **Re-baselined delay budget**: the [roadmap](ROADMAP.md#quality-bar)'s 10 ms budget measures **Pluto's client
    delay** (input to socket and socket to first pixel); T3's server and provider harnesses stay measured without a
    budget, and no custom direct-HTTP chat driver is added (propose OpenAI *Sign in with ChatGPT* upstream to T3
    rather than forking a driver or impersonating T3).
  - **CH2 leaks and terms audit first**: fix the Codex keyring `AGENTS.md` leak, price and settle OpenCode chat
    plugin isolation on the 4 GB HP laptop, verify Anthropic Agent SDK compliance for T3's `claude` invocation, and
    remove or strictly gate the ToS-violating credential probes (`claudeResetCredits.ts`, `antigravityUsageLimits.ts`,
    [debt](debt.md#the-server)).
  - **Search behaviour**: web search is always on by default (remove the `+` menu toggle from the uwui mockups
    `docs/design/desktop/parts/capsule.js` and `docs/design/mobile/parts/plus.js`); no switch
    turns it off for a chat (owner, 2026-12-29); rename `Research` to **`Deep research`** across both
    clients and mockups; make the non-native search backend pluggable beyond `chatTools.braveApiKey` with a local
    monthly query counter and warning before overage.
  - **Guided setup and honest usage**: a first-run / health check showing installed CLIs, sign-in state, keys and a
    testable check; two settings (owner, 2026-12-29): per-turn token/cost display, **off by default**, saying
    *unknown* when the provider hides it, and confirmation before heavy actions such as Deep Research, **on by
    default**; small reusable prompt templates (including a guided-learning preset); per-thread isolated chat workspaces (`chats/<thread-id>/`)
    so `code_run` cannot read another chat's files.
- **T3 footprint & kill condition.** Uses T3's existing provider settings and events; drops any piece T3 ships itself.
- **Done when.** `scripts/chat-agents.mjs` passes under 5,000 tokens with zero `AGENTS.md` leak; client-side delay is
  measured ≤ 10 ms; a clean-profile setup run completes without shell edits.

### Typst local plugin (1 session, LB6 foundation)

**Built on 2026-12-30**, as the Library's [LB9](library.md#lb9--pdfs-set-by-the-computers-typst).

- **Delivers.** Host `typst` detected on demand (never bundled in `pluto-server`), executed inside
  `bwrap --unshare-all` with no network, `--root <run-dir>` and no `@preview` auto-download, so Deep Research (CH5)
  and Library Documents produce publication-grade PDFs beside the browser PDF path ([local plugins](rules/local-plugins.md)).
- **Done when.** Host file reads (`#read("/etc/passwd")`) and network package imports are refused inside the sandbox,
  and a synthetic CH5 report compiles cleanly to PDF.

### CH7 — Heavy files, scanned PDFs, audio/video and local search (2 to 3 sessions, both clients)

- **Delivers.**
  - **Sandboxed document extraction**: reuse LB8's `poppler-utils` (`pdftotext -bbox-layout`, `pdftoppm`) inside
    `bwrap --unshare-all` for born-digital PDFs with page and bounding-box coordinates (no second C++ PDF engine such
    as PDFium without a benchmark proving `poppler-utils` fails).
  - **Per-page OCR for scans only**: detect textless or garbled PDF pages and run **Tesseract 5** one page at a time
    in a killable `bwrap` worker, cached atomically by `(sha256, page, engine_version)`. Optional PP-OCRv6 ONNX is
    offered only on ≥ 8 GiB machines; Docling is never the base; remote vision fallback requires explicit consent.
  - **Audio and video attachments**: sandboxed `ffmpeg` + local speech-to-text producing timestamped segments so
    citations jump to the time offset.
  - **Local document search in a Pluto-owned SQLite DB** (separate from T3's DB, rebuildable, lock-exclusion ready):
    SQLite FTS5 with **Snowball French and English stemming** plus `unicode61 remove_diacritics 2` (0 MB idle RAM),
    generic over chat project folders so connectors plug in at CH8.
  - **Pre-uwui citation previews**: server-rendered PNG crops of the cited PDF page (since neither client holds a
    native PDF viewer before uwui).
  - **Server-wide Heavy-Job Coordinator**: at most one heavy worker (OCR, audio STT, Blender, indexing) at a time,
    checking `/proc/meminfo` `MemAvailable`, `nice -n 19`, `ionice -c 3`, single-thread cap on < 6 GiB hosts,
    cancellable with `--die-with-parent`.
  - **Local embeddings (`sqlite-vec` 256-d int8 + quantized multilingual embedder)** remain an opt-in follow-up gated
    on a real HP laptop measurement (unloaded when idle; reranker off by default on < 8 GiB hosts).
- **T3 footprint & kill condition.** Zero T3 DB migrations; separate Pluto package and DB; drops any extraction step T3
  ships natively.
- **Done when.** Scanned FR/EN PDFs are readable by Codex and OpenCode; French plurals (`cathode`/`cathodes`) and
  accents (`preavis reduit`/`préavis réduit`) both match; a synthetic 50-page scan + indexing run stays zero-swap on
  a 4 GB-bounded check and survives mid-run cancellation with zero orphan processes.

### CH8 — Bidirectional `ChatGuard` and standalone read-only connectors (2 to 3 sessions, both clients)

- **Delivers.**
  - **Bidirectional `ChatGuard` first**: reading any external content (web page, RSS item, Zotero PDF/note, Obsidian
    note, GitHub issue/release, search snippet or imported thread) taints the chat and requires explicit owner approval
    with exact payload before private reads (memory, other threads, Obsidian) **or outbound `web_search` / network
    egress**, closing the prompt-injection exfiltration path. Extend `scripts/chat-agents.mjs --guard` with hostile
    RSS, PDF and Obsidian fixtures.
  - **Standalone local MCP server(s)** outside T3's files ([following T3 Code](rules/following-t3-code.md)),
    **read-only in v1** (no writes), ticked per chat with per-call approval unless explicitly relaxed by the owner:
    - **Obsidian**: vault-aware (`[[wikilinks]]`, YAML frontmatter with size/anchor caps, `#tags`, `.canvas` without
      fetching remote URLs), canonical `realpath` confinement rejecting symlink escapes, hard-blocking `.obsidian/`,
      `.git/` and `.trash/` for **both reads/indexing and writes** (so plugin API keys in `.obsidian/plugins/*/data.json`
      never enter the index), with clean fallback to a plain Markdown folder when `.obsidian/` is absent.
    - **Zotero**: reads via Zotero's local HTTP API (`127.0.0.1:23119`) when running or an atomic read-only snapshot
      copy — never opening live `zotero.sqlite` directly; linked PDFs restricted to explicitly registered roots.
    - **RSS / Atom** (including arXiv/academic feeds): HTTP(S) only, DNS resolved once with private/loopback/link-local/
      CGNAT/ULA IPs rejected and the validated IP pinned on the socket across every redirect (max 5), DTD/entity-disabled
      XML parser, 5 MiB / 15 s caps, HTML stripped to plain text, zero idle polling wake-ups.
    - **GitHub read-only**: external repos, releases, advisories, issues and discussions via public unauthenticated
      reads or a dedicated fine-grained read-only token — never the owner's full coding token. T3 stays the sole owner
      of Code mode PRs, issues and CI.
  - **One list of these connectors** (owner, 2026-12-29), in `pluto-core`, on the computer and the phone: each with
    "Connect", its state and "Disconnect". Online services (Notion, Slack, Google Drive, Stripe, SumUp) are not in it:
    the owner set them aside ([ideas](ideas.md)).
  - **Bot boundary**: Bot use of these connectors waits for the Bot's own framing so `the-bot.md`'s no-owner-context
    rule is never weakened.
- **T3 footprint & kill condition.** Zero patches to T3 core; standard MCP registration + `ChatGuard` hook.
- **Done when.** Hostile-fixture tests prove an injected RSS item or PDF cannot read Obsidian notes or exfiltrate
  them through `web_search`; symlink escape, `.obsidian/` read, Zotero live lock and RSS loopback/redirect SSRF are
  all blocked by tests; idle wake-ups stay at 0.

### Standalone 1-day Voice Latency Trial (no pre-uwui voice milestone)

- **Why a trial first.** Additive best-case latency for local STT + T3 harness + cloud LLM + Pocket TTS + `ffmpeg`/
  `pw-play` is **2.1 to 3.4 s** on the desktop and **3.1 to 8.5+ s** on the 4 GB HP laptop — above the 2 s bar in
  [The chat](chat.md#what-waits). Desktop `read_aloud` has never been listened to ([debt](debt.md#the-egui-client-and-the-android-app)),
  and Android has zero voice code (PH5 waits for uwui).
- **Delivers.** Listen to `read_aloud` and measure real PipeWire/PulseAudio output leads, then measure T3's existing
  `/ws/voice` + warm harness + Pocket TTS (MIT/CC-BY-4.0; never archived Supertonic, avoid GPL-3.0 Piper linking) in
  French and English on both hardware tiers.
- **After the trial.** Full-duplex live voice (echo cancellation, barge-in that preserves tool traces, Android PH5)
  waits for uwui's native audio layer ([ADR-0113](adr/0113-answers-are-read-aloud-by-the-systems-programs.md)). If the
  local chain cannot meet 2 s, offer an opt-in vendor realtime speech-to-speech API (Gemini Live, Grok Voice or OpenAI
  Realtime on a paid user key with an explicit session spend cap).

### Unified in C8 Backend (right after this wave)

Multi-model comparison, mid-chat model switching and locked chats stay in [C8](plan/c8-what-the-drawings-add.md)
beside Profiles and the Dashboard rather than being designed twice:

- **Multi-model compare & mid-chat switch**: sibling threads via existing `thread.fork` / `chat_versions` (zero T3
  schema change), read-only isolated until a winner is picked, sequential on the HP laptop and phone with quota
  warning; mid-chat switch obeys `memory.receives` and carries `ChatGuard` taint.
- **Locked chats (owner, 2026-12-29)**: **true encryption at rest** in a separate encrypted storage/profile rather
  than mere UI hiding, with a written threat model covering SQLite, FTS5, backups, `server.trace.ndjson`, CLI
  transcripts (`~/.claude`, `~/.codex`), `ChatMemoryReactor`, push notifications, Android drafts (`texts.rs`) and
  `FLAG_SECURE`.

### Kept for later (owner, 2026-12-29)

- **Rich Canvas editing** (selection-targeted inline diffs) waits for uwui; LB2 comments finish interactive HTML
  artifacts now.
- **Full history import** (ChatGPT, Claude, Grok; partial Gemini labelled as inferred; Perplexity after a sample)
  stays *decided later*. When built, it uses a separate Pluto-owned `imported-chats.sqlite` (zero T3 DB bloat, lazy
  promotion via unmodified `importedHistory.ts` only when continued), a streaming `bwrap` parser with ZIP-bomb/cycle/
  depth caps, strips Grok auth/billing and Claude login files before storing raw records, routes memories through a
  line-by-line review queue, and wires T3's existing `agentSessions.import`.

## Hardware budget and local trials (2026-12-29)

**4 GB HP laptop (Athlon Silver 3050U, 2 cores, 3.25 GiB free, zero-swap budget).** Measured desktop baselines
([measurements](measurements.md)) already put Linux + `pluto-server` (~390 MiB) + egui client (~405 MiB incl. shared
GPU memory) + 2 harnesses (~380–690 MiB) at **~1.6–1.9 GiB** before any heavy worker. Therefore on hosts under 6 GiB
RAM: Heavy-Job Coordinator runs 1 worker at a time (`nice`/`ionice`, 1 thread), Tesseract 5 replaces PP-OCRv6, FTS5 +
Snowball runs with zero model RAM (embeddings off by default), and multi-model compare runs sequentially.

**Local Trial 1 — FTS5 document index (2026-12-29, Ryzen desktop, throwaway synthetic data).** 200 synthetic FR+EN
documents, 10,000 chunks (6.77 MB UTF-8), SQLite FTS5 `unicode61 remove_diacritics 2`: indexed in **0.261 s**, DB
**21.14 MB**, query **3.35 ms p50 / 7.46 ms p95**, exact page and character-offset recovery, accents matched
(`preavis reduit` → `préavis réduit`), **0 hits on French singular/plural (`cathode` vs `cathodes`)**. This proved
Snowball FR/EN stemming is required in CH7 even before optional embeddings.

**Local Trial 2 — Multi-vendor history tree reconstruction (2026-12-29, Ryzen desktop, synthetic data).** 300 chats,
20,100 messages (7.24 MB JSON; 2026 ChatGPT `parent`-only nodes + reversed Grok BSON timestamps): reconstructed 150/150
branches in **16 ms**, peak RSS **68.3 MB** (**9.4× amplification**), proving real 450 MB–2 GB archives must be
streamed shard-by-shard rather than loaded whole into memory.

**Not yet measured.** Neither the HP laptop zero-swap baseline nor live voice end-to-end latency has run on hardware;
both gate their respective defaults before shipping.
