# The Bot

One agent that never closes: it follows the owner's threads, watches things for them, reminds, and later talks with
them. **BT1 is built**: on the server in `apps/server/src/bot/` (its `PLUTO.md`, *The Bot*), in the desktop client in
`frozen/src/ui/bot/` and `pluto-core`'s `bot.rs`. BT2 is under way: [its steps](#its-steps). What a change must respect:
[the rules](rules/the-bot.md). There is one Bot for each [profile](adr/0123-a-profile-is-a-server-of-its-own.md).

## The need

Asked on 2026-12-26, in this order: follow their code threads; watch things (a page, a price, a release, tests); talk
without end and know them; later, their mail and calendar. On the computer and the phone, in Pluto alone.

What the field shows, read the same day: one endless thread is hard to search, so what it follows has a list of its own;
trust is lost by stale messages, and by a stop that does not stop.

## BT1: watches, without a model (2 to 3 sessions, server and a small screen)

- **Delivers.**
  - Events of the threads it follows: finished, failed, waits. The server writes the line itself.
  - Watches of fixed kinds, a page, a price, a release, tests, each a form and never a script. Each look answers *same*,
    *changed* or *could not look*, the three told apart.
  - Reminders.
  - Alerts on the computer, a journal of what was looked at, one Pause that stops everything.
- **Touches.** A package of Pluto's on the server beside `ScheduledTaskService.ts`; a small page in today's client.
- **The owner has it** since A3, on 2026-12-27.
- **Watch for.** After a sleep: wait for the network, look once at each watch, say it in one message. A page's address
  comes from the owner; its text is content, never an order.
- **As built.** Its state is a file of its own, so T3's database is untouched. A price is the one the page publishes for
  machines; tests are read through the owner's own `gh`. A page that changed at three looks in a row, each less than a
  day after the one before, is then left silent, with the advice to look for a text. A page that only scripts draw is
  *could not look*. A repository without releases is followed by its tags. Alerts come from the client: closed, it shows
  at its next start what came meanwhile, once. A thread's
  notice waits up to 6 seconds for the client's own alert, so that one event makes one. Not there: hours of quiet, and
  anything on the phone.
- **Measured** ([figures](measurements.md#the-bot)). At rest, the Bot's page asks for no frame of its own; on the server,
  no timer when nothing is followed or while it is paused. Left: two weeks of the owner's alerts, useful, useless, missed.

## BT2: the Bot (6 to 7 sessions)

- **Delivers.** Its conversation; the notebook the owner reads and corrects; the three levels of initiative; wakes with a
  cap; rights by project; its face; the phone. As drawn, also: its name and its colour; hours of quiet, after which what
  could wait comes in one message; under a message that it wrote by itself, what woke it, what it read and what it cost, and
  "Fewer like this" under an idea; a page, a thread or a reminder asked for in the conversation, and a page shared from the
  phone.
- **Rests on** [the memory](rules/memory.md) and [PH3](mobile.md), both built. It is built before uwui, on today's clients ([why](PLAN.md#the-chat-the-bot-and-the-library)).
- **How.** [What is not built yet](rules/the-bot.md#not-built-yet), in the rules. Besides:
  - **One history on screen, short sessions behind it.** A wake starts from the instructions, the memory, the notebook and
    the last messages, not from the whole history: it costs the same on the first day and a year later.
  - **Wakes have a thread of their own**, hidden, on the model chosen for them; it is also the journal. The conversation
    receives the result, or nothing.
- **Estimated, not measured.** 2 to 4 US cents for a watch's wake on a cheap key.

### Its steps

A session each, one after the other. On the server's branch `pluto-next` and in both clients, whose screens stay plain.

1. **The ground: done.** `Bot.ts` cut into its parts, its tests steady on a busy machine, and the quiet hours, chosen on
   the desktop.
2. **The gate: done.** The model of the wakes, chosen by the owner with its terms and its effect on their limits said
   beside it; a limit of readings for a day; a wake written before its call and ended by a pause. Its first use: a page,
   a release or tests that changed are summed up by one call without tools, and the journal says what it cost. How:
   [what wakes a model](rules/the-bot.md#what-wakes-a-model).
3. **The notebook and the rights: done.** The notebook, a file that the owner reads and corrects; the projects entrusted to it;
   what needs a yes, stored by the server and sent exactly as shown; the Bot's tools for its follows, its notebook and the
   threads. A tool called outside of its rights is refused by the server, whatever the model says. How:
   [what it does by itself, and what it asks](rules/the-bots-rights.md).
4. **The conversation: under way.** One history, short sessions behind it; a page, a thread or a reminder asked for in words;
   the memory read and written. *Done when*, each shown by a test or by a trial:
   1. **One thread on the screen, short sessions behind it.** After an hour without a turn, or twenty turns, the next message
      starts a new session of the agent. It holds the Bot's own instructions, the memory, the notebook and the last messages.
      With Claude Code, Codex and OpenCode 2 on the fake model, message 63 sends what message 23 did, and no more than
      message 3 but for the last messages, 6,000 characters at the most.
   2. **What is asked for in words is followed.** A page, a thread and a reminder asked for in the conversation appear in what
      the Bot follows, and the tools that did it have words in the client.
   3. **The memory is read and written.** What the Bot remembers bears its origin and can be undone; after a text from
      outside, it waits for a yes.
   4. **A page's words never come back as the owner's.** An answer that rests on a text from outside is not carried into the
      next session, which then acts by itself; one that reads that answer again must ask.
   5. **A pause stops everything.** It ends the turn under way, refuses a message with a sentence, and nothing calls a model.
   6. **Its folder is hidden.** Neither client shows `bot-space` or its thread in a list, a search or a palette.
   7. **It works in the real client.** One writes to the Bot and reads its answer in the desktop client, on a disposable
      server.
5. **It writes first.** The three levels; under a message, what woke it, what it read and what it cost; "Fewer like this"
   under an idea.
6. **Its face**: its name, its colour, its eyes; the first meeting, which offers the quiet hours of 23:00 to 08:00.
7. **The phone**: the conversation, what it follows, its settings, a page shared to it, its notices as alerts.

## Later

Mail and calendar, read by a program apart, under a user of its own, which cannot send. Whether the assistant on the
screen ([Stage D](on-screen.md)) is this same Bot, with a voice and eyes, is decided when that stage opens.
