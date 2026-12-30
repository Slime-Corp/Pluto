# A chat's files

Concerns: `scripts/chat-agents.mjs`, `frozen/src/ui/chat_mode.rs`, `frozen/src/ui/deleted_chat_files.rs`,
`frozen/crates/pluto-core/src/deleted_chat_files.rs`, `frozen/crates/pluto-ffi/src/sheets.rs`

What a chat's agent may open of the computer it runs on. The code is the server's: its `PLUTO.md`, *The files of a chat*.

- **A chat's agent reads its own chat's files, and no other's** (owner, 2026-12-29): what the owner gave it, and what its Python
  made. Its Python sees nothing else. A page or an image of its answer takes nothing else, and a link that the Python leaves leads
  nowhere: the server follows it to the end before it opens a file.
- **Each program is held by what it offers.** Claude asks the owner before it reads anything else. OpenCode is refused it, and
  what its Python made too, which it reads through Python: it follows a link without a word. Codex has no tool that opens a file in a
  chat: the one that looks at a picture is off, since no setting of it holds it to a folder.
- **What a chat's Python makes stays in `.pluto/runs/<thread>` of the chats' folder.** Refused: a folder for each chat as its
  agent's own working folder, which would lose the chats already begun and the links of their answers, and start OpenCode again
  for each.
- **A chat that is deleted takes what its Python made with it, and the owner is told first** (owner, 2026-12-30): how many files
  go, in the question before the deletion. Where they turned that question off, files alone bring it back: a conversation can be
  read before it goes, and files are easily forgotten. A count that fails, or that no connection lets ask for, is said so, and never
  taken for none. A temporary chat goes without a word, as it says that it leaves nothing.
- **Files stay while a chat that is not deleted goes on from them**, a fork's, and go with the last of them. What a link leads to is never
  touched, and only the server deletes: a client that deleted by itself would know of neither. It waits for the chat's Python to end,
  and holds each folder that it empties rather than its name, in whose place a program could still put a link.
- **It is proved with the real programs**, by `scripts/chat-agents.mjs --files`: another chat's file, one of the owner's, and a link
  to it, each asked for by each agent. A new way for an agent to open a file is tried there first.
