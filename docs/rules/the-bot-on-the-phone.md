# The Bot on the phone

Concerns: `frozen/crates/pluto-ffi/src/bot.rs`, `frozen/crates/pluto-ffi/src/bot`,
`frozen/crates/pluto-core/src/bot/settings_form.rs`, `android/app/src/main/kotlin/app/pluto/mobile/ShareActivity.kt`,
`android/app/src/main/kotlin/app/pluto/mobile/ui/Bot.kt`, `android/app/src/main/kotlin/app/pluto/mobile/ui/BotFace.kt`,
`android/app/src/main/kotlin/app/pluto/mobile/ui/BotForm.kt`, `android/app/src/main/kotlin/app/pluto/mobile/ui/BotMission.kt`,
`android/app/src/main/kotlin/app/pluto/mobile/ui/BotMissionForm.kt`, `android/app/src/main/kotlin/app/pluto/mobile/ui/BotSettings.kt`

What the phone does with the Bot. The rest about it: [what it may do](the-bot.md).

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
- **Its conversation is reached from its page, its alerts, and what waits for the owner when it asks there**: no list of threads
  shows it, as [on the desktop](the-bots-conversation.md).
- **Settings that stay open follow what another client changes**, but for what was touched here (`SettingsForm::follow`, for both
  clients). The projects and the model are sent whole: an old page would give back a trust that was withdrawn. Checked by
  `what_was_taken_away_elsewhere_is_not_given_back`.
- **Its face does not move on the phone.** The eyes change at once with what they say, so its page draws nothing at rest.

## Its missions

[What a mission is](bot-missions.md) and what its page says are the core's, for both clients.

- **What a mission says is asked for while its page, or the form that changes it, is open and the app on screen**, and again only for
  what the state says has changed. In a pocket, nothing is asked. Checked by `the_page_asks_for_what_is_open_while_it_is_looked_at`.
- **A press is for what was shown.** The page, or the form, hands back with it a token of what stood there (`asked`): when the list was
  read again meanwhile, the Bot has another model, or the form is at another step, it does nothing. Checked by
  `what_it_asks_is_agreed_to_as_it_was_read`.
- **A yes whose answer was lost is never said twice.** The form follows its mission by the identifier that it gave it: heard, it
  closes, or becomes the form that changes it; not heard, the same yes makes one mission. So it is not left while a yes is on its way.
- **One form at a time, and never replaced.** An alert opens over it; another form asked for then gives the first one back.
- **A line that is typed is the screen's, until the core changes it itself** (`turn`): what comes back from the core while typing
  never takes the place of newer letters.
- **An alert, or "Open the mission" beside its news, opens the mission it tells of**, over the Bot's page. When it tells of several, or of one
  that was erased, the Bot's page tells enough. The alert may come before the state that names the mission: it then opens
  once the state is there, unless the Bot's page was left. Checked by `an_alert_opens_the_mission_that_it_tells_of`.
- **What is for good is asked first**: the end of a mission, its erasing, that of an item.

## Its alerts

- **What the Bot tells and asks rings under its name**, as [the others](phone-alerts.md) do: the locked screen says that there
  are news of it, and nothing of what. It rings once for each thing, and not for what was read before the alert left.
- **What it asks can be refused from the notification, and agreed to in the app alone.** Its asks are texts and commands that no folded
  line holds, and a yes there may write in another thread.
- **What the quiet hours kept comes in one message**, an ask included when there is other news: it is refused or agreed to on the
  page that this opens.
- **A thread that rings by itself does not ring again because the Bot follows it**, nor in a summary of such threads alone: one that
  holds other news rings. The Bot's word of it rings only where the thread would have been silent. Its quiet hours hold what it says, never the thread's own alerts ([why](the-bot.md#when-it-speaks)).
- **One notification for each thing followed or asked**, beside those of the conversations: a newer alert of the same thing takes its place.
- **On screen, its news are posted all the same, unless they were read there**: another page says no more of them than a number, and a
  reminder has its minute. Such a notification goes once its news are read in the app, never before a newer one of the same
  thing is.
- **An answer typed under what it wrote is a message of its conversation**: a pause refuses it in the Bot's words, and it goes to
  the composer, as [any message there](the-bots-conversation.md).
