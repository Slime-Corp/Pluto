# Plan

What is being worked on now. Direction beyond this stage is in [`ROADMAP.md`](ROADMAP.md); the milestones to come are
in [`plan/`](plan/README.md), a file each; the stages done are in [`history.md`](history.md); the known debt is in
[`debt.md`](debt.md). A *stage* is a step of the roadmap; a *milestone* is a small, verifiable step of a stage.

Every milestone ends with the definition of done in [`AGENTS.md`](../AGENTS.md#definition-of-done).

## Current

- **The pause** ([ADR-0128](adr/0128-the-pause-comes-after-the-bots-first-step.md)). The desktop client and the Android
  app take fixes only, and what the owner asks. The server follows T3's stable releases, about once a month.
- **What ends it**: uwui's common base. [Stage C](plan/README.md) then opens, with C1.
- **Stage B is closed without its audit**: the owner stopped it on 2026-12-28
  ([why](plan/README.md#the-order)).
- **The owner's server is T3 v0.1.17 with Pluto's additions**, since 2026-12-27: the branch `pluto`, worktree
  `~/Projects/pluto-server`. The earlier one is kept as `pluto-0.1.0`. The next changes are prepared on `a3-switch`,
  worktree `~/Projects/pluto-server-bt1`. All have a private copy on GitHub.
- **The owner uses `main`'s client every day.** After each lot, once CI is green, `target/release/pluto` in the main
  checkout is replaced by a fresh release build.
- **The owner's steps**, which no agent can take: turn on GitHub's private vulnerability reporting; turn Grok Build on
  and sign in to it; give the database's space back (A3).

## Open milestones

### A3 — The switch, its end

- **Left.** The database's space, given back with the server stopped (`pluto-server doctor --fix`; T3's "Reclaim" cannot
  do it here), then its size read again: about 12 of its 18 GiB are an event log the new server prunes
  ([the figures](measurements.md#what-fills-the-database)). Then the client's settings for the drivers that are gone
  taken out.
- **The way back**, until then: the copy of the earlier data is `~/.pluto-before-0.1.17`, the script
  `~/pluto-passage/retour-arriere.sh`. **The old server does not refuse a migrated database**: it opens it and writes in
  it, so the copy is restored first.
- **Done when.** The owner has worked a day on it, on the desktop and on the phone.

### A4 — The next update

- **Goal.** T3's next stable release is taken by a procedure any agent can follow.
- **Delivers.** The procedure in the server's `PLUTO.md`, corrected by its first use; the additions T3 has gained
  meanwhile dropped.
- **Measured.** The time it takes, and the conflicts it meets.

## After uwui

Designed, and waiting for the client on uwui: the chat ([CH2 to CH5](chat.md)), Design and Web
([DW3 and DW4](design-and-web.md)), the phone ([PH2 to PH5](mobile.md)), the Bot itself ([BT2](bot.md)). Their order is
the owner's, asked when that work opens.

## Ideas

Ideas outside the current work are in [`ideas.md`](ideas.md).

## Known debt

In [`debt.md`](debt.md), each item with why it stays and what follows it.
