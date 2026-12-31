# What the chats may read of the owner's

Concerns: `frozen/crates/pluto-core/src/connectors.rs`, `frozen/src/ui/connectors.rs`,
`frozen/crates/pluto-ffi/src/connectors.rs`, `android/app/src/main/kotlin/app/pluto/mobile/ui/Connectors.kt`,
`scripts/chat-agents.mjs`

A connector lets the chats read something of the owner's: their notes, an Obsidian vault or any folder of Markdown files, and their Zotero
library. The code that reads is the server's, and how it does it is in its `PLUTO.md`, *The connectors*. What does not hold is in the
[debt](../debt.md#the-server).

- **A connector is part of the server, and asks only where there is a risk** (owner, 2026-12-31). Its tools are given to the chats once
  the owner connected something, one pair for them all, and called without a question. [The guard](what-may-leave-a-chat.md) asks, with the exact words, when the chat already holds
  a text from outside, and always for an agent whose searches Pluto does not see; one of these that cannot ask is refused, since a note may be what a page wrote.
  Each connector counts apart: a note read does not have the next one ask, a paper read does. Refused: a program of its own for each connector, which runs beside
  the server, and a question before each call: one that comes too often teaches to accept without reading.
- **A connector writes nothing where it reads**, not even beside a note: no lock, no index, no date; not in Zotero's database either. What it keeps to search is in the
  server's own folder, and leaves with "Disconnect", or when another place is connected; at the next look, should that have been cut short. A call that was waiting then reads nothing: it asks again
  what is connected once it is its turn. A yes to read something is for that folder alone.
- **Nothing runs between two questions**: no watcher, no timer. The call that asks brings the index up to date, reading for 40 seconds at most, then says what is
  left.
- **Notes are read inside their folder alone.** No link is followed, even one that stays inside: a link can change after it was checked. Whatever has a name that begins with a
  dot is not there, neither listed, indexed nor read: `.obsidian` holds the keys of its plugins, `.git` and `.trash` what the owner took out. The owner's
  whole home, any folder in a hidden one and Pluto's own data are refused as a folder of notes. The folder is checked again at each call, and the system says
  where each file that was opened really is.
- **Zotero's live database is never opened**: a copy taken at once is, and goes with the call, whether Zotero runs or not. Zotero
  holds its file locked while it runs, and a second program there could keep it from writing. Refused: its local address, which is off until the owner finds the setting, and gone as
  Zotero closes. What the trash holds and the feeds that Zotero follows are not there.
- **Of Zotero's files, only those of its own storage are opened**, and only a PDF, when a chat reads it; the search takes the text that Zotero drew out of them. One that Zotero only links
  is named, never opened: its path is in the library, which a shared one lets others write.
- **What a note holds is read by code of Pluto's own that is linear and bounded**, properties included: a library for YAML took 27 seconds on 16 KB
  written to slow it. A note, a picture or a page named in a note is never fetched.
- **A chat alone has them, and only one that may know the owner**: no code thread, no temporary chat, no agent that is kept from the memory. The Bot has
  none until its own framing says how. One that is not connected adds nothing to a chat's first message.
- **There is one list of them, in `pluto-core`** (owner, 2026-12-29), on the computer and the phone: each with "Connect", its state and "Disconnect".
  Online services are not in it ([ideas](../ideas.md)). The server names those that it can connect; a client leaves out one that it does not know.

## Not built yet

- **A PDF that Zotero links** may be opened only under folders that the owner named (owner, CH8). Until they can name one, none is.
- **RSS and Atom, then GitHub to read** (owner, CH8), in this order, each finished before the next. A feed is asked at public addresses
  alone, checked again at each redirect, five at most, without the entities of XML, within 5 MiB and 15 seconds, and never by itself. GitHub is read without an account or with a token
  that can only read, made for this, never the one that the owner codes with.
- **A connector that reaches the network is itself a way out**: what it is asked must be shown whole, and wait, once the chat holds both a text from
  outside and something of the owner's. The server will have to know which connectors give public texts only.
