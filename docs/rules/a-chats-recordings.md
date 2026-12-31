# A chat's sounds and videos

Concerns: `scripts/chat-agents.mjs`, `frozen/crates/pluto-core/src/document_links/moments.rs`, `frozen/src/ui/recording_moment.rs`,
`frozen/src/ui/read_aloud/excerpt.rs`, `frozen/crates/pluto-ffi/src/document_pages.rs`,
`android/app/src/main/kotlin/app/pluto/mobile/ui/Moments.kt`

How a chat reads what is said in a recording. It is one of [the chat's files](a-chats-files.md), whose rules hold here too: whose
files are read, by which call, what is kept and when it goes. The code is the server's: its `PLUTO.md`, *The documents of a chat*.

- **A recording is a document whose pages are its minutes** (CH7). The agents have no tool more: `document_read` gives each sentence with its
  time, `document_search` finds it. Refused: a tool of its own, whose description every first message of a chat would pay for.
- **It is heard by the model that the owner chose for the dictation** (owner, 2026-12-30), on this computer: one setting, and nothing to
  download. Without a model, or with one that knows English alone, the agent is told so and says what to change. A model changed hears
  again what is asked for. Refused: a second setting; a model that Pluto would choose and download by itself.
- **On the processor alone**, though the dictation may use the graphics card: a long recording would hold the card for minutes, and the sandbox
  does not show it.
- **It is one of the server's [heavy jobs](chat-beyond.md)**, four minutes of sound a turn, started only while the model's size and 800 MiB are
  free. What a call has heard when it stops is kept, and the agent asks for the rest.
- **A moment is written `lecture.mp3#t=12:34,12:50`**, as the W3C writes one (Media Fragments): the form that the tool gives, which the agent
  copies with no sum to do. Seconds alone are understood too.
- **A cited moment opens a small window** (owner, 2026-12-30): the sentences said around it, the cited ones marked, and "Listen". It says what was
  heard already, and hears nothing by itself. Another player is not opened: the file may be on another computer.
- **No sound starts without a press** (owner, 2026-12-30), and it stops with the window, which goes with its chat. The server sends a minute of it at most, never the
  file: a phone away from home pays for what it plays.
- **What is said comes from outside**, as the text of a document does: it gives no order, [the guard](memory.md) holds the chat that heard it, and an
  address said aloud is not given.
- **It is proved with the real programs**, by `scripts/chat-agents.mjs --files`, given a model and a sound.
