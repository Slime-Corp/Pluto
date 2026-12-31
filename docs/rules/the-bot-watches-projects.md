# How the Bot watches the person's projects

Concerns: `frozen/crates/pluto-core/src/bot.rs`, `frozen/crates/pluto-core/src/bot`, `frozen/src/ui/bot`,
`docs/bot-bt5.md`

BT5 tells of flaws in the libraries that a project uses, and each week of what moves in them. What the Bot does already for a
project: [its tests and releases](the-bot.md#what-it-does). Why, and in what order it is built: [BT5](../bot-bt5.md).

## Not built yet

[BT5's sessions 4 and 5](../bot-bt5.md#in-sessions) bring these. Until then GitHub's own mail tells of them, once its alerts are turned on.

### Flaws

- **They are GitHub's alerts, read once a day through the `gh` that the server uses** (owner, 2026-12-31), for the repositories that the person ticks. GitHub holds their lists of libraries already: no name
  goes elsewhere. Refused by the owner: a scanner on the computer. The one tried answers "clean" for what it could not check; and both at once.
- **The person turns the alerts on, at GitHub.** A repository where they are off, or that the account may not read, is "not checked", with why: never "no flaw". Pluto
  changes nothing there.
- **What rings: a flaw called high or critical, and a library that somebody booby-trapped** (owner), unless it serves development alone. The rest waits for the
  week. Refused by the owner: critical alone; all of them. One without a severity says so, in the week's message.
- **One line for each library**, for all its flaws and all the projects, with the version that repairs them all: flaws come in bursts, 61 in a week on one list of 2,553 packages.
- **The first look gives one state of things, never a burst of alerts.**
- **A flaw is one, whatever its numbers**: those that name each other are the same.
- **"I know" silences a flaw** (owner), with a reason if the person likes. It comes back if its severity rises, or if it joins the public list of flaws that are
  exploited, CISA's, which the server reads whole. It stays counted in the week. Refused by the owner: each Monday; after a month.

### What "repaired" means

- **Three states** (owner): "a version that repairs it is out"; "applied on your main branch at such a commit"; "no longer reported: its notice changed". Until the first, it is "no repair yet". One closed for
  another cause says it when Pluto read it, closed at GitHub by hand or by a rule, or its list moved, and else "no longer reported, cause not known".
- **"Applied" is said only when Pluto read the list of locked versions itself at that commit**, the one that the alert names, and every version there is out of the notice's range, or the
  library is gone. It reads the lists of Cargo, npm and pnpm; for another it is "not checked". An alert that closes proves nothing: a notice is withdrawn, a file moves. Refused by the owner: to believe GitHub's "fixed".
- **What runs on a computer or a phone is "not known", always**, and so is a repair merged by the library's authors and not released.
- **It is the main branch as GitHub has it.** Other branches, what was not pushed, and Nix's inputs are "not checked", which the page says.

### The week

- **On a day chosen**: the flaws still open; new major versions of the libraries that the project names itself; those that are abandoned or withdrawn. Smaller versions are
  counted. A project where nothing moved has a line.
- **A version of less than seven days is not proposed**, unless it repairs a flaw: a booby-trapped one is most often found within days.
- **The public registries of Rust and npm are asked by name**, and only for a library that the list of locked versions says comes from them. One of a private registry, of a folder or of a
  repository is never named there: it is "not followed", as those of another language. pnpm's list does not name the registry: the person sees the names before the first request, takes
  theirs out, and a new scope ("@name") waits for their yes. Refused: to read the settings of npm, which may hold a token.
- **A model sums up the notes of the major versions** (owner): one call without a tool, ten libraries at most, each sentence with a quotation that the server found in the notes. Notes that are missing or empty are said so.
  It is given the names of the libraries, never the project's. Refused by the owner: the bare list; the flaws alone.

### Its life

- **The watch has no end** (owner): it costs no call, and a flaw must not be missed because a date went by. The summary alone stops after three months without a yes, and says so.
- **A project that is private for the chats is "one of your projects" in a notice, an alert or what the Bot's agent reads**; its name is on the mission's page alone.
- **Notes and notices are texts from outside**: shown on one line, without links but the notice's own address, and never followed.
