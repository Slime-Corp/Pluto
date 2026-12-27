# 0130. On the phone, what is done with a message comes by holding it

- Status: Accepted
- Date: 2026-12-27

## Context

On the desktop, a message's hour, a copy and the rest come under it with the pointer
([ADR-0124](0124-the-desktops-interface-on-uwui.md)). A phone has no pointer: other applications keep a row of icons under
each answer. The owner asked for a gesture instead, like Apple's 3D Touch.

## Decision

**Nothing stands under a message**, neither buttons nor the hour. A quiet line says its sources when it has some.

**Held 420 ms, the message lifts**: what is behind is blurred, and a menu comes beside it with its hour, its model, then
copy, change or ask again, quote, select, listen. The finger may slide to a line and let go. A finger that has not moved
chooses nothing when it lets go: the menu stays.

**A row of a list lifts the same way**: rename, pin, put away, archive, delete.

**Every one of these acts has a second way.** A screen reader finds them as actions of the message or the row; "This
thread" in the sidebar holds those of the thread.

**It stays light**: the blur is there only while something is held up. With less transparency the ground is plain, with less
motion nothing moves. Until uwui has its blur, which comes after Pluto
([ADR-0132](0132-pluto-is-uwuis-first-program.md)), the ground is dimmed instead.

## Alternatives considered

- **A row of icons under each answer**: found at once, and repeated all along what one reads.
- **The same under the last answer alone**: less noise, and two ways to learn.
- **A press that shows the row**: falls on links, code and the choice of a word.

## Consequences

- The gesture is not seen until it is tried.
- Holding no longer selects a word: "Select text" does, in the menu.
- uwui has to give the gesture whole, and actions to a screen reader without a button on the screen
  ([its needs](../uwui-needs.md#general-needs)).

## Validation and reconsideration

Tried with simulated touches: a hold without moving, a slide to a line, a scroll that begins on a message. Real fingers, the
phone's vibration and TalkBack were not. Reconsider if the owner looks for a button after some weeks.
