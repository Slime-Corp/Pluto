# The phone's interface, drawn

The working page and the design system of Pluto's Android app on uwui. It is a model for who builds it, never the app: its
code is not taken over. What was decided is in [The phone's interface](../../mobile-interface.md) and in
[ADR-0129](../../adr/0129-the-phones-interface-one-thing-at-a-time.md) to
[ADR-0131](../../adr/0131-an-image-is-asked-of-a-model-with-its-effort.md).

- **To see it**, open `phone.html` in a browser, from the disk. It needs no network: a phone at its size, used with a mouse, a
  long press included. Its address opens a screen: `#show=` then `chats`, `chat`, `write`, `list`, `thread`, `changes`, `pr`, `waits`,
  `new`, `bot`, `library`, `settings`, `failed`, `loading`, `share`, `scan`, `lock` or `shade`; `&theme=light`; `&ts=2`, text at
  200 %; `&w=360&h=740`, another size; `&link=off`, without the computer.
- **To change it**, edit `parts/`, then run `python3 docs/design/mobile/build.py`. `phone.html` is never edited by hand. The
  fonts, the logos, most icons and the invented threads are the desktop's, read from `../desktop/parts`.

It continues [the desktop's design system](../desktop/README.md): colours, states and their shapes, type, corners, icons and
words are described there. This file says only what a phone changes. If the page and this file differ on a size, the page is
right; on a rule, this file is. Threads, figures and answers are invented.

## Sizes

- Text: 12, 13, 14, 15 (the interface), 16 (an answer in Code), 18 and 20 (its first sentence), 24, 30. It follows the phone's
  setting up to 200 %, where labels leave the bar and rows go on two lines.
- Every target is 44 at least on the page, 48 for what is alone. **On uwui, 48 dp for all.** 8 between two targets that do not
  mean the same.
- Corners: 12 for a control, 16 to 18 for a card, 24 to 28 for a menu, a sheet and the field. The margin of a page is 16.

## Depth and motion

- Three levels: the page, what floats, and a menu or a lifted message with its shadow.
- **Only a lifted message blurs what is behind it**, while it is held up. Nothing else is glass.
- 110 to 260 ms, the desktop's curve; what is lifted passes its place a little and comes back. Nothing moves at rest.
- Three things move while they last: the voice's bars, the sky of the effort in fast mode while its menu is open, and a page
  of the Library that is alive by nature.
- **The horizon** is the desktop's, with its choice, Horizon or Plain. It is drawn once, to the edge of the screen.

## The parts

- **The headers** are low. The sidebar's button at the left, then Back on a page; the title; the count of what waits. No logo.
- **The field**: one line at rest, `+`, dictation, then the live conversation (Chat, Bot) or Stop (a thread at work). Send takes
  that place with the first letter. The model and the effort come with the keyboard, and their menus open above it.
- **The `+`**: camera, photos, files everywhere; research and web search in Chat; a file of the project, a skill, a pull request,
  Plan first in Code; follow a page or a thread, remind me in the Bot.
- **The model**: the agents, what is left of their limit in Code, their models with their maker's mark. "Ask several" on an
  empty page only.
- **The effort**: the desktop's slider and its bolt, 44 high.
- **A thread** opens on its last message. An answer stands whole, its first sentence as a title; the work before it is one line
  that opens step by step. Its live subagents follow its plan. What fills the context offers Compact session.
- **A message that is held** lifts after 420 ms, with its hour and what can be done with it. The finger may slide to a line and
  let go; one that has not moved chooses nothing. A row lifts the same way.
- **The changes**: a file after the other, its name kept at the top while its lines pass. Commit stands above the field, and leaves
  once nothing is left.
- **A request**: the desktop's card. One is open, the others are lines. Allow after every line of the command or of the change
  has been on the screen; a press counts on the card where it began. What would be lost is a line of its own, in amber.
  Characters that hide or turn the text are written out. A key is typed in a field that hides it.
- **A new thread**: the projects' marks side by side, the one in the middle chosen; its name below opens the whole list.
- **The Library**: "Make something new", a row that slides: image, document, sheets, slides, prototype, then the others; then the
  pages, two by two, still. A page opens whole, alive, at the phone's width.
- **The Bot**: its face and its name, low; one line of time for its words, what woke it and its requests. Its page holds its
  colour, name, model, limit, quiet hours and pause.
- **Something done by mistake** comes back with Undo for five seconds; deleting asks for a second press as well.
- **A search** reads what was said, the code and the commands, with or without accents, and opens the place it found.
- **A setting** is the desktop's, with its words. What needs the computer says so. What was archived is in Storage.

## On a modest phone

| Effect | Without it |
|---|---|
| Horizon and grain | The plain ground |
| The blur behind a lifted message | The plain ground, a little dimmed |
| The voice's bars, the sky, pages alive | Still |

The first app on uwui begins without the first two rows and the sky: gradients and blur come to uwui
[after Pluto](../../mobile-interface.md#before-uwuis-stage-2).

## Not measured

The page was checked in a headless browser: no real phone, no frame's time, no battery, no TalkBack read aloud. What a lifted
message, the fade at the foot of a page and the live pages cost is to be measured on uwui.

## Sources

Icons: Lucide ([licence](../desktop/parts/LUCIDE-LICENSE)). Fonts: Geist, Geist Mono
([SIL OFL](../desktop/parts/fonts/OFL.txt)). Logos belong to their owners and only name their products.
