# The rules in force

One page for each topic: what a change must respect, why, and what was refused. No other record of a decision is
written; Git keeps what a page said before.

```sh
scripts/rules.py <path>...   # the pages that concern these files: read them before changing the files
scripts/rules.py             # checks the pages; scripts/check.sh runs it
```

The pages so far: [the checks and CI](checks.md), [following T3 Code](following-t3-code.md). For any other topic, the
[older records of decisions](../adr/README.md#topics-without-a-page), the ADRs, still rule: that table names them. The
milestone that touches a topic writes its page from them, then takes its row out of the table. They are never all
written at once: much would describe a client about to be replaced.

## Changing a rule

- **The page changes in the commit that changes the rule**, the new one in the place of the old one. The commit's
  message says what changed, and why.
- **`(owner)` after a rule** means that the owner decided it, and alone changes it. Another may be changed with a
  reason, told in the report or the pull request.
- **A decision whose topic has no page yet** is written in the [file of its milestone](../plan/README.md), or starts
  the page.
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
- The check refuses a page of another form, and a rule in force that cites a path or a name that the repository no
  longer holds. It cannot tell that a rule is true: the review does.
