# What the Bot can take on over time

Concerns: `frozen/crates/pluto-core/src/bot.rs`, `frozen/crates/pluto-core/src/bot`, `frozen/src/ui/bot`,
`docs/bot-missions.md`

## Not built yet

The [cases and checks](../bot-missions.md) describe the work after BT2. Until each part ships, the
[Bot's current rules](the-bot.md) apply. A mission gives no new right to an ordinary watch or a chat.

- **A person can entrust the Bot with a result** (owner, 2026-12-29). It can research, keep a selection
  current, prepare work and carry out authorised steps through to a verifiable outcome. A project watch
  is one use among many. A list of specialised watches or a prompt repeated on a schedule leaves the person
  to connect the steps and notice what fell through.
- **Permission to discover sources belongs to one mission** (owner). Show what can be searched publicly,
  which sources may be visited, the limits on pages and model calls, and when the permission ends.
  The person may narrow or withdraw it. Asking about every result interrupts the work, while a fixed list
  of sites can miss the source the person needed help finding.
- **Keep private criteria out of public research** (owner). The person approves the public search terms.
  For instance, publish neither the rent limit nor the reason for moving when looking near a station.
  The server alone makes requests within that scope and checks redirects too. A model may select among
  eligible results. Text from a page never authorises another request.
- **Compare privately** (owner). Use local checks where possible. If judgement needs a model, only one
  allowed to see those criteria may compare them, without tools or a route back into public research.
  Say when this sends data to a provider. The extra call can cost more, so count it through the same
  [gate](the-bot.md#what-wakes-a-model). A budget or a missing permission can leave an item unjudged.
- **An observation and a decision are separate.** A watch can finish by reporting a change. A mission
  can have several findings on one page. Track which still need judgement across a pause, a full allowance
  and a restart. Recheck freshness before alerting. If two offers might be different, keep both visible.
- **External evidence keeps its origin.** Store the source and time of an observation. An excerpt or
  summary shown later still counts as outside material, including in another conversation. Keep it
  out of the Bot's trusted overview. Check quoted words as in [CH5](../chat.md#ch5--research-whose-quotes-are-checked-2-sessions-both).
  Finding the words cannot prove the claim.
- **Some messages can go automatically to named recipients** (owner). This is a separate permission.
  Searching, reading, drafting and the Bot's level of initiative never grant it. It changes no rule for
  code threads, the desktop, or [the future reader of mail and calendars](../bot.md#later), which cannot send.
  Payments, publication, permanent deletion and account changes still require a decision each time.
- **The person approves the first delivery and its limits** (owner). Show the actual sending account,
  every recipient, the full message and attachments. The person chooses the mission, account, exact
  recipients, permitted content and sources, frequency and duration. Approving just one message never
  enables later ones. Permission can end early at any time.
- **Recheck at dispatch.** The server must establish that the delivery still fits, including attachments,
  recipients in copies and the sources behind a report. A recipient alone would allow unrelated disclosures.
  Keep the writer isolated from material outside the grant. If a limit cannot be enforced, show the exact
  draft and ask. Changed permissions, a different account or an expanded audience require fresh consent.
  A learned preference or a helper's claim never stands in for a check.
- **An uncertain delivery stays uncertain.** Record the attempt before sending. After a cut, reconcile
  with the service before another attempt. If that is impossible, show what may have happened and ask.
  Stop prevents new work and cancels outstanding work where possible. It cannot recall a delivered message.
