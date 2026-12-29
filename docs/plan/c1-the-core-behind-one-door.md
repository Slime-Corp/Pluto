# C1 The core behind one door

**Goal.** `pluto-core` reaches the network, the clock and its files through one place, so that the web replaces that
place and not its callers ([ADR-0132](../adr/0132-pluto-is-uwuis-first-program.md)). It lives in `crates/`.

**Shape.** Some 27 of the core's 122 files touch a socket, a file, the time or a thread. They move behind the door; the
rest becomes plain state that is given its inputs. The core's own whole-file write, which knows Linux and Android
alone, gives way to [`pluto-platform`'s](../adr/0066-the-durable-write-and-the-one-writer-lock.md). The egui client and
the phone follow in the same change: they keep working at each step.

**The dates are Pluto's own from here** ([the rule](../rules/independence.md)): a crate in the place of chrono, which `deny.toml`
refuses in `crates/`. It opens with a trial.

- **It computes from what it is given.** The door reads the zones and the clock.
- **What the callers do stays**: reminders and scheduled tasks refuse an hour that a change of clock skips; a snooze moves it
  later, and takes the first occurrence still ahead of a repeated one; a reminder keeps the zone that it was written in. One thing is
  corrected: a reminder or a task set for a repeated hour takes the earlier. Chrono's `earliest()` gives the later on Linux.
- **Where the zones come from**: the system's files on Linux and macOS; Android keeps them in one file of its own form; Windows has
  none, so the database goes with the program there, as data. The trial confirms the last two.

**The door is a crate apart**, since the core is to be a pure layer: it holds the sockets, with today's WebSocket library, the
files and the clock.

**First**, the notes of Stage B's audit are sorted. What is the core's or the phone's is checked, then corrected with
the test that failed first. What is an egui screen's becomes a test that the new client must pass.

**Also here.** The lines of `deny.toml` that refuse `pluto-core` go; it enters `dependency-direction.toml` as a pure
layer; `debt.md` is sorted; the page of rules of the core is written.

**Out of scope.** The other parts that Pluto writes itself; what the core tells its screens (C2); any new crate for the interface.

**Done when** the core builds for WebAssembly in CI; the direction check holds it pure; no other place opens a socket or
a file, or reads the time; chrono has left the three crates and its exception `frozen/deny.toml`; the egui client and the Android app pass their checks on it, and the owner has used both for
a week, in a trial build beside theirs, as [the rule](../rules/independence.md#the-proof) asks of the dates; the sorted notes leave none without a test or a written reason.
