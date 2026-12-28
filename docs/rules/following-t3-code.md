# How Pluto follows T3 Code

Concerns: `frozen/crates/pluto-core/src/protocol.rs`, `frozen/crates/pluto-core/src/http.rs`,
`frozen/crates/pluto-core/src/model.rs`, `frozen/src/ui/providers.rs`, `scripts/fork-replay.sh`,
`crates/pluto-recording/fork-harness`, `scripts/fixture-server.sh`, `docs/parity`, `NOTICE.md`

`pluto-server` is T3 Code's server with a thin layer of additions, in a repository of its own. How to take a release and
how to move the owner's server to it is in that repository's `PLUTO.md`. These are the rules that both sides keep.

## Which T3

- **Its latest stable release, never its development branch** (owner). An update starts from the release's tag and
  brings the layer over again; T3's history is never merged into it. Refused: merging T3's branch, whose conflicts fell
  on patches that nobody wanted any more. Starting again makes each addition earn its place.
- **About once a month,** not each release as it comes: one week of T3's changes most of the files that the layer
  touches. A release that repairs a security fault, or an agent that the owner uses, does not wait for the month:
  its update starts at once (owner).
- **T3 Code stays the server** (owner). Refused: a harness of Pluto's own, OpenCode or Pi as the foundation, and Paseo.
  Look at it again if T3 stops publishing stable releases, changes its licence or closes its protocol, if two updates
  in a row cost more than they bring, or if Paseo declares its protocol stable for clients outside its own packages.

## The layer

- **An addition stays only if the owner uses it and T3 lacks it** (owner). When T3 gains its equal, Pluto's goes.
- **It lives in packages and files of its own,** reached from T3's code by the smallest call, marked `Pluto:`; its tests
  too, in `*.pluto.test.ts`. Nothing of T3's is deleted or renamed: a name or a default that Pluto changes is set by its
  Nix package. The few exceptions are listed in `PLUTO.md`.
- **What an outside program can give through MCP, or a setting can hold,** leaves T3's files when it is next touched.
- **DeepSeek's, Mistral's and local models go through OpenCode,** which T3 drives itself (owner). Pluto adds no driver
  of its own for a model that OpenCode reaches. Refused: ACP agents of Pluto's, programs to follow for models already
  reached.
- **T3's speed and memory are T3's.** They are measured at each update and reported, without a budget; T3 is not patched
  to change them.
- **Nothing is sent of its own accord** (owner). The layer keeps T3's telemetry off, and off until asked for: its checks
  for new versions, and the suggested prompt, which spends the plan's quota. T3's readers of usage open a provider's
  sign-in file only for an agent that the owner allowed (`usageAccess`), and Pluto never allows one by itself.

## An update

- **No version reaches the owner unproved** (owner): its types and its tests pass, the database migrates on a copy,
  timed, and Pluto's client opens, lists, reads, sends, approves and answers against it.
- **The switch is the owner's step** (owner). Their database is copied first, with the server stopped. The branch
  `pluto` is what their machine runs: the next version is prepared in a worktree beside it, and the running server is
  never restarted by an agent.
- **An older server is never started on a migrated database** before its copy is put back: the one before v0.1.17 opens
  it and writes in it.

## The client

- **It speaks T3's protocol as it is.** What it does not understand, it never rewrites nor drops: it shows that
  something is there.
- **A thread of an agent that Pluto no longer drives is still read,** and says why it cannot go on. Those agents are in
  `RETIRED_DRIVERS`; a saved instance says the same, and its key stays hidden.
- **T3's sources are read in the server's worktree, never brought into this repository.** The code already taken from
  them (MIT) keeps its notice in `NOTICE.md`.

## Not built yet

- **An item of a conversation whose kind the core does not know** should show that something is there; today
  `TurnItem::is_known` leaves it out without a word. [C3](../plan/c3-t3s-contract-compared.md) brings it.

The reasons at length: [ADR-0087](../adr/0087-pluto-follows-t3-code-with-its-own-client.md),
[ADR-0112](../adr/0112-deepseek-mistral-and-local-models-through-opencode.md).
