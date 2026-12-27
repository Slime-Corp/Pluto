# 0132. Pluto is uwui's first program: the desktop, the phone, then the web

- Status: Accepted; supersedes in part [0003](0003-what-pluto-is-to-become.md) (the web client,
  optional and later) and [0098](0098-the-heavy-components-are-plutos-own-on-uwui.md) (what the desktop
  client waits for); amends [0094](0094-the-android-app-moves-to-uwui-too.md) (what follows the phone); superseded in part by
  [0133](0133-plutos-whole-look-comes-with-its-port.md) (the gradient and the blur after Pluto)
- Date: 2026-12-27

## Context

The desktop client was to move to uwui after a game's interface and beside the owner's launcher. The web
client had no date. The owner uses Pluto more than any of their other programs.

## Decision

The owner's decision of 2026-12-27, taken with uwui's side
([SlimeEngine's ADR-0398](https://github.com/Slime-Corp/SlimeEngine/blob/main/docs/adr/0398-pluto-first-on-uwui-on-the-desktop-on-android-and-on-the-web-before-its-1-0.md)).

**The port opens as soon as uwui has its common base,** its Stage 1. In this order: the desktop client
(uwui's Stage 4), the Android app (Stage 5), the web client (Stage 5b).

**The web client is the desktop's interface in a browser,** the same code, served by Pluto's server. It
draws through WebGPU alone. It is no longer optional.

## Alternatives considered

- **As before, after a game's interface**: masks, blur and glass tried first, of which no screen of Pluto's
  needs any, and the program of every day some 36 milestones away.
- **The desktop and the phone, the web after uwui's 1.0**: less to do first, but the web's limits would meet
  a finished core, uwui's and Pluto's.
- **T3's own web client for good**: nothing to write, and it stays served meanwhile; but it lacks what Pluto
  adds, and its interface is another.

## Consequences

- From its first milestone, the client on uwui reaches the network, the clock and its files through one
  place in `pluto-core`: the web replaces that place, not its callers.
- The pause ([0128](0128-the-pause-comes-after-the-bots-first-step.md)) is shorter by what no longer comes
  before Pluto. What it holds does not change.
- What the web asks of Pluto is in [`uwui-needs.md`](../uwui-needs.md#what-the-web-asks-of-pluto).
- The ground's gradient and the blur behind a message wait for uwui's Stage 2, after Pluto: plain colours
  stand for them.

## Validation and reconsideration

Each client passes its stage's bar in the [roadmap](../ROADMAP.md#stage-c--the-client-on-uwui). Reconsider
the web if, when its stage opens, the owner's browsers still need options set by hand to have WebGPU.
