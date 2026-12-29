# Contributing to Pluto

Pluto is one place to work with every model and every coding agent, native, frugal and private
([README](README.md)). This page says how to set up, where to start, and how a contribution is
accepted. Security issues go privately, as [`SECURITY.md`](SECURITY.md) says, never in a public
issue.

## The repository's two halves

- **`frozen/` holds the clients**: the egui desktop client, the shared core `pluto-core`, and the
  Android app's Rust core `pluto-ffi`, a workspace of its own. Its name dates from when it was
  frozen; it no longer is.
- **The root** is the workspace of `crates/`: the tools (the fake model, the recordings, the
  measures, a virtual keyboard) and the durable write.
- `android/` is the Android app, in Kotlin; `assets/` holds the fonts, icons and logo; `docs/`
  holds what the code cannot say (below); `scripts/` the checks and the measurements.

## Setting up

With [Nix](https://nixos.org/download/) and flakes, one command gives every tool the checks use:

```sh
nix develop                # the Rust toolchain, cargo-deny, lychee, the libraries eframe loads
nix develop .#mobile       # the same, with the Android SDK and NDK, Gradle and cargo-ndk
```

Without Nix, `rustup toolchain install`, run in the repository, installs with
[rustup](https://rustup.rs/) the toolchain `rust-toolchain.toml` names. That is enough to build and test the root workspace;
`scripts/check.sh` also needs [cargo-deny](https://github.com/EmbarkStudios/cargo-deny),
[lychee](https://github.com/lycheeverse/lychee) and Python 3.11 or later, and the frozen client
needs the Vulkan, Wayland and X11 libraries the flake lists.

## The commands

```sh
scripts/check.sh --fast                   # before each commit; it says what it skipped
scripts/check.sh                          # every check CI runs, before a merge or a push to main; its head lists them
scripts/check.sh --apk                    # the Android app too, in `nix develop .#mobile`
scripts/rules.py <path>                   # the pages of rules that concern a file
cargo test -p pluto-fake-model            # one crate of the root workspace
cargo test --manifest-path frozen/Cargo.toml -p pluto-core   # one crate of the frozen code
cargo run --release --manifest-path frozen/Cargo.toml -- --server URL   # the desktop client
```

Both workspaces build into the one `target/` folder at the root. Builds of the frozen client are
heavy: on a machine with little memory, give cargo `-j2`.

A debug build keeps only the debug information that a backtrace needs. To read variables in a
debugger, build with `cargo build --profile debugging`, into `target/debugging`.

CI runs `scripts/check.sh` on every push and pull request; builds and tests on Windows and macOS
the root workspace's crates that do not need Linux (the fake model and
`pluto-platform`); and builds the
Android app when a change reaches it ([the rules](docs/rules/checks.md)). A pull request passes when
all of it does.

## Where to start

1. [`docs/PLAN.md`](docs/PLAN.md): what is being worked on now. But for the chat, the Bot and the Library, the two
   clients take fixes only until the common base of uwui, the maintainer's UI framework, is ready, unless the maintainer asks.
2. [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md): the parts and how they fit.
3. [`docs/rules/`](docs/rules/README.md): the rules in force, a page for each topic; for a topic
   without a page, [the older decisions](docs/adr/README.md#topics-without-a-page) that rule
   meanwhile. Never undo one of them in passing: propose the change instead.
4. [`docs/plan/`](docs/plan/README.md): the milestones to come, and what was decided for them.
5. [`AGENTS.md`](AGENTS.md): the same for coding agents, with what must hold in every file.

A change that is not in the current work starts as an issue; the maintainer decides whether it enters
the plan. A coding agent that works for the maintainer writes the idea in
[`docs/ideas.md`](docs/ideas.md) instead.

## The fake model

Pluto's checks never call a real model: they run `pluto-fake-model`, which streams scripted answers
over Anthropic's, OpenAI's and Ollama's APIs and counts what it receives.

```sh
cargo run --release -p pluto-fake-model -- --script crates/pluto-fake-model/scripts/workload.json
```

It listens on `127.0.0.1:11435` and prints the address it serves. Point a client's model endpoint
there; a prompt that holds `[turn N]` plays turn N of the script. Its options are at the head of
[`src/bin/pluto-fake-model.rs`](crates/pluto-fake-model/src/bin/pluto-fake-model.rs), the script's
format in [`src/script.rs`](crates/pluto-fake-model/src/script.rs).

## Adding an agent

Agents are driven by the server, not by this repository. One T3 Code already drives needs only its
name and its logo in the client. One it does not is a package of `pluto-server`, whose `PLUTO.md`
says how; propose it to T3 Code first.

## The rules a change follows

The checks enforce what they can; the review reads for the rest. Those on one topic, with their reasons, are on the
[pages of rules](docs/rules/README.md), and what must hold in every file is in [`AGENTS.md`](AGENTS.md#rules-everywhere).
The word *owner* there means Pluto's maintainer, who decides its direction.

**Code**

- In `crates/`: no `unwrap` or `expect` outside tests, public items documented, `unsafe` only where a crate declares it.
  Everywhere, each `unsafe` block has its `// SAFETY:` comment
  ([ADR-0054](docs/adr/0054-the-root-workspaces-rules.md)). A new crate enters its layer in `dependency-direction.toml`;
  it depends only on its own layer or a lower one.
- In `crates/`, a whole file is written by `pluto_platform::durable::write_durably` alone; clippy refuses the other ways
  ([ADR-0066](docs/adr/0066-the-durable-write-and-the-one-writer-lock.md)). In the clients too, a write is atomic.
- Every reader of outside input (a file, the protocol, a program's output) is fuzzed: a target in `frozen/fuzz/`, its
  regressions replayed by the crate's tests.
- No abstraction without a second use today, or a benefit that a page of rules or an ADR that still rules names. Nothing
  of the standard library written again without a measurement.
- Search for a helper before writing one: there is one way to do a thing.
- It reads plainly to a newcomer: names that say what things are, one job per function, comments that say why, not what.
  No commented-out code, no dead code, no unused parameter.
- Every changed line serves the change. Report what else you find, or send it apart.

**Tests**

- A bug is fixed with the test that failed first; a new behaviour has its test.
- Edge cases are tested: empty, huge, malformed, concurrent, interrupted, offline, a server that drops.
- A check is never weakened to make it pass (a skipped test, a raised budget, a silenced lint): ask first.
- No test starts a session with a real provider, nor reads a real person's data: use the
  [fixture](README.md#development), the [fake model](#the-fake-model) and the recorded sessions.
- Run the program and look at what you changed. Say in the pull request what you could not verify.

**Dependencies**

- A new one needs a reason, an alternative weighed and a license that `deny.toml` accepts; ask in an issue first. Copied
  code, assets and fonts are listed in [`NOTICE.md`](NOTICE.md) with their source and license.

**Documents**

- They describe the code as it is now, limits and debt included: wrong documentation is worse than none. A change that
  leaves a document wrong is not finished.
- Everything in the repository is in English, in plain words and short sentences. A coined term is explained
  where it is used. Nothing refers to a conversation that the reader cannot see.
- Each fact has one home, and the others link to it: a contract, a limit or a figure in the code's documentation; a rule
  and what was refused on its topic's page; a flow across parts in `docs/ARCHITECTURE.md`; the status in `docs/PLAN.md`;
  what falls short in [`docs/debt.md`](docs/debt.md); an idea in [`docs/ideas.md`](docs/ideas.md).
- A decision that a newcomer would question goes on its topic's page, with what was refused. No ADR is added.
- A change that users see adds a fragment to [`changelog.d/`](changelog.d/README.md).

**Commits**

- One logical change each, in English, the subject in the imperative.
- No personal data: no home path, account, token, nor screenshot of a desktop.

## How a contribution is accepted

Pluto takes contributions under the [Developer Certificate of Origin](https://developercertificate.org/)
([ADR-0055](docs/adr/0055-outside-contributions-under-a-dco.md)):

- **Sign off every commit** with `git commit -s`, which adds
  `Signed-off-by: Your Name <your e-mail>`, the e-mail being the commit's author's. By it you
  certify that you wrote the change, or have the right to submit it, under the project's license.
  `git rebase --signoff main` signs off commits already made. CI checks every commit of a pull
  request that comes from a fork.
- **A known identity suffices**: a pseudonym you are known by is accepted.
- **Only a person signs off.** A change written with a coding agent is signed off by the person who
  submits it, who has read it and answers for it.
- **The license is the code's**: MIT in `frozen/`, MIT OR Apache-2.0 elsewhere, as each crate's
  manifest states. A contribution enters under the license of the code it touches.
- **Pull requests are merged by squash.** The maintainer writes the final message; it keeps every
  sign-off, and credits no AI, which the project's history never carries.
