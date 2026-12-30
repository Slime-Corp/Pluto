# The conversation with the Bot

Concerns: `frozen/src/ui/bot/conversation.rs`, `frozen/crates/pluto-core/src/spaces.rs`, `frozen/src/ui/chat_mode.rs`,
`frozen/crates/pluto-ffi/src/bot/talk.rs`, `scripts/chat-agents.mjs`

One writes to the Bot in a single thread, which its page opens. How the server holds it is in `pluto-server`: *Its
conversation*, in its `PLUTO.md`. The rest about the Bot: [what it may do](the-bot.md) and [its rights](the-bots-rights.md).

- **One history on the screen, short sessions behind it** (owner). After an hour of silence, twenty turns, or a change of
  agent, the next message starts a new session of the agent. It holds the Bot's own instructions, what the owner wrote for
  every chat, the last messages, the memory and the notebook. So it costs the same on the first day and a year later.
  Refused: to let the agent sum up its own history, a call that nobody asked for, whose words are a page's as much as the
  owner's. Checked by the server's tests, and by `scripts/chat-agents.mjs --talk` with the real programs.
- **What a page said never comes back as the owner's.** A session forgets what it read, so the next one acts by itself again:
  an answer that rested on a text from outside is then left out of the last messages, and says that it was. An agent that
  reads it again must ask. Of the memory, the Bot is told only what no page can have written; a search gives it the rest, and
  its acts ask after it.
- **What it wrote by itself is a message of its own, never the owner's nor an answer's.** Only the server writes it there, from a
  wake that the Bot's own agent did: no agent, workflow nor client can. When a text from outside was read for it, the session
  that sees it asks as if it had read that text, and the later ones are told that it exists without its words. Checked by the
  server's tests, and by `scripts/chat-agents.mjs --wake` with the real programs.
- **It reads and writes the owner's memory** (owner), under [the memory's rules](memory.md), as one more origin, *by the Bot*.
  What it wants to remember, correct or forget is one of its acts: done at once, or left for a yes.
- **A pause stops it too** (owner): the answer under way ends, a message is refused before it is written and goes back to where it
  was typed, and no turn starts, whoever wanted it. A server that cannot tell how the Bot stands starts none.
- **Its folder is the Bot's page's alone**, but for the phone's list of [what waits for the owner](the-bot-on-the-phone.md), which holds what its
  agent asks there. No other list, search, picker nor palette of a client shows `bot-space`, its
  thread or those of its wakes, and a new thread never starts there: a second conversation would be one that the owner
  does not find again. It has neither versions, side chats, research nor images. Neither the recent threads nor the keys
  that go from one to the next lead to it, and the chats' search does not find it.
- **No other agent acts there.** The words of the owner's messages say what the Bot does by itself. So the server refuses what
  another thread's agent or a workflow would write, edit or stop there, or change of its project, and, from anyone, a copy, a
  merge, a guest, a pull request to follow or the archive. Checked by the server's tests, through T3's own orchestrator, and by `--talk`.
- **Only Claude Code, Codex and OpenCode 2 serve it**, and none that is not to know the owner. One writes to it on the model that
  the composer shows; the first is the one that the owner's threads start with, where it can. That choice is not the model of
  [its wakes](the-bot.md#what-wakes-a-model).
