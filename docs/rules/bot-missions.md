# What the Bot can take on over time

Concerns: `frozen/crates/pluto-core/src/bot.rs`, `frozen/crates/pluto-core/src/bot`, `frozen/src/ui/bot`,
`docs/bot-missions.md`

A mission on one public list is built: how it [reads](a-mission-reads-a-list.md), [judges](a-mission-judges.md),
[tells](a-mission-tells.md), and [what it keeps](what-a-mission-keeps.md). It gives no right to a chat or watch.

## Every mission

- **An observation and a decision are separate.** A watch can finish by reporting a change. A mission
  can have several findings on one page. Track which still need judgement across a pause, an exhausted allowance
  and a restart. Recheck freshness before alerting. If two offers might be different, keep both visible.
- **Keep the full journal and useful evidence per mission** (owner). The profile's server keeps checks,
  results, dated excerpts, decisions and actions. Entire pages are optional for each mission. The recent
  journal rolls over too soon, while keeping every page by default can keep private material needlessly.
  Keep the history independent of the model. Let the person inspect, correct and erase it.
- **Warn before space runs out** (owner). If the next step cannot be recorded, stop it and say why.
  Keep ordinary reminders working even if a mission cannot be read. Clients fetch details on demand.
  Only the relevant parts within the chosen permissions may reach a model. The history grants no right
  to add to [personal memory](memory.md) or to disclose anything outside the mission.
- **External evidence keeps its origin.** Store the source and time of an observation. An excerpt or
  summary shown later still counts as outside material, including in another conversation. Keep it
  out of the Bot's trusted overview. Check quoted words as in [a chat's research](research.md).
  Finding the words cannot prove the claim.

## Not built yet

The [steps after BT3](../bot-missions.md#milestones-after-bt2) bring these; until then, [the Bot's rules](the-bot.md) apply.
BT4 has its pages: [several lists](a-mission-follows-several-lists.md), [the shortlist](a-mission-keeps-a-shortlist.md),
[adverts that are one](a-mission-unites-adverts.md), [terms](a-mission-follows-terms.md) and [how they are read](a-mission-reads-terms.md), [private texts](a-mission-and-private-texts.md),
[what one has](a-mission-and-what-one-has.md). BT5
has [searching](a-mission-searches.md), [ideas](a-mission-brings-ideas.md), [a question](a-mission-follows-a-question.md),
[sites](a-mission-finds-sites.md), [projects](the-bot-watches-projects.md).

- **BT3 to BT5 and BT8 to BT10 ship before uwui on both clients** (owner), though the screens are built again.
- **A person can entrust the Bot with a result** (owner, 2026-12-29). It can research, keep a selection
  current, prepare work and carry out authorised steps through to a verifiable outcome.
- **Start with the Web and chosen files** (owner); calendar and mail are set aside. No connected service is
  required to try a mission. A general tool setup would ask too much of a newcomer. Keep the reader
  separate from the sender. A person chooses which account and information each mission may use.
  No mission inherits the tools, files or accounts of a coding agent.
- **Permission to discover sources belongs to one mission** (owner). Show what can be searched publicly,
  which sources may be visited, the limits on pages and model calls, and when the permission ends.
  The person may narrow or withdraw it. Asking about every result interrupts the work, while a fixed list
  of sites can miss the source the person needed help finding.
- **Keep private criteria out of public research** (owner). The person approves the first searches; then
  [what chooses the next ones knows nothing private](a-mission-searches.md#its-words) (owner, 2026-12-31).
  Publish neither the rent limit nor the reason for moving when looking near a station.
  The server alone makes requests, and checks redirects too.
- **Compare privately** (owner). Use local checks where possible. If judgement needs a model, only one
  allowed to see those criteria may compare them, without tools or a route back into public research, but
  that [the pages opened may tell a site](a-mission-and-private-texts.md#a-text).
  Say when this sends data to a provider. The extra call can cost more, so count it through the same
  [gate](the-bot.md#what-wakes-a-model). A budget or a missing permission can leave an item unjudged.
- **Some messages can go automatically to named recipients** (owner). This is a separate permission.
  Searching, reading, drafting and the Bot's level of initiative never grant it. It changes no rule for
  code threads or the desktop.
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
- **The server checks when a delivery is due.** A conversation
  that has read outside text cannot trigger one, move it earlier, or change the authorisation. An agent's
  request for an action remains subject to the Bot's ordinary rules.
- **An uncertain delivery stays uncertain.** Record the attempt before sending. After a cut, reconcile
  with the service before another attempt. If that is impossible, show what may have happened and ask.
  Stop prevents new work and cancels outstanding work where possible. It cannot recall a delivered message.
- **Reuse a method and involve helpers only after approval** (owner). Show the steps and which agents may
  carry them out. Let the person edit, decline or withdraw them. A changed method or an added agent needs
  approval again. Repeating work from scratch wastes effort, but silent reuse could spread a mistake.
- **A method carries no private data or permissions.** Bind its inputs afresh. Each helper receives
  only the information and rights needed for its step, within the current mission's permissions, cost
  limits and stop. If the server cannot enforce those limits, do not delegate. No helper can approve
  another agent's request.
