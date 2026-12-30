# A chat's files

Concerns: `scripts/chat-agents.mjs`, `frozen/src/ui/chat_mode.rs`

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
- **It is proved with the real programs**, by `scripts/chat-agents.mjs --files`: another chat's file, one of the owner's, and a link
  to it, each asked for by each agent. A new way for an agent to open a file is tried there first.
