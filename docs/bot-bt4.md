# BT4: follow a goal across sources

Framed on 2026-12-31 with the owner, as BT3 ended. BT4 is the second of [the milestones after BT2](bot-missions.md#milestones-after-bt2):
a mission follows several lists, or pages of terms; it takes a private text or a list of what one has into account, keeps a shortlist
current, and goes on when the person changes what they want or the model that judges. It passes three of [the
cases](bot-missions.md#cases-to-pass): the flat, the competing plans, and the project, with a list of dependencies that the person supplies.

The rules, not built yet: [several lists](rules/a-mission-follows-several-lists.md), [the
shortlist](rules/a-mission-keeps-a-shortlist.md), [adverts that are one](rules/a-mission-unites-adverts.md), [pages of terms](rules/a-mission-follows-terms.md) and [how they are read](rules/a-mission-reads-terms.md), [private
texts](rules/a-mission-and-private-texts.md) and [what one has](rules/a-mission-and-what-one-has.md). They hold what the owner chose and refused, and why.

**Out of scope**: searching by itself, reports, checking an advisory against real versions ([BT5](bot-missions.md#milestones-after-bt2)); RSS and Atom
feeds; PDF and Word files; a table of chosen points; a model that compares two adverts ([the ideas](ideas.md)).

## In sessions

Nine, an estimate. The owner chose all of the server first, then the screens; refused: the flat first, down to the phone. So nothing
of BT4 is seen before session 7, and each session on the server is tried by hand on the made-up site and the fake model of
BT3 (`mission-site.ts` in the server). The owner's go covers all of BT4 and BT5: each session starts the
next one, and the fourth waits for the second and the third. BT5's first goes beside; its second waits for the sixth here, its eighth for the
ninth, and [the one that ends last starts it](bot-bt5.md) (owner, 2026-12-31). What is done is on the server's branch `bot-bt4`.

**What BT3 may still change.** It was tried on made-up lists and a fake model alone. The owner's two weeks on a list of theirs
may show verdicts, costs or lists that move this order: read what they found before session 1, and again before session 5.

1. **Several lists** (done, 2026-12-31). The file's version 2, items that belong to the mission, a health for each list, turns in which each list has its
   share, a list added, withdrawn and added again, one message that names what was not read. With it, the contract for several lists.
   *Done when* the trials *The busy and the quiet list*, *The blocked site* and *The old file and the old client* pass, each also with a restart after every step; BT3's trials pass
   unchanged on one list; files of version 1, whole, damaged, cut at each write and with only their copy, open in version 2 with the same items,
   verdicts, refusals and notices; the figures of [a mission's file](measurements.md#the-bot) are taken again with three lists.
2. **The shortlist** (done, 2026-12-31). What the person keeps, followed; dated rows; what is unanswered; notes; the marks of likeness, the items united
   and parted; the pages forgotten.
   *Done when* *Two sites*, *The kept flat*, *The twin* and *The new building* pass, and a year of three lists stays under the 100 MB of a mission, copy included.
3. **Terms, read and compared** (done on 2026-12-31, on the branch of these sessions). Rows under their headings, ticks as words, two versions compared, a rewritten page known for one. No model, no turn.
   *Done when*, on made-up pages of each shape met (a table, a grid of blocks, a list for each plan, hidden words, labels, icons without a
   name), each tick that its page gives words to is seen when it is turned, and the others are counted; sections and rows put in another order come to no change or to one that says that the row moved;
   and no page of 2 MB holds the server for more than the 377 ms of [a mission's list](measurements.md#the-bot). The six rows in ten are measured again:
   [they hold](measurements.md#the-bot).
4. **Terms, followed** (done, 2026-12-31). Their tables, the look an hour later, the call, the two dated sides, the message.
   *Done when* *The lost benefit*, *The redesign* and *The site that tries two pages* pass, with the same restarts, and a client of BT3 shows a mission of terms
   without a fault.
5. **The private text and the list of what one has** (done, 2027-01-01). The call that draws sentences, their agreement, the numbers in place of reasons, the names matched, the
   sides shown, the taking back.
   *Done when* *The private marker*, *The dependency list* and *Taken back* pass, and `scripts/chat-agents.mjs` shows that Claude Code, Codex,
   OpenCode 2 and a service with a key draw sentences without a tool, on the fake model.
6. **Other criteria, another model** (waits for the owner, who asked for a pause, 2027-01-01). The cost said, the choice, the earlier verdicts in view, the amount settled by the server, the refused ones offered, "Let it
   decide".
   *Done when* *The change of criteria* and *The other model* pass. The version 2 of the file and the contract are then compared with the five pages of rules
   before the clients are built on them. The contract leaves the `kind` of a mission open, [which BT5 needs](bot-bt5.md#what-sessions-2-and-8-must-read-again-first).
7. **The core and the desktop.** The form and the page of each kind, [below](#what-the-screens-show).
   *Done when* the desktop's tests draw each state, on a server of BT3 too, a mission of each kind is made, corrected and taken back by hand on the fixture server, and a page at
   rest asks for no frame.
8. **The phone.** The same.
   *Done when* `scripts/check.sh --apk` passes, and a mission begun on one device is changed on the other, offline included.
9. **The conversation, the trials and the end.** The Bot proposes a mission of several lists or of terms; its agent reads finds without anything private. Then
   the review that closes BT4.
   *Done when* the three cases pass whole, from an empty profile, with a restart and with the work picked up on the other device; `--rights` shows that no private
   sentence reaches the agent; a server put back, then forward again, keeps the missions.

The work of sessions 1 to 6 stays on a branch of its own: it enters `pluto-next` once the file's version 2 is frozen.

Then, by the owner, with a real model: a flat on two sites and two pages of plans for two weeks, each message marked useful, useless or late, and each pair united by the
Bot looked at.

### What the screens show

Drawn plainly, the same parts on both.

```text
Flat in Lyon                                  [Pause] [Change] [End]
Two lists every hour, last look 14:02, 6 readings of 20 in 24 hours
Not read since Tuesday: agency-b.example, it refuses

You keep (1)
  2 rooms, 45 m², 780 € on agency-a, 790 € on agency-c      [Not the same]
  Was 810 € until yesterday. The floor is not given. Your note: call on Monday
Suits (2)
  2 rooms, 41 m², 760 €. Looks like the one that you refused on Monday
To check (3)   Not judged yet (2)   Others (18)
This week: 1 cheaper, 2 new, 1 gone                         Journal
```

A mission of terms shows, for each page, when it was last read, then its changes: the heading, the row, both sides with their dates, and whether it was told.

## The trials of BT4

On made-up sites, a clock that is moved and the fake model, as [BT3's](bot-missions.md#the-trials-of-bt3).

- **The busy and the quiet list.** One has 150 items, the other 5: the quiet one is judged on the first day.
- **Two sites.** The same flat is on two lists, with the same reference: one line, both prices, told once, then a quiet line for the second. Two agencies with a
  "Ref. 12" for two flats: never united.
- **The blocked site.** One list refuses at the first look, another a week later: the mission starts and goes on, each message names the gap, and a good look at one
  clears nothing of the other.
- **The new building.** Two flats of one building, the same words, price and surface, a floor given on one alone: both show, marked, and both are told.
- **The kept flat.** Its price falls, it leaves, it comes back unchanged, then cheaper: each is told once, without a reading.
- **The twin.** A refused flat comes back on the other site, in other words: told within a day, marked. With the same reference: refused too, and the quiet line says so.
  Parted by the person, the second is told; so it is when the server parts them, its surface having come to differ.
- **The lost benefit.** One plan loses what another still has, at the same price: told with both sides dated. The same with a benefit that moves from a
  plan to a dearer one.
- **The redesign.** All the page is written anew with the same terms: no benefit is said lost. One is then taken away: it is to check, or told.
- **The site that tries two pages.** One visitor in two sees another price for ninety days: one message. A benefit is lost, comes back after ten days, or after sixty,
  and stays: its return is told, thirty days later at most.
- **The private marker.** A private sentence holds a marked word: it is in the calls that draw and judge, and in no other request, notice, alert, journal line, log or
  answer to the Bot's agent, though a listing asks for it. In a list of what one has, a version and a name that no item has are marked: they are in no call at all, nor anywhere but on that
  mission's page, in its file and in its copy.
- **The dependency list.** A list of 600 lines, an advisory that names one in its title, one on its page alone, one by another name, one that names a word like "read":
  each shown with both sides, or counted apart. A newer list finds an advisory that had left the page.
- **Taken back.** After a private text is taken back, and the mission ended, no byte of it is in the folder of the missions nor in the notices, but
  in a damaged file set aside, which is named. The same when the server stops at each step, and while a call is under way.
- **The change of criteria.** The amount rises: no call for what the server had put out by a sum that it is sure of and that is still over. A sentence is added for what comes alone:
  no reading, and the earlier verdicts say so. A refused flat is taken back by its tick alone.
- **The other model.** It judges what comes, and nothing else moves.
- **The old file and the old client.** A year-old mission of version 1 opens with its items and refusals; a client of BT3 shows a mission of two lists and breaks
  nothing in it. With session 7, a client of BT4 on a server of BT3 offers one list alone.

## What was measured for it

On 2026-12-31, by throwaway programs, none of which is kept, with the code of the server as BT3's session 6 left it.

- **Eight known pages of plans**, asked once each: 0.2 to 1.5 MB, all with their prices in the page. The words "included" and "not included" reach the text that the Bot reads
  on three; on the others they are in labels, titles or icons without a name.
- **Ticks turned one by one on six of them**, 1,287 in all: 81 seen by the words gone or new on the whole page, 414 by its lines taken without order, all by
  rows in their order. A prototype could show the right row to check for 1,246.
- **Four pages of plans, a public archive's copy each month for six months**: in most months a few lines move; one page was redesigned, and one went from dollars to euros and back,
  by the country of the reader.
- **A page that is another for some visitors**, computed: if half see it, waiting for two looks alike still gives a false message every six looks, for ever,
  unless the versions told of are remembered.
- **The file of a mission**, a year of [the measured list](measurements.md#the-bot): 100 MB, copy included, are reached in 634 days with one list, 210 with three, 130 with five. Without the pages of
  what was put out and left a month ago, a year takes 13.3 MB, not 28.8, and
  the copy as much: three lists for a year are then 80 MB, where a mission begins to warn.
- **Another amount**, on sixty made-up flats: all judged again, 9 readings and 24 pages for 6 flats that move; those alone, 3 readings.
- **A dependency list**, the server's own: after 30 days 28 % of its names are absent or have another version, after 90 days 51 %. Of the last hundred changed npm advisories, 29 concerned a
  public list of 855 names; their titles named 21 of these, their titles and descriptions all, with 58 others that did not concern it.

What was read of the field: published matching of two adverts for one home is right about 92 times in 100 when it says "the same" ([Bank of
Italy, 2018](https://www.bancaditalia.it/pubblicazioni/temi-discussione/2018/2018-1171/en_tema_1171.pdf)), on fields richer than a
card's words; models see poorly what is missing from a text ([AbsenceBench](https://arxiv.org/abs/2506.11440), 2025) and lose a quarter of a document over twenty
rewritings ([DELEGATE-52](https://arxiv.org/abs/2604.15597), April 2026). None was measured on what the Bot reads.

**Not known**: how good a real model's sentences from a private text are; how often strict proofs unite two adverts, or wrongly; how many sites show some visitors
another page; all of it on a modest machine. A look stops at 2 MiB, and one page of plans grew from 1.2 to 1.5 MB in three months.
