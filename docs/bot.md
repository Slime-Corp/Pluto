# The Bot

One agent that never closes: it follows the owner's threads, watches things for them, reminds, and later talks with
them. **BT1 is built**: on the server in `apps/server/src/bot/` (its `PLUTO.md`, *The Bot*), in the desktop client in
`frozen/src/ui/bot/` and `pluto-core`'s `bot.rs`. BT2 is under way: [its steps](#its-steps). What a change must respect:
the rules of [what it may do](rules/the-bot.md),
of [its rights](rules/the-bots-rights.md) and of [its conversation](rules/the-bots-conversation.md). There is one Bot for each [profile](adr/0123-a-profile-is-a-server-of-its-own.md).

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
- **How.** [When it writes first](rules/the-bot-writes-first.md), in the rules. Besides:
  - **Wakes have a thread of their own**, hidden, on the model chosen for them, which goes with them: what woke it, what it read and
    what it cost stay under its message and in the journal. The conversation receives the result, or nothing.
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
4. **The conversation: done.** One history on the screen, short sessions behind it; a page, a thread or a reminder asked for in
   words; the memory read and written; a pause that ends an answer. How: [the conversation](rules/the-bots-conversation.md);
   what it costs: [the figures](measurements.md#the-bot).
5. **It writes first: done.** The three levels; under a message, what woke it, what it read and what it cost; "Fewer like this"
   under an idea. How: [when it writes first](rules/the-bot-writes-first.md); what it costs: [the figures](measurements.md#the-bot).
   Left: how a real model chooses between a message and silence.
6. **Its face: done.** A name, one of eight colours, eyes that say how it is; the first meeting of a Bot that was never used,
   which offers the quiet hours of 23:00 to 08:00 and chooses no model. How: [its face](rules/the-bots-face.md).
   Drawn and left for uwui: the wink under the pointer, the look that follows what is typed, the face behind the composer.
7. **The phone: under way.** The conversation, what it follows, its settings, a page shared to it, its notices as alerts.
   Done when, on an emulator, with a disposable server, a fake model and a push service of the bench's own:
   - with the app stopped, a page that changed, a reminder, an idea and what the Bot asks each ring once, under its name.
     Nothing rings for what was read before the alert left, for what the quiet hours keep, nor twice for a thread that rings
     by itself. The locked screen says nothing of what;
   - what it asks can be refused from the notification, and agreed to in the app alone. Answered elsewhere, the
     notification goes;
   - an answer typed under a message that it wrote asks `BotConversation.beforeMessage` first, as a message from a client does: a
     pause refuses it in the Bot's words, and a new session begins when one is due;
   - the menu has the Bot, under its name, with what is not read. Its page has what it said and asks, what it follows and its
     journal. A follow is added, edited, looked at and removed there, and the Bot paused. A yes is taken only 0.6 seconds after
     what it is for is on the screen, whole;
   - its conversation opens as a thread does. A message that it wrote by itself says why, and takes "Fewer like this";
   - its name, its colour, its quiet hours, the projects entrusted to it, its model with who pays, when it writes first and its
     limit are set there, and only what changed is sent. A Bot never used begins with the first meeting;
   - a page shared to Pluto from another application opens the form with its address and its title, and is followed once saved;
   - an older server shows no Bot. Without a connection, what it last said can be read, and nothing can be sent.

## Later

Mail and calendar, read by a program apart, under a user of its own, which cannot send. Whether the assistant on the
screen ([Stage D](on-screen.md)) is this same Bot, with a voice and eyes, is decided when that stage opens.
