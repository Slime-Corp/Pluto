# How a mission judges

Concerns: `frozen/crates/pluto-core/src/bot.rs`, `frozen/crates/pluto-core/src/bot`, `frozen/src/ui/bot`,
`docs/bot-missions.md`, `scripts/chat-agents.mjs`

What becomes of the items that BT3's mission [read on a list](a-mission-reads-a-list.md), before [it tells
them](a-mission-tells.md). What holds for every mission: [the Bot's missions](bot-missions.md). Its limits: [what a
mission keeps](what-a-mission-keeps.md#limits).

How: `pluto-server`, *How a mission judges* and *The turns of a mission* of its `PLUTO.md`.

## How it judges

- **The server compares the amount, and never sends the limit.** A card whose one amount is over the most that the
  person set is out without a call, when nothing else in it may be the price: nobody would see one that was put out
  wrongly, and a doubt costs a share of a call. For the others the model points at the amounts that count, charges included if that
  is asked, and the server reads them in the item's own words, adds and compares them. Without a sure one the item is to
  check: a range, a sum for a year, a week or a square metre, two currencies. Refused: to believe a card's amount, where "720 €"
  may leave out 95 € of charges; to take the number that a model writes.
- **The amount has the currency chosen beside it**, the euro at first (owner, 2026-12-30). A price in another one is
  neither compared nor converted: its item is to check. A sign that several share, as "$", is that of the name written near
  it ("$800/month CAD"), and the chosen one when none is; two names, or another money named beside a second sum, leave the item to check. Refused by the owner: an amount without one, with which any
  currency was compared as it was.
- **One call without a tool**, through [the gate](the-bot.md#what-wakes-a-model): the question, the sentences to keep
  in mind and some items in, a verdict for each out: suits, does not, or not known. It knows what the person looks
  for, which the Bot's other readings [never do](the-bot.md#what-wakes-a-model), and nothing else of them: neither the
  mission's title nor the items' addresses. What is looked for is never in how a program is started, which others on the
  computer see. A verdict for an item that was not given is dropped, and two that differ make it "not known". What it
  says loses its links. Checked with the real programs by `scripts/chat-agents.mjs --judge`.
- **Each verdict rests on words of its own item**, a refusal too, or becomes "not known". They are kept as the item
  writes them, in the card, the page or both. One listing may try to have its neighbours refused. This lowers that risk
  and does not remove it, so what was refused stays listed, with why.
- **No other model judges for a mission** than the one that the person allowed it: when the Bot's is another, none is
  asked, and the mission's page offers the new one. The person says yes to it there. Before a mission starts, the form
  says who judges, what is sent to them and who pays; without a model, none starts.

## What goes to be judged, and when

- **Four that wait or fewer have their pages opened right away.** Of more, a first call rules out from the cards, and
  only the others' pages are opened. The newest go first. A page that cannot be opened is asked for once more, then the
  item is judged by its card. None is opened while no model may be asked.
- **A verdict is given again when an amount moved, or when the words that it rested on left the text that they came
  from**, the card or the page. One that is not known, or not judged, is also given again when anything else in the card changed, its page
  opened anew, once a day at most. Counters and ranks move at every look. What moves on its page alone is not
  seen.
- **What was not judged waits**, over a pause, a restart, a used-up allowance and an outage; if it left meanwhile, it
  is judged all the same. An allowance that returns wakes the mission by itself.
- **One item cannot hold up the others.** After a failure that is not an outage, half as many are sent, down to one.
  An item alone that fails twice, or that two answers left out, is "not judged". In an outage nothing is counted
  against it, and the calls come less and less often, never more than three hours apart. One that failed alone goes
  after the others. A model always too slow for it is told from one that is away only once it answers about another.
- **A change of what is asked names the version that it began from**, and is refused from an older one: the form then takes
  what changed elsewhere for all that was not touched in it. Refused: the last to save wins, which erased the sentence just
  written on another device.
- **A changed question, or sentence to keep in mind, has judged again at once what is still there.** An answer to the
  earlier one is dropped, and counts.
- **"Not this one" and "This one suits" win over the model**, for that item, whatever the question becomes.
- **A sentence to keep in mind is typed by the person.** The model's reason is never offered as one: a listing may
  have written it. It stays in the mission, and out of [the memory](memory.md).

## Not built yet

With [BT3's last session](../bot-missions.md#bt3-in-sessions):

- **The conversation proposes a mission, and never starts it**: its yes opens the filled form, then what was read.
  What the Bot's agent reads of a mission's finds counts as [a text from outside](the-bots-rights.md#the-rights).
