# The Library's kinds

Concerns: `frozen/crates/pluto-core/src/library_kinds.rs`, `frozen/crates/pluto-core/src/library_kinds`,
`frozen/crates/pluto-ffi/src/library.rs`, `frozen/src/ui/library.rs`, `frozen/src/ui/library`, `frozen/src/ui/design_home.rs`,
`frozen/src/ui/design_home`, `frozen/src/ui/followed.rs`

What can be asked of an agent in the [Library](../library.md), and how the request reaches it. The server's half is in
its own repository, whose `PLUTO.md` lists it.

- **The server keeps the kinds** (owner): Pluto's own, their order, those taken off, the owner's. The desktop and the phone
  show the same. A client names no kind, no use and no sheet in its code: a kind added on the server shows without a new client.
- **What a client does not know, it shows.** A kind of a later server has its name; one drawn on an unknown sheet is
  drawn on a screen; a choice that its sentence leaves out is said at the end of it. Refused: hiding it, which would look
  as if it were lost.
- **Taken off is not deleted** (owner). A kind that leaves the row can be put back, one of the owner's own included, and
  what was made with it keeps the name and the rule that it had: they are written in the design's own profile, in its folder.
- **A client says which change, never the whole row.** Two clients that change it at once then keep both changes. Refused:
  sending the row back, where the later erases the other's.
- **The server prepares a design, whole or not at all**: its folder, its Git repository, its profile and its project, from one
  request with an id. The same request sent again gives the same design; one that fails, or that no thread follows within
  the hour, is undone, and a folder that the owner chose is as it was. The client then starts the thread as any other.
  Refused: the client's four steps, which the phone cannot do and which left empty folders when one failed.
- **What was typed for a design comes back to its page** until its thread is there: the words, what is attached and the
  choices, whatever refused it or cut it. The same design asked again keeps its id.
- **The profile stays at version 1**, with fields more, so that an older server reads it. The names of before (`deck`,
  `landing`) are still read, as slides and website.
- **A use that needs a file other than a page is not offered** before the agent has a tool that makes it and the server a
  check that reads it ([LB4](../library.md#lb4--files-that-serve-elsewhere)).
- **Games have no kind of their own** (owner): a game scene and a game's interface go to a
  [plugin for SlimeEngine](../ideas.md), where an agent works in the engine itself.
- **A document can also be a Word file, and slides a PowerPoint** (owner). They come last in the sentence, on whichever sheet
  the kind was moved to: a page of the web, given as a PDF, stays what they start with.
- **An inline engine choice appears in the sheet's sentence** when a use has more than one available engine (such as
  Blender beside three.js or manifold3d), pre-filled from Settings → Plugins and snapshotted in the design's profile
  ([local plugins](local-plugins.md)).
- **Against a server without the Library**, the desktop makes a design as before, in its own steps, and the phone shows no
  Library. That way leaves with the desktop client on egui.

## Not built yet

- **Audio**, the sixteenth kind (owner, LB7): standalone UI sounds, voice-overs and audio editing or mixing, ready for a
  future DAW or local audio plugin.
