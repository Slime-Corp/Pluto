# C2 From the server to the screen

**Goal.** A change costs what changed. Today the server sends a streaming text whole at each update, and the core
counts changes to the list and to the open thread in one number, so that any of them has the timeline built again. No
framework makes that fast, however fast it draws.

**Delivers.**

- The added text alone: the client declares `acceptTextDeltas`, which T3's contract already has, and applies the
  pieces.
- Changes told by key: which thread, which item, which request, instead of one count for all.
- The cause of each change, a person or an agent, carried from the core into uwui's signals. A program's own store loses
  it unless it passes through a task or a channel of uwui's
  ([SlimeEngine's ADR-0403](https://github.com/Slime-Corp/SlimeEngine/tree/main/docs/adr)).
- One bridge between the core and uwui's signals, the only place that knows both.

**Tried before any crate is cut**, on uwui's first slice: a thread of 5,000 messages, and 15 threads that write at once
with one on screen. If a budget is missed, the shape is changed here, while it is cheap.

**Done when** the two scenarios hold the [quality bar's](../ROADMAP.md#quality-bar) frame budget; a hidden thread that
streams builds and draws nothing; an answer of any length costs the same for each piece added; a test loses the
connection in the middle of a text and finds it whole after.
