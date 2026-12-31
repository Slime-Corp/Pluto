# What the chats may read of the owner's

Concerns: `frozen/crates/pluto-core/src/connectors.rs`, `frozen/src/ui/connectors.rs`,
`frozen/crates/pluto-ffi/src/connectors.rs`, `android/app/src/main/kotlin/app/pluto/mobile/ui/Connectors.kt`,
`scripts/chat-agents.mjs`

A connector lets the chats read something of the owner's: their notes so far, an Obsidian vault or any folder of Markdown files. The
code that reads is the server's, and how it does it is in its `PLUTO.md`, *The connectors*. What does not hold is in the
[debt](../debt.md#the-server).

- **A connector is part of the server, and asks only where there is a risk** (owner, 2026-12-31). Its tools are given to the chats once
  the owner connected it, and called without a question. [The guard](what-may-leave-a-chat.md) asks, with the exact words, when the chat already holds
  a text from outside, and always for an agent whose searches Pluto does not see; one of these that cannot ask is refused, since a note may be what a page wrote. Refused: a program of its own for each connector, which runs beside
  the server, and a question before each call: one that comes too often teaches to accept without reading.
- **A connector writes nothing where it reads**, not even beside a note: no lock, no index, no date. What it keeps to search is in the
  server's own folder, and leaves with "Disconnect", or when another place is connected; at the next look, should that have been cut short. A call that was waiting then reads nothing: it asks again
  what is connected once it is its turn. A yes to read a note is for that folder alone.
- **Nothing runs between two questions**: no watcher, no timer. The call that asks brings the index up to date, reading notes for 40 seconds at most, then says what is
  left.
- **Notes are read inside their folder alone.** No link is followed, even one that stays inside: a link can change after it was checked. Whatever has a name that begins with a
  dot is not there, neither listed, indexed nor read: `.obsidian` holds the keys of its plugins, `.git` and `.trash` what the owner took out. The owner's
  whole home, any folder in a hidden one and Pluto's own data are refused as a folder of notes. The folder is checked again at each call, and the system says
  where each file that was opened really is.
- **What a note holds is read by code of Pluto's own that is linear and bounded**, properties included: a library for YAML took 27 seconds on 16 KB
  written to slow it. A note, a picture or a page named in a note is never fetched.
- **A chat alone has them, and only one that may know the owner**: no code thread, no temporary chat, no agent that is kept from the memory. The Bot has
  none until its own framing says how. One that is not connected adds nothing to a chat's first message.
- **There is one list of them, in `pluto-core`** (owner, 2026-12-29), on the computer and the phone: each with "Connect", its state and "Disconnect".
  Online services are not in it ([ideas](../ideas.md)). The server names those that it can connect; a client leaves out one that it does not know.

## Not built yet

- **Zotero, RSS and Atom, and GitHub to read** (owner, CH8), in this order, each finished before the next. Zotero is read through its local address
  or a copy taken at once, never by opening the live `zotero.sqlite`, and a PDF that it links only under folders that the owner named. A feed is asked at public addresses
  alone, checked again at each redirect, five at most, without the entities of XML, within 5 MiB and 15 seconds, and never by itself. GitHub is read without an account or with a token
  that can only read, made for this, never the one that the owner codes with.
- **A connector that reaches the network is itself a way out**: what it is asked must be shown whole, and wait, once the chat holds both a text from
  outside and something of the owner's. The server will have to know which connectors give public texts only.
