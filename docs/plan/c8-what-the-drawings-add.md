# C8 What the drawings add

**Goal.** What [the two drawn interfaces](../desktop.md) show, that Pluto has never had and that no other milestone brings.
C4 lists what Pluto does today and C6 brings it back: without this file, what is new would be in neither.

The drawings were read whole for it on 2026-12-29, page by page, and compared with today's client, its server and the plan.

| Part | Today | Under the screen |
|---|---|---|
| **Profiles**: made, named, deleted; a project moved from one to another; what waits in all of them in one list ([ADR-0123](../adr/0123-a-profile-is-a-server-of-its-own.md)) | One server, one profile | A folder, a port and a start for each server; C5's trial of two side by side comes first |
| **The Dashboard**, in a window of its own if wanted | Nothing | Tokens a minute over the last hour, the last values of each thread, a feed of what agents do ([what the server does not send](../desktop.md#what-the-server-does-not-send-yet)) |
| **The capsule** ([ADR-0125](../adr/0125-how-a-request-is-answered-and-where-it-shows.md)) | The system's notifications | Nothing of the server's; uwui's surface above the other windows, which comes after its 1.0 |
| **Several models on one question of a chat**, side by side, one kept; mid-chat model switching | In code alone, a thread and a worktree for each | Sibling threads via `thread.fork` / `chat_versions` (read-only isolated until winner picked; sequential on the 4 GB HP and phone with quota warning); mid-chat switch obeys `memory.receives` and carries `ChatGuard` taint |
| **Chats locked away**, out of the list, search, memory and notifications, on both clients | Nothing | **True encryption at rest** in a separate encrypted storage/profile (owner, 2026-12-29), with a threat model covering SQLite, FTS5, backups, traces, CLI transcripts, `ChatMemoryReactor`, push alerts, Android drafts and `FLAG_SECURE` |
| **A conversation aloud**, on both clients | Dictation and reading aloud | Built only if [the trial](../chat.md#what-waits) says it is worth it |
| **Tasks that start on an event**: a check fails on main, a pull request gets a comment | At a time, every so often, or a web address called | Two events more, beside the scheduled tasks |
| **The changes**: a file ticked once read, a piece undone, another agent's remarks under the lines | Remarks of one's own under the lines; ticks on a pull request alone | A piece taken back without touching the rest; the ticks kept |
| **A project's page**: its worktrees with their size, freed in one press; an action that runs when a thread ends; actions proposed from its files | Clean-up by age; actions run by hand or in a new worktree | The size of each worktree; the end of a thread as a moment to run |
| **Settings of one's own data**: the keys given to agents, listed and forgotten; all exported as files; past conversations of other assistants brought in | A chat exported alone | The list of the keys without their values; the export; the import, which [the owner decides later](../chat.md#what-waits) |
| **The first opening**: the agents found on the machine, each ready, to sign in or to install | "Add a project to start" | Nothing new |

**What is under the screens comes first, without uwui** (owner, 2026-12-29): the last column, on the server and in `pluto-core`, is
built once the chat, the Bot and the Library are done ([the plan](../PLAN.md#the-chat-the-bot-and-the-library)). It opens with a
framing session, which cuts it into milestones and begins with the trial of two servers side by side. The capsule and the
conversation aloud are not of it.

**Order of the screens.** After C6. The profiles come first, since the list of what waits, the settings and the phone's pairing stand on them. The
capsule holds nothing back: it comes when uwui can draw it.

**Out of scope.** The two kinds of the Library for games, which [the owner took out](../library.md#what-is-already-settled).

**Done when** each part is there or refused by the owner; the capsule may wait for uwui after the stage has ended.
