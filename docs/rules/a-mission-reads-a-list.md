# How a mission reads a list

Concerns: `frozen/crates/pluto-core/src/bot.rs`, `frozen/crates/pluto-core/src/bot`, `frozen/src/ui/bot`,
`docs/bot-missions.md`

The first mission, BT3: a person gives the address of a public list and says what they look for. What holds for every
mission: [the Bot's missions](bot-missions.md). What follows the reading: [how it judges and
tells](a-mission-judges-and-tells.md). Where it is kept, and its limits: [what a mission
keeps](what-a-mission-keeps.md).

The server does it: how is in `pluto-server`, the section *What a mission reads* of its `PLUTO.md`, whose tests hold a
made-up page for each shape of list. Nothing calls it before [BT3's fourth session](../bot-missions.md#bt3-in-sessions).

## What it reads

- **The list, its next pages, and the page of an item** (owner, 2026-12-29), **on that site alone**: another host, port or
  a less safe protocol, by a link or a redirect, is refused before it is asked. `www.` is another host too. Refused by
  the owner: the list alone, which omits the charges on 87 % of the French cards measured.
- **It goes on to the next page while the last one held something new**, five pages and 300 items at most, and says when
  there is more. The look after one that was cut reads all the pages. Refused: to start again at the page missed, since
  what the pages hold has moved from one to another by then.
- **A site that refuses a plain reader is said to refuse it.** Nothing is done to pass for a person.
- **The server tells the items apart, without a model**: by the list that the page publishes for machines, whose cards
  give the words when it shows them, else by what repeats in it. Refused: a model that cuts the page, at a call a look.
- **What a page shows under "no result" is from elsewhere**: it has no item, and what it says is kept to be shown. "Cart:
  0 items" in a header, or the words of a closed box, are not the list's.
- **The page of an item is where its name leads**, never its maker's page, nor an address that does something, such as
  "add to favourites" or "delete": none is ever asked. An item with no other link has no page.
- **A page that is no longer that list could not be looked at**: no item where there were some, another path, a
  parameter lost, another shape. Its items did not leave.
- **An item is gone when its own page says so**: an answer of 404 or 410, a title or a heading, not a word in its text.
- **Two lines of a card are never joined without a mark**: "Paris 3" beside "780 €" would read as one amount.
- **A page is read in steps**, none of which holds the server for more than the 377 ms [measured for a
  watch](../measurements.md#the-bot). The server's tests check it on pages made to be slow; one that still takes too long
  is given up, and said so.

## Which item is which

- **The same address is the same item**, without its fragment nor what follows it to track, as long as the rest still
  tells the items apart. What changes at each look in an address that otherwise stays is dropped too: LinkedIn's end
  so. It takes three items whose words stayed, half of the look, and nearly all of them: fewer may be items put there
  again.
- **An item shown twice is one**: the same address with the same text, on one page or two.
- **An address that different items share names none of them**; they are known by their text, less how long ago they
  were put there.
- **The same text at another address "looks like" the other**, and both show.
- **A site whose addresses keep nothing from one look to the next cannot be followed**, once three items show it. Refused: to know its items by
  their text, since dates move and would bring them all back as new.

## Not built yet

It comes with [BT3's sessions](../bot-missions.md#bt3-in-sessions), the fourth and those after it.

- **It shows what it read before it starts**: the page's title, how many items, three of them. Nothing is followed,
  and no model called, before the person's yes. Of 17 real lists, 2 were read wrong, and a search without a result
  showed other towns' flats.
- **The page of each item that may suit is opened** (owner, 2026-12-29), not of every one.
- **It reads all five pages when it has not for a day**: not every list is in the order of dates.
- **After three looks at a page that is no longer that list** the mission says so and shows what it reads now: the person
  says whether this is still their list, be it empty.
- **An item has left, too, when a look at all the pages did not find it.** It is then "no longer there", never sold: a
  look at the first page alone says nothing of the others.
- **An item known already keeps its verdict and its refusal**, also when another comes to share its address. Items that
  look alike are each judged for themselves, and a refusal is for the one that the person meant.
- **The mission says that a site cannot be followed**, when its addresses keep nothing.
