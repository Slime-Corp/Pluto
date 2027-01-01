# What a mission does with a private text

Concerns: `frozen/crates/pluto-core/src/bot.rs`, `frozen/crates/pluto-core/src/bot`, `frozen/src/ui/bot`,
`docs/bot-bt4.md`, `scripts/chat-agents.mjs`

BT4 lets a person give a mission a text of theirs; [a list of what they have](a-mission-and-what-one-has.md) has its page. What holds for every private criterion: [the
Bot's missions](bot-missions.md). Why, and in what order it is built: [BT4](../bot-bt4.md).

## Not built yet

[BT4's session 5](../bot-bt4.md#in-sessions) has built these on the server's branch `bot-bt4`, which `pluto-next` takes after session 6; what a form or a page says comes with sessions 7 and 8. How, and all that
may go out: *What a person gives a mission of their own* in its `PLUTO.md`. Until then a mission knows the question and the sentences that the person typed.

### A text

- **It is for a mission of lists: pasted, or a file of plain text, 12,000 characters at most.** Refused for now: PDF and Word, whose readers keep words elsewhere.
  Nothing is read by itself on the person's disk, and a file is what it was on the day it was given.
- **Sentences are drawn from it once, and they alone serve** (owner, 2026-12-31). One call of the mission's model, with that text and no
  other, proposes ten at most, each beside its passage; what no sentence took is shown too, the rest of a sentence taken in part included, since a detail may be missed. The person corrects them and agrees.
  Refused by the owner: to send the whole text at each reading, beside pages that may try to draw it out.
- **That call has a yes of its own**, which says to whom the whole text goes, amounts included, and who pays. It counts as a reading. Checked
  with the real programs by `scripts/chat-agents.mjs --draw`: no tool, and the text nowhere else.
- **An amount goes to the field of the amount**, which [no call that judges is told](a-mission-judges.md#how-it-judges), never into a sentence. The
  sentences count among the twenty of a mission. A drawn one that says a sum is refused, the person's own corrections included.
- **The agreed sentences travel with the items to be judged**, as those that the person types. The form says so, and says it again when another
  model is to judge.
- **The mission keeps the text** (owner), so that other sentences can be drawn when the person asks. It is then in its file and in the day's copy.
  Refused by the owner: to forget it at once.
- **OpenCode may serve, and the form says what it leaves** (owner): what it was sent stays for a while in a file of its own, which Pluto cannot clean
  ([the debt](../debt.md)) and the person's plugins see. Refused by the owner: to keep it from these missions.
- **The site may guess a private sentence from the pages that are opened, and the form says so** (owner). The pages opened are those of the items that may
  suit, private sentences counted, and each day those that the person keeps. Refused by the owner: to choose them by the question alone, which tells the site
  nothing and takes more pages and readings. This narrows [the rule for private criteria](bot-missions.md#not-built-yet):
  no private word is in a request, but what is asked for depends on them.
- **In a mission that has a text, all the sentences are private**, those typed beside it too, and what follows is of these missions alone. One that had a text or a list stays so once it is taken back. The
  question, the title and the person's notes are not private: nobody said that they were when they typed them.
- **No reason in the model's words**: it answers the number of the sentence that decided, which the mission's
  page shows. A free one could carry private words to a notice or a phone, or to a page that asks for them.
- **Notices, alerts, the journal and the Bot's agent get neither the text, nor its sentences, nor that number**, nor which of them an item leaves unanswered.
  The agent does not get the words that a verdict rests on either: "200 m from the dialysis centre", quoted, tells the sentence.

### Taking it back

- **The person takes back a text, a sentence or a list at any time, once the mission ended too.** The words go from the file, what was asked before, its copy and
  the notices, with what was drawn from them. The amount stays: the person agreed to it in a field of its own. It closes the turn under way, whose answer is dropped, and one that a stop cut is finished at the next start.
- **Every verdict given with them in the call goes at once, with the words quoted for it.** The form gives [the cost and the choice](a-mission-keeps-a-shortlist.md#other-criteria): those items
  judged again, or what comes alone: the earlier ones are then marked, and out of the queue. Without a list of what one has, what named nothing of it waits under that same choice. In a mission that ended, the items stay, without a verdict.
- **A sentence that the person removes or words otherwise is not taken back by it**: the mission keeps what was asked before, lists these too, and takes each back when asked. What was judged since without a
  thing keeps its verdict once that thing is taken back.
- **Two devices never undo each other**: a form opened before something was given or taken back is refused. Else an old form would give again, in silence, what was taken back.
- **It says what it cannot take back**: an alert that a phone already showed, what the provider holds, what OpenCode left, what the Bot's agent read while the mission had nothing private, and any damaged file set aside, by its name.
