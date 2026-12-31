# What a mission does with a private text

Concerns: `frozen/crates/pluto-core/src/bot.rs`, `frozen/crates/pluto-core/src/bot`, `frozen/src/ui/bot`,
`docs/bot-bt4.md`

BT4 lets a person give a mission a text of theirs, or a list of what they have. What holds for every private criterion: [the
Bot's missions](bot-missions.md). Why, and in what order it is built: [BT4](../bot-bt4.md).

## Not built yet

[BT4's session 5](../bot-bt4.md#in-sessions) brings these. Until then a mission knows the question and the sentences that the person typed.

### A text

- **It is pasted, or a file of plain text, 12,000 characters at most.** Refused for now: PDF and Word, whose readers keep words elsewhere.
  Nothing is read by itself on the person's disk, and a file is what it was on the day it was given.
- **Sentences are drawn from it once, and they alone serve** (owner, 2026-12-31). One call of the mission's model, with that text and no
  other, proposes ten at most, each beside its passage; what no sentence took is shown too, since a detail may be missed. The person corrects them and agrees.
  Refused by the owner: to send the whole text at each reading, beside pages that may try to draw it out.
- **That call has a yes of its own**, which says to whom the text goes and who pays, and counts as a reading.
- **An amount goes to the field of the amount**, which [no model is told](a-mission-judges.md#how-it-judges), never into a sentence.
- **The agreed sentences travel with the items to be judged**, as those that the person types. The form says so, and says it again when another
  model is to judge.
- **The mission keeps the text** (owner), so that other sentences can be drawn when the person asks. It is then in its file and in the day's copy, and
  goes nowhere else. Refused by the owner: to forget it at once.
- **The site may guess a private sentence from the pages that are opened, and the form says so** (owner). The pages opened are those of the items that may
  suit, private sentences counted. Refused by the owner: to choose them by the question alone, which tells the site
  nothing and takes more pages and readings. This narrows [the rule for private criteria](bot-missions.md#not-built-yet):
  no private word is in a request, but what is asked for depends on them.
- **No reason in the model's words** in a mission that has private sentences: it answers the number of the sentence that decided, which the mission's
  page shows. A free one could carry private words to a notice or a phone, or to a page that asks for them.
- **Notices, alerts, the journal and the Bot's agent get neither the text, nor its sentences, nor that number.**

### A list of what one has

- **One thing a line, a name then anything**: a package and its version, a book, an appliance; 3,000 lines at most. Those that could not be read are counted.
  Refused: a reader for each format of lock file, which serves one occupation.
- **The server matches the names in each item and on its page, and this sorts, never puts out.** What names nothing of the list is not judged; it stands
  apart, counted, and can be opened. Refused: to put it out in silence; of 29 real advisories that concerned a list, eight did not name it as the list does in their title.
- **Every item's page is opened, whether it matches or not**, within the eighty a day: a card seldom names all, and the site learns nothing of the list by it.
- **The model is given the name that matched, never the version nor the rest of the list.** It says whether that is the thing named: "which" and "read" are packages and
  words.
- **Both sides are shown, and the person concludes** (owner): "your list of 3 March has ws 7.5.9; the notice says before 7.5.16". Refused by the owner: to
  compute it now, where versions follow other rules in each language and a wrong "not concerned" is costly. The sure answer comes with
  [BT5](../bot-missions.md#milestones-after-bt2).
- **Nothing found is never "nothing concerns you".** The message says when the list was given, how many lines were not read and what period the
  lists cover. What changed on the person's side since is unknown.
- **After thirty days it asks for a newer list**, once. The newer one is compared with all that the mission kept, items gone from
  the lists included.

### Taking it back

- **The person takes back a text, a sentence or a list at any time, once the mission ended too.** The words go from the file, its earlier versions, its copy and
  the notices, with what was drawn from them. The page says that the provider may still hold what it was sent, and names any damaged file set aside.
