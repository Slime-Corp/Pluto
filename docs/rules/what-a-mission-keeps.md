# What a mission keeps, and its limits

Concerns: `frozen/crates/pluto-core/src/bot.rs`, `frozen/crates/pluto-core/src/bot`, `docs/bot-missions.md`

What a [mission](bot-missions.md) writes on the server's disk, who owns it, and what happens when it is damaged, too
large or read by another version. What it does with it: [how it reads a list](a-mission-reads-a-list.md), [how it
judges and tells](a-mission-judges-and-tells.md).

How the server does it: *The file of a mission* in `pluto-server`'s `PLUTO.md`. Nothing calls it before [BT3's fourth
session](../bot-missions.md#bt3-in-sessions).

## Who owns what

- **A mission is an entity of its own**, beside the follows and the reminders. Refused: one more kind of follow, which
  has one source and one text; a scheduled task with an agent, which has tools, costs a call each time and keeps no
  list of what was decided.
- **One SQLite file for each mission** (owner, 2026-12-29), `bot/missions/<id>.sqlite`, by Node's own reader, which
  T3's server uses: no dependency. A stop leaves nothing half written, and to ask whether an item was ever seen takes
  no rewriting of a year of them. Refused by the owner: text files, eleven times the writing; one database for all,
  which one damage takes.
- **That file owns all that is the mission's**, from each version of what was asked to whether each report was told.
  Refused: what was asked in the Bot's own file, what was found in this one. Two owners lose finds, or tell them
  twice.
- **The Bot's own file keeps what is the Bot's**: the wakes, the sites that asked to wait, the notices, each with the
  missions and reports that it tells. BT3 raises no version there: a server put back keeps its reminders.
- **What a look saw is written with what it means**, validators and items in one transaction: else a cut between the
  two would answer "not changed" for ever over an item that nobody saw.
- **A report is written untold, then the notice, then told.** After a stop, a report that a notice names already is
  marked; any other goes through a look again.
- **The source is written beside each item and excerpt**, though BT3 has one: BT4 brings several.

## When something is wrong

- **A damaged file concerns its mission alone.** It is set aside, never deleted, and the day's copy takes its place.
  The mission then stays paused until the person resumes it, and says what it lost: since the copy they may have ended
  it, or refused items, which may be told again. Without a good copy it shows as unreadable, and can be erased.
- **The copy is made once a day, and checked before it takes the place of the last one.** A letter changed inside a text
  passes.
- **A stop holds even when the disk refuses it**, until the server restarts; the person is told.
- **An answer that comes after a pause, an end or an erasure is dropped**: each closes the turn in which the mission
  looks and judges.
- **To erase a mission takes the file, its copies, its notices and its lines of the Bot's journal.** Its wakes go on
  counting, without its name. A file is never made by opening it: a turn under way cannot bring back what was erased.
  An item erased leaves a mark without words, so that no look finds it anew; the file and its copy are written again.
  What a notice said of it stays, and so may a damaged file set aside, which is named.

## Versions

- **The file says its version.** One of a later server is left alone, and only that mission says it.
- **An earlier server ignores the folder**, and the missions stand still there.

## Limits

Each is the server's, and is reached out loud. **What a mission may not write, it does not do**; the follows and the
reminders go on.

| What | At most | Then |
|---|---|---|
| Missions not ended | 20 | a new one is refused |
| Time between two looks | 15 minutes to a week | refused |
| The question; sentences to keep in mind | 1,000 characters; 20 of 200 | refused |
| On the disk, copies included | 100 MB for one, 1 GB for all | warned at 80 %; then it looks no more, and says why |
| Free space left | 1 GB | the same |
| Pages of a list at a look; items read | 5; 300 | it says that there is more |
| Kept of a card; of an item's page | 500; 2,500 characters | cut, and marked |
| Items given to a model at once | 12,000 characters; 20 cards, or 4 when one has its page | the others wait |

- **Twenty readings in 24 hours for a mission, at first** (owner), changed for each one, within [the Bot's
  own](the-bot.md#what-wakes-a-model). Each is counted before its call, so one whose answer is dropped counts too.
- **Three months at first** (owner), another date being the person's to choose. Refused by the owner: no end, where a
  forgotten one goes on spending.

## Not built yet

With [BT3's next sessions](../bot-missions.md#bt3-in-sessions):

- **The form says how many readings the first look needs**, and how many are left for the whole Bot.
- **At most 80 items' pages opened in 24 hours**, one at a time. The others wait, and say so.
- **Three days before its end it says so**; a gesture extends it, else it ends and stays readable.
- **A mission left by an earlier server takes up its work with a look first**, never as if it had looked meanwhile.
- **The clients are sent a line for each mission**; its items and its journal are asked for, 50 at a time. An earlier
  one shows a mission's notice alone.
- **A file of an earlier version is copied, then changed in one transaction.** Version 1 changes freely until a person
  can make a mission.
