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
4. **The conversation: under way.** One history, short sessions behind it; a page, a thread or a reminder asked for in words. CH3,
   which it waited for, is built: the memory is read by `memory.instructions({ instanceId })`, outside of any chat, and
   written by `memory.change` alone, with an origin of the Bot's to add to `MemoryOrigin` and to `pluto-core`'s. Its text
   speaks of a chat's `memory_*` tools: a parameter is to say otherwise when the Bot has none. `memory.receives(instanceId)`
   says whether a model may be given the memory at all. A line written after a page was read may have been dictated by that
   page: a chat's guard is `ChatGuard.ts`, the Bot needs the same.
   - The rights are held for any agent that works in the server's folder `bot-space`, which no client creates yet, nor
     hides from the lists of projects. Its instructions there are still a chat's: it needs its own.
   - Since a short session forgets, what a page said must not come back as the owner's words. The guard looks at the
     thread: a message that the server writes there must be known as such (`createdBy` is not `user`), and a session that
     starts from the last messages must keep what they had read.
   - A pause must also stop the turn under way in its conversation: today it refuses its tools.
   - `pluto-core` gives the `bot_*` tools no words of their own yet (`tool_presentation::TOOLS`).
5. **It writes first.** The three levels; under a message, what woke it, what it read and what it cost; "Fewer like this"
   under an idea.
6. **Its face**: its name, its colour, its eyes; the first meeting, which offers the quiet hours of 23:00 to 08:00.
7. **The phone**: the conversation, what it follows, its settings, a page shared to it, its notices as alerts.

## Later

Mail and calendar, read by a program apart, under a user of its own, which cannot send. Whether the assistant on the
screen ([Stage D](on-screen.md)) is this same Bot, with a voice and eyes, is decided when that stage opens.
