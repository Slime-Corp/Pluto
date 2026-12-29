# The phone

What Pluto's Android app must do, and in which order it is built. What it looks like is in
[The phone's interface](mobile-interface.md). The status is in the [plan](PLAN.md); why is in:

- [ADR-0117](adr/0117-how-the-phone-reaches-the-computer.md): reaching the computer from outside;
- [How the phone is alerted](rules/phone-alerts.md): notifications;
- [ADR-0119](adr/0119-what-the-phone-gains-before-uwui.md): what is built in today's app, what
  waits, and the order;
- [ADR-0018](adr/0018-the-markets-features-and-the-triage.md): the whole of what the app is to
  become.

## The need

Asked on 2026-12-26, the owner uses the phone outside, at home away from the desk, and with the
computer off. They chat, follow and unblock agents, start and steer them, and read again. **One
priority: a really good chat.** Of code, they read the summary only.

What hurts: notifications missing or late, a reconnection at each opening, writing, and finding
things. Outside, nothing works: the server answers on the home network alone, and the phone's
always-on VPN holds the one place Android gives. No machine is always on for now.

What they want of notifications: an agent blocked, work finished, a failure or a limit; a chat's
answer by a switch on each chat, off by default. While they are at the desk the phone stays silent,
and takes over after a few minutes without an answer. The locked screen says that an agent needs
them, nothing more. They approve from the notification, the phone unlocked.

Aloud: dictate, listen to an answer, hold a conversation, in French and English. Ways in: sharing to
Pluto, a shortcut. Neither a widget nor the phone's assistant.

## What was found on 2026-12-26

On an emulator (Android 14), the app of `b7ee832`, a server 0.1.17 of its own and a scripted agent in
place of Claude Code. Battery, deep sleep, a mobile network and the feel are not judged here.

**Repaired the same day**, on the owner's go: a notification lost when Android stopped the app; none
after a restart of the phone; none for a request that came just before leaving; a draft lost; a sent
message out of view; a composer that promised files and commands. **By PH1**: a message that could go
twice; a whole list of threads at each opening (4.2 MB for 2,300 threads, now 0.12 MB); a request of
Chat unseen in Code, and the reverse; the empty page at opening; controls without a name.

**Left:**

| Fault | Proof |
|---|---|
| The phone must be paired again after 30 days, from the computer | Read (`SessionStore.ts`): only a device paired with a proof key is renewed |
| Without the server nothing can be read | Seen |
| A connection that dies in silence while the phone sleeps is noticed at its waking | Read |
| Mathematics as raw LaTeX; no copy or redo under an answer; an agent's page "opens on the computer"; search in titles alone | Seen |
| No project can be created from the phone; the keyboard stays over the drawer; the "Continue" chip is cut at the edge | Seen |

**What holds**: reconnection when the network returns, notifications while the app lives, the
approval card with its hidden characters shown, text at 1.6 times its size.

## What the field does

ChatGPT's, Claude's, Gemini's and Grok's apps, and those that drive agents (T3 Code, Happy, Orca,
Paseo, Copilot, Codex, Claude's Remote Control), read in their documentation, code and users'
reports.

**To take**
- One place for what needs the owner, cleared from any device; the first answer wins everywhere.
- The exact command on an approval, and "do this instead" beside Approve and Decline.
- No ring while the owner is at the machine; separate switches for "finished" and "needs you".
- Open from what the phone holds, then catch up. A message kept until the server has it.

**To avoid**
- A dead connection shown as alive; a push trusted without a sign when it fails.
- Approve taken out of notifications; questions answered by themselves; "sent" for what waits.
- Notifications that depend on one company's cloud and on Google's services.
- Dictation sent at the first pause.

We found none that approves from a locked phone today, nor one that pushes without Google's services.

## Principles

1. **What decides is in Rust**, in `pluto-core` or on the server: today's app and the app on uwui take
   it as it is. Kotlin draws it plainly.
2. **The phone never says more than it knows**: sent, waiting, not delivered, connected.
3. **A message is sent once.** What cannot leave waits, in sight, and can be taken back. An approval
   never waits: it is given to the request on screen, or not at all.
4. **The home network's path always stays**, whatever is added beside it.

## What both apps share

What it looks like is in [The desktop](desktop.md) and [The phone's interface](mobile-interface.md).

- **Chat and Code**, the same words and the same conversations on both. The phone has the Bot and the Library beside
  them, in a bar at the bottom ([ADR-0129](adr/0129-the-phones-interface-one-thing-at-a-time.md)).
- **What waits for you**: one list for both places, above everything: an approval, a question, a secret,
  a limit, from subagents too. Each row says what is asked, by which conversation, and since when.
  Answered on one device, it leaves the others.
- **A conversation** has one state among: works, waits for you, failed, finished and unread, at rest.
  The same rules give it on both (`pluto_core::notifications::status`).
- **A chat** shows the question, the answer, then one line: what it used and kept
  ([CH4](chat.md#ch4--an-answer-that-shows-what-it-did-2-sessions-both-clients)). Versions of a chat are
  one chat.
- **A thread of code** shows on the phone the request, the answer and a summary of the changes; the
  desktop adds the diff, the files, the terminal.
- **A request** is one card with the same content in the thread, in the list and in the notification:
  what exactly would run, why it is asked, the choices. On a small surface it may say less only if it
  then opens the whole.
- **A message** is typed, waiting, sent, or refused with its text back.
- **Reading above** is never disturbed: a view follows the end only for one who is there.
- **What stays apart**: density, shortcuts, panels side by side and drag on the desktop; one column, the
  thumb's reach, the share sheet and notifications on the phone.

## Milestones

A session is one agent's work on one milestone; the sizes are rough.

### PH1 — Sent once, opened light (1 to 2 sessions, core and app)

- **Delivers.** A message sent again under its own ids until its receipt; the list of threads trimmed
  and resumed as T3's clients ask for it; *What waits for you* above both places; the app that opens on
  the last conversation; names for screen readers on every control.
- **Touches.** `pluto-core` (`protocol.rs`, `commands.rs`, both shared with the desktop), `pluto-ffi`'s
  session and views, `Home.kt`, `Drawer.kt`, `Widgets.kt`.
- **Waits** for A2's lots on the client (`a2-kept`, `a2-timeline`, `a2-states`): the same files of the
  core.
- **Measured.** Bytes and time from opening to a list that can be read, with 2,300 threads, before and
  after. The connection cut at each step of a send: one message on the server, never two.
- **Done** on 2026-12-26: the opening goes from 4,227,300 to 120,137 bytes and from 86.9 to 1.3 ms (on
  the computer's loopback, other work beside it), a reconnection with one change takes 2,335 bytes. Tried
  on an emulator against a server 0.1.17, then briefly by the owner on their phone; not with TalkBack.

### PH2 — The computer reached from outside (2 sessions)

- **Before it, a trial without code**, with the owner: [below](#checked-by-hand). If it fails behind the
  phone's VPN, the decision comes back to the owner. It comes back in any case, with iroh's weight in the app beside something
  lighter, still to be found ([why](rules/independence.md#the-boundary)).
- **Delivers.** `pluto-link`, a small Rust program beside the server, which takes paired devices by their
  key and passes their connection on, reading nothing; the same transport in the app; the pairing code
  that carries both; a device removed at once from both; a session renewed while the phone is used.
- **Touches.** A new crate; where `pluto-core` opens its connections; the pairing (`pairing.rs`,
  `Scanner.kt`, the desktop's Connections page); the Nix package.
- **Waits** for A3.
- **Measured.** From opening to connected, at home and on a mobile network; from Wi-Fi to mobile without
  losing the thread; the app's size; a stranger's key refused; `pluto-link` at rest.

### PH3 — Alerts that arrive (server and app)

- **Built** on 2026-12-28, server, core, app and desktop; [what holds](rules/phone-alerts.md), and
  [the figures](measurements.md#alerts-on-the-phone). Tried whole on an emulator, against a push service of the bench's
  own: never through a real one, nor on a phone.
- **Left, the owner's**: the server switched to `pluto-next`, then [the week of alerts](#checked-by-hand). If it passes,
  the kept connection leaves the app (`ConnectionService.kt`, `StartReceiver`, what `notices.rs` posts), and its setting.

### PH4 — Read and prepared without the computer (2 to 3 sessions, core and app)

- **Delivers.** The last 30 days, 500 MB at most, encrypted on the phone, read and searched at once
  while the connection is made; messages and new chats that wait, in order, with their files, and leave
  by themselves; drafts under the same encryption, with their attachments and the answers typed to a
  question.
- **Watch for.** A refused id stays refused; a file sent more than a day ago is gone from the server and
  must be sent again; a new thread waits for a fresh list; a temporary chat is never kept.
- **Touches.** A new store in `pluto-core`; the session, `Thread.kt`. An encryption library, to ask the
  owner for.
- **Waits** for PH1; never beside CH4, which changes the same screen.
- **Measured.** From a cold start to the last conversation readable; the store's size; the app killed at
  each step: nothing lost, nothing twice.

### PH5 — The interface and the voice, on uwui

- **Delivers.** [The phone's interface](mobile-interface.md), whole, at uwui's Stage 5; dictation; a conversation aloud if
  [the trial](chat.md#what-waits) says it is worth it. Its size is estimated when that stage opens.
- **Waits** for uwui's Stage 5, the client on uwui, and the desktop's reading aloud. What is under its screens comes with
  [other milestones](mobile-interface.md#when-each-part-is-built).
- **Measured.** Against the Kotlin app on the owner's phone: start, frames, memory, power. Each target at least 48 dp; the
  whole by TalkBack; text at 200 %; nothing drawn at rest.

The rest of the chat on the phone (mathematics, search in messages, versions grouped, sources,
memories, research) comes with [CH3 to CH5](chat.md#what-the-chat-asks-of-the-phone).

## Order

PH1 and PH3, done, but for PH3's week on the owner's phone. The [Bot](PLAN.md#the-chat-the-bot-and-the-library) needs it: until PH2,
an alert is answered only where the phone reaches the computer. The others come after uwui, in an order asked again then.

## What a client on uwui keeps

| Wish | Where | Kept by uwui |
|---|---|---|
| Sent once, light opening, what waits for you | `pluto-core` | All but the drawing |
| From outside | `pluto-link` and `pluto-core` | All |
| Alerts | Server; Android's part in Kotlin | The server's part, the rules |
| Offline, messages that wait | `pluto-core` | All but the drawing |
| Organisation, actions, sharing, shortcut | The app | Nothing but the choices |
| Motion, glass, two panes on large screens, live notifications refined | uwui alone | — |

## What waits

- **Chatting with a model while the computer is off**: the owner wants nothing built for it. An
  always-on machine of theirs, a rented one perhaps, would run the whole server instead.
- A widget, models on the phone, the fingerprint asked for sensitive actions, files and a terminal on
  the phone: in ADR-0018, for the app on uwui.
- What the phone could ask of an agent that drives the computer: to see its screen and to stop it.

## Checked by hand

What no emulator tells, for the owner:

1. **The trial of PH2.** `dumbpipe`, iroh's ready-made pipe, between the computer and the phone's
   Termux, the VPN on: does Pluto open on `127.0.0.1` from a mobile network, how fast, and still after
   an hour of sleep? Its ticket opens the server's port to who holds it: it is ended after the trial.
   The agent that prepares it looks first for something lighter to try beside it.
2. **After an update**: a restart of the phone, then an agent's request with Pluto never opened.
3. **A night** with notifications on: the battery used, and a request made at the end of it.
4. **The week of alerts**, once the server runs `pluto-next`. Install ntfy (or Sunup) on the phone, open it once, and lift
   its battery limits in Android; in Pluto, Settings → Alerts, turn them on, then *Send a test*. A real request, the phone
   locked: approve it from the notification. Seven days after, the same page gives what was sent, what came, and how
   late: note the figures, and the battery used by ntfy and by Pluto. One alert in a hundred lost comes back as a question.
5. The feel: the thread that follows its end, the keyboard, one hand.
6. The pairing code read by a real camera ([debt](debt.md)).
