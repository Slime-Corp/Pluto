# What a mission keeps, and its limits

Concerns: `frozen/crates/pluto-core/src/bot.rs`, `frozen/crates/pluto-core/src/bot`, `docs/bot-missions.md`

What a [mission](bot-missions.md) writes on the server's disk, who owns it, and what happens when it is damaged, too
large or read by another version. What it does with it: [how it reads a list](a-mission-reads-a-list.md), [how it
judges and tells](a-mission-judges-and-tells.md).

## Not built yet

All of it comes with [BT3's sessions](../bot-missions.md#bt3-in-sessions).

### Who owns what

- **A mission is an entity of its own**, beside the follows and the reminders, in a folder of the Bot's code. Refused:
  one more kind of follow, which has one source and one text; a scheduled task with an agent, which has tools, costs a
  call each time and keeps no list of what was decided.
- **One SQLite file for each mission** (owner, 2026-12-29), `bot/missions/<id>.sqlite`, by Node's own reader, which
  T3's server uses: no dependency. A stop leaves nothing half written, and to ask whether an item was ever seen takes
  no rewriting of a year of them. Refused by the owner: text files, eleven times the writing; one database for all,
  which one damage takes.
- **That file owns all that is the mission's**: what was asked and each version of it, its state, its limits, the
  model allowed, the pages' validators, the items, their dated excerpts, the verdicts, the person's corrections, the
  journal, and whether each report was told. Refused: what was asked in `bot.json` and what was found in the file. Two
  owners lose finds, or tell them twice.
- **`bot.json` keeps what is the Bot's**: the pause, the wakes counted by the gate, each with its mission, the sites
  that asked to wait, the notices. A mission's notice is of the kind `summary`, with each mission and report that it
  tells beside it. So BT3 raises no version there, and a server put back keeps its reminders.
- **What a look saw is written with what it means**, validators and items in one transaction: else a cut between the
  two would answer "not changed" for ever over an item that nobody saw.
- **A report is written untold, then the notice, then told.** After a stop, a report that a notice names already is
  marked; any other goes through a look again.

### When something is wrong

- **A damaged file concerns its mission alone.** It is set aside, never deleted, and the day's copy takes its place.
  The mission then stays paused until the person resumes it, and says what it lost: since the copy they may have ended
  it, or refused items, which may be told again. Without a copy it shows as unreadable, and can be erased.
- **The copy is made once a day, after the file was checked.** The check reads the file's structure: a letter changed
  inside a text passes.
- **A stop holds even when the disk refuses it**, until the server restarts, as the Bot's pause does; the person is
  told.
- **An answer that comes after a pause, an end or an erasure is dropped**, and counts at the gate.
- **To erase a mission takes the file, its copies, its notices and its lines of the Bot's journal.** Its wakes go on
  counting, without its name. A file is never made by opening it: a turn under way cannot bring back what was erased.
  An item erased leaves a mark without words, so that the next look does not find it anew, and the copy is made again.

### Versions

- **The file says its version.** An earlier one is copied, then changed in one transaction. One of a later server is
  left alone, and only that mission says it.
- **An earlier server ignores the folder.** The missions stand still there, and take up their work, with a look first,
  when the later one returns: never as if they had looked meanwhile.
- **An earlier client shows a mission's notice** with its title and its address, and nothing else of it.
- **The source is written beside each item and excerpt from the first version**, though BT3 has one: BT4 brings
  several.

### Limits

- **Twenty readings in 24 hours for a mission, at first** (owner), changed for each one, within [the Bot's own
  limit](the-bot.md#what-wakes-a-model). The form says how many the first look needs, and how many are left for the
  whole Bot.
- **Three months at first** (owner), another date being the person's to choose. It says so three days before, a
  gesture extends it, else it ends and stays readable. Refused by the owner: no end, where a forgotten one
  goes on spending.
- **The others are the server's**, each reached out loud:

  | What | At most | Then |
  |---|---|---|
  | Missions not ended | 20 | a new one is refused |
  | Time between two looks | 15 minutes to a week, an hour at first | |
  | Pages of a list at a look; items read | 5; 300 | it says that there is more |
  | Items' pages opened in 24 hours | 80, one at a time | the others wait, and say so |
  | Kept of a card; of an item's page | 500; 2,500 characters | cut, and marked |
  | Items given to the model at once, beside the question | 12,000 characters: 20 cards, or 4 with their pages | several calls |
  | The question; sentences to keep in mind | 1,000 characters; 20 of 200 | refused |
  | On the disk, copies included | 100 MB for one, 1 GB for all | warned at 80 %; then it looks no more, and says why |
  | Free space left | 1 GB | the same |

- **What a mission may not write, it does not do.** The follows and the reminders go on.
- **The clients are sent a line for each mission**; its items and its journal are asked for, 50 at a time.
