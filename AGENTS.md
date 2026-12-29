# AGENTS.md

For the AI agents that work here. How a person sets up, writes a change and sends it: [`CONTRIBUTING.md`](CONTRIBUTING.md),
whose rules on code and documents bind agents too.

## Project

Pluto is a native client for coding agents, on T3 Code's server: code, chat, design and orchestration, with every agent
that T3 drives. Native, frugal and private, in Rust, for Linux first. The owner uses it every day.

- **Desktop client**, on egui: `frozen/src/`. The client on uwui, the owner's UI framework, will replace it.
- **Its core**: `frozen/crates/pluto-core`, shared with the phone.
- **Android app**: `android/`, Kotlin and Compose over the core through `frozen/crates/pluto-ffi`.
- **Server**: `pluto-server`, T3 Code's latest stable release with a thin layer, in TypeScript, in a repository of its
  own, `~/Projects/pluto-server` (its `PLUTO.md`).
- **Tools**: `crates/`: agents' sessions recorded, a fake model, measures, a virtual keyboard, the durable write.

AI agents write it; the owner sets its direction. You remember nothing from earlier sessions: what is not in the
repository is lost.

## Where things are

- [`docs/PLAN.md`](docs/PLAN.md): what to do now. [`docs/plan/`](docs/plan/README.md): the milestones to come, a file each,
  and what was decided for them. Where one of them changes what an older document says, it is right.
- [`docs/rules/`](docs/rules/README.md): the rules in force, a page for each topic. `scripts/rules.py <path>` names the
  pages that concern a file: read them before you change it.
- [`docs/adr/`](docs/adr/README.md): history, but for the topics that have no page yet. Its table names, for each, the
  ADRs that rule: read them before you touch the topic. No ADR is added.
- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md): the parts and the flows. [`docs/debt.md`](docs/debt.md): what is known to
  fall short; search it before you report a fault.
- [`docs/uwui-needs.md`](docs/uwui-needs.md): before any change to what the client asks of its UI framework.
- To plan, or before a decision: [`docs/ROADMAP.md`](docs/ROADMAP.md), the direction, the quality bar with its budgets,
  what is still open.

The code and its checks are the truth. Where a document disagrees with them, follow the code and say so, unless the
document says that the rule is not built yet.

## Commands

```sh
nix develop                   # the toolchain and the checks' tools; `.#mobile` for Android
scripts/check.sh --fast       # before each commit; says what it skipped
scripts/check.sh              # every check, as CI; before a merge or a push to main
scripts/check.sh --apk        # Android too, in `.#mobile`: before a push that touches android/, pluto-ffi or pluto-core
scripts/fixture-server.sh     # a disposable server on :3999 with synthetic threads, to run the client against
cargo test --manifest-path frozen/Cargo.toml -p pluto-core <test>
```

The others (the frame bench, the measures, fuzzing, the icons) are in the README's
[*Development*](README.md#development).

## Never

- **Never run a real provider turn.** A message sent starts a session on the owner's accounts and spends their quota. Use
  the fixture, the fake model, recorded sessions. `scripts/record-session.sh` is the owner's alone.
- **Never touch the owner's data**: `~/.pluto`, `~/.t3`, the agents' own homes. Measure on a copy.
- **Never change the server's branch `pluto`,** which the owner's machine runs, **nor restart the live server.** Its next
  version is prepared in a worktree beside it.
- **Never change uwui or SlimeEngine,** unless the owner asks.

## Traps

- **`frozen/` is not frozen**: the name dates from another plan. It is a Cargo workspace of its own, with its own lock.
- **`target/release/pluto` in the main checkout is the client that the owner's shortcut starts.** Build it with
  `cargo build --release -j2 --manifest-path frozen/Cargo.toml`: more jobs are killed for lack of memory.
- **A change to `crates/pluto-recording`,** to what it depends on or to `scripts/fork-replay.sh` fails the check until
  `scripts/check.sh --fork` has replayed the recordings, on the owner's machine alone.

## Rules everywhere

- **Fixes only, for now**, but for [the chat, the Bot and the Library](docs/PLAN.md#the-chat-the-bot-and-the-library): neither client gains
  another feature during [the pause](docs/PLAN.md#current), unless the owner asks.
  What the owner cut ([ADR-0022](docs/adr/0022-the-triage-row-by-row.md),
  [the inventory](docs/parity/t3-v0.1.17.md#group-5-deliberately-cut-before-not-gaps)) stays cut.
- `pluto-core` never depends on egui, nor on any UI crate. The client never becomes a web view.
- The interface's thread never waits on the network or a disk.
- Nothing runs, polls or redraws in the client while there is nothing to do: no timer that wakes for nothing.
- The client's writes are atomic. The owner's database is copied before a migration.
- Pluto's own code never looks for, reads, logs or keeps another program's credentials; T3's usage readers run only for
  an agent that the owner allowed. Secrets are typed by the owner.
- Nothing leaves the machine of Pluto's own accord: no telemetry, no update check without consent. Two exceptions: an
  answer's safe images and link icons; the lists by which the server's browser blocks ads, asked of Brave.
- Each provider's terms are honoured: Pluto reaches it by its official CLI, by a sign-in that it offers to third-party
  applications, or by a key ([ADR-0020](docs/adr/0020-the-chat.md)). Its web services are never scraped.

## Done

- `scripts/check.sh` passes before a merge or a push to `main`, and the program was run and did what was expected.
- New behaviour has a test. The budgets that the change touches are measured and met, their figures in
  [`docs/measurements.md`](docs/measurements.md) and the roadmap. One missed becomes debt only by the owner's decision.
- The pages of rules, the PLAN and every other document that the change makes wrong are corrected in the same change, and
  reread as a newcomer would. What the owner decides that changes the plan is written into the PLAN; an idea outside it,
  into [`docs/ideas.md`](docs/ideas.md).
- The PLAN, `docs/ARCHITECTURE.md` and the build manifests are changed by one session at a time.

## Stop and ask

Before a decision that no page, plan or ADR covers; a new dependency; a request against the roadmap, a milestone's file,
a rule of this page, one marked `(owner)` or an ADR that still rules; a plan that turns out wrong; deleting or rewriting
much code.
