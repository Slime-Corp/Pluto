# A chat's research

Concerns: `frozen/crates/pluto-core/src/research.rs`, `frozen/crates/pluto-core/src/chat_requests.rs`,
`frozen/crates/pluto-ffi/src/research.rs`, `frozen/src/ui/research.rs`, `frozen/src/ui/chat_research.rs`,
`android/app/src/main/kotlin/app/pluto/mobile/ui/Research.kt`

A message sent with Deep research: the agent plans, the owner corrects the plan and starts it, the agent hands a report in, and
the server looks for each quote on its page. The server's half, with its limits, is in its `PLUTO.md`, *The researches*.

- **What is said of a quote is about its words, never about what the report claims**: found, not found, or the page could not
  be read, and why. "12 of 15 quotes have their words on the page" is as far as Pluto goes, on the page of the report, under the
  answer and to the agent. Those whose words are not there are counted apart, under the answer too. Refused: a mark of
  confidence, a colour that would read as *true*.
- **Nothing is searched before the owner starts it, unless they turned that question off** (owner, 2026-12-29), but for a search
  or two that the plan needs. It is on at first: a research is the heaviest thing that a chat does. Off, the server's answer to the
  plan tells the agent to go straight on, and the plan can still be read. The server refuses the steps and the
  report of the run that made the plan; in a later one, it takes the owner's message for their agreement. The plan is text, a title then a step
  on each line, beside what is left of their plan with that agent. It is sent with its number: one that changed meanwhile is refused,
  and what was typed stays. The number of questions that the agent may ask first is three.
- **The work is the server's.** A client shows what it is told, and may close at any moment. It follows the researches of the
  chats in sight alone, and asks for nothing at rest.
- **A page that no search nor page gave opens only once the owner agrees**, since a model could have put what the chat knows in its
  address. The addresses are shown whole, each on a line, and those taken out of the field stay closed. Agreeing to a plan opens
  none. Codex does not say what its search found: all its pages wait, in one question.
- **One notice, above the composer or at the end of the conversation on the phone**, for the last research alone: the plan, the
  step under way with the searches and pages of its runs, the quotes being looked for, what waits. A plan stays until it is
  started, another takes its place or it is hidden, and quotes until they were all looked for. The rest goes once the research is over,
  or once the chat went on to something else; what is left to do stays under the answer.
- **The report is a page of [the Library](what-agents-made.md)**: its versions, its export, its comments and how it opens are theirs. It
  runs nothing and loads nothing, no picture either. Its export has one form more where the computer has Typst, "PDF (Typst)",
  which [the server sets](local-plugins.md) with the same quotes and what was found of each.
- **Its end rings the phone as any other** ([the alerts](phone-alerts.md)), and always: the owner went away because it is long.
- **A server without the capability `research`** gets the request of before, whose report is the answer itself.
- **It is proved with the real programs**, on the fake model and saved pages, by `scripts/chat-agents.mjs --research`: a right quote,
  an altered one, a missing one and a page that fails each told apart, and the report there when a client that had closed comes back.
