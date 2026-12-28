# C1 The core behind one door

**Goal.** `pluto-core` reaches the network, the clock and its files through one place, so that the web replaces that
place and not its callers ([ADR-0132](../adr/0132-pluto-is-uwuis-first-program.md)). It lives in `crates/`.

**Shape.** Some 27 of the core's 122 files touch a socket, a file, the time or a thread. They move behind the door; the
rest becomes plain state that is given its inputs. The core's own whole-file write, which knows Linux and Android
alone, gives way to [`pluto-platform`'s](../adr/0066-the-durable-write-and-the-one-writer-lock.md). The egui client and
the phone follow in the same change: they keep working at each step.

**First**, the notes of Stage B's audit are sorted. What is the core's or the phone's is checked, then corrected with
the test that failed first. What is an egui screen's becomes a test that the new client must pass.

**Also here.** The lines of `deny.toml` that refuse `pluto-core` go; it enters `dependency-direction.toml` as a pure
layer; `debt.md` is sorted; the page of rules of the core is written.

**Out of scope.** What the core tells its screens (C2); any new crate for the interface.

**Done when** the core builds for WebAssembly in CI; the direction check holds it pure; no other place opens a socket or
a file, or reads the time; the egui client and the Android app pass their checks on it, and the owner has used both for
a day; the sorted notes leave none without a test or a written reason.
