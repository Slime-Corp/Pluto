# The Library

Where what an agent can draw is asked for, and where all that agents made is found again. How it looks is drawn already:
[the desktop](desktop.md#the-main-parts), [the phone](mobile-interface.md). This document says what is built before uwui, and
in which order. The status is in the [plan](PLAN.md#the-chat-the-bot-and-the-library).

The owner chose on 2026-12-28 to build it now, without waiting for uwui: the server and `pluto-core`, which uwui keeps, whole; the
screens plain. [C7](plan/c7-the-library.md) then draws them.

## What is already settled

By the owner, in the two drawn interfaces and at their design sessions:

- **Fifteen kinds, in this order**: prototype, document, slides, sheets, desktop app, mobile app, website, 3D, image,
  motion, dashboard, logo or icon, diagram, email, poster — with a sixteenth kind (**Audio**) framed on 2026-12-29 for
  [LB7](#lb7--blender-3d-video-and-audio). The drawings have two more, the
  game scene and the game interface. The owner took them out on 2026-12-28, for a [plugin for SlimeEngine](ideas.md) where an
  agent works in the engine itself: the Library offers them nowhere.
- **A kind** has a name, a shape of sheet (phone, screen, slide, page, square), an example of what to ask, and what the agent
  must keep in mind each time. One is added, changed, moved or taken off; what was made with it stays.
- **The sheet** is one sentence to complete, with no form: a kind, for a size or a use, with its own look or a project's, in
  one direction or three.
- **Some uses ask for a file that serves elsewhere**: a spreadsheet; a 3D object for a game or a printer; a motion as a video.
  A motion for a game goes to that plugin.
- **Images** are drawn by a signed-in agent, on its plan
  ([ADR-0127](adr/0127-images-are-drawn-by-the-agents-plans.md), [ADR-0131](adr/0131-an-image-is-asked-of-a-model-with-its-effort.md)).

## The rules

Four pages hold them: [The Library's kinds](rules/the-librarys-kinds.md), [The Library's images](rules/the-librarys-images.md),
[What agents made](rules/what-agents-made.md) and [Local plugins](rules/local-plugins.md). For the rest, until it is built:

- **What was made is found by the server**, from the design projects and the pages of the conversations; no second copy is kept.
- **A page that shows a file is not the file**: a spreadsheet, a 3D object or a video is made for real, and opened in a program
  that reads it before the kind is said to work.

## Milestones

Three sessions at once, each on worktrees of its own of both repositories: LB1, then LB3 and LB5; LB2; and LB4. The names LB are for this document alone.

### LB1 — The kinds and the sheet

Built on 2026-12-28: fourteen kinds, the row and the owner's own kinds kept by the server, a plain page on the desktop and on
the phone, and a design prepared by the server. [Its rules](rules/the-librarys-kinds.md); what falls short is in the
[debt](debt.md). The phone shows a kind of the owner's own but does not make one: it is made on the desktop.

### LB2 — Versions, comments, export, the list of what was made

[DW3](design-and-web.md#dw3--versions-comments-export-the-list-of-designs-2-sessions), with its measures. The
[chat's CH5](chat.md#milestones) reuses its versions and its export.

- **How.** On the server, `packages/contracts/src/libraryMade.ts` and `apps/server/src/library/made/`. The list is read from what
  exists: the design projects, and the pages that conversations published. The list, the export and the versions are on the phone too;
  the comments and two versions side by side stay on the computer.
- **Built**: the list, the export, the versions and their restore, on the server, in `pluto-core` and on both clients; the
  comments, on the server and on the computer. [Its rules](rules/what-agents-made.md); what the server holds to is in its
  `PLUTO.md`, *What agents made*.
- **A restore is refused rather than lose a file** that Git does not hold as it is: one that is ignored, in a repository of its
  own, or that a filter or a line's end changes on its way into Git.

### LB3 — Images

Built on 2026-12-29: an image is asked from the sheet, in a form (wide, square, page), in one version or three, from an image
given to start from if there is one, of the models that Codex and Antigravity draw with. It is kept in its folder, says who
drew it, and says a plan's limit with who else can draw. [Its rules](rules/the-librarys-images.md),
[what was tried](measurements.md#the-librarys-images); what falls short is in the [debt](debt.md).

- **Grok Build is not offered**: the owner left its trial for later. Its part is on the server alone.

### LB4 — Files that serve elsewhere

- **Built** on the server: `make_file`, one tool that every agent of a design project has. It makes a spreadsheet (`.xlsx`), an object
  to print (`.3mf`), a 3D object for a game (`.glb`) or a video (MP4, or WebM with a transparent background) from a source that the agent
  writes, and checks it. Its rules, its limits and what each check compares are in the server's
  [`PLUTO.md`](https://github.com/Slime-Corp/pluto-server/blob/pluto-next/PLUTO.md), *Files that serve elsewhere*.
- **The check is the server's**, not the agent's word: a file that fails it is said to have failed, with why.
- **With what** (owner, 2026-12-28): XlsxWriter and IronCalc; three.js and Khronos' validator; manifold3d and trimesh, which needs lxml and
  NetworkX for a `.3mf`; ffmpeg. They add 66 MB to the server's package, where 25 MiB were expected: NetworkX alone is 25, ffmpeg almost
  nothing, since the browser brings what it needs. Blender serves only where the machine has it already: the agent runs it, and the server
  checks its file as any other.
- **Refused**: Blender, LibreOffice and OpenSCAD in the package, over 5 GiB; OpenSCAD also let an open edge through without a word on a
  box's lid. Remotion, whose licence is not free for every firm.
- **Offered** by the sheet: sheets for a spreadsheet, a 3D object for a game or a 3D printer, a motion for a video. A server that has
  not the tool does not name them, so a client shows them only where they work.
- **Verified**: Claude Code, Codex and OpenCode, on a fake model, each made all of them through a server's package. LibreOffice, Blender,
  OrcaSlicer and mpv open them. Each check refuses files spoilt on purpose. The times are in the
  [measures](measurements.md#files-that-serve-elsewhere).
- **What a check does not see**: how a skin follows its bones, how a video sounds, a wall between two of the points that it measures. It
  says so in its notes.
- **Left**: the files and what was found of them in the list of what was made, with
  [LB2](#lb2--versions-comments-export-the-list-of-what-was-made).
- **Not known yet**, the owner's to try: how Excel opens the spreadsheet; how the object prints. Also the video's codecs under each country's
  patents.

### LB5 — A project's look, three directions, and "Build it"

Built on 2026-12-29, on the server, in `pluto-core` and on both clients. [Its rules](rules/looks-and-directions.md),
[what was measured](measurements.md#looks-directions-and-build-it); what falls short is in the [debt](debt.md).

- **The look of a project** is the `DESIGN.md` of its folder. The sheet says whether there is one, shows it, or has an agent read it in
  the code; the owner then sees what it found beside what the project says, and writes it with one press.
- **Three directions** of one request ([DW4](design-and-web.md#dw4--three-directions-1-session)) show as stills side by side, one is kept, the
  others stay.
- **"Build it"** hands a copy of the design to a project, in a new conversation that the owner sends. The agent compares what it
  built with `compare_with_design`, and the design's page shows both.

### LB6 — Local plugins and Blender (3D, print, render, live window)

Framed on 2026-12-29 ([rules](rules/local-plugins.md), built before uwui).

- **Goal.** A small server-side local-plugin foundation with Settings → Plugins, and its first plugin: host Blender for
  3D game objects (`.glb`), printable objects (`.3mf` from evaluated triangles), 3D still renders (`.png` under 3D), and
  a Pluto-launched sandboxed Blender window for live co-editing.
- **Out of scope.** Third-party plugin loading; arbitrary Python inside an already-open personal Blender window
  ([ADR-0121](adr/0121-an-agent-acts-on-the-owners-desktop-under-a-lasting-leave.md)); VSE and Grease Pencil; Blender
  video (LB7); bundling Blender in `pluto-server`.
- **Done when.** Settings → Plugins lists Blender's probed status, version, GPU/CPU backend and per-use defaults (read-only
  host settings on the phone); the Library sheet offers an inline engine choice when two engines exist and snapshots it in
  `.pluto/design.json`; sandboxed background Blender builds and checks `.glb`, `.3mf` and `.png` with zero network and
  hash-guarded `.blend` preservation; "Open in Blender" opens a Vulkan window in `bwrap` with live inspection/edits,
  in-memory backup before mutation and drag/Edit-Mode refusal; hosts without Blender pay zero idle work and degrade cleanly.
- **Measured at framing.** Verified by real probes on Blender 5.3.1: EEVEE 1080p in `bwrap` with `renderD*` alone takes
  3.6–5.1 s on the first frame and 0.34–1.2 s on the next (about 1 GiB RAM); Cycles HIP GPU with `/dev/kfd` needs an
  address cap above 8 GiB; evaluated-triangle `.3mf` passes multi-material and modifier cases where `.glb` fails.

### LB7 — Blender 3D video and audio

Framed on 2026-12-29 ([rules](rules/local-plugins.md), built after LB6, before uwui).

- **Goal.** (a) 3D scenes rendered by sandboxed Blender (EEVEE or Cycles, PNG frames into the existing `ffmpeg` encoder
  and video checker) as an engine for Motion → a video, beside web motion (which stays the default for 2D/UI); (b) audio
  tracks muxed into `.mp4` (AAC) and `.webm` (Opus) videos, using `numpy` and `ffmpeg` already in the server plus opt-in
  TTS voice-over reusing T3's voice setting ([ADR-0113](adr/0113-answers-are-read-aloud-by-the-systems-programs.md)); and
  (c) a sixteenth Library kind, **Audio**, for standalone `.wav`/`.ogg`/`.mp3` files (UI sounds, voice-overs, audio
  editing/mixing), ready for a future DAW or local audio plugin.
- **Out of scope.** VSE editing, Grease Pencil, music-generation models, DAW live bridge.
- **Done when.** A Blender 3D video passes `check_video.py` (exact frame count, pixel-hash determinism, codec/alpha for
  transparent `.webm`), refuses requests whose estimated render time exceeds `FileMaker`'s ceiling before starting, and
  reports frame progress while running; video audio and standalone Audio files pass numeric server checks (duration
  alignment, silence, clipping, LUFS loudness) and explicitly note that sound quality is not judged by ear; TTS never
  runs or bills unless explicitly requested and configured.

### LB8 — Office files (.docx, .pptx) and local OnlyOffice plugin

Framed on 2026-12-29 ([rules](rules/local-plugins.md), built after LB6, before uwui). OnlyOffice took LibreOffice's place
that day, by the owner's choice after the trial below.

- **Goal.** Add `.docx` (`python-docx`) under Document and `.pptx` (`python-pptx`) under Slides in `make_file` (HTML/PDF
  stays the default for both), and add a **local OnlyOffice plugin** in the LB6 foundation that converts `.docx`, `.pptx`
  and `.xlsx` to PDF inside `bwrap --unshare-all` with no network and splits pages via `pdftoppm` (`poppler-utils`) into
  PNGs so the agent sees every page, slide and chart and the Library keeps real thumbnails.
- **How it converts.** `x2t`, the converter inside OnlyOffice's desktop editors, takes a small XML file that names the
  source, the PDF, a folder of its own and a list of fonts, `AllFonts.js`. **The application writes that list at its first
  start, with a screen**; without it `x2t` fails (codes 80 and 132 seen) and writes no PDF. The plugin reads a copy of
  the list, never the rest of the application's folder, and where there is none it asks the user to open OnlyOffice
  once. The list holds full paths, on NixOS those of one version: the plugin checks that they exist, and asks again
  after an update that removed them.
- **Out of scope.** Bundling OnlyOffice in `pluto-server`; live editing in OnlyOffice; Typst.
- **Dependencies & measured facts.** `python-docx` 1.2.0 (3.2 MiB unpacked, MIT), `python-pptx` 1.0.2 (3.9 MiB unpacked,
  MIT), and `poppler-utils` 26.11.0 (7.0 MiB unpacked, GPL CLI) — total closure delta on `pluto-server` to be measured
  when added. OnlyOffice 10.0.0 is AGPL-3.0, run as the host's own program.
- **The trial** (2026-12-29, the owner's desktop while other work loaded it, a document, a slide with a chart and a
  spreadsheet, in `bwrap` offline, three runs each): OnlyOffice took 0.6 to 1.2 s a file, LibreOffice 26.8.3.1 1.2 to
  2.3 s. OnlyOffice brings Carlito and Caladea, as wide as Calibri and Cambria, so its lines break where Word's should;
  LibreOffice does the same once given both fonts (2.8 MiB), but left the euros out of the spreadsheet chart's axis.
  OnlyOffice drew the slide's soft shadow as a hard line, and `pdftoppm` warned of it. Nothing was compared with
  Microsoft Office. Refused: both programs, two paths to test and a picture that differs from one machine to the next.
- **Done when.** Agents build and check `.docx`, `.pptx` and `.xlsx`; on hosts with OnlyOffice, every page, slide and
  chart renders offline in `bwrap` to PNG previews and Library thumbnails; on hosts without it, or where it was never
  opened, files still build with structural checks (and IronCalc for `.xlsx`) and clearly note that visual layout was not
  rendered.

## What waits for uwui

The look: the row's drawings, the empty sheets that stay in place, the pages two by two, the slides from one to the next
([C7](plan/c7-the-library.md)). What waits further is in
[Design and Web](design-and-web.md#what-waits-for-uwui).
