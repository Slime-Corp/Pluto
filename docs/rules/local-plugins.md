# Local plugins

Concerns: `frozen/crates/pluto-core/src/local_plugins.rs`, `frozen/crates/pluto-core/src/library_kinds.rs`,
`frozen/crates/pluto-core/src/library_kinds/sheet.rs`, `frozen/crates/pluto-ffi/src/plugins.rs`,
`frozen/src/ui/plugins_settings.rs`, `frozen/src/ui/plugins_settings/`, `frozen/src/ui/design.rs`,
`frozen/src/ui/library.rs`, `frozen/src/ui/settings.rs`,
`android/app/src/main/kotlin/app/pluto/mobile/ui/Plugins.kt`, `docs/library.md`

Programs of the server's computer that `pluto-server` drives: Blender, OnlyOffice and Typst first, then SlimeEngine and others that
the owner uses. How the server does it, its limits and its tests are in its `PLUTO.md`, *Local plugins*.

- **One small foundation on the server** (owner). Its plugins are built in and show under Settings → Plugins; nothing loads
  another's code ([ADR-0074](../adr/0074-what-pluto-loads-and-the-trust-gate.md)). Refused: an open marketplace, and a
  bare choice of engine in the Library.
- **Looked for on demand, never polled.** A computer without the program is offered nothing. What it can do is tried in the
  sandbox of the work itself, and kept until the program, its path or the leave for the graphics card changes.
- **Blender stays out of the server's package** (owner). It is the computer's own, not a Flatpak nor a Snap, whose sandbox
  hinders Pluto's; versions 4.2 to 5.x, on 8 GiB of memory at least.
- **Blender has no reach.** Wherever it runs for Pluto it has no network and no home folder, and does not run the scripts
  that a `.blend` carries. For a file, it reads the design and writes in a folder of its own, within limits. The graphics
  card is the owner's to allow for files; without it the processor renders, and both the file's notes and the settings say
  so. A window always has it: Blender draws with nothing else.
- **An agent only builds the scene.** The export, the render and the checks are the server's code, in a run of Blender that
  opens the saved scene and that the script has no part in: it cannot hand over a file as the result. An object for a printer
  is made of the triangles that Blender would render, not of a `.glb`, which shows hidden cutters.
- **The window is one that Pluto opens** (owner), from "Open in Blender" on a design made with Blender. Only that design's
  folder is within its reach, without what Git and Pluto keep there, and nothing is added to the owner's own Blender. Where
  a compositor lets programs type in other windows or copy the screen, the window goes through a connection that it
  restricts (`security-context`); where that leaves something of the kind, it is not opened. An agent's edit waits while the
  owner drags or is in Edit Mode, has a time limit, is copied before, and is undone in one step. Refused: Python in a
  Blender the owner opened ([ADR-0121](../adr/0121-an-agent-acts-on-the-owners-desktop-under-a-lasting-leave.md)), and
  an add-on of named actions, which limits the modelling.
- **The window alone finds the owner's screen** (owner). The server's service is kept away from it, so that nothing an agent
  starts shows there by accident. On "Open in Blender", the server asks systemd where the session's screen is now, and hands
  the answer to the window's guard alone: never to the service's environment, nor to another program's. Only the process
  that systemd started asks: a server that an agent tries, which inherits the same environment, is refused. This keeps
  accidents away, not a program set on it.
- **What a window answers is data.** An agent's code runs in the same Blender as the script that answers for it: the server
  follows no path from there, and checks a picture before it passes it on.
- **The Python script is the source, the `.blend` is made from it.** Git and [the versions](what-agents-made.md) leave out
  the heavy `.blend`. The owner's work in one is never lost. A file that they changed is not replaced by a
  build: a copy is kept, and "Open in Blender" goes on from the file written last. In a window, the scene is copied out of
  the window's reach before each edit of an agent begins, and as Pluto closes it, which says where. What cannot be copied
  stays open until the owner gives it up. The last twenty windows and files stay.
- **Settings for the default, the Library's sentence for a choice** (owner). Each use starts with the engine that the
  settings name; the sentence offers the others where there are several. The design's profile keeps the one that was chosen. When it is gone
  or turned off, the design refuses: no other engine takes its place unasked. The phone shows the plugins, changes
  nothing of them, and offers the same choice.
- **A 3D render is under 3D, not under Image.** Blender computes it: it names no model, unlike [the images that agents draw](the-librarys-images.md).
- **OnlyOffice only shows** what Python made: [its rules](office-files.md).
- **Typst sets PDFs, beside the browser's, which stays** (owner). It is the computer's own, never in the server's package. It
  runs in `bwrap --unshare-all`: without network, with the design's folder as its root, which no link leaves, and
  with no package, neither downloaded nor of the computer's. A document starts as a web page unless the settings or the sheet say Typst; without
  Typst nothing else changes, and what asks for it says why it is not there.
- **A research's report is set by the server, not by an agent.** It is read from the page that the server wrote, and handed to
  one template as data: no word of a report runs as Typst. Refused: a `.typ` written by the model, which could change
  what the quotes say, and would cost another run.
- **Blender's videos** follow this page, and [that of sounds and videos](sounds-and-videos.md).
