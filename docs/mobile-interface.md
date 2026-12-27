# The phone's interface

What Pluto's Android app looks like and how it behaves on uwui, at uwui's Stage 5. Nothing of it is built, and nothing
of it goes into today's app ([ADR-0128](adr/0128-the-pause-comes-after-the-bots-first-step.md)). What the app must do,
and its milestones, are in [The phone](mobile.md). Why is in:

- [ADR-0129](adr/0129-the-phones-interface-one-thing-at-a-time.md): the four places, one thing at a time, what stays on
  the computer;
- [ADR-0130](adr/0130-what-is-done-with-a-message-comes-by-holding-it.md): a message that is held;
- [ADR-0131](adr/0131-an-image-is-asked-of-a-model-with-its-effort.md): the model of an image, on both applications;
- [ADR-0125](adr/0125-how-a-request-is-answered-and-where-it-shows.md): answering an agent, the same as on the desktop.

It is drawn: [a page that works, and its design system](design/mobile/README.md). It continues [the desktop](desktop.md):
the same words, greys, states and drawings. This document holds what was decided; the page shows it.

## The need

Asked on 2026-12-26, the owner uses the app every day, a great deal, with either hand. What annoys them there: reading an
answer, writing, and seeing where the agents are. They go back by the gesture from the edge. They want it plain and fine,
without what serves nothing on so small a screen.

## The screen

| Place | What it holds |
|---|---|
| The bar, at the bottom | Chat, Code, Bot, Library. It leaves with the keyboard |
| The sidebar, from the left | In Chat: Scheduled, the projects, the chats by day. In Code: what belongs to the open thread (changes, pull request, agents, context), then the projects and their threads. At its foot, the profile's face and name, which open the settings, and New |
| The page | One thing: a conversation, the changes, a pull request, a page of the Library, the settings |

- The app opens on a new chat. Each place comes back as it was left; a second press goes to its start, and in Chat starts a
  new chat.
- What waits shows as a count at the top right, from every place, and nothing says so when nothing waits.
- From 700 points wide and 600 high, the sidebar stays at the left.
- Places, in Appearance: Code and Chat, or one alone, as on the desktop.

## The rules

The desktop's six, and four of the phone's own:

1. **The thumb decides.** What is done often is at the bottom.
2. **One thing at a time.** What the desktop shows beside a conversation is one press away.
3. **Details stay on the computer.** No contents above a chat, no agent's name nor state above a thread, no model in the
   field until one writes.
4. **What is typed is never lost.** A file, a quote or a shared page adds to a draft. Without the link, a message waits in
   sight and can be taken back.

## What differs from the desktop

| Part | On the phone |
|---|---|
| Under a message | Nothing. Held, it lifts, with what can be done and its hour ([ADR-0130](adr/0130-what-is-done-with-a-message-comes-by-holding-it.md)) |
| The field | One line at rest: `+`, dictation, then the live conversation, or Stop while a thread works. The model and the effort come with the keyboard |
| A new thread | The projects' marks side by side, dragged or pressed, the last one used in the middle |
| An answer in Code | Whole; the work before it is one line that opens step by step. An agent at work shows "Step 3 of 4" and its plan |
| The changes | A page of their own, opened from the sidebar, one file after the other |
| Requests | One is open, the others are lines that open it. A second press within 350 ms never falls on another button |
| The Library | The desktop's kinds; first image, document, sheets, slides, prototype |
| The Bot | One line of time for its words, what woke it and its requests; what it follows and its journal are in the sidebar |
| Not taken | The Dashboard, the panel at the right, the capsule, the keys, several rows chosen at once |

Left to the computer for now: ticking a file once read, a remark on a line, a kind of one's own, comparing two versions of a
design.

## Without the computer, and outside the app

- One line above the field says whether the phone or the computer is cut off, and what is still true. What was read can be
  read. **No request is answered**, then or later.
- An answer is said given once the computer confirms it. Until then the card says so, offers to look again, and is never
  sent twice. One answered elsewhere says where.
- A notification has Decline, Open, and Allow once only when the whole command stands on it. The locked screen says that an
  agent needs the owner, never what for.
- A page or a file shared to Pluto goes to a new chat, a new thread, the Bot or the last chat.

## When each part is built

All of it on uwui. The screens are [PH5](mobile.md#ph5--the-interface-and-the-voice-on-uwui); what is under them comes with its own
milestone.

| Part | Comes with |
|---|---|
| Reading and writing without the link; what is said of it | [PH4](mobile.md#ph4--read-and-prepared-without-the-computer-2-to-3-sessions-core-and-app) |
| Notifications, the locked screen | [PH3](mobile.md#ph3--alerts-that-arrive-2-sessions-server-and-app) |
| Pairing with each profile | [PH2](mobile.md#ph2--the-computer-reached-from-outside-2-sessions), [ADR-0123](adr/0123-a-profile-is-a-server-of-its-own.md) |
| The memory's page | [CH3](chat.md#ch3--one-memory-that-knows-the-owner-2-sessions-server-then-both-clients) |
| Sources, a chat's versions, the search in what was said | [CH4](chat.md#ch4--an-answer-that-shows-what-it-did-2-sessions-both-clients) and [what the chat asks of the phone](chat.md#what-the-chat-asks-of-the-phone) |
| Designs, their versions and directions | [DW3 and DW4](design-and-web.md) |
| The Bot | [BT2](bot.md) |

What the server does not send yet is [the desktop's list](desktop.md#what-the-server-does-not-send-yet), the request's words
above all: the notification needs them too. What uwui must add is marked *(phone)* in
[its needs](uwui-needs.md#general-needs).

## On a modest phone

The floor is uwui's: an entry-level Android 14 phone with 4 GB. Detail goes first, never function: the horizon, then the
blur behind a message that is held, then what moves while it lasts. The battery saver and reduced motion do the same.

## Before uwui's Stage 2

Pluto comes before uwui's gradients, masks and blur ([ADR-0132](adr/0132-pluto-is-uwuis-first-program.md)). The first app on
uwui does without them, and loses no function: the ground is Plain, a dimmed one stands behind a message that is held, the
foot of a page has a plain edge, and the sky of the effort is still. The page shows what they become after it.

## Left open

- Whether subjects such as health, beliefs or money are remembered: drawn as a choice, off to begin with.
- The name of the profile on a request, once a phone follows several.

## Not verified

The page was tried in a headless browser alone, at 360, 393 and 430 points, unfolded, lying down, light and dark, with text
at 200 %. Not tried: a real phone, its gestures, frames and battery; TalkBack read aloud; a camera, notifications and the
share sheet, which are only drawn.
