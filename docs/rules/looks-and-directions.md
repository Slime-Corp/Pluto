# Looks, directions and "Build it"

Concerns: `frozen/crates/pluto-core/src/library_design.rs`, `frozen/crates/pluto-ffi/src/library_design.rs`,
`frozen/src/ui/library/design.rs`, `frozen/src/ui/library/made/parts.rs`,
`android/app/src/main/kotlin/app/pluto/mobile/ui/LibraryDesign.kt`

What the [Library](../library.md) does of a design beside showing it: the look of a project of code, several directions of one
request, and the design that a project builds. The server's half is in its own repository, whose `PLUTO.md` says what it holds to.

## The look of a project

- **It is the `DESIGN.md` at the top of its folder.** One text, which designs and agents of code both read, in the owner's
  repository. Refused: a copy kept by Pluto, which would drift from the code.
- **Nothing is written there that the owner did not ask for and see.** An agent reads the look in a design of its own; the
  page of that design shows what it found beside what the project says now, and one button writes it. The button names the two
  texts that were shown: if either changed meanwhile, nothing is written. No setting and no agent presses it.
- **A text that shows only its start is neither written nor replaced**, since what was not shown was not seen.
- **What stood there before is kept by the server.** The file may not be in Git yet.
- **The sheet says where the look stands**: read from its file, or not written down, with what to do about it. Reading it
  starts an agent, so it waits for a press.

## Directions

- **A new design starts with one direction** (owner, 2026-12-27). Three are asked for, from the sheet or in words. Refused:
  three by default, which cost three times as much for a small request.
- **One agent draws them, in one turn, each a page of the same design.** Refused here: several agents, which wait for uwui.
- **They show as stills, side by side, all at one width.** No page of theirs lives until one is opened, and that one alone:
  nothing is drawn and nothing wakes while they are compared. Checked by `frozen/src/ui/library/made/parts/tests.rs`.
- **Keeping one deletes nothing.** The choice is written in the design's own list, so its versions hold it and its agent reads it
  before each change. Another can be kept later.
- **A design whose directions are not chosen opens on them**; one that has a look to keep opens on that look.

## Build it

- **What is handed over is a copy**, of the version that shows. The design can change while it is built, and what was built is
  compared with what was handed over.
- **It waits for a direction to be kept** while the directions show: nothing on that screen says which one would be built.
  From then on the kept one is built, and not another that was only looked at; on the desktop, whose page shows one
  file large, that file is.
- **The owner sends the message.** The client opens a new conversation of the project they chose, with the request
  written; nothing is sent by itself. If they went elsewhere meanwhile, they are not brought there.
- **The agent compares, on the design's own terms**: it gives a picture of what it built, and the server draws the design at the
  same width. Both show side by side on the design's page, with what the agent says still differs. Pluto does not say that
  they match: no figure tells that, and the owner's eye does.
- **What a server does not know, a client does not ask**: each of these shows only where the server says it has them
  (`libraryDesign`). An answer with more than a client knows shows what it does know.
