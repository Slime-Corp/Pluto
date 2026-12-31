# What the Bot does by itself, and what it asks

Concerns: `frozen/crates/pluto-core/src/bot/asks.rs`, `frozen/crates/pluto-core/src/bot/notebook.rs`,
`frozen/src/ui/bot/asks.rs`, `frozen/src/ui/bot/notebook.rs`, `scripts/chat-agents.mjs`

The agent that speaks for the Bot has tools of its own. How the server holds them is in `pluto-server`: *Its agent and
its rights*, in its `PLUTO.md`. The rest about the Bot: [what it may do, and when it speaks](the-bot.md).

## The rights

- **The server holds them, not the model.** It answers each call from what it knows by itself: where the agent works,
  what that conversation read, which projects are entrusted. Refused: to write the rights in the model's instructions,
  which a page can talk it out of. Checked by the server's tests, and by the real programs with `scripts/chat-agents.mjs
  --rights`.
- **It reads the code threads** (owner), but for those of a project that is private for the chats, and of temporary
  chats.
- **To write to a thread or to start one asks, but in the projects entrusted to it** (owner), one by one, in its
  settings.
- **Even there it asks** for a message that begins as a command, and past 20 in 24 hours.
- **There it writes to a thread in any mode, Full access included** (owner), whose agent may then publish or delete by
  itself. Refused by the owner: a yes for those threads alone. A thread that the Bot starts edits the project's files at
  most, and asks before it reaches further.
- **A text from outside takes its freedom away.** Once [its session](the-bots-conversation.md) read a page, a webhook's text, or
  a thread that read one, or searched the memory, where a chat may have noted a page's words, all that it changes asks, a
  reminder, a note and a memory included: their words come back in a session that read nothing. A wake begins that way when
  what woke it is a page, a price, a release or tests, whose words come from others.
- **It follows by itself only an address that the owner wrote there**: any other can carry away what it knows.
- **An agent that has tools of its own beside the server's is given none**: Claude Code, Codex and OpenCode 2 alone can
  be kept to the Bot's.
- **The same when nobody asked it anything.** Woken by itself, it has these rights and no other, at each level of what it may
  write first.

## The missions

- **The conversation proposes a mission, and never starts one**, whatever it read and whoever wrote the address. The
  proposal opens the form, filled: the person sees there what the page shows, corrects what they like and says yes. A yes to the
  proposal alone is refused by the server: it would agree to a page that nobody saw.
- **The mission has the id of its proposal**: a yes on two devices, or one whose answer was lost, comes to one
  mission, and the proposal goes with it. Refused: to have a client answer the proposal once its mission is made, which a
  lost connection leaves waiting beside it.
  A form still open on the other device closes when nothing was typed in it; what was typed becomes a change of that
  mission, to be saved, and an address typed for another list makes another one. Whose yes was heard is not known: a form never
  takes its own, whose answer was lost, for it.
- **Its agent has no tool that changes, corrects, pauses or ends a mission**, and does not propose sentences to keep in mind:
  that is [typed by the person](a-mission-judges.md#what-goes-to-be-judged-and-when), on the mission's page.
- **What a mission found is a text from outside.** The Bot reads it when it is asked about it, and then asks for all that it
  does. Its overview has the person's question, the counts and what stops the mission, and neither its title, which a page
  may have given, nor its address, nor a word of the model that judges. Checked by `scripts/chat-agents.mjs --rights`.

## The yes

- **What waits is stored by the server and sent exactly as shown** (owner). A character that does not show is taken out
  before it is stored, so that nothing is agreed to unseen; the client names any that is left, and offers no yes to an
  ask that it cannot show whole. The owner reads every reason to be careful, not the first alone.
- **A yes is done once.** What was cut is looked for before it is asked again; where nothing tells, the ask says so.
- **What just came, or came back, takes no press for a moment**, as the agents' requests
  ([ADR-0125](../adr/0125-how-a-request-is-answered-and-where-it-shows.md)).
- **A pause refuses a yes** and every tool. A no is always taken.

## The notebook

- **It is one file, which the owner reads and corrects** (owner), in Pluto or in any editor: 8,000 characters, since the
  Bot reads it whole each time.
- **Nobody's words are lost.** A correction names the text that it replaces and is refused when that has changed; the
  last twenty texts of the owner's and the last twenty of the Bot's are kept beside the file.
- **What it holds of the owner is not the memory**, which the chats share: [the memory](memory.md) has its own rules.
