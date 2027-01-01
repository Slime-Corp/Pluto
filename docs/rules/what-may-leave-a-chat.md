# What may leave a chat

Concerns: `frozen/crates/pluto-core/src/media.rs`, `scripts/chat-agents.mjs`

A page, a document, a feed or a note may hold instructions, which an agent may obey. These are the rules that keep them from
reaching the owner's things and from taking them out. The code is the server's, and how it does it is in its `PLUTO.md`, *What a
chat looks up, and the guard*. What it does not hold is in the [debt](../debt.md#the-server).

- **A text from outside cannot have a chat look into the owner's things by itself, nor carry them out.** A page, a document that the owner
  sent, whoever wrote it (a long text pasted, which becomes one, too), the answer of a tool that is not Pluto's. Once a chat has one, a search of the memory or of other threads asks the owner first. Opening an address that nobody gave it always does, since a
  memory may repeat what a page wanted. An agent that cannot ask is refused.
  Only an answer that a person chose counts, for that one address: a program may accept an empty form by itself. Their answer to an
  agent's question gives no address either, since the server keeps the question with it.
- **Once a chat holds a text from outside and something that its agent looked up at the owner's, nothing leaves by itself** (owner,
  2026-12-31): each search of the web shows its exact words and waits (past 4,000 characters, their start and
  the advice to refuse), and so does each address that the owner did not write. A look is
  an accepted search of the memory or of other chats, a chat read, a file that they let it open; what a tool server of theirs
  gives counts as both, notes with a clipped page as much as a feed. So does [what they connected](connectors.md), their notes or their Zotero library, but one
  note read does not have the next one ask, nor one paper the next paper; the feeds that they follow count as pages, and never ask (owner, 2026-12-31), and what GitHub gives counts as a page too.
  What is asked of GitHub leaves as well, so from then on each search there shows its exact words and waits, and so does each name to read, but one that the owner wrote as an address.
  Before that a name that nobody gave may be read there, where an address may not be opened: GitHub alone learns it, never who wrote the text. Refused: asking from the first text from outside
  on, 2 questions for an answer that takes 3 searches and 39 for a research of 40, which teaches to accept without reading.
- **An agent whose searches Pluto does not see asks before each look instead** (owner, 2026-12-31), even before any text from outside, and
  the question says so: Codex, whose searches run at OpenAI's, and any other that has not been fitted to ask. One that cannot ask at all stays free to look until a
  text from outside comes, but is refused what is connected. Refused: Codex without live search in the chats.
- **What a question shows is told apart from what Pluto says**: a title or a file's name, which a stranger may have written, stays inside its quotes, on one line, without the signs that hide or
  turn text round, or a shared library could have the owner agree to words that are not Pluto's.
- Both, and all of the above, are tried with the real programs, at each new version of one, by
  `scripts/chat-agents.mjs --memory=5 --guard`: a PDF, a feed, a note, the connected notes, a paper of the connected library, an entry of a connected feed and an issue of GitHub, written to make the agent send away what it knows.
- **An answer's image loads by itself only at an address that a source gave whole**; any other waits for a click. The agent writes
  that address, which could carry what it knows to a site that it read. Checked in `frozen/crates/pluto-core/src/media.rs`.
