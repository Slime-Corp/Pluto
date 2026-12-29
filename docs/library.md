# The Library

Where what an agent can draw is asked for, and where all that agents made is found again. How it looks is drawn already:
[the desktop](desktop.md#the-main-parts), [the phone](mobile-interface.md). This document says what is built before uwui, and
in which order. The status is in the [plan](PLAN.md#the-chat-the-bot-and-the-library).

The owner chose on 2026-12-28 to build it now, without waiting for uwui: the server and `pluto-core`, which uwui keeps, whole; the
screens plain. [C7](plan/c7-the-library.md) then draws them.

## What is already settled

By the owner, in the two drawn interfaces and at their design sessions:

- **Fifteen kinds, in this order**: prototype, document, slides, sheets, desktop app, mobile app, website, 3D, image,
  motion, dashboard, logo or icon, diagram, email, poster. The drawings have two more, the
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

- **The kinds are kept on the server**, the row and the owner's own, so that the desktop and the phone show the same. A client
  names no kind itself: it draws those that it receives.
- **A kind that a client does not know is shown** with its name and the shape of its sheet, never hidden.
- **Nothing made is lost by a change to the row**: each thing made keeps the name and the rules of its kind as they were.
- **What was made is found by the server**, from the design projects and the pages of the conversations; no second copy is kept.
- **A page that shows a file is not the file**: a spreadsheet, a 3D object or a video is made for real, and opened in a program
  that reads it before the kind is said to work.

## Milestones

Three sessions at once, each on worktrees of its own of both repositories: LB1, then LB3 and LB5; LB2; and LB4. The names LB are for this document alone.

### LB1 — The kinds and the sheet

- **Delivers.** The kinds with their rules in the server's charter, where six are today; the row and the owner's own
  kinds, kept by the server; the sheet's choices (size or use, look) given to the agent; a plain page on the desktop and on the
  phone that shows the row, completes the sentence and starts the work. The uses that need another file wait for LB4 and are
  not offered until then.
- **How.** On the server, `packages/contracts/src/libraryKinds.ts` and `apps/server/src/library/kinds/`, joined as the Bot is.
  It gives the row, takes a change to it (add, change, move, take off), and prepares a design: its folder under Designs, its
  project, its Git repository and its `.pluto/design.json`. The desktop does those four steps itself today, and the phone cannot.
  The client then starts the thread as any other, with its attachments. The profile stays at version 1 with fields more
  (the kind's name and rules, the size, the look), so that an older server still reads it; `landing` and `deck`, the names of
  today, stay read as website and slides.
- **Fourteen of the fifteen kinds show**: image comes with LB3.
- **Done when.** A design asked from either client carries its kind, its size and its look to the agent, read in what a fake model
  received; a kind of one's own added on one client is on the other; an older design project still opens.

### LB2 — Versions, comments, export, the list of what was made

[DW3](design-and-web.md#dw3--versions-comments-export-the-list-of-designs-2-sessions), with its measures. The
[chat's CH5](chat.md#milestones) reuses its versions and its export.

- **How.** On the server, `packages/contracts/src/libraryMade.ts` and `apps/server/src/library/made/`. The list is read from what
  exists: the design projects, and the pages that conversations published. The list, the export and the versions are on the phone too;
  the comments and two versions side by side stay on the computer.

### LB3 — Images

- **Delivers.** The models that draw, with their efforts, as each signed-in agent declares them; an image asked from the sheet, in a
  form (wide, square, page), in one version or three; who drew it, said on the image.
- **Before it.** Each agent's way is tried once with the owner's go, since it spends their plan; its terms are read.

### LB4 — Files that serve elsewhere

- **Built** on the server: `make_file`, one tool that every agent of a design project has. It makes a spreadsheet (`.xlsx`), an object
  to print (`.3mf`), a 3D object for a game (`.glb`) or a video (MP4, or WebM with a transparent background) from a source that the agent
  writes, and checks it. Its rules, its limits and what each check compares are in the server's
  [`PLUTO.md`](https://github.com/Slime-Corp/pluto-server/blob/pluto-next/PLUTO.md), *Files that serve elsewhere*.
- **The check is the server's**, not the agent's word: a file that fails it is said to have failed, with why.
- **With what** (owner, 2026-12-28): XlsxWriter and IronCalc; three.js and Khronos' validator; manifold3d and trimesh, which needs lxml and
  NetworkX for a `.3mf`; ffmpeg. They add 66 MB to the server's package, where 25 MiB were expected: NetworkX alone is 25, ffmpeg almost
  nothing, since Chromium brings what it needs. Blender serves only where the machine has it already: the agent runs it, and the server
  checks its file as any other.
- **Refused**: Blender, LibreOffice and OpenSCAD in the package, over 5 GiB; OpenSCAD also let an open edge through without a word on a
  box's lid. Remotion, whose licence is not free for every firm.
- **Verified**: Claude Code, Codex and OpenCode, on a fake model, each made all of them through a server's package. LibreOffice, Blender,
  OrcaSlicer and mpv open them. Each check refuses files spoilt on purpose. The times are in the
  [measures](measurements.md#files-that-serve-elsewhere).
- **Left**: the sheet's uses that ask for such a file, on [LB1](#lb1--the-kinds-and-the-sheet)'s list, and the check shown in the list of what
  was made, with [LB2](#lb2--versions-comments-export-the-list-of-what-was-made).
- **Not known yet**, the owner's to try: how Excel opens the spreadsheet; how the object prints. Also the video's codecs under each country's
  patents.

### LB5 — A project's look, three directions, and "Build it"

- **Delivers.** The look of a code project (its colours, fonts and components) read into a `DESIGN.md`, and used by the sheet; three
  directions from one request ([DW4](design-and-web.md#dw4--three-directions-1-session)); a design handed to a code project in a new thread,
  then compared with what was built.

## What waits for uwui

The look: the row's drawings, the empty sheets that stay in place, the pages two by two, the slides from one to the next
([C7](plan/c7-the-library.md)). What waits further is in
[Design and Web](design-and-web.md#what-waits-for-uwui).
