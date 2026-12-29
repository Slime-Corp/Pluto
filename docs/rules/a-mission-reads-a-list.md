# How a mission reads a list, judges and tells

Concerns: `frozen/crates/pluto-core/src/bot.rs`, `frozen/crates/pluto-core/src/bot`, `frozen/src/ui/bot`,
`docs/bot-missions.md`

The first mission, BT3: a person gives the address of a public list and says what they look for. What holds for every mission:
[the Bot's missions](bot-missions.md). Where it is kept, and its limits: [what a mission keeps](what-a-mission-keeps.md).

## Not built yet

All of it comes with [BT3's sessions](../bot-missions.md#bt3-in-sessions).

### What it reads

- **It shows what it read before it starts**: the page's title, how many items, three of them. Nothing is followed, and no model
  called, before the person's yes. Of 17 real lists, 2 were read wrong, and a search without a result showed other towns' flats.
- **The list, its next pages, and the page of each item that may suit** (owner, 2026-12-29). The person's yes is for that site
  alone: another host, by a link or a redirect, is refused. Refused by the owner: the list alone, which omits the charges on 87 % of the French cards measured.
- **It goes on to the next page while the last one held something new**, five pages at most, and once a day reads all five: not every
  list is in the order of dates. Beyond them it says that there is more.
- **A site that refuses a plain reader is said to refuse it.** Nothing is done to pass for a person.
- **The server tells the items apart, without a model**: by the list that the page publishes for machines, else by what repeats in it. Refused: a
  model that cuts the page, at a call a look.
- **A page that is no longer that list could not be looked at**: no item where there were some, another path, another
  shape. Its items did not leave.
- **An item that is not on the page any more is "no longer in what was read"**, never sold or gone.

### Which item is which

- **The same address is the same item**, without the parameters known to track. Its fragment stays when items differ by it alone.
- **An address that two items share names neither**: they are then known by their text.
- **The same text at another address "looks like" the other**, and both show. The model's opinion serves for both; the
  person's refusal is for the one they meant.
- **A site that gives its items new addresses at each look cannot be followed**, and the mission says so. Refused: to know them by
  their text from then on, since dates move and would bring them all back as new.

### How it judges

- **The server first.** An amount that the person sets as the most is compared there and never sent. An item with several
  amounts, or none, goes on.
- **Then one call without a tool**, through [the gate](the-bot.md#what-wakes-a-model): the question, the corrections and some items in, a
  verdict for each out: suits, does not, or not known. It knows what the person looks for, unlike the Bot's other readings,
  and nothing else of them. What it says loses its links.
- **Four new items or fewer have their pages opened at once.** Of more, a first call rules out from the cards, and only the others'
  pages are opened.
- **Each verdict rests on words of its own item**, a refusal too, or becomes "not known". One listing may try to have its
  neighbours refused. This lowers that risk and does not remove it, so what was refused stays listed, with why.
- **The mission keeps the model that the person allowed it.** When the Bot's is changed, or this one is gone, it waits and asks.
  The form says who pays and where the question goes. Without a model, none starts.
- **An item is judged again only when an amount moved, or words that its verdict rested on went.** Counters and ranks move at every look.
- **What was not judged waits**, over a pause, a restart, a used-up allowance and an outage. Only an answer that leaves the item
  out counts as a try; after two, it shows as "not judged". After a failure the next call waits longer, three hours at most.
  An item that left meanwhile is judged all the same.
- **An allowance that returns wakes the mission by itself**, though the page has not changed.

### What it tells

- **Only after a look made in the same turn.** One that left is told as such, with when it was last seen.
- **What suits and what is not known, in one message** (owner): a good offer badly described is not missed.
- **Once for each item**, and again only when it did not suit and now does. One that the person refused is never told again.
- **It never falls silent because a list changes often.** When five pages held nothing known, some may have passed unseen: it says
  between which hours, and proposes a shorter pace.
- **In the quiet hours it goes on looking and tells nothing.** At their end, and after a sleep, the missions' news come in one message
  of their own, once their turns are over, ten minutes later at most. It wakes no agent of the Bot's.

### What the person corrects

- **"Not this one" and "This one suits" win over the model**, for that item, whatever the question becomes.
- **A sentence to keep in mind is typed by the person.** The model's reason is never offered as one: a listing may have
  written it. It stays in the mission, and out of [the memory](memory.md).
- **A changed question has judged again what is still there.** An answer to the earlier question is dropped.
- **The conversation proposes a mission, and never starts it**: its yes opens the filled form, then what was read. What the Bot's
  agent reads of a mission's finds counts as [a text from outside](the-bots-rights.md#the-rights).
