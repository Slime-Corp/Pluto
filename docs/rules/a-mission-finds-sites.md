# How the Bot finds sites that hold a list

Concerns: `frozen/crates/pluto-core/src/bot.rs`, `frozen/crates/pluto-core/src/bot`, `frozen/src/ui/bot`,
`docs/bot-bt5.md`

For a purchase, a home or a place: BT5 helps to find the lists that [a mission follows](a-mission-follows-several-lists.md). How it
searches: [the engine and its terms](a-mission-searches.md#with-what). Why, and in what order it is built: [BT5](../bot-bt5.md).

## Not built yet

[BT5's session 1](../bot-bt5.md#in-sessions) has built the server's half on the server's branch `bot-bt5`, which `pluto-next` takes after session 7; session 8
brings the form. Until then the person pastes the address of each list.

- **A button, "Find sites", in the form of a mission of lists** (owner, 2026-12-31), where a list is given or added. Nothing runs when it is not pressed. Refused by the owner:
  a mission that searches each month, whose fourth list has no place; nothing at all.
- **The person types the very words that leave**, "letting agencies Rennes": no model is asked, and the form says that they are public. It offers nothing drawn from the mission's
  private text.
- **No offer is told from a search.** Prices there are often wrong, and what the engine gives may not be stored. Only the site is proposed.
- **It opens the pages of the first twenty results, a site's one after the other until one holds a list, then shows five sites at most, with three items read on each**, so that the person sees that it is their list. It stops
  once five have a list with amounts. Those that refuse a program are named, with their reason, and offer nothing to tick. Those that the engine labels as closed to AI use are counted
  and not named: their names are its answer, [which is not kept](a-mission-searches.md#with-what).
- **A page is offered when it has five items or more, each with a page of its own on that site, and half with an amount.** The reader of BT3 finds a "list" on
  nearly any page: on 266 of 269 articles and documents. None of them passes this. A part of the same page is no page of its own, and four items in five must have one. A list without
  amounts is shown apart, last, "to look at yourself", unless its items are the subjects of a forum or the pages of an encyclopedia: 20 of the 269 are, most of them real indexes of articles.
- **It proposes a site, the person gives the list**: the page that a search finds is seldom the filtered one. The form says to open the site, set its filters and
  paste the address; the page found can also be ticked as it is. Either way the [yes to what was read](a-mission-follows-several-lists.md#the-lists) stays.
- **A site shows since when its name is registered, and that Pluto does not check who is behind it** (owner). Most false shops of a recent survey were a few months old, and an
  old site may deceive too: so a date, never a mark of trust. "Not known" where the registry says nothing, and for a shop under
  its builder's name, whose age would be the builder's. Refused by the owner: the reminder alone.
- **With its one search, "nothing" is said when the engine itself answers that it has no page.** An outing whose searches are all empty could not search.
- **One at a time for the whole Bot, and it goes on when the form is closed.** A pause or a stop cuts it, and it is taken up from its last step.
