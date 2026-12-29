# Local plugins

Concerns: `frozen/crates/pluto-core/src/library_kinds.rs`, `frozen/src/ui/library.rs`, `frozen/src/ui/settings.rs`,
`docs/library.md`

Host programs that `pluto-server` drives beside its built-in tools (Blender first, then SlimeEngine and any other local
program the owner uses). Framed on 2026-12-29; nothing is built yet.

## Not built yet

- **One small local-plugin foundation on the server** (owner, LB6). Built-in modules only, surfaced under Settings →
  Plugins; no third-party extension loader ([ADR-0074](../adr/0074-what-pluto-loads-and-the-trust-gate.md)). Refused: an
  open plugin marketplace, and a bare Library engine picker that leaves no home for SlimeEngine.
- **Detected on demand, never polled** (LB6). A machine without a plugin's program pays zero wake-ups and never sees a
  broken option. Hardware probes (GPU render node, compute backend) run inside the same sandbox as the work itself,
  cached by binary path and version, refreshed only when asked.
- **Blender stays out of the server's package** (owner, LB6). The server drives the host's native Blender (not Flatpak
  or Snap), records its exact version and capabilities, and refuses versions outside the tested range.
- **Sandboxed background runs for Library files** (LB6). Blender runs with `--factory-startup --disable-autoexec
  -noaudio --python-exit-code 1` inside `bwrap --unshare-all` (no network, no full host `/etc`, design folder read-only,
  one writable run folder, bounded memory, threads and file size). GPU access (only the needed `renderD*` node for
  EEVEE; plus `/dev/kfd` with a raised address limit for Cycles HIP) is opt-in and degrades cleanly to CPU or refusal
  when `PrivateDevices` hides the card or host RAM is under 8 GiB.
- **Live Blender runs in a Pluto-launched sandboxed window** (owner, LB6). "Open in Blender" launches a real Vulkan
  window inside `bwrap` with an injected bridge script — no add-on installed in the owner's Blender preferences, no
  network, no access to the home folder, only the design folder reachable. The bridge refuses edits while the owner
  drags or is in Edit Mode, saves an in-memory backup (`save_as_mainfile(copy=True)`) before an agent's first mutation,
  and wraps each agent step cleanly. Refused: arbitrary Python in an already-open personal Blender window (forbidden by
  [ADR-0121](../adr/0121-an-agent-acts-on-the-owners-desktop-under-a-lasting-leave.md)), and a named-actions-only add-on
  that limits modelling power and breaks across Blender releases.
- **Independent checks stay the server's** (LB6). Every `.glb`, `.3mf`, `.png` render and video from Blender is verified
  on a copy by the server's own checkers ([LB4](../library.md#lb4--files-that-serve-elsewhere)). Printable `.3mf` reads
  Blender's evaluated triangles directly rather than converting through `.glb` (which splits multi-material meshes into
  open parts and leaks modifiers); video compares pixel hashes rather than PNG file bytes (Blender writes timestamps in
  PNG metadata).
- **`.py` is the versioned source; `.blend` is a hash-guarded derived file** (LB6). `.blend`, `.blend1` and `.blend@`
  stay out of Git and LB2's versions so large binaries do not bloat checkpoints. Before regenerating a `.blend`, the
  server checks its hash: if the owner edited it by hand, it copies it to a backup outside the design folder and never
  overwrites it silently. Opening a `.blend` outside the sandbox passes `-Y` (autoexec off).
- **Defaults in Settings → Plugins, quick choice in the Library sentence** (owner, LB6). Per-use defaults and host
  settings live in a versioned server file (unreadable and newer files preserved, as `kinds.json`). When a use has two
  available engines, the Library sheet shows a short inline choice in its sentence, pre-filled from Settings.
  `.pluto/design.json` stays at version 1 and snapshots the chosen engine; if that engine later vanishes on the host, the
  design refuses rather than silently switching engines. The phone shows host settings read-only and keeps engine choice
  when starting a design.
- **3D still renders live under 3D, not Image** (LB6). A deterministic local Blender `.png` render carries no AI model
  attribution and stays separate from [the Library's drawn images](the-librarys-images.md).
- **Blender 3D video comes after 3D** (owner, LB7). Web motion stays the default for 2D and UI; Blender covers 3D scenes
  rendered with EEVEE or Cycles (not VSE or Grease Pencil in v1) under an explicit frame and time budget checked before
  rendering starts.
- **Audio in videos and a sixteenth Audio kind** (owner, LB7). `make_file` muxes audio tracks into `.mp4` (AAC) and
  `.webm` (Opus) and builds standalone `.wav`, `.ogg` and `.mp3` files for the **Audio** kind (UI sounds, voice-overs,
  mixing and editing user-supplied audio), using `numpy` and `ffmpeg` already in the server. Every track is checked
  numerically (duration aligned with video, no unintended silence, no clipping, LUFS loudness) with a note that the
  server cannot judge sound by ear. Voice-over TTS reuses T3's configured voice
  ([ADR-0113](../adr/0113-answers-are-read-aloud-by-the-systems-programs.md)) only when asked (never billed silently),
  or a future local TTS/DAW plugin.
- **Office files and a local LibreOffice plugin** (owner, LB8). `make_file` builds `.docx` (`python-docx`) and `.pptx`
  (`python-pptx`) as uses of Document and Slides (their HTML/PDF pages stay the default). Where the host has
  LibreOffice installed (never bundled in `pluto-server`), a local plugin runs `soffice.bin` inside `bwrap --unshare-all`
  with **no network** (mandatory so external links in Office files never send HTTP requests), handles LibreOffice's
  first-run profile exit code `81`, and renders `.docx`, `.pptx` and `.xlsx` via PDF and `pdftoppm` (`poppler-utils`)
  into per-page PNGs so the agent sees every page, slide and chart and the Library keeps a real thumbnail. Without
  LibreOffice, files still build with structural checks (plus IronCalc on `.xlsx`) and a note that layout was not
  rendered visually. No live editing in LibreOffice.
- **Typst PDF plugin on the LB6 foundation** (owner, after LB6). Where the host has `typst` installed (never bundled in
  `pluto-server`), a local plugin runs `typst compile` inside `bwrap --unshare-all` with **no network**,
  `--root <run-dir>` and no `@preview` auto-download so Deep Research (CH5) and Library Documents produce clean PDFs
  beside the browser export ([the chat beyond CH5](../chat-beyond.md#typst-local-plugin-1-session-lb6-foundation)).
