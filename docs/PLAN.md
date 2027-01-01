# Plan

What is being worked on now, in one page. Direction beyond this stage is in [`ROADMAP.md`](ROADMAP.md); the milestones to
come are in [`plan/`](plan/README.md), a file each; the rules in force are in [`rules/`](rules/README.md). A *stage* is a
step of the roadmap; a *milestone* is a small, verifiable step of a stage, which ends as
[`AGENTS.md`](../AGENTS.md#done) says.

## Current

- **The chat, the Bot and the Library are built now, before uwui** (owner, 2026-12-28), on today's clients:
  [below](#the-chat-the-bot-and-the-library).
- **The pause holds for the rest** ([ADR-0128](adr/0128-the-pause-comes-after-the-bots-first-step.md)). The desktop client
  and the Android app take fixes only, and what the owner asks. The server follows T3's stable releases, about once a
  month.
- **What ends it**: uwui's common base. [Stage C](plan/README.md) then opens, with C1.
- **Stage B is closed without its audit**: the owner stopped it on 2026-12-28
  ([why](plan/README.md#the-order)).
- **The owner's server is T3 v0.1.17 with Pluto's additions**, since 2026-12-27: the branch `pluto`, worktree
  `~/Projects/pluto-server`. The earlier one is kept as `pluto-0.1.0`. The next changes are prepared on
  [`pluto-next`](#the-chat-the-bot-and-the-library). All have a private copy on GitHub.
- **The owner uses `main`'s client every day.** After each lot, once CI is green, `target/release/pluto` in the main
  checkout is replaced by a fresh release build.
- **The owner's steps**, which no agent can take: turn on GitHub's private vulnerability reporting; turn Grok Build on
  and sign in to it; give the database's space back (A3); switch the server to `pluto-next`, then live a week with
  [the phone's alerts](mobile.md#checked-by-hand); read [a mission's figures](measurements.md#the-bot) on the laptop, half
  a minute in a checkout of `pluto-next`: `node apps/server/scripts/measure-mission.ts`.

## The chat, the Bot and the Library

- **Why now.** uwui is not ready, and the owner wants them before it. What decides is on the server and in `pluto-core`,
  which uwui keeps. The screens are drawn plainly, since they will be drawn again.
- **Five sessions at once**, each on its own list, one milestone after the other (but BT5's first session, beside BT4), designed in its own document:
  - **The chat**: CH1 to CH5, done ([The chat](chat.md#milestones)). This list is finished; what follows is
    [below](#the-chat-beyond-ch5).
  - **The Bot**: BT2, done in [seven steps](bot.md#its-steps), on the desktop and the phone. What follows is
    [below](#the-bot-beyond-bt2). PH3, alerts that arrive on the phone, the Bot's included, is built and waits for
    [a week on the owner's](mobile.md#checked-by-hand).
  - **The Library**, in three ([The Library](library.md#milestones)): LB1, the kinds and the sheet (done), LB3, images
    (done), then LB5, looks, directions and "Build it" (done); and LB2, the versions, the export, the list of what was
    made and the comments on it (done); LB4, the spreadsheets, 3D objects and videos (done), LB6, local plugins and
    Blender for 3D objects, prints, renders and a window (done, [rules](rules/local-plugins.md)), LB7, Blender's
    videos, sound in videos and the Audio kind (done, [rules](rules/sounds-and-videos.md)), LB8, Word and PowerPoint
    files, whose pages the computer's OnlyOffice draws (done, [rules](rules/office-files.md)), and LB9, documents and
    research reports set as PDFs by the computer's Typst (done, [rules](rules/local-plugins.md)).
- **They share** `pluto-core`, the Android app and the server's layer. Each works in worktrees of its own, on both
  repositories, takes `main` in before it merges, and writes to the other before it changes a contract that another uses.
  None touches the server's branch `pluto`: all merge into `pluto-next`, which the owner's machine takes when they
  switch it. A new library in the core or in a client waits for the owner's word
  ([what Pluto writes itself](rules/independence.md)).
- **Next, once these are done** (owner, 2026-12-29): what is under the screens of
  [what the drawings add](plan/c8-what-the-drawings-add.md) (profiles, the Dashboard's figures, several models in a chat,
  chats locked, tasks started by an event), on the server and in `pluto-core`, still before uwui.
- **Refused by the owner that day**: also building the large screens that wait for uwui
  ([the list](chat.md#what-waits)); the computer alone, without the phone.

## The chat beyond CH5

**CH6 through CH8 follow CH5 before uwui**, on desktop and phone together (owner, 2026-12-29),
[framed](chat-beyond.md#milestones-after-ch5). CH6 is done: clean-up, guided setup, optional honest usage, the choice of a search
engine, `Deep research`. CH7 is done: scanned PDFs, the search in documents, and sound and video as text with its times,
one heavy job at a time. CH8 has one session left: the bidirectional `ChatGuard` is done, and four connectors that only read: the owner's notes, their Zotero
library, the feeds that they follow and GitHub ([rules](rules/connectors.md)). The last, which waits for the owner's word (a pause, 2027-01-01), is [a token for
GitHub](rules/connectors-on-the-web.md#not-built-yet) that sees the private repositories that the owner chooses (owner, 2027-01-01).
A one-day voice trial runs separately; rich Canvas editing, duplex voice and bulk history import stay deferred;
multi-model compare and true at-rest encrypted locked chats stay unified in [C8](plan/c8-what-the-drawings-add.md).

## The Bot beyond BT2

**BT3 to BT5, then BT8 to BT10, follow BT2 before uwui**, on desktop and phone together (owner, 2026-12-29). BT6 and BT7, the
calendar and mail, are [set aside](ideas.md) (owner, 2026-12-31).
[Framed, BT3 done](bot-missions.md#milestones-after-bt2). First a question about one source, then several
sources and chosen files, then discovery and reports. The project watch is one test of BT5.
Approved deliveries, reusable methods and delegation follow, under [the mission rules](rules/bot-missions.md).
BT3 is done, in [eight sessions](bot-missions.md#bt3-in-sessions) (2026-12-31). BT4 is framed, in [nine
sessions](bot-bt4.md#in-sessions), all of the server first (owner, 2026-12-31). Sessions 1 to 5, several lists, the
shortlist, the terms read then followed, the private text and the list of what one has, are done, on the server's branch `bot-bt4`. Then a pause, which the owner asked for (2027-01-01): the sixth waits for their word. Their go covers BT4 and BT5, where each session starts the next one (owner, 2026-12-31).
BT5 is framed, in [eleven sessions](bot-bt5.md#in-sessions), all of the server first too (owner, 2026-12-31). Its first
is done, beside BT4, on the server's branch `bot-bt5`, [measured on real searches](bot-bt5.md#what-was-measured-for-it); the second waits for BT4's sixth, which starts it, the eighth for the seventh and for BT4's ninth; whichever ends last starts it. No decision of the owner's is missing.

## Open milestones

### A3 — The switch, its end

- **Left.** The database's space, given back with the server stopped (`pluto-server doctor --fix`; T3's "Reclaim" cannot
  do it here), then its size read again: about 12 of its 18 GiB are an event log the new server prunes
  ([the figures](measurements.md#what-fills-the-database)).
- **The way back**, until then: the copy of the earlier data is `~/.pluto-before-0.1.17`, the script
  `~/pluto-passage/retour-arriere.sh`. **The old server does not refuse a migrated database**: it opens it and writes in
  it, so the copy is restored first.
- **Done when.** The owner has worked a day on it, on the desktop and on the phone.

### A4 — The next update

- **Goal.** T3's next stable release is taken by a procedure any agent can follow.
- **Delivers.** The procedure in the server's `PLUTO.md`, corrected by its first use; the additions T3 has gained
  meanwhile dropped.
- **Measured.** The time it takes, and the conflicts it meets.

## After uwui

Designed, and waiting for the client on uwui: the rest of the phone ([PH2, PH4 and PH5](mobile.md)) and the
large screens of the chat ([the list](chat.md#what-waits)). Their order is the owner's, asked when that work opens.

## Ideas

In [`ideas.md`](ideas.md): what is outside the current work.

## Known debt

In [`debt.md`](debt.md), each item with why it stays and what follows it.
