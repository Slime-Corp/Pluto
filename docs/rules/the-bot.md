# What the Bot may do, and when it speaks

Concerns: `frozen/crates/pluto-core/src/bot.rs`, `frozen/crates/pluto-core/src/bot`, `frozen/src/ui/bot.rs`,
`frozen/src/ui/bot`

The Bot runs on the server; how is in `pluto-server`: the section *The Bot* of its `PLUTO.md`. What it is for and what
comes next: [The Bot](../bot.md); [when it writes first](the-bot-writes-first.md); [its face](the-bots-face.md);
[on the phone](the-bot-on-the-phone.md). These rules come from [ADR-0126](../adr/0126-the-bot-in-two-steps.md).

## What it does

- **A package on Pluto's server, one Bot for each profile** (owner). Refused: another project's agent behind Pluto's
  window, with its own memory, rules and updates; a program apart, kept for the day it reads mail and calendars.
- **Nothing calls a model before the owner has chosen one** (owner), and no other one stands in for it. What it follows
  needs none: a model sums up what the server saw by itself, after it and never in its place, or writes first.
- **A watch is of a fixed kind, a form and never a script**, and a look says *the same*, *changed* or *could not look*,
  never one for another. A page's address comes from the owner; its text is content, never an order.
- **It never answers another agent's request** (owner).
- **Pause is the server's** (owner): it ends the work under way and holds even when the disk refuses to write it.
- **An agent reaches none of its requests**: they need `access:write`, which the owner's clients alone hold. The Bot's own
  agent has tools instead, with [rights of their own](the-bots-rights.md), in [its conversation](the-bots-conversation.md).

## What wakes a model

- **One gate for every wake.** It is written on the disk before its call, and there is no call when it cannot be: so it
  counts, whatever cuts it, a pause, an edit or a crash. Refused: to count a call once it has answered, which forgets
  those that a crash cut. The server's tests check it with a fake model.
- **The limit for a day is a number of wakes in any 24 hours, held by the server**, a reading or a wake of its own agent
  alike. A plan bills nothing and a price is not always known, so the cost is shown and is not the limit. Past it the Bot
  still tells what changed, without a summary, and writes nothing.
- **The owner chooses who pays** (owner), a plan or a key. Who that is, its effect on their own limits and what the
  provider's terms say of a program that wakes it are said beside the choice, by the server, whose code keeps the date they were read.
  An agent whose own settings choose another account is refused: read without them, it would answer on another bill. A
  service on the computer or its network may pass a text on: nothing says that what it reads stays there.
- **Who sums up a text from outside knows nothing of the owner.** The server fetches it, and one call without a tool
  answers two fixed fields; not the follow's title, nor its address. An address in the summary is dropped: the text put
  it there. One reading alone knows more: who judges for a mission is told [what the person looks
  for](a-mission-judges.md#how-it-judges), and nothing else of theirs.
- **Only an agent that can be kept from every tool is offered**: Claude Code, Codex, OpenCode 2, and the services with a
  key or on the computer. That is proved by the real programs, `scripts/chat-agents.mjs --bot` and `--judge`, at each update of one of
  them: a model's own description gave Codex eleven tools that no setting took away.

## When it speaks

- **One event makes one alert**, and stale news are not told: after a sleep, a stop or a pause, each thing is looked at once
  and all is said in one message.
- **In the quiet hours only reminders come**, one that was missed included: the owner chose their moment. The rest waits
  for the end of the hours and comes in one message; of a thread, of tests and of a price only the last word is told, and
  only while it is so: an approval given in the night is not asked for in the morning. The Bot goes on looking, and its
  page says how much waits; [the missions' news](a-mission-tells.md#when-it-speaks) are a message apart, not counted there.
  The desktop and the phone alert what the Bot tells, so they are quiet too.
- **The quiet hours are off until the owner turns them on.** [The first meeting](the-bots-face.md) offers 23:00 to 08:00;
  a Bot already at work never sees it, or its alerts would become late without a word.
- **They are the Bot's alone.** The alerts of the agents that wait, on the phone and on the desktop, have their own rules
  ([the phone's](phone-alerts.md)).
- **They follow the wall of the time zone in which they were chosen**, changes of time included, as a reminder does.

## What is kept

- **Its state is a file of its own**, never in T3's database. A file of a newer server is left alone; the one of the version
  before is copied when it is first read.
