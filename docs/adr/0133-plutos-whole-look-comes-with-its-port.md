# 0133. Pluto's whole look comes with its port, gradients and blur included

- Status: Accepted; supersedes in part [0132](0132-pluto-is-uwuis-first-program.md) (the gradient and the blur after
  Pluto)
- Date: 2026-12-27

## Context

[ADR-0132](0132-pluto-is-uwuis-first-program.md) puts Pluto before uwui's Stage 2, a game's interface, which holds its
gradients, masks and blur. Plain colours were to stand for them, then be replaced. The owner refuses to have each screen done
twice.

Read in both drawn pages on 2026-12-27, Pluto uses few of these effects, and the desktop uses some too: the horizon, the
lists that fade out at their edge, the sky of the effort in fast mode. Only the phone blurs, behind a message that is held.

## Decision

**uwui gives Pluto the effects its pages draw while Pluto is built**, so that no screen is taken up again for its look:

| Effect | Where Pluto draws it | Needed for |
|---|---|---|
| Straight and radial gradients of several stops, dithered, with a grain | The horizon; the edges and fills of a few parts | The desktop |
| A straight fade at the edge of what scrolls, over a ground that is not one colour | Lists and pages, on both | The desktop |
| Motion that lasts while something does, at a rate capped, still while saving power | The sky of the effort, the voice's bars | The desktop |
| What is behind an element blurred, the element kept as an image and only scaled | A message or a row that is held | The phone |
| Motion that follows the finger, let go without a jump | The sidebar | The phone |

**Nothing else of Stage 2 is asked**: no glass that bends light, no shape that morphs, no mask that moves, no blend mode,
nothing of gamepads.

**uwui builds each before the screens that draw it**: the desktop's three in its Stage 4, the phone's two in its Stage 5
([SlimeEngine's ADR-0399](https://github.com/Slime-Corp/SlimeEngine/blob/main/docs/adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md)).
The web client draws what the desktop does.

**Each effect keeps its plain form**, for a modest machine, the battery saver, and less motion or transparency.

## Alternatives considered

- **Plain colours first, the effects after**, as ADR-0132 had it: Pluto sooner, and each screen judged, then judged again.
- **The whole of Stage 2 before Pluto**: 29 milestones, most of which no screen of Pluto uses.
- **The effects taken out of Pluto's look**: nothing to wait for; the owner chose them, the horizon first.

## Consequences

- Pluto comes some 6 milestones of uwui's later: 3 for the desktop, 3 for the phone, a first estimate of ADR-0399's, which
  uwui's planning reads again on its Stage 1. Its Stage 2 shrinks by about as much.
- uwui's renderer is tried by masks and a blur before Pluto is whole, not after: a fault found there costs less.

## Validation and reconsideration

The list was read in the pages' style sheets. Each effect is measured on uwui against the client's budgets, on the high tier
and on the lowest machine, before a screen relies on it. If one cannot hold its budget, its plain form stands and the owner is
told.
