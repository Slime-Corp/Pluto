# 0129. The phone's interface: four places under the thumb, one thing at a time

- Status: Accepted; supersedes in part [0119](0119-what-the-phone-gains-before-uwui.md) (the app's places and where they
  stand)
- Date: 2026-12-27

## Context

[ADR-0119](0119-what-the-phone-gains-before-uwui.md) gave the app two places, Chat and Code, and left to a design session
where they stand and what the side panel holds. [ADR-0124](0124-the-desktops-interface-on-uwui.md) then drew the desktop's
interface, and [ADR-0128](0128-the-pause-comes-after-the-bots-first-step.md) kept the phone's for uwui alone. The session
of 2026-12-26 drew eight directions, then the whole of the one the owner kept, as a page that works.

## Decision

**It is the desktop's application, continued**: its words, its states with their shapes, its drawings, its rules. A setting
or a kind of the Library is the same on both.

**Four places, in a bar at the bottom: Chat, Code, Bot, Library.** The bar leaves with the keyboard. What waits is not a
fifth: its count stands at the top right of every place, and only when something waits.

**The sidebar holds the rest**, and opens from the top left: the projects and conversations, what belongs to the open
thread (its changes, pull request, agents, context), and the profile, which opens the settings.

**One thing at a time.** The conversation is alone on the screen. A wide screen keeps the sidebar beside it, nothing more.

**Details stay on the computer**: no contents above a chat, no agent's name nor state above a thread. The model and the
effort show while one writes.

**The app opens on a new chat**, closed for good and opened again too. Each place comes back as it was left. A second press
on Chat starts a new chat.

## Alternatives considered

- **The profile, or what waits, in the bar**: a place under the thumb for what is opened rarely, or for what is most often
  empty.
- **A tab above a thread for its changes**: always in sight, for something read once at the end.
- **Opening on the last conversation**, as today: one press less to go on, one more to ask something new, which the owner
  does more often.
- **A second press on Chat that opens the sidebar**, which the session recommended: the conversations within the thumb's
  reach, and no conversation left by mistake. The owner prefers the new chat.
- **The other directions**: panes that slide, a capsule, a journal of the day, a page like a document.

## Consequences

- The sidebar's button is out of a thumb's reach on a tall phone.
- A second press on Chat leaves the conversation; it is found again in the sidebar.
- Whoever wants the details of a thread opens the sidebar, or the computer.
- Today's app keeps its own places until uwui.

## Validation and reconsideration

The page was checked in a headless browser: 360 to 430 points wide, a tablet, text at 200 %, light and dark, each target at
least 44 points. Not on a phone. Reconsider a rule when a month of use contradicts it, the button's place first.
