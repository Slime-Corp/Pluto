# Specification

What the desktop client keeps, gains and leaves out, as the owner decided it in November 2026
([ADR-0022](adr/0022-the-triage-row-by-row.md), [ADR-0023](adr/0023-the-specification-accepted.md)). It is read
again when the client moves to uwui: the [list of what Pluto does](plan/c4-the-parity-list.md), written from the
code, replaces it, and [The desktop](desktop.md) says how it looks.

- Numbers in brackets are rows of the triage (`1.27`) or families (`family 3`), kept
  [under the archive's tag](https://github.com/Slime-Corp/Pluto/blob/archive/harness-2026-12-28/docs/features.md) with this specification's other sections: the server that will not be
  built, its protocol, the phone.
- The stages named here are the old ones.
- The budgets are in the [quality bar](ROADMAP.md#quality-bar).

## 1. What holds everywhere

- **Every agent alike.** Every first-rank agent (Claude Code, Codex, Antigravity, Pluto's loop) has steering, interrupt, resume, checkpoints,
  approvals, the plan and its usage, native or supplied by Pluto. A grid of tests on recorded
  sessions says, per agent and ability, native, supplied or impossible (ADR-0017).
- **Nothing at rest.** No part runs, polls or draws while there is nothing to do. State is read when
  it is used or pushed by events: providers' status when the picker opens or a session starts
  (16.11), a pull request's state on events, its forge polled only while it is followed (11.12),
  generated images on events (31.32), the dashboard's quotas and machines on events, their last
  values kept at rest (1.28).
- **Instant.** No common action shows a loading state; a thread visited before shows whole in the
  frame after the click (ADR-0017).
- **Nothing is lost.** Drafts, pending review comments, threads, worktrees with uncommitted work and
  history survive a crash, a cut, an update or a migration. Every format is versioned and
  migrated; writes are atomic; a migration backs up first ([ADR-0008](adr/0008-storage-and-the-history-moved.md)).
- **Private.** Pluto needs no account and no cloud. Only the agents' own traffic leaves, each to its
  own vendor and cut to the least that keeps the agent whole, and Pluto shows which (ADR-0017,
  [ADR-0081](adr/0081-the-engines-sandboxes-and-what-leaves-the-machine.md)), with one exception: an image or link icon in an answer loads by itself only when its exact URL
  appears in content the model did not shape (a cited source, a fetched page, an MCP result), without a query string when it comes from a tool's result, never from a special-purpose address,
  only from a host the thread's sandbox allows; any other loads on a click; never through a third party (2.5, [ADR-0072](adr/0072-privacy-secrets-and-the-sandbox.md)). Pluto downloads nothing of
  its own accord: models, catalogs and agents' programs only on the owner's request. It never reads
  an agent's stored credentials ([ADR-0072](adr/0072-privacy-secrets-and-the-sandbox.md)).
- **Keyboard first**, the mouse complete; WCAG 2.2 AA with a screen reader; reduced motion and
  transparency followed.
- **Tokens.** Everything Pluto adds to an agent (tools, instructions, memory) is measured and can be
  turned off per thread; a turn costs at most 5 % more tokens than the agent alone (ADR-0017).
- **Configuration** lives in the interface and in readable TOML files, per machine and per project,
  which the owner's NixOS can write; a value is inherited from default to machine, project and
  thread, and the layers icon says where it comes from (19.3 to 19.7); the server's settings are
  checked, saved and announced to every client (19.26). A value a read-only file fixes, as NixOS
  writes them, shows locked, with its file named.

## 4. The desktop client

Pluto's own look on uwui (ADR-0003, ADR-0016); its base built at Stage 5, the rest at Stage 6.

### 4.1 The dashboard

The home screen (family 1, ADR-0022):
- a grid of thread cards, the threads that work first, then the latest; filtered by project or
  machine, the filter kept (1.0, 1.2, 1.25);
- a card shows the thread's title and project, its state and its live line (what it does, for how long), its agent, model
  and machine (1.3, 1.5); a draft carries a mark (1.12); a parent's children fold under it, a
  delegation to another provider alike (27.14);
- on a card: approve, answer, stop, send a message, pin, settle, snooze, from the keyboard too
  (1.9, 1.27);
- sections for pinned, live, snoozed and settled threads, their folding kept (1.1);
- multi-select and its menu, a sweep along the list, a thread dragged between sections or onto a
  composer, files dropped on a thread, the undo notice (1.13 to 1.16, 1.18);
- a hover card with branch, worktree, terminals, pull requests, model, earlier agents and error
  (1.4, 1.17);
- the thread's one menu: rename in place, pin, settle, snooze, regenerate the title, mark unread,
  copy, archive, delete, each confirmation as set (1.10, 1.11);
- the snooze's presets and dialog (1.7, 1.8);
- a strip at the top, updated on events and still at rest: each quota as a gauge, each machine's
  load and memory, the next scheduled
  tasks; a click opens their page (1.28);
- opening a thread puts it over the dashboard, with a compact list of threads beside it; a key
  returns (1.19, 1.20).

### 4.2 A thread

**The timeline** (family 2):
- answers as pages, full width; the owner's message in a light block above (2.8, 2.9);
- a finished turn begins with its summary: duration, files changed (unfolding to their list, a file
  opening the review there), commands run, result; then the answer; tools and thinking folded
  (2.10, 6.10);
- a running turn streams its text and shows its actions on one live line, with "working for…"
  (2.14, 2.15); thinking live in grey, then folded to "thought 40 s";
- tools grouped by step, runs of one kind merged, edits and commands one per line (2.12); an opened
  command as in a terminal: exit code, duration, coloured output, folded, run again (2.13);
- Markdown with tables, images, Mermaid, math, a safe subset of HTML (2.1, 2.3, 2.4); code blocks
  with highlighting, language, copy, line numbers, folding, wrap, open in an editor or saved, run in
  the terminal after confirmation (2.2);
- a cited path opens at its line, in Pluto or the owner's editor (2.5);
- a message copied as text or Markdown; edited and resent; forked from, to the same agent or another;
  a passage quoted into the composer or a side question (2.6, 2.7);
- an outline of the thread (messages, turns' summaries, questions, approvals) and keys to the
  previous and next turn; "scroll to end" (2.17, 2.18);
- dividers for interruptions, handoffs, forks, created threads, superseded attempts and compaction;
  the status line under the last message (2.11, 2.19, 1.24);
- a thread of 5,000 messages within the frame budget; a thread opens whole (2.16);
- subagents as cards that open their thread, neighbours folded; "subagent of" at the head; a
  lineage card with parent, forks, children, transfers and a workflow's phases, merging a fork and
  stopping a child (27.1 to 27.6);
- media: the lightbox, video, generated and tools' images, decoded off the interface's thread in a
  bounded cache (family 30).

**The composer** (family 3): the prompt's editor, mentions, a draft per thread, prompt history,
context chips, the queue and steering; local dictation, optional (ADR-0018); side questions that neither turn
the agent from its work nor fill its context.

**Requests and plans** (families 4, 5): approvals, questions and secrets entered privately; the
proposed plan refined, implemented, saved, or implemented in a new thread; both supplied to every
agent (ADR-0017).

**Rewind** (family 29): a thread rewound to a message, files included; undo; answers' versions.

**Notifications** (family 21): a thread finished or waiting, toasts, the composer's notices, the
triggers' notices; a tray icon while the window is closed.

### 4.3 The panel and its surfaces

A panel beside the thread, its tabs and their menu, a closed tab reopened, its state and width kept
per thread, maximized, a sheet in a narrow window; the review opened after a turn
when the setting says so (0.1 to 0.7).

- **Review** (family 6): unified or split; a tree of the changed files, each marked viewed until it
  changes; find in the diff; unchanged context expanded; whitespace, wrap, collapse; a hunk kept or
  rejected; comments on lines kept like a draft and sent in one batch; "Have it reviewed by…"
  another provider's agent (6.1 to 6.17). A full-window review mode beside the panel (6.0).
- **Files** (family 8): the project's tree by mouse and keyboard, search, a file dragged into the
  composer, a clickable breadcrumb; highlighted source; small edits;
  images, SVG and AVIF, Markdown rendered with its task boxes, CSV and TSV tables, video, HTML and PDF
  in place; a line commented for the agent; "open in" the owner's editor (8.1 to 8.12, 8.14).
- **Terminal** (family 7), as today: a drawer and tabs, splits and groups, links, selection added to
  the chat.
- **Browser** (family 9), optional: the server's tabs, back, forward, reload, address, DevTools, the
  local dev servers to open, control taken or given, an element commented for the agent, recordings
  watched; computer use's session watched in the same way (9.1, 9.2, 9.4 to 9.6, 9.9 to 9.18).
- **Artifacts** (families 15 and 25): agents' pages and MCP apps open whole here, in uwui's isolated
  web view, without network or files by default; a preview stays in the thread. Versions, replayed,
  exported, changed in the conversation; open in the system browser (0.11, 15.1 to 15.8, 15.12). An
  MCP app's tool calls that are not read-only, and its messages, ask first (15.5).

### 4.4 Pull requests

Family 11:
- a strip in the thread with the state, the checks and the reviewers' remarks, each forwarded to the
  agent, its files in the review (11.8);
- a page of the pull requests of Pluto's threads (open, in review, CI red), from the dashboard,
  with its hosts, refresh and states (11.1, 11.4 to 11.7);
- linked from the palette or a dialog; "#" in the composer (11.9, 11.10, 11.14);
- the offer to let an agent fix a failed CI or answer a remark (11.18).

### 4.5 Search, the palette and keys

- **One search**, in the palette: threads, messages, files, code, commands and settings, on every
  machine, by section, by words and, optionally, by meaning; find in the open thread or file (12.0 to 12.2, 12.4).
- **The palette and menus** (family 13): Ctrl+K, Ctrl+P to a file, context menus, `pluto://` links,
  their duplicates merged.
- **Keys** (family 14): every command bound per zone (thread, composer, review, terminal…),
  remapped on a page with search, recording, conflicts and defaults, and in a readable TOML file
  watched for changes; a command's key shown beside it; optionally, a modal navigation (j/k, gg, /)
  on the editor's modal core, with a leader key, built with that core if the editor returns ([ADR-0040](adr/0040-out-of-the-plan.md)) (14.1, 14.3 to
  14.11, 14.13, 14.14, 14.16 to 14.18).

### 4.6 Agents, models and usage

- **The picker** (family 16): one searchable list, favourites first, then by agent, local models
  equal, each agent's quota and state beside it, by keyboard (16.13, 17.11); the model's options and
  runtime modes (16.15, 16.16); one prompt to several models, their threads side by side (16.14).
- **An agent's page**: its instances, status and why it is not ready, version, accent colour,
  environment variables, models (favourites, hidden, order, filter), custom models as an id and a
  name, an instance added (16.1 to 16.9, 16.12, 16.17, 20.8).
- **Local models**: the installed list, pull, delete, unload, the catalog (17.13 to 17.15).
- **Usage** (family 18): cost at list prices, tokens per model, quota windows per account with their
  pace and reset, prices edited; periods and keys; the context meter and "compact"; a limit's banner
  offering to resume or switch (18.1 to 18.10).

### 4.7 Settings and appearance

- **Settings** (family 19): a few pages by subject (General, Agents, Appearance, Keybindings,
  Machines and devices, Privacy, Storage), their search, the layers icon, restoring defaults with a
  list, a confirmation and a copy to undo; new threads' defaults, confirmations, start from origin,
  the composer collapsed on scroll, rich text, the send key, proactive panels; Diagnostics and licences;
  Archive; personalisation; scheduled tasks (19.1 to 19.24).
- **Appearance** (family 20): Pluto's theme, dark and light, following the system, and high
  contrast; an accent colour, a density, the diffs' colours; two font families (interface, code)
  and their sizes, Geist by default, loaded once; Pluto's code theme and an imported one for the
  editor; the Lucide catalog (20.4 to 20.9, 20.11 to 20.13).
- **The capture** of a window or an area, through Wayland's portal, at the owner's request
  (19.17, ADR-0020).

### 4.8 Projects and design

- **A project's page** (family 28): its threads, worktrees and their size, pull requests, settings
  and overrides, MCP servers, skills and instructions, actions; its icon, a coloured monogram or one
  chosen from a small grid; the new threads' defaults; "open in" (28.1 to 28.5, 28.9, 19.4, 19.25).
- **Design projects** (family 25), optional, a kind of project, added with a brief sent as the
  first message: the artifacts panel as the studio beside a narrow chat; the project's HTML files as
  pages, reloaded; following the newest page or one pinned; full, tablet and phone widths; versions
  compared side by side; several proposals from one or several models; an element inspected or
  commented, comments batched; `DESIGN.md` and OpenDesign's catalog on request; a design session
  from a thread; a validated mockup handed to a code thread (25.1 to 25.16).

### 4.9 The chat

Family 22 and [ADR-0020](adr/0020-the-chat.md): the chat space and its projects, every model equal;
research, images, answers' versions, temporary chats, exports (PDF, Word, Markdown, a web page); a
document written together, the model's edits shown as diffs; living artifacts, small applications among them (section 4.3); sources cited;
a global shortcut opening a small chat window; text selected anywhere translated, explained or
rephrased; one question to several models side by side; voice; locked chats; the chat's tasks and
connectors.

### 4.10 The editor

An idea, out of the plan since [ADR-0040](adr/0040-out-of-the-plan.md). If it returns, as [ADR-0019](adr/0019-a-code-editor-in-pluto.md) decides: on uwui's
code-editor component, its core in the server, Vim and Helix engines held to the real programs, the
owner's Neovim imported, a live merge with the agents' edits, language servers, huge files, a
terminal mode.

## 6. What leaves

Cut by the triage, from the egui client and the Android app in [M1.4](history.md#m14--the-cuts) where
they are there, and never built again (ADR-0022): 0.8 to 0.10, 1.21 to 1.23, 8.13, 9.3 (in the uwui
client; the egui client keeps it while it has no web view), 9.7, 9.8, 11.2, 11.3, 11.16, 12.3,
14.2, 14.12, 14.15, 16.10, 16.11, 16.22, 18.15, 18.17, 19.27, 20.1 to 20.3, 20.10, 27.7, 28.6 to 28.8,
28.11; Bitbucket and Azure DevOps (family 10); project grouping, the working
shelf, provider update checks and the fold of legacy features (19.9, 19.10, 19.14); Google's
favicon service.
