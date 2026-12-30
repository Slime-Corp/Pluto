# The Bot on the phone

Concerns: `frozen/crates/pluto-ffi/src/bot.rs`, `frozen/crates/pluto-ffi/src/bot`,
`frozen/crates/pluto-core/src/bot/settings_form.rs`, `android/app/src/main/kotlin/app/pluto/mobile/ShareActivity.kt`,
`android/app/src/main/kotlin/app/pluto/mobile/ui/Bot.kt`, `android/app/src/main/kotlin/app/pluto/mobile/ui/BotFace.kt`,
`android/app/src/main/kotlin/app/pluto/mobile/ui/BotForm.kt`, `android/app/src/main/kotlin/app/pluto/mobile/ui/BotSettings.kt`

What the phone does with the Bot. What rings, and what shows of it: [the phone's alerts](phone-alerts.md#the-bot). The rest about
the Bot: [what it may do](the-bot.md).

- **It is the desktop's Bot, on a smaller screen.** What it may do, when it speaks and what a form refuses are decided on the
  server and in `pluto-core`, which both clients call. The phone's own code only says it in the phone's words: "this computer"
  is "this phone" there. A rule about the Bot written in Kotlin would soon differ from the desktop's.
- **Its notebook stays on the computer.** It is a long text, corrected with an editor. The phone's settings do not mention it.
- **What it asks is whole on its page before a yes is taken.** The commands and the texts are shown to their end, never folded, and
  a press counts once they stood still for 0.6 seconds, as [a request's](phone-alerts.md#what-shows). What this version cannot
  show whole can only be refused there. Checked by the tests of `pluto-ffi`.
- **A page shared from another application fills the form and does nothing else.** Any application can send one: only the shared
  text and its subject are read, as an address and a title, and nothing is followed before the owner saves. A text without a web
  address says so. On a server without a Bot, Pluto says that too. Checked by the tests of `pluto-ffi`.
- **Without a connection, what it last said can be read, and nothing is sent.** Nothing waits to leave later, when it may no
  longer be true. A request cut on its way is said to be, and is never sent twice by itself.
- **Its conversation is reached from its page and its alerts alone**, as [on the desktop](the-bots-conversation.md): no list of
  the phone shows it.
- **Its face does not move on the phone.** The eyes change at once with what they say, so its page draws nothing at rest.
