# What the chats remember

Concerns: `frozen/crates/pluto-core/src/memory.rs`, `frozen/crates/pluto-core/src/memory`,
`frozen/crates/pluto-core/src/chat_files.rs`, `frozen/crates/pluto-core/src/media.rs`, `frozen/crates/pluto-ffi/src/remembered.rs`, `frozen/crates/pluto-ffi/src/memory.rs`,
`frozen/src/ui/memory.rs`, `frozen/src/ui/memory`, `frozen/src/ui/memory_settings.rs`,
`android/app/src/main/kotlin/app/pluto/mobile/ui/Remembered.kt`, `scripts/chat-agents.mjs`

One memory of the owner, whatever the model they talk to. The code is the server's, and how it does it is in its
`PLUTO.md`, *The memory*; the figures are in the [measurements](../measurements.md#the-memory).

- **The server alone writes it.** The clients, the agents and the reading of finished chats ask it for a change. A change names the
  version that it replaces, and is refused when another came first: several writers at once lose nothing. Refused:
  clients that write the file, as they did, where one could erase what another had just written.
- **Nothing is kept in secret, nothing is lost at once** (owner). Each memory says where it comes from, and whether it was
  guessed rather than said. Each change is undone in one gesture for 30 days, an undoing too; of several on one memory,
  the last first. Refused: the owner approving each memory, a chore that teaches nothing once it is left undone;
  memories kept during the chat only.
- **What was forgotten can be brought back for 30 days, and the page says it.** The text stays on the owner's disk
  meanwhile.
- **A chat is told at most 1,500 tokens of it**, by one rule: what the owner said before what was guessed, the latest first; in
  a project, its own memories first, in half of the room; then the code and design projects of the last 60 days, by name and
  date. The rest is found by a search. A correction reaches an open chat with its next message. `scripts/chat-agents.mjs
  --memory=200` counts it and tries the correction, with the real programs.
- **The owner's memory is known in every project, a project's own in that project alone** (owner). A temporary chat is told
  nothing and leaves nothing.
- **The Bot reads and changes it too** (owner), and what it kept says so. [Its conversation](the-bots-conversation.md) is not read
  once it goes quiet: it notes by its tool, or not at all.
- **One switch for each agent** (owner): off, its chats are told nothing, are not read, and cannot search the memory or the other threads.
  Refused: no agent until it is allowed, which leaves most models strangers; each agent knowing only what was said with
  it, which is no longer one memory.
- **Nothing leaves a private project** (owner): neither its name, its threads, its memories, nor what a chat remembered
  after it, or one whose history it holds, looked there, nor that chat. This is between chats: a code thread sees them all,
  as in T3.
- **A finished chat is read by its own provider, a local model's by that model alone** (owner). What it costs is shown. Refused: one
  model that reads them all, which would send a local chat to a company. Tried with the real programs by
  `scripts/chat-agents.mjs --memory=5 --learn`.
- **Health, beliefs and money are not noted unless the owner turns it on** (owner). The reading of finished chats drops what the model says is
  of these; an agent that saves during a chat is told not to.
- **A page from the web cannot have a chat look into the owner's things by itself, nor carry them out.** Once a chat has text from
  outside, a search of the memory or of other threads asks the owner first. Opening an address that nobody gave it always does, since a
  memory may repeat what a page wanted. An agent that cannot ask is refused.
  Only an answer that a person chose counts, for that one address: a program may accept an empty form by itself. Tried with the real programs, at each new version of one, by
  `scripts/chat-agents.mjs --memory=5 --guard`.
- **An answer's image loads by itself only at an address that a source gave whole**; any other waits for a click. The agent writes
  that address, which could carry what it knows to a site that it read. Checked in `frozen/crates/pluto-core/src/media.rs`.
- **What an answer used and kept shows under it**, and is undone there ([the line](under-a-chats-answer.md)).
- **What another assistant says of the owner is pasted, then kept or refused line by line** (owner). Pluto never signs in there to
  fetch it.
- **It is the owner's whole** (owner): read, corrected, said in a sentence, exported as a Markdown file for each subject and each project.
- **A server without the capability `memory` keeps today's files**: the clients read and write them as before
  (`chat_files.rs`), and never do so on a server that has it. That code leaves with the last server without it.

## Not built yet

- **A code thread that asks for the memory** (owner). No code thread receives it meanwhile.
- **The whole histories of other assistants**: decided later ([the chat](../chat.md#what-waits)).
