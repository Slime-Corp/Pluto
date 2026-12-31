# How a mission searches the web by itself

Concerns: `frozen/crates/pluto-core/src/bot.rs`, `frozen/crates/pluto-core/src/bot`, `frozen/src/ui/bot`,
`docs/bot-bt5.md`

A mission that looks for pages that nobody named. What it makes of them:
[ideas at a date](a-mission-brings-ideas.md), [the answer to a question](a-mission-follows-a-question.md), [sites that hold a
list](a-mission-finds-sites.md). What holds for every mission: [the Bot's missions](bot-missions.md). Why, and in what order: [BT5](../bot-bt5.md).

## Not built yet

[BT5's session 2](../bot-bt5.md#in-sessions) brings these; the first has built, on the server's branch `bot-bt5`, what finding sites needs of them.
Until then a mission reads only what the person named.

### With what

- **Brave's search, by the server's own call, with the person's key** (owner, 2026-12-31), the key of the chats' settings. The mission stays with it when the
  chats change engine. Refused by the owner: Exa, whose terms let it train on what is searched; no key at all. Refused: the
  search built into an agent, whose words are the model's and leave several at once.
- **Without a key or a model, no mission searches**, and the form says so.
- **Nothing of the engine's answer is kept once the outing ends, or a day later when it was cut**: its terms forbid storing results, "in whole or
  in part". What stays is what Pluto read itself on the pages that it opened, their address included. A stop in between takes the same results up again and pays nothing twice.
- **The person's words are searched as they are**: the engine's own spelling is off, the country and the languages are the mission's, and no window of dates is
  set, which leaves out pages without a date.

### Its words

- **The person approves the first searches, then the Bot chooses freely** (owner), so that it can follow what it learns. This changes, for these
  missions alone, their decision of 2026-12-29 to approve every word. Refused by the owner: a yes to each new search; words that they type
  themselves, which find what they know already.
- **What chooses the words knows nothing private.** That call gets the public description, the words searched before, how many pages each gave that were not opened yet, and what the pages
  opened say. It gets neither the private field, nor what was told, kept or refused. So a page that orders it to search something has
  nothing to have it betray: at worst it wastes searches.
- **Each search has 200 characters at most, without an address, a line break or an operator of the engine**, or is dropped and counted.
- **Every search is in the journal, word for word, with its time**, and the mission's page shows the last outing's. The person can bar a word, which no search then holds.

### The private field

- **A mission that searches has two fields: what may be searched, and what is private** (owner). The form says which is which. Refused by the owner: all in public.
- **Four calls, each with what it needs**: one chooses the words; one sorts titles, to say which pages to open, from the public field alone; one judges
  the pages with the private field; one writes what is told and picks its quotations, without it. So no search, no page opened for the first time and no
  word that is told comes from the private field.
- **The call that judges answers numbers, and words copied from the page**, never a reason of its own, as with [a private text](a-mission-and-private-texts.md#a-text).
  Both stay on the mission's page: a quoted "200 m from the dialysis centre" would tell the sentence.
- **Which finds are told does depend on it.** The form says that who reads a notice may guess, and so may a site whose page, once told, is read again.

### An outing

- **The person chooses the pace, once a day at most** (owner), a week at first. Refused by the owner: weekly alone; monthly.
- **Eight searches of ten results at most, in two rounds**, then twenty pages opened, or ten read longer for a question. That is ten calls: two choose words, two sort forty titles, five
  judge, one writes, which alone may take 50,000 characters. An answer also read as a text takes one more. The engine's extra extracts are not asked.
- **An outing books its ten calls in the Bot's day before it starts**, or waits a day at most, then goes before the lists. The form refuses missions whose outings alone exceed that day, and says what is left for the lists.
- **An address is known once Pluto opened its page**, not when a search gave it: one left out is sorted again. One that refused, or failed on two days, is left alone for thirty days, as if
  known. One opened is read again when it is a source of something told.
- **Each search has its first unopened result opened, whatever the sort says**: a title may order the model to leave the others out.
- **A page found so is opened only if the site's `robots.txt` allows it, and the engine does not label it as closed to AI use.** A page that a person names is theirs to
  answer for. Its failure refuses; its absence, or a 403, allows. No link in a page is followed.
- **Five hundred searches in thirty days for the whole Bot, at first**, each counted before it leaves: the chats keep a part of the free plan. The
  person changes it. Past it, an outing could not search.
- **An outing ends in one of three ways: something, nothing, or could not search.** The last is for a key refused, a plan used up, an answer that is not the engine's,
  every search empty, or half of the pages unreadable. It is tried again the next day and said the second time. Never "nothing new".
- **A mission whose searches give nothing unopened for four outings says that it runs dry**, and offers its description to be changed.
