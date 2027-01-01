# The rules in force

One page for each topic: what a change must respect, why, and what was refused. A decision is written here and nowhere
else, but for one that waits for its [milestone](../plan/README.md); Git keeps what a page said before.

```sh
scripts/rules.py <path>...   # the pages that concern these files: read them before changing the files
scripts/rules.py             # checks the pages; scripts/check.sh runs it
```

The pages so far: [the checks and CI](checks.md), [following T3 Code](following-t3-code.md),
[the Bot's missions](bot-missions.md), [how one reads a list](a-mission-reads-a-list.md),
[judges](a-mission-judges.md), [tells](a-mission-tells.md) and [what it keeps](what-a-mission-keeps.md), how one is to
[follow several lists](a-mission-follows-several-lists.md), [keep a shortlist](a-mission-keeps-a-shortlist.md), [unite adverts](a-mission-unites-adverts.md),
[follow terms](a-mission-follows-terms.md), [as it reads them](a-mission-reads-terms.md), and [use a private text](a-mission-and-private-texts.md) or
[a list of what one has](a-mission-and-what-one-has.md), how one is to [search the web by itself](a-mission-searches.md), [bring ideas](a-mission-brings-ideas.md),
[follow a question](a-mission-follows-a-question.md) and [find sites](a-mission-finds-sites.md), how the Bot is to [watch projects](the-bot-watches-projects.md),
[the Library's kinds](the-librarys-kinds.md), [the Library's images](the-librarys-images.md),
[its sounds and videos](sounds-and-videos.md),
[what agents made](what-agents-made.md), [looks, directions and "Build it"](looks-and-directions.md),
[local plugins](local-plugins.md), [Office files](office-files.md), [what a chat's agent is given](a-chats-agent.md), [a chat's files](a-chats-files.md),
its [sounds and videos](a-chats-recordings.md),
[what shows under a chat's answer](under-a-chats-answer.md), [a chat's research](research.md), [the chat beyond CH5](chat-beyond.md),
[what the chats remember](memory.md), [what they may read of the owner's](connectors.md) and [of the web](connectors-on-the-web.md), [what may leave a chat](what-may-leave-a-chat.md),
[the phone's alerts](phone-alerts.md), [the Bot](the-bot.md), [its face](the-bots-face.md), [when it writes first](the-bot-writes-first.md),
[its rights](the-bots-rights.md)
[its conversation](the-bots-conversation.md) and [the Bot on the phone](the-bot-on-the-phone.md), [what Pluto writes itself](independence.md). For any other topic, the
[older records of decisions](../adr/README.md#topics-without-a-page), the ADRs, still rule: that table names them. The
milestone that touches a topic writes its page from them, then takes its row out of the table. They are never all
written at once: much would describe a client about to be replaced.

## Changing a rule

- **The page changes in the commit that changes the rule**, the new one in the place of the old one. The commit's
  message says what changed, and why.
- **`(owner)` after a rule** means that the owner decided it, and alone changes it. Another may be changed with a
  reason, told in the report or the pull request.
- **A decision whose topic has no page yet** starts the page, unless a milestone to come owns the topic: then it is
  written in that [milestone's file](../plan/README.md).
- **A rule read in an ADR carries no `(owner)`.** The owner decided those on what Pluto does and how it looks, on its
  architecture, formats, platforms and dependencies, on security and on privacy: ask before changing one.
- **Two rules that contradict each other**: the later is right when that is plain; else ask the owner.
- **A rule that a type, a test, a lint or CI comes to hold** leaves the page, unless its reason must be kept.

## Writing a page

```markdown
# When the client draws

Concerns: `frozen/src/app.rs`, `frozen/src/ui`

- **A hidden window draws nothing.** Why, in a sentence. Refused: what someone would try again, and why not. Checked
  by `frozen/tests/ui.rs`.

## Not built yet

- **What is decided and does not exist.** What brings it, and what holds until then.
```

- A rule is what a change must respect, and what a newcomer would undo: one to four sentences.
- Left out: how the code does it, a contract or a figure that the code's documentation states, history.
- A page answers one question, in under 1,000 words. Past that, it is cut in two.
- The check refuses a page of another form, and a rule in force that cites a path that the repository no longer holds,
  or a name of the code that it can tell from a plain word (`has_room`, `Surface::rate`). It cannot tell that a rule is
  true: the review does.
