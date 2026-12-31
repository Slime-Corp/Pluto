# How a mission follows a question

Concerns: `frozen/crates/pluto-core/src/bot.rs`, `frozen/crates/pluto-core/src/bot`, `frozen/src/ui/bot`,
`docs/bot-bt5.md`

BT5's second kind of report: an answer kept up to date, on the ordinary web. How it finds pages: [how a mission
searches](a-mission-searches.md). Its first cousin, asked once by hand: [a chat's research](research.md). Why, and in what order
it is built: [BT5](../bot-bt5.md).

## Not built yet

[BT5's sessions 6 and 7](../bot-bt5.md#in-sessions) bring these. Until then a question is asked again by hand, in a chat.

### The answer

- **The answer is a list of points, twenty at most** (owner, 2026-12-31), each a sentence with one to three quotations found on their pages. Refused: one text that a model rewrites
  each time; tried on documents, twenty rounds lose a quarter of them.
- **The person chooses for each mission to also read it as a text** (owner). It is composed anew from the points when they change, never from the text before, and says that the points
  are what holds. What it cites are points; one that names none of them is not shown.
- **The model answers for each find, and touches nothing else**: supports a point, adds one, contradicts one, or is beside the question. The server applies it. A
  find without an answer is "not judged", and waits.
- **What changed is computed by the server**, from its rows. No model is asked what is different.
- **A point that is to be added when there are twenty waits**, and the person says which one leaves.
- **"This is wrong", on any point, takes it out**, and what says the same is not added again. The person's word wins over every page.
- **No scientific paper is sought as such** (owner): neither journals, nor preprints linked to their articles, nor withdrawn studies.

### When sources disagree or change

- **A page that says the contrary makes a point "contested", with both sides and their dates** (owner). That words are on a page proves that they are written there, not that they are
  true. Refused by the owner: the latest wins, by which one false page rewrites the answer; to ask them each time.
- **A point is replaced only when none of its quotations is on its page any more, or when two sites that do not copy each other say otherwise.** The same passage on several sites is one source.
- **A quarter of the pages quoted is read again each week, without a model** (owner), so each within a month. Words that are gone mark the point with the date,
  and it is judged again at the next outing. A page that no longer answers leaves its point, marked "its page is gone since". One that
  could not be read says nothing. Refused by the owner: to read them only before speaking; never.
- **Every statement keeps its dates**: when its words were first read, last found, and what the page itself says.

### When it speaks

- **When the answer changes** (owner): a point contested or replaced, or one added that the model calls important to the question. The message has the point, before and after, with its sources. Refused by the
  owner: a date, most often to say that nothing moved; both.
- **Its page always says when it last searched, and with what success.** [Could not search](a-mission-searches.md#an-outing) is told the second time.
- **Each state of the answer is kept with its date**, in the mission's file, as rows: any earlier day can be read again beside today's.
