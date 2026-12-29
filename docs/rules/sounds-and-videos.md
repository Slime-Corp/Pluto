# The Library's sounds and videos

Concerns: `frozen/crates/pluto-core/src/library_kinds.rs`, `frozen/crates/pluto-core/src/library_kinds/sheet.rs`,
`frozen/crates/pluto-core/src/library_made.rs`, `frozen/crates/pluto-core/src/read_aloud.rs`, `frozen/src/ui/design_home/sheet.rs`,
`frozen/crates/pluto-ffi/src/library.rs`

What holds when an agent makes a video or a sound in the [Library](../library.md#lb7--blender-3d-video-and-audio), and when a
voice reads in one. How the server does it, its limits and its tests are in its `PLUTO.md`, *Files that serve elsewhere*;
what holds for all of Blender's work is on [the local plugins' page](local-plugins.md).

- **Web motion stays the default for a video** (owner), for what is flat and for interfaces. Blender is offered beside it, for
  3D scenes that EEVEE or Cycles renders. Its video editor and Grease Pencil are out of this version: what a script leaves in
  the first is not in the video, and nothing is said to an agent of the second.
- **A video of Blender's is refused before it is drawn when it would take too long** (owner). A few of its pictures are drawn first, and
  their time is counted for all. Refused: an estimate from the scene's figures, which says nothing of a shader or of the machine.
- **Two of Blender's drawings of one picture are compared by their pixels** (owner), never by the bytes of their files: its
  PNG files say when they were written.
- **A sound is made by the agent's own code, or by a voice.** No model makes music (owner). The user's own files
  can be cut and mixed.
- **A sound goes under a video that is there in another file.** The one there stays as it is: it may be the user's only copy,
  with a sound of its own. Refused: changing it in place, which lost that sound without a word.
- **Every sound is checked by its figures, and the check says that nobody listened** (owner): its length, silences, clipping and
  loudness, alone or under a video. One is never put under a video that ends before it. Refused: letting an agent say that
  it sounds good, which it cannot know.
- **A voice reads only where the user asked for one** (owner), since it may cost them money. Asking is choosing a use that has a voice,
  in the sheet's sentence; an agent that wants one elsewhere is told to go on without. The leave is kept by the server, not in the
  design's folder, and stops at a number of characters, which count as soon as they are sent. It goes when the folder is asked
  again without a voice, or when no thread followed the request.
- **It is the voice that reads answers aloud** (owner): the client sends the one set for that server, and no second setting
  exists. The system's own voices read nothing into a file: with them, or with none, the sheet's request is refused
  in words that say what to set. No other voice takes its place.
- **A client asks a use whether it needs a voice** (`needs_voice`) and sends one with no other. It names none of these uses.

## Not built yet

- **A voice asked from the phone.** Its app reads aloud with the phone's own voice alone, so it has none to send: the server
  refuses, and says that a phone cannot ask yet. Until then, a voice is asked for on the desktop.
- **A local program for sound**, a DAW or a voice of the computer's own, as a [local plugin](local-plugins.md) (owner). Until then,
  `numpy` and ffmpeg make sounds, and a local model reads where read-aloud is set to one.
