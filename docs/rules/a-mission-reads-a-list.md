# How a mission reads a list

Concerns: `frozen/crates/pluto-core/src/bot.rs`, `frozen/crates/pluto-core/src/bot`, `frozen/src/ui/bot`,
`docs/bot-missions.md`

The first mission, BT3: a person gives the address of a public list and says what they look for. What holds for every
mission: [the Bot's missions](bot-missions.md). What follows the reading: [how it judges and
tells](a-mission-judges-and-tells.md). Where it is kept, and its limits: [what a mission
keeps](what-a-mission-keeps.md).

## Not built yet

All of it comes with [BT3's sessions](../bot-missions.md#bt3-in-sessions).

### What it reads

- **It shows what it read before it starts**: the page's title, how many items, three of them. Nothing is followed,
  and no model called, before the person's yes. Of 17 real lists, 2 were read wrong, and a search without a result
  showed other towns' flats.
- **The list, its next pages, and the page of each item that may suit** (owner, 2026-12-29). The person's yes is for
  that site alone: another host, by a link or a redirect, is refused. Refused by the owner: the list alone, which
  omits the charges on 87 % of the French cards measured.
- **It goes on to the next page while the last one held something new**, five pages at most, and reads all five when
  it has not for a day: not every list is in the order of dates. Beyond them it says that there is more. A look that
  was cut starts the next time at the page it missed.
- **A site that refuses a plain reader is said to refuse it.** Nothing is done to pass for a person.
- **The server tells the items apart, without a model**: by the list that the page publishes for machines, else by
  what repeats in it. Refused: a model that cuts the page, at a call a look.
- **A page that is no longer that list could not be looked at**: no item where there were some, another path, another
  shape. Its items did not leave. After three such looks the mission says so and shows what it reads now: the person
  says whether this is still their list, be it empty.
- **An item has left when its own page says so, or when a look at all the pages did not find it.** It is then "no
  longer there", never sold: a look at the first page alone says nothing of the others.

### Which item is which

- **The same address is the same item**, without its fragment nor what follows it to track, as long as the rest still
  tells the items apart. What changes at each look in an address that otherwise stays is dropped too: LinkedIn's end
  so.
- **An item shown twice is one**: the same address with the same text, on one page or two.
- **An address that different items share names none of them**; they are known by their text. An item known already
  keeps its verdict and its refusal.
- **The same text at another address "looks like" the other**, and both show. Each is judged for itself, and a refusal
  is for the one that the person meant.
- **A site whose addresses keep nothing from one look to the next cannot be followed**, and the mission says so.
  Refused: to know its items by their text, since dates move and would bring them all back as new.
