# The milestones to come, a file each

[`PLAN.md`](../PLAN.md) says what is being worked on. This folder holds one file for each milestone of Stage C, the
client on uwui: its goal, what is out of scope, and *done when*. A milestone's file is removed in the change that
marks it done: what stays true goes to the code's documentation and the pages of rules.

The owner chose what follows on 2026-12-28, at a design session that built nothing. Where a file here changes what an
ADR says, the file is right, and names the ADR.

## When

Stage C opens once uwui has its common base ([ADR-0132](../adr/0132-pluto-is-uwuis-first-program.md)). Until then the
pause holds ([ADR-0128](../adr/0128-the-pause-comes-after-the-bots-first-step.md)): none of these milestones starts
before, C1 included, since the owner's client and the phone stand on the core that it moves.

## The order

1. [C1, the core behind one door](c1-the-core-behind-one-door.md).
2. [C2, from the server to the screen](c2-from-the-server-to-the-screen.md): what changed reaches the screen, and only that.
3. [C3, T3's contract compared](c3-t3s-contract-compared.md).
4. [C4, the parity list](c4-the-parity-list.md), which the owner ticks.
5. [C5, the client the owner works in](c5-the-client-the-owner-works-in.md): the first threshold.
   Beside it, in the server's repository, [C5b, diagrams drawn by the server](c5b-diagrams-drawn-by-the-server.md).
6. [C6, the rest, and egui removed](c6-the-rest-and-egui-removed.md): the second threshold.
7. [C7, the Library drawn](c7-the-library.md), over what [is built before uwui](../library.md).
8. [C8, what the drawings add](c8-what-the-drawings-add.md): the profiles, the Dashboard, the capsule and the rest that Pluto
   never had.

The parts that Pluto writes itself come after, but for the dates: [below](#what-pluto-writes-itself-and-when).

C3 and C4 share no file with C2 and may run beside it. The Android app and the web follow, as ADR-0132 says.

Beside C1, the server's layer has a milestone of its own, in the server's repository: what Stage B's audit noted of it is
sorted and corrected there. It does not leave with egui, since the server stays.

Stage B's audit was stopped by the owner on 2026-12-28, after half an hour, and is not taken up again: the client that
it read is about to be replaced. Its notes are kept by the owner, outside this repository; C1 sorts them.

## What Pluto writes itself, and when

Decided by the owner on 2026-12-29: [what Pluto writes, and what proves it](../rules/independence.md). **Only the dates come before
the client on uwui.** The other parts enter it with today's library, behind a crate of Pluto's that shows none of its types. The
sizes are rough estimates in milestones, added to those planned; each part's trial corrects them.

| When | Part | Size |
|---|---|---|
| C1 | dates, in the place of chrono, which is no longer maintained | 1 to 4 |
| Beside C2 to C5 | [diagrams drawn by the server](c5b-diagrams-drawn-by-the-server.md) | 1 to 2 |
| After C8, beside the phone, and before the web client, since `alacritty_terminal` does not build for a browser | the terminal | 6 to 16 |
| Then, beside the phone and the web, which wait for none of them | Markdown, the phone's too | 4 to 8 |
| | the WebSocket, QR codes, the small parts | 3 to 6 |
| | the colours of code | 6 to 15 |
| | mathematics | 10 to 20 |
| Once uwui has them | JSON, base64, images | 1 to 3 |
| Last, if the owner still wants it | diagrams of our own | 12 to 35 for the six commonest kinds |

That is 32 to 74 milestones without the last line. The client that the owner works in comes 1 to 4 milestones later, a part of which was due: chrono had to
leave at C1 anyway.

Refused by the owner: nothing before the client, with the dates moved to jiff first, then written; and Markdown and the
WebSocket before it too, 6 to 15 milestones later, with new network code tried in the client of every day.

## Where the logic lives

- **`pluto-core` holds everything that is not drawing**: for each server a session, with its state, the drafts, the
  navigation and the preferences. It depends on no interface, neither egui nor uwui.
- **It says what changed**, by key (a thread, an item, a request), and who caused it, a person or an agent.
- **One crate holds the everyday screens**: the list, the conversation, the composer, the requests and the changes.
  They only show, and send back what the person did.
- **The settings, the pull requests with the issues, and the workflows** become crates once their ties with the rest go
  one way.
- **The heavy components** stay crates of their own on uwui's public API, without Pluto's state in them
  ([ADR-0098](../adr/0098-the-heavy-components-are-plutos-own-on-uwui.md)).
- **Three hosts**, the desktop, the phone and the web, each a thin program over the same core.

Refused: eight crates by domain from the start, since the domains call each other both ways today and would make one
cycle; and the screens carried over with their logic inside, which would be written a second time for the phone and the
web. Some 46,500 of the 267,600 lines of `frozen/src/ui/` draw nothing: that part moves to the core.

## The tree

- The crates of the harness left the tree on 2026-12-28. They are whole under the tag `archive/harness-2026-12-28`; the
  durable write alone stayed, in `crates/pluto-platform`.
- `pluto-core` leaves `frozen/` at C1, for `crates/`
  ([ADR-0053](../adr/0053-the-frozen-code-in-a-workspace-of-its-own.md) kept the root workspace from depending on it).
- C6 removes egui's package alone. `pluto-ffi` and the Android build stay in `frozen/` until that app moves to uwui.

Refused: the core moved during the pause, a risk for the client of every day that gives its owner nothing; and the
harness's crates kept until Stage C's end.

## The documents

- **[Pages of rules](../rules/README.md)**, `docs/rules/<topic>.md`: what holds today, in the present, each rule naming the
  check that holds it. Two were written during the pause, for what is worked on meanwhile: the checks, and following T3
  Code. The milestone that touches another topic writes its page from the
  [ADRs that still rule it](../adr/README.md#topics-without-a-page); C1 and C2 write the core's.
- **No new ADR.** Those written stay as they are, an archive. A decision is written on its topic's page, with what was
  refused; until the page exists, in the milestone's file or here.
- **[`specification.md`](../specification.md)** and the [inventory](../parity/t3-v0.1.17.md) leave when C4's list is
  written.
- **[`debt.md`](../debt.md)** is sorted at C1: what egui takes away with it, what binds the new client, what is paid.
- **[`ARCHITECTURE.md`](../ARCHITECTURE.md)** is written again part by part, as each part is made.

Refused: everything written again during the pause, since much would describe a client about to go; and nothing changed,
which left agents reading of a harness that no longer existed.
