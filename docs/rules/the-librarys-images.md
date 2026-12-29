# The Library's images

Concerns: `frozen/crates/pluto-core/src/library_drawn.rs`, `frozen/crates/pluto-core/src/library_kinds/drawers.rs`,
`frozen/src/ui/drawn_image.rs`

Who draws an image asked of the [Library](../library.md#lb3--images), what they are given and what is said of it. The
server's half is in its own repository, whose `PLUTO.md` lists it. What holds for every kind is on
[its page](the-librarys-kinds.md); the images of a chat still follow
[ADR-0127](../adr/0127-images-are-drawn-by-the-agents-plans.md).

- **An agent that is signed in draws, on its plan, with its own tool** (owner). No key is asked for. Refused: keys only, a bill for each
  image beside plans already paid; the vendors' web sites driven by a browser, which their terms forbid.
- **No key reaches the agent that draws.** Some programs pay by the key as soon as they find one, in their environment or in
  their settings, and the owner would learn it from the bill. An agent set to a key is not offered; the others draw from a
  home of their own, without the files where they would find one.
- **It is asked of a model with its effort**, through the same two menus as a conversation (owner). The choice is the Library's
  image's alone: it changes neither the model nor the effort of the chats and threads. Changed in the image's thread to an agent
  that does not draw, it is refused in words when it is asked.
- **The list is what each agent declares** (owner). A client writes no agent's name nor any model's. An agent without a
  drawing tool is not offered; one that gains it appears without a new client.
- **An agent is tried before it is offered**: the same request at its lowest and its highest effort, with the owner's go since it spends
  their plan, and its terms read. An effort that changes nothing leaves the menu: Codex's did, Antigravity's stayed
  ([what was seen](../measurements.md#the-librarys-images)).
- **It draws and does nothing else.** It has no tool of Pluto's, none of the owner's, no folder but its own, and asks before the rest: what
  it reads, an image given to start from included, may be written by anyone.
- **An image has a folder of its own.** One asked in a folder that is used already goes in `design/…` there: whatever works in the
  folder itself would else become an image's agent. A page asked where images are drawn does the same.
- **The server keeps the image**, in the design's folder, before the turn ends: the agent's own copy is in a folder that it may empty.
  A name is never used twice, even after the thread is taken back: the clients keep a picture under its name.
- **The image says who drew it** (owner), where it shows.
- **A limit is said as the plan says it, with when it ends and who else can draw** (owner). One whose end has passed holds no more, though
  the server did not say so yet. Who has nothing left can still be chosen.
- **An image shows once.** Codex keeps a copy that the clients also find: they leave it out of a conversation whose images the
  server keeps, but show it where the server could not keep any.

## Not built yet

- **The list of what was made says it too.** The server tells it (`drawnBy`); both clients will show it with the comments of
  [LB2](../library.md#lb2--versions-comments-export-the-list-of-what-was-made).
