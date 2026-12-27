# 0128. The pause until uwui comes right after the Bot's first step

- Status: Accepted; supersedes in part [0107](0107-the-essentials-of-design-and-web-before-uwui.md)
  (DW3 and DW4 before uwui), [0114](0114-the-chats-foundations-before-uwui.md) (CH2 to CH5 before
  uwui), [0119](0119-what-the-phone-gains-before-uwui.md) (PH2 to PH5 before uwui) and
  [0126](0126-the-bot-in-two-steps.md) (the order after BT1, and what ends Stage B)
- Date: 2026-12-26

## Context

Three design sessions had put the chat's foundations, the rest of Design and what the phone lacks before
the client on uwui. After the switch and the Bot's first step, that left 16 to 19 sessions, one after the
other on the longest path. Their screens, plain ones in egui and Kotlin, would have been drawn again.

## Decision

**Before uwui: the switch (A3) and the Bot's first step (BT1). Then the pause.** The owner decided it on
2026-12-26, told of the whole list.

**After uwui**: CH2 to CH5, DW3, DW4, PH2 to PH5, then the Bot itself (BT2), which waits for CH2, CH3 and
PH3. Their milestones stay as designed; their order is asked again when that work opens.

**During the pause** the desktop client and the Android app take fixes only. The server still follows T3's
stable releases, about once a month, with A4's procedure. A feature waits, unless the owner asks for it.

**Stage B ends** when no row of the inventory waits, DW1, DW2, CH1, PH1 and BT1 are done, and its audit is.

## Alternatives considered

- **All of it before uwui**, as planned: the owner has the features sooner, for 30 to 60 hours of an agent's
  work, and their screens are drawn twice.
- **The parts uwui keeps, before it** (the server's and the core's: the chat's tools, the memory, the alerts
  pushed): nothing thrown away, but long work without a screen to judge it by.

## Consequences

- Until then a chat keeps the instructions and tools of a code agent, nothing remembers the owner, and
  designs have neither versions nor export.
- The phone reaches the computer from outside only by the owner's own means, its alerts depend on the
  connection it keeps, and nothing is read with the computer off.
- What the phone's interface session designs is for uwui alone; nothing of it is built in Kotlin.
- The designs may age before they are built: each milestone is read again against T3's release of the day.

## Validation and reconsideration

Reconsider if uwui's client is late enough for one of these gaps to weigh every day: that milestone alone is
then brought forward.
