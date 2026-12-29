# How the work is checked, here and in CI

Concerns: `scripts/check.sh`, `.github/workflows`, `scripts/dependency-direction.py`, `dependency-direction.toml`,
`deny.toml`, `frozen/deny.toml`, `clippy.toml`, `scripts/bench-tools-clippy`, `rust-toolchain.toml`, `flake.nix`,
`Cargo.toml`, `frozen/Cargo.toml`, `scripts/fork-replay.sh`, `crates/pluto-recording`, `scripts/fuzz.sh`,
`frozen/fuzz`, `scripts/android-apk.sh`, `android`, `frozen/crates/pluto-ffi`, `frozen/crates/pluto-core`,
`frozen/src/fuzzing.rs`, `scripts/sign-off.py`, `.cargo/config.toml`

What each check does is at the head of `scripts/check.sh`.

## One script

- **`scripts/check.sh` holds every check, and CI runs it unchanged,** in the Nix shell that a contributor uses. A new
  check goes in the script, never in a workflow alone: what fails in CI can then be reproduced. Its budget is 20
  minutes with CI's cache; a run without the cache may take about 30 (owner).
- **`--fast` is for each commit, never enough to merge or to say that the work is done.** It names what it left out. A
  check that it leaves out stays in the whole run.
- **`--apk` passes before a push that touches `android/`, `frozen/crates/pluto-ffi` or `frozen/crates/pluto-core`**, in
  `nix develop .#mobile` (owner). CI runs it only when what the app is built from changes, and weekly: a
  crate that `frozen/crates/pluto-ffi` comes to depend on, or a file that its build reads, is added to both lists of
  `.github/workflows/android.yml`.
- **A check that fails on `main` is repaired before any new work.** Weakening one waits for the owner's go.
- **No check spends anything on an account.** Fixtures, the fake model and recorded sessions stand in for the
  providers.

## Two workspaces

- **The root never depends on `frozen/`,** and its checks never build eframe: `scripts/dependency-direction.py` refuses
  a path crate outside `crates/`, a crate missing from the table's layers, and a dependency on a higher layer.
- **One policy of dependencies for each workspace,** `deny.toml` and `frozen/deny.toml`, each exception with its reason.
  Refused: one policy for both, since the exceptions that egui's dependencies need would cover the tools too.
- **One `target/` for both,** set in `.cargo/config.toml`. `target/release/pluto` is the client that the owner's
  shortcut starts: no binary of the root is named `pluto`.
- **The compiler's version is in `rust-toolchain.toml`,** which the flake and rustup both read, and in the
  `rust-version` of both workspaces' manifests. A new compiler is a commit of its own, which changes the three.

## What CI cannot run

- **A stamp stands for the replay through the server.** CI cannot reach the server's code, so `scripts/check.sh --fork`
  replays the recordings on the owner's machine and writes the hashes of what it read. A change to
  `crates/pluto-recording/src`, its manifest, its recordings, `crates/pluto-recording/fork-harness`,
  `scripts/fork-replay.sh` or the crate's locked dependencies makes the plain check fail until that replay. Never write
  the stamp by hand.
- **Fuzzing runs by hand, for a bounded time and memory,** with `scripts/fuzz.sh`. Every new reader of text from outside
  gets a target in `frozen/fuzz`; those that have none yet are in the [debt](../debt.md); an input that failed is kept
  in `frozen/fuzz/regressions`, which the crates' tests replay on the stable compiler. Refused: random inputs in
  ordinary tests (proptest), which nothing guides and which find less in a parser.
- **Nothing becomes public to be fuzzed.** The entry points are in a module that only the `fuzzing` feature and the
  tests compile (`frozen/crates/pluto-core/src/fuzzing.rs`, `frozen/src/fuzzing.rs`).

## CI itself

- **A pull request runs with `pull_request`, never `pull_request_target`,** without a secret and with read-only
  permissions: its code is a stranger's. Actions are pinned to a commit's hash.
- **Both workflows also run each Monday,** so that a project at rest still learns of a new advisory or of an SDK that no
  longer builds.
- **The root's crates are built and tested on Windows and macOS too,** all but those that `LINUX_ONLY` names in
  `.github/workflows/ci.yml`: a new crate is covered without anyone thinking of it. Nix does not run on Windows, so
  these jobs use rustup.
- **Every commit of a contributor's pull request carries its author's sign-off,** checked by `scripts/sign-off.py` when
  the request comes from another repository. A branch of this one holds the owner's own work, and is not judged: an
  agent never signs in a person's name (owner). How, and who may sign, is in [`CONTRIBUTING.md`](../../CONTRIBUTING.md#how-a-contribution-is-accepted).

The alternatives weighed at length: [ADR-0056](../adr/0056-the-checks-and-ci.md) for the script and CI,
[ADR-0053](../adr/0053-the-frozen-code-in-a-workspace-of-its-own.md) for the two workspaces,
[ADR-0048](../adr/0048-fuzzing-with-cargo-fuzz-replayed-as-tests.md) for fuzzing.
