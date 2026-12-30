# The Bot's face, its name and the first meeting

Concerns: `frozen/crates/pluto-core/src/bot/face.rs`, `frozen/src/ui/bot/face.rs`, `frozen/src/ui/bot/meeting.rs`

As drawn: `docs/design/desktop/parts/bot.js`. How the server keeps it is in `pluto-server`: *Its face* and *The first
meeting*, in its `PLUTO.md`. The rest about the Bot: [what it may do](the-bot.md).

- **It is a small moon, with two eyes and no mouth, in one of eight colours, white at first** (owner). It is drawn by the
  client's own shapes. Refused: a picture, which would need one for each colour, size and look.
- **Its eyes say how it is, and nothing else.** Asleep: paused, not met yet, or not heard. Looking up: it answers. Wide:
  something waits to be read or answered. A smile, for a moment: it has a new face, or had a yes. They never move to pass the
  time: at rest no frame is asked for them. Checked by the client's tests.
- **What its eyes say is also said in words** beside them, since they are small and a screen reader does not see them.
- **The name is the server's, one for every client,** and of 24 characters at most. Left empty it is "Bot" again. What cannot be
  a name or a colour is refused, never cut to fit: the owner would find another one than they typed.
- **"Bot" takes an article within a sentence, a name does not**: "Pause the Bot", "Pause Ada" (`State::within`,
  `State::says`). The name stands wherever the Bot is an actor or a place to go. What explains the feature itself keeps "the
  Bot": the notes of its settings and of the form, the server's refusals, "by the Bot" in the memory.
- **Its own agent is told the name, no other one is.** A model that reads a page for the Bot knows nothing that the owner
  chose.
- **A client keeps a colour that it does not know**, draws it white, and sends it back as it was when only the name changes.
- **The first meeting is for a Bot that never did anything**: one at work never sees it. It offers the quiet hours of 23:00
  to 08:00, chosen beforehand (owner). Nothing is set before "Start", and any setting changed from another client ends it.
- **It chooses neither a model nor how much the Bot writes first, and says so.** The drawing has the levels there. They now
  depend on a model, which [the owner alone chooses](the-bot.md#what-wakes-a-model), with who pays beside it.
