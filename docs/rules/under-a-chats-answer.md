# What shows under a chat's answer

Concerns: `frozen/crates/pluto-core/src/answer_traces.rs`, `frozen/crates/pluto-core/src/answer_traces`,
`frozen/crates/pluto-core/src/chat_usage.rs`,
`frozen/src/ui/answer_traces.rs`, `frozen/crates/pluto-ffi/src/answer_traces.rs`,
`android/app/src/main/kotlin/app/pluto/mobile/ui/AnswerTraces.kt`

One line under a finished answer says what it used, made and kept; opened, it gives each thing. The server's part is in its
`PLUTO.md`, *The memory* and *What a chat's agent is given*.

- **It says what happened, never what the agent claims**, but for one thing: which memories the answer rests on. Pages, searches,
  calculations, files, documents and chats read come from the tools that ran; what was kept, from the memory's own list of changes.
- **The agent names the memories that its answer rests on**, in a last line that no client shows and the server takes out of
  what searches, notifications and other agents get. All those that a chat is told would say nothing: there may be a hundred. So
  the line may forget one. A memory forgotten since is shown as gone.
- **What it computes is in `pluto-core`**: the steps, their order, the sentence. A client draws them, and holds one answer's
  whole until its run or the memory changes: a line on screen costs no more than its text, and wakes nothing.
- **It is short.** Beyond six things of a kind, five and how many more. A search or a calculation that failed says nothing once
  another of the same answer worked: an agent that tries again changes its words. What the owner refused is not a failure. A
  calculation or a failure is in the line only when no other step is.
- **A source is a page found that the answer links to, or else one that it read.** A link to a page that no search gave is none.
  An agent whose search does not say what it found (Codex) has the links of its answer as sources, but these never let
  [an image](memory.md) load by itself.
- **A document is told once, with the pages that were read**, how many from their pictures and how many could not be. Its pages come from the
  tool's own answer, never from what the agent asked for.
- **A passage found in a document shows when the answer cites its page**, or all of them when it cites none: a search finds more than
  what serves. Pressed, it opens [the picture of the page](a-chats-files.md),
  or [the moment](a-chats-recordings.md) of a recording, whose minutes are told as pages are.
- **The report of [a research](research.md) is there**, under the answer of its last run, with how many quotes have their words on their
  page, and what is left to do: a page to look at again, or to let be opened.
- **What it used is there only for who asked to see it** (owner, 2026-12-29): a setting, off at first since most people do not want
  it. Its tokens, and what they would cost at the model's list prices whatever the owner's plan. Nothing is guessed: *unknown*
  where the provider does not tell or the model has no known price, *at least* where a part was not counted or has no price. Refused: what is left
  of a plan as an exact share, which no provider gives. The server is asked once for each answer that ends, for the chats in sight.
- **Only the last answer of a run has it, in a chat.** A thread of code has its own tools on screen.
- **What it changed in the memory is undone there**, by the memory's own undo ([the memory](memory.md)); a memory is corrected or
  forgotten there too, and a chat, a file or a page opened. What the reading of a finished chat kept shows under the answer that
  it came after.
