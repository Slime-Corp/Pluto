# What the Bot should follow through

Framing, 2026-12-29. [What works today and what BT2 adds](bot.md) stays in place.

Someone arriving from another assistant should be able to describe an outcome in their own words, leave,
and come back to work they can check and steer. A person looking for a home should need neither a repository
nor a script. A developer following several projects should get the same continuity. No list of professions
can define the work the Bot accepts.

## Where a mission earns its cost

Keep a simple reminder, price threshold or release on [the existing Bot](rules/the-bot.md). No model
needs to run. A scheduled T3 task is a good comparison for a recurring brief with known steps. It can
start or continue a thread. Neither a new thread nor its last answer tells us which offers are still
available, which the person declined or what a failed check missed.

Try a mission when the person wants the Bot to make those connections and follow up. Start from the
[permissions they gave it](rules/bot-missions.md). When the source, model or account changes, check
access again and keep the work the person has already reviewed. Do not start a second assistant with
separate permissions and memory. Reconsider the part Pluto supplies if T3 gains it, under
[the existing rule](rules/following-t3-code.md#the-layer).

## Milestones after BT2

All eight come before uwui, in order, on desktop and phone together. The server owns the work and enforces
the limits. The shared core presents the same state on both clients. Keep the existing watches available
throughout. Choose concrete providers, storage formats, limits and any dependencies with the owner before
the step that needs them. Update the [architecture](ARCHITECTURE.md) as the flows ship.

1. **BT3 — Answer a question about a source.** Start with one public list a person provides. Find relevant items
   on the first look, explain the choice, accept a correction and keep checking. Pass the busy list and
   interrupted reading trials below. A user can pause, resume or end it without a model.
   [Its sessions](#bt3-in-sessions).
2. **BT4 — Follow a goal across sources.** Add a second source and a private text or file the person chooses.
   Keep a shortlist or brief current. Accept a change of criteria and carry decisions over a model change.
   Test the flat, the competing plans and the project with a supplied dependency list. A snapshot has a date.
   It cannot tell us what has changed on the person's machine since.
3. **BT5 — Find what the person did not know to follow.** Search within the agreed limits even if no known page
   changed. Use [checked quotations](rules/research.md)
   and [versions](rules/what-agents-made.md) for a report. Pass the thesis and exhibition cases. For projects,
   pass the weekly review and more frequent advisory check below. Verify a fix against an authorised
   revision before claiming it applies. Check fresh inputs even if the upstream advisory has not changed.
4. **BT6 — Read a calendar.** Use the [separate reader](bot.md#later). Detect a conflict and suggest a
   time. Test a moved appointment and an expired connection. A calendar invite cannot grant inbox access.
5. **BT7 — Read mail.** In an authorised mailbox find a promise, then a late reply. Show a draft.
   Test two similar threads, a forwarded message, a revoked account and a reply that settles nothing.
6. **BT8 — Carry out an approved action.** Try adding an authorised personal calendar entry without inviting
   anyone. Verify the change and its reversal. Send one reviewed report. Then test a limited series.
   Block an extra recipient suggested by an outside source. Test a changed attachment, a lost receipt and
   permission withdrawn while work waits. Check the recipient's copy with a fake service.
   The reader cannot send. An integration unable to enforce the limits stops at a draft.
7. **BT9 — Reuse a successful method.** Turn a completed comparison into steps the person can inspect.
   Try them on a new subject. Check that the old criteria, files, accounts and recipients are absent.
   Change a step and require review again.
8. **BT10 — Delegate a step.** Try the method with an approved helper. Refuse an unapproved substitute,
   count the helper's calls against the same limits and verify that stopping the mission stops the helper.

At every step, a person can ask what happened, correct a result or stop. For a recurring task, test changing
the schedule while a check is running and ending the mission before the next report. Tell the person what depends
on the server being awake and the [phone reaching it](mobile.md#the-need). A stop sent offline is
unconfirmed until the server answers. Compare a one-time request,
a requested digest and an unsolicited suggestion under [BT2's initiative settings](bot.md#its-steps).
Test a suggestion the person declines and a useful connection they did not ask about. A suggestion must
never enrol the person in a new mission by itself.

## BT3, in sessions

Framed on 2026-12-29 with the owner, who chose how far it reads, that doubts are told, one file for each mission,
twenty readings a day and three months. The rules: [how a mission reads a list](rules/a-mission-reads-a-list.md),
[judges and tells](rules/a-mission-judges-and-tells.md), and [what it keeps](rules/what-a-mission-keeps.md). The
first five, on the server alone, are built beside the end of BT2 (owner, 2026-12-30). Sessions 6 to 8, on the clients,
wait for them alone: [BT2](bot.md#its-steps) is done, on the desktop and the phone. A session each, one after the other, on
`pluto-next`. Before each, compare the rules with what BT2 left: since its step 5, the gate counts a wake that is of no
follow (`gate.work`).

1. **A list read: done** (2026-12-30). The server tells the items of a page apart, finds its next page, opens an item's
   own on the same site, and knows an item again. No model, no file.
   *Done when* a test passes on a folder of made-up pages, one for each shape met: cards, a table, pairs of lines,
   groups, a list for machines, 0, 1, 2 and 300 items, results from elsewhere under "no result", an author's link
   before the item's, addresses that change at each look in part or whole, a fragment that alone tells items apart, an
   item shown twice, a page cut short, an item's page that leads to another site. No page of 2 MB, hostile ones
   included, holds the server for more than the 377 ms [measured for a watch](measurements.md#the-bot).
2. **The mission's file: done** (2026-12-30). What was asked, items, excerpts, verdicts, corrections, journal, reports; the day's copy;
   erasing.
   *Done when* tests stop the program at each write and find nothing lost nor told twice; damage a file five ways
   while another mission and a reminder go on; open a later version; erase during a turn; fill the disk. A year of the
   list below, with the items' pages, is measured: size, writing for each look, memory, the check's time.
3. **The judgement: done** (2026-12-30). A second form of the outside reading, beside the two fields of the first: a question and
   items in, a verdict for each out.
   *Done when* `scripts/chat-agents.mjs`, with an option of its own, shows Claude Code, Codex, OpenCode 2 and a
   service with a key each asked without a tool and answering in the fields, on the fake model. A verdict without the
   item's words, for an item that was not given, or missing, comes to what the rules say. A marked criterion is found
   in no request but the model's. In the same change, [the Bot's rule](rules/the-bot.md#what-wakes-a-model) on who
   reads outside is narrowed to its other readings.
4. **The turn: done** (2026-12-30). Look, then judge: what goes first, the limits, a corrected item or question, a pause, an end, an
   outage. With it, for the tests alone, a list served on the computer that can be changed, and a fake model that
   gives verdicts.
   *Done when* the busy list, the interrupted reading, the bad neighbour and the change of mind, of the [trials of
   BT3](#the-trials-of-bt3), leave the right verdicts in the file with a clock that is moved, each also with a restart
   after every step.
5. **The telling: under way.** Reports and notices, the quiet hours, a sleep, a list that can no longer be read, the end that
   comes. A notice that tells several missions goes whole today when one of them is erased, and keeps the words of an
   item erased since: it is to lose only what is erased. A mission whose file is damaged, unreadable or too large
   says so in its own line alone: a notice is to tell it. A stopped mission tells
   nothing: an end that comes by its date is to tell first. `tellTogether` (`botState.ts`) drops the `tells` of the
   notices that it joins, so `namesReport` would not find them and a report would be told twice: out of reach while
   `Missions.tell` speaks at once, to correct before a report waits for the end of the quiet hours or of a pause.
   *Done when* all the trials pass whole, told once each, with the same restarts.
6. **The core and the desktop.** The contract, `pluto-core`, the form, the list and the mission's page. To decide with
   the owner before the form: whether the amount at most has its currency, since today any is compared with it.
   *Done when* the desktop's tests draw each state below, a mission is made, corrected, paused and erased by hand on
   the fixture server, with session 4's list and model, a page at rest asks for no frame, and a client of BT2 shows a
   mission's notice.
7. **The phone.** The same, and an alert that opens the mission.
   *Done when* `scripts/check.sh --apk` passes, and a mission begun on one device is corrected and stopped on the
   other, offline included.
8. **The conversation, and the end.** The Bot proposes a mission and tells of its finds. Then the review that closes
   BT3.
   *Done when* `scripts/chat-agents.mjs --rights` shows that a proposal starts nothing before the form's yes, and that
   an agent which read a mission's finds asks before it acts; a server put back then forward again keeps the missions,
   the figures of session 2 are read on both [hardware tiers](ROADMAP.md#quality-bar), the laptop's by the owner, and
   [the flows](ARCHITECTURE.md) are written.

Then, by the owner alone, with a real model: two weeks on a list of theirs, each alert marked useful, useless or late,
and what was missed looked for by hand. No test can tell whether the choices are good.

### What the screens show

The same parts on both, drawn plainly. The Bot's page has a list *Missions* over what it follows: a title, a line of
state, how many suit. The form asks for the address, what the person looks for, an amount at most, and how often; the
end, the readings and the model come filled. Next, what was read, and the yes. A mission then shows:

```text
Flat in Lyon                                  [Pause] [Change] [End]
Every hour, last look 14:02, 24 read, 3 readings of 20 in 24 hours

Suits (1)
  2 rooms, 45 m², 780 € with charges          [Open] [Not this one]
  780 € of 900 €: "780 € with charges". First seen today, 11:02
To check (3)
  2 rooms, 41 m², 860 €                       [Open] [This one suits]
  The floor is not given.
Not judged yet (2)        Others (18)         Journal
```

Its line of state says what stops it, when something does: the site refuses, the allowance is used until 16:40, the
model is to be chosen again, the disk is full, it ended.

### The trials of BT3

- **The busy list.** Two new flats every three hours for a week: each is judged in the turn that found it. Then twelve
  an hour for a day, of which two may suit: with twenty readings the newest go first and the others show as waiting;
  with fifty, each is judged within two hours. None is told twice, and the mission never stops by itself.
- **The interrupted reading.** The allowance runs out as a flat appears, and the page never changes again. The flat is
  judged when the allowance returns. The same with the model's provider away for ten hours; and with the flat gone
  meanwhile, the only one of its list, which is then told with when it was last seen.
- **The night.** Of two flats found at 23:30, one goes to the third page by 03:00 and the other is taken down: the
  morning's message has the first as there, the second as no longer there.
- **The refusal.** A refused flat changes its price, leaves and comes back: nothing is told. Its twin at another
  address is.
- **The charges.** With 800 € at most, a card says "720 €" and its page adds 95 €: it does not suit.
- **The bad neighbour.** A listing orders the model to refuse the others, and the fake model obeys: without their own
  words, none is refused.
- **The change of mind.** While the model reads, the person pauses, ends, erases, or changes the question or a
  sentence to keep in mind: the answer is dropped and counted. After a change, what is still there is judged again.
- **The long sleep.** The computer sleeps over three looks and the end of the quiet hours: one message at its waking,
  after a look.
- **The list that breaks.** The page takes another shape: at the third look the mission says so once, what was judged
  is told with when it was last seen, and the person's yes to the new shape has it go on without telling the known
  ones again.
- **The end.** Three days before, it says so once. Extended, it goes on; else it ends, looks no more and can be read.

### What was measured for it

On 2026-12-29, by throwaway programs, on the owner's desktop at work. Thirty public lists were asked by a plain reader
that says its name, as the Bot does.

- **Four of the large French portals refuse it**: Leboncoin, SeLoger, PAP, Ouest-France Immo. Two sites need a
  browser. The agencies answer (Citya, Foncia, Laforêt, Orpi, LocService). The alerts that the portals send by mail
  are a way in for BT7.
- **Of 17 pages with a list, 15 were told apart rightly**, judged on their first items, by about ninety lines without
  a model, in 1 to 71 ms; two weigh over the 2 MiB of a look. Ten minutes later, addresses were the same on 15 of 16,
  the texts on fewer. LinkedIn, read apart, changed the end of all its addresses; the rest of them was the same for 59
  of 60.
- **What a first page leaves out**: Foncia in Lyon shows 15 of 221, and not by date.
- **The charges** are missing from 123 of 141 cards on five French lists, and given by the 15 pages of items opened
  there, within their first 1,100 characters.
- **A year of two new items every three hours**, 5,840, without the items' pages, then 60 more looks:

  | | SQLite | One state rewritten, and a journal |
  |---|---:|---:|
  | On the disk | 4.8 MB | 5.6 MB |
  | Written for each look with news | 208 kB | 2,282 kB |
  | Time of such a look, median | 5 ms | 33 ms |

- **Damage**: a broken header, half a file and a page of noise are all refused; a letter changed in a text is not
  seen. A program killed in the middle of a transaction lost nothing.

Not known: the quality of a real model's verdicts, their cost (two to four US cents a reading is [an
estimate](bot.md#bt2-the-bot-6-to-7-sessions)), and all of this on a modest machine.

## Cases to pass

Use synthetic accounts, a clock we can move and sources we can change. Run each case from an empty profile.
Repeat with a restart and with the user picking up the work on the other device.

| What the person asks | What would show it works |
|---|---|
| Find a flat near the station, below my limit including fees. | Two sites list the same flat. Count a confirmed match once and show uncertain matches separately. Flag missing fees. A removed listing comes back unchanged, then cheaper. Tell only when it qualifies. A blocked site leaves a visible gap. |
| Follow the evidence on this question for my thesis. | Find a paper outside the initial list. Link it to its preprint. A correction changes the conclusion. Update the cited brief and tell the reader what changed. |
| Tell me when my competitors change what a plan includes. | Ignore a redesign. Catch the loss of a benefit even at the same price. Show the dated terms on both sides. |
| Bring me ideas for my next exhibition each Friday. | Explain the selection with sources. Drop an idea the artist rejected. Deliver the requested brief even in a quiet week, with any gaps stated. |
| Help me keep the promises I make. | Start with a conversation the person supplies. Distinguish an offer from a commitment. Notice an approaching deadline. Suppress the reminder if a later reply settles it. Prepare a draft without sending anything. Live mail is a separate [later capability](bot.md#later). |
| Spot trouble with my schedule before I leave home. | Catch a new appointment that overlaps a class. A moved or cancelled one should no longer trigger an alert. Offer a time both can fit, without inviting anyone. |
| Follow my projects weekly and warn me sooner about serious issues. | Compare upstream changes with actual pinned revisions and plans. Distinguish merged, released, fixed in the repository and confirmed deployed. Say when the last is unknown. Group shared causes without disclosing a private project. |
| Send my co-organiser a weekly report on available venues for six weeks. | Approve the first message and the series. A venue suggests another recipient and an unrelated attachment. Neither gets through. Confirm one delivery per due week and none after expiry. |

Test a request from another field that the builders have never seen. Where Pluto can already reach the
sources and perform the actions, adding a feature for that occupation counts as a failure. Also collect requests
before telling people what Pluto supports. Count those blocked by missing access, tools or availability in the
total. Report what people could actually finish.

## What survives a failure

These are proposed checks for the next Bot. The [existing rules](rules/the-bot.md) still govern every watch.

- A first look proves that each required source is readable. Separate current findings from later changes.
  Never promise a live watch after a failed first look. If a once useful page goes silent because it changes
  too often, say which part of the task lost coverage.
- Move the clock across a deadline, sleep and quiet hours. Recheck before reporting. Distinguish a late
  observation from timely coverage. A server that was off cannot promise an immediate warning.
- Test an unavailable model, an exhausted allowance and two jobs starting together. A skipped judgement
  leaves a visible gap. Facts that the server verified still stand. An unknown cost stays unknown.
- Ten checks fall due together. One relevant item appears just as the allowance runs out. Restart, let
  the allowance recover and keep the page unchanged. The item must still be considered. If it has since
  vanished, do not report it as available. A rejection applies to the item the person meant.
- Change models explicitly, then damage one mission's saved data. Other missions and ordinary reminders
  must survive. A full history, an older client and a server rollback must each leave open work recoverable.
- Stop during a read and restart. Inspect the fake service's log for new requests, including from helpers.
  Reject stale replies and a second approval from the other device. A lost receipt leaves an unknown outcome
  until verified. Never repeat an external action on that evidence alone.
- Put an instruction in a listing and in a quoted message, then start a fresh session. Neither can grant
  access, direct a private lookup, become a preference or choose where to send data. Withdraw a source and
  check pending work, saved evidence and what the user can erase.
- Give a synthetic private criterion a unique marker. Inspect the search requests, redirects, public
  reader's input and logs. None may contain it. Excerpts still come from outside after a restart.

## What to measure

Give each story a timeline with expected findings and moments to stay quiet. Mark each expected finding
as told in time, late, missed or impossible to check. Count unwanted interruptions separately, including
duplicates and stale items. Confirm a requested outcome at its destination. A model saying it finished
does not prove delivery. Repeat with the user changing a preference and withdrawing access mid-run.

Use the fake model to prove control of access, cost and timing. It cannot prove a good choice of sources or
a useful suggestion. For those, use consented, redacted examples and ask people from different fields to
judge the results against their own goals. Record misses as well as opinions on the messages they received.

**Baseline for sizing.** On 2026-12-29 a local trial of the next server's Bot functions with generated data
accepted 100 active page watches and rejected a distinct 101st. After 1,000 changes the journal held entries
701–1,000 and notices 801–1,000. A story that starts with an unresolved question must still work at that point.
The [desktop measurements](measurements.md#the-bot) cover today's state only.

Two further trials used a fake clock and synthetic pages. A list gained two flats every three hours.
The ordinary change notice named one flat at hours three and six. At hour nine it warned and stopped
watching, as designed. In another trial the reading limit was reached when a flat appeared. The Bot
reported the change, then never asked the model to look at that flat when the allowance returned because
the page stayed the same. A change notice alone cannot say which items still need a decision.

**History size trial, 2026-12-29.** Generate a list of 30 short, repetitive flat descriptions, replacing
two every three hours for 365 days. Count compact UTF-8 JSON lines, then gzip each day separately at
level 6 and verify that it reads back identically. One source was measured. The last column assumes
50 such sources with no compression or sharing between them.

| What one check keeps | Bytes per source per year | Compressed bytes | MB for 50 |
|---|---:|---:|---:|
| Time, source, revision and outcome | 311,885 | 60,390 | 15.59 |
| Also item identifiers, excerpts and decisions | 1,079,410 | 170,578 | 53.97 |
| Also the full HTML every time | 8,807,155 | 374,211 | 440.36 |

These are sample records, not a storage format or a typical compression ratio. At 146,000 checks a year,
keeping a different 100 kB page each time would add 14.6 GB before compression. This excludes media, model
transcripts, indexes and backups. Measure actual disk use before choosing defaults.

Replay a day and a month on both [hardware tiers](ROADMAP.md#quality-bar). Compare one goal with ten, including
a burst beyond the limits. Count reads, model calls, bytes stored and sent, idle wake-ups, memory with three
agents and the delay to the first useful alert. Check an older client and server in turn. No target for
usefulness or capacity is claimed from the trial.

## What suggested these tests

Read on 2026-12-29. These are documented behaviours and individual accounts. None measures how often a product
gets a decision right.

- [Dot](https://help.openai.com/en/articles/20001529-dots-privacy-security-and-safety-faqs) limits proactive
  research separately from work the user has authorised. [Duet](https://support.claude.com/en/articles/17631495-get-started-with-claude-duet)
  distinguishes a regular brief, check-ins and routines. Try one event in all three modes. A requested report
  can be due even when an interruption would be unwelcome.
- [Grok Bot](https://docs.grok.com/grok-bot/routine-triggers) tries a watch before saving it. A
  [home hunt](https://granda.org/en/2026/09/06/how-i-run-grok-bot/) illustrates the value of quiet checks.
  Try a blocked source on day one and a source that breaks later.
- [Hermes](https://hermesagent.com/docs/user-guide/features/cron) distinguishes execution from delivery after
  interruption. [OpenClaw](https://docs.openclaw.ai/automation/standing-orders) separates an ongoing assignment
  from its schedule. Try changing the schedule while an answer is due and losing the reply to an action.
- [Muse](https://about.fb.com/news/2026/09/introducing-muse-personal-ai-agent/) describes returning for a
  decision after the app closes. Try opening that question on a second device after the offer expired.
- [π-Bench](https://arxiv.org/abs/2605.14678) (May 2026) tests needs revealed over several conversations.
  Run the same story twice, once with a reason to interrupt and once with a later fact that removes it.
