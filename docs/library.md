# The Library

Where what an agent can draw is asked for, and where all that agents made is found again. How it looks is drawn already:
[the desktop](desktop.md#the-main-parts), [the phone](mobile-interface.md). This document says what is built before uwui, and
in which order. The status is in the [plan](PLAN.md#the-chat-the-bot-and-the-library).

The owner chose on 2026-12-28 to build it now, without waiting for uwui: the server and `pluto-core`, which uwui keeps, whole; the
screens plain. [C7](plan/c7-the-library.md) then draws them.

## What is already settled

By the owner, in the two drawn interfaces and at their design sessions:

- **Sixteen kinds, in this order**: prototype, document, slides, sheets, desktop app, mobile app, website, 3D, image,
  motion, dashboard, logo or icon, diagram, email, poster, and audio, which the owner added on 2026-12-29
  ([LB7](#lb7--blender-3d-video-and-audio)) and which the drawings do not show. The drawings have two more, the
  game scene and the game interface. The owner took them out on 2026-12-28, for a [plugin for SlimeEngine](ideas.md) where an
  agent works in the engine itself: the Library offers them nowhere.
- **A kind** has a name, a shape of sheet (phone, screen, slide, page, square), an example of what to ask, and what the agent
  must keep in mind each time. One is added, changed, moved or taken off; what was made with it stays.
- **The sheet** is one sentence to complete, with no form: a kind, for a size or a use, with its own look or a project's, in
  one direction or three.
- **Some uses ask for a file that serves elsewhere**: a spreadsheet; a 3D object for a game or a printer; a motion as a video;
  audio always. A motion for a game goes to that plugin.
- **Images** are drawn by a signed-in agent, on its plan
  ([ADR-0127](adr/0127-images-are-drawn-by-the-agents-plans.md), [ADR-0131](adr/0131-an-image-is-asked-of-a-model-with-its-effort.md)).

## The rules

Five pages hold them: [The Library's kinds](rules/the-librarys-kinds.md), [The Library's images](rules/the-librarys-images.md),
[Its sounds and videos](rules/sounds-and-videos.md), [What agents made](rules/what-agents-made.md) and [Local plugins](rules/local-plugins.md). For the rest, until it is built:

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
  nothing, since the browser brings what it needs. Blender serves only where the machine has it already
  ([LB6](#lb6--local-plugins-and-blender-3d-print-render-live-window)).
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

Built on 2026-12-29 ([rules](rules/local-plugins.md), [measures](measurements.md#local-plugins-and-blender-lb6)):

- **Settings → Plugins** says what Blender the computer has and what it can render with, and sets its limits, its use of the
  graphics card, its path and the engine that each use starts with. The phone shows it.
- **Three uses of 3D with Blender**, chosen in the sheet's sentence: an object for a game (`.glb`), one for a printer
  (`.3mf`) and a still render (`.png`), each checked by the server as the other engines' files are.
- **"Open in Blender"**, on a design made with it: a window where the owner and the agent work on one scene. The agent
  has a tool, `blender_live`: look, take a picture, edit, save.
- **Out of scope**: loading a third party's plugin; Python in a Blender that the owner opened
  ([ADR-0121](adr/0121-an-agent-acts-on-the-owners-desktop-under-a-lasting-leave.md)); Blender's video editor and Grease
  Pencil; Blender in the server's package.

### LB7 — Blender 3D video and audio

Built on 2026-12-29 ([rules](rules/sounds-and-videos.md), [measures](measurements.md#videos-of-blenders-and-sounds-lb7)); what falls
short is in the [debt](debt.md).

- **A video made with Blender**, beside the web's, which stays first: the sheet's sentence offers both where the computer has
  Blender. The server weighs it before it draws it, says how far it is, and checks it as it does the others.
- **Sound under a video**, in a `.mp4` (AAC) or a `.webm` (Opus), new or made already.
- **Audio, the sixteenth kind**: sounds for an interface, a voice-over, a mix, in one take or three, as `.wav`, `.ogg` or
  `.mp3`.
- **A voice**, for a voice-over or a video that has one: the one set to read answers aloud, on the desktop alone.
- **Out of scope**: Blender's video editor, Grease Pencil, models that make music, a DAW driven live.

### LB8 — Office files (.docx, .pptx) and local OnlyOffice plugin

Built on 2026-12-29 ([rules](rules/office-files.md), [measures](measurements.md#office-files-and-onlyoffice-lb8)). OnlyOffice
took LibreOffice's place that day, by the owner's choice after the trial below.

- **`make_file` makes `.docx` and `.pptx`** with python-docx 1.2.0 and python-pptx 1.0.2 (both MIT), as uses of Document and
  Slides, and checks what they hold. The list of what was made knows both.
- **Settings → Plugins has OnlyOffice**, a program of the computer: its converter, `x2t`, turns `.docx`, `.pptx` and `.xlsx`
  into a PDF, without network, and `pdftoppm` (`poppler-utils`, GPL, run as a program) draws the pages. The agent gets them
  in six pictures at most, the Library the first one. The phone shows the plugin.
- **It has to be opened once.** `x2t` needs two files that the application writes at its first start, with a screen:
  `AllFonts.js`, and `font_selection.bin`, without which it crashes. They name fonts by their full paths, on NixOS those of
  one version, so an update asks for another opening.
- **The trial** (2026-12-29, the owner's desktop while other work loaded it, a document, a slide with a chart and a
  spreadsheet, in `bwrap` offline, three runs each): OnlyOffice took 0.6 to 1.2 s a file, LibreOffice 26.8.3.1 1.2 to
  2.3 s. OnlyOffice brings Carlito and Caladea, as wide as Calibri and Cambria, so its lines break where Word's should;
  LibreOffice does the same once given both fonts (2.8 MiB), but left the euros out of the spreadsheet chart's axis.
  OnlyOffice drew the slide's soft shadow as a hard line. Refused: both programs, two paths to test and a picture that
  differs from one machine to the next.
- **Verified**: Claude Code, Codex and OpenCode, on a fake model, each made the three files through a server's package, and
  got their pages; with OnlyOffice never opened, the files were made and said why nobody had seen them.
- **Not known**: how the pictures compare with Microsoft Office, which was not tried; what a real model makes of them.
- **Out of scope**: OnlyOffice in the server's package; editing in its window; Typst, which is [LB9](#lb9--pdfs-set-by-the-computers-typst).

### LB9 — PDFs set by the computer's Typst

Built on 2026-12-30 ([rules](rules/local-plugins.md), [measures](measurements.md#pdfs-set-by-typst-lb9)), framed with
[the chat beyond CH5](chat-beyond.md#typst-local-plugin-1-session-lb6-foundation).

- **Settings → Plugins has Typst**, a program of the computer, looked for as the others are. The look sets a small report to
  the end, in the sandbox of the work. The phone shows the plugin.
- **A document on A4 or Letter is a web page, or is set by Typst**: the sheet's sentence offers both where the computer has
  it, and the settings say which it starts with. The agent writes a `.typ`, `make_file` makes the `.pdf` and draws its pages
  for the agent and the Library.
- **A research's report has "PDF (Typst)"** among its exports, beside "PDF", the browser's. The server reads the report from its page and sets
  it with a template of its own: numbered pages, a contents list for a long one, each quote with what was found of it.
- **Verified**: `#read("/etc/passwd")`, a path or a link that leaves the folder, and a package of the network are refused in
  the sandbox, and nothing leaves it; a report in the form of CH5's is set whole, with what looks like Typst in it printed as
  text. Claude Code, Codex and OpenCode, on a fake model, each made a document through a server's package and were refused the
  same file and package; the report of a research of each was then exported.
- **Not known**: what a real model makes of a `.typ`.
- **Out of scope**: Typst in the server's package; packages of `@preview`, even fetched beforehand; editing the `.typ` in Pluto.

## What waits for uwui

The look: the row's drawings, the empty sheets that stay in place, the pages two by two, the slides from one to the next
([C7](plan/c7-the-library.md)). What waits further is in
[Design and Web](design-and-web.md#what-waits-for-uwui).
