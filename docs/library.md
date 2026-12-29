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
- **Built**: the list, the export, the versions and their restore, on the server, in `pluto-core` and on both clients. What
  the server holds to is in its `PLUTO.md`, *What agents made*. **Left**: the comments, on the computer.
- **A restore is refused rather than lose a file** that Git does not hold as it is: one that is ignored, in a repository of its
  own, or that a filter or a line's end changes on its way into Git.

### LB3 — Images

- **Delivers.** The models that draw, with their efforts, as each signed-in agent declares them; an image asked from the sheet, in a
  form (wide, square, page), in one version or three; who drew it, said on the image.
- **Before it.** Each agent's way is tried once with the owner's go, since it spends their plan; its terms are read.

### LB4 — Files that serve elsewhere

- **Delivers.** Four files made for real by an agent and checked without a person, then offered by the sheet and found in the list: a
  spreadsheet (`.xlsx`), a 3D object for a game (`.glb`), a 3D object for a printer (`.3mf`), a motion as a video (MP4, or WebM where the
  background is transparent).
- **With what** (owner, 2026-12-28): light tools in the server's package, about 25 MiB together, and Blender for a harder object
  only where the machine has it already. Each was tried by hand that day, on one object:

  | File | Made with | What the trial showed | What checks it |
  |---|---|---|---|
  | Spreadsheet | XlsxWriter; IronCalc computes the values, written in the file beside the formulas | 57 formulas of 58 as LibreOffice computes them; a named constant is an error that shows. Without the values, LibreOffice shows the zeros that the file holds | No error value; each formula has its value |
  | For a game | three.js and its GLTFExporter, in the server's browser | A lamp's arm bends about the right pivot, at its size in metres, once read by another program | Size, triangles, names, pivots, a pose of each joint |
  | For a printer | manifold3d, read back by trimesh | A box and its clipped lid, closed, that fit | Closed surface, number of parts, volume, size, overlap once assembled, thinnest wall (not tried) |
  | Video | A page that draws the moment asked for (`seek`), the browser's pictures, ffmpeg | 120 frames of 120 in 1080p, the same at each run, in 15 s for 2 s; CSS and WebGL | Codec, size, exact count of frames, none frozen |

- **The check is the server's**, not the agent's word: a file that fails it is said to have failed, with why.
- **Refused**: Blender, LibreOffice and OpenSCAD in the package, over 5 GiB; OpenSCAD also let an open edge through without a word on that
  same lid. Remotion, whose licence is not free for every firm.
- **Not known yet**: how Excel opens the spreadsheet; how the object prints; the video's codecs under each country's patents.
- **Done when.** Each of the four has made one real file from a request of a fake model, opened in the program that it is meant for
  (Excel and a printer are the owner's to try); each check refuses a file spoilt on purpose.

### LB5 — A project's look, three directions, and "Build it"

- **Delivers.** The look of a code project (its colours, fonts and components) read into a `DESIGN.md`, and used by the sheet; three
  directions from one request ([DW4](design-and-web.md#dw4--three-directions-1-session)); a design handed to a code project in a new thread,
  then compared with what was built.

## What waits for uwui

The look: the row's drawings, the empty sheets that stay in place, the pages two by two, the slides from one to the next
([C7](plan/c7-the-library.md)). What waits further is in
[Design and Web](design-and-web.md#what-waits-for-uwui).
