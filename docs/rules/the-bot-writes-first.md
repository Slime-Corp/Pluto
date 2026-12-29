# When the Bot writes first

Concerns: `frozen/crates/pluto-core/src/spaces.rs`, `frozen/crates/pluto-core/src/bot/wakes.rs`,
`frozen/crates/pluto-core/src/bot/wrote.rs`, `frozen/src/ui/bot/settings.rs`, `frozen/src/ui/bot/wrote.rs`, `scripts/chat-agents.mjs`

How the server does it is in `pluto-server`: *When it writes first*, in its `PLUTO.md`. Each wake passes
[the gate](the-bot.md#what-wakes-a-model). What it leaves is a message of [the conversation](the-bots-conversation.md).

- **As much as the owner lets it** (owner): about what was entrusted to it; with suggestions, twice a day at most; free,
  which gives more wakes and never more rights. The choice belongs to that of a model, so there is none without one, and
  a model chosen before for summaries alone wakes nothing more until the owner says so.
- **News wake it once they are told**, all together. A reminder, a failure to look and what waits for a yes wake
  nothing: they are already said in full. Neither does the news of what it set a thread to do when nobody asked: it
  would keep itself awake. The news that waited when a pause began are dropped; what it finds once it is resumed wakes
  it as any other.
- **An idea is looked for at fixed hours of the day, and only when a thread did something since the last time.** A
  thread that only waits for the owner did nothing. An hour that passed in the quiet hours is not made up for, nor one
  that a sleep or a stop hid for over an hour. Refused: a wake at each event of a thread, which the owner's own work
  would set off all day.
- **It works out of sight, and starts from nothing of the wake before.** Each wake has a thread of its own, removed once
  it is done, which no client keeps (`is_bots_wake`, in `spaces.rs`): kept, it would be alerted, opened, and read by the
  next one. What the Bot sends from there comes from its conversation, for the one who reads it. The conversation
  receives one message, or nothing: silence is an answer. Refused: to wake it in the conversation, whose session the
  owner's next message would then pay for.
- **The owner sees why**: what woke it, what it read and what it cost, under each such message, from what the server saw
  and not from what the model says. Such a message opens under the Bot's name, never under that of the conversation's
  model, which did not write it. "Fewer like this" is told to the next wakes, for the last ten; it is not a setting, and
  nothing takes it back.
