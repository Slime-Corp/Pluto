# How the phone is alerted

Concerns: `frozen/crates/pluto-core/src/phone_alerts.rs`, `frozen/crates/pluto-ffi/src/alerts.rs`,
`frozen/crates/pluto-ffi/src/notices.rs`, `frozen/src/app/desk.rs`,
`android/app/src/main/kotlin/app/pluto/mobile/Push.kt`, `android/app/src/main/kotlin/app/pluto/mobile/PushKeys.kt`,
`android/app/src/main/kotlin/app/pluto/mobile/PushReceiver.kt`,
`android/app/src/main/kotlin/app/pluto/mobile/AnswerService.kt`,
`android/app/src/main/kotlin/app/pluto/mobile/Notifications.kt`, `android/app/src/debug`, `scripts/fake-push-service.mjs`

The server's half, what rings and when, is in `pluto-server`: the section *The phone's alerts* of its `PLUTO.md`.

## The way of an alert

- **The server pushes, through an application that the owner chose** (owner): UnifiedPush, by ntfy or Sunup. The phone has
  no Google services. Refused: T3's relay and Google's; Pluto's own connection kept open, which Android closes as it
  sleeps, so that alerts came late or never.
- **No library is added for it**: the protocol is a few broadcasts, and the ciphers are the platform's.
- **The push service reads nothing.** What it carries is encrypted for the phone (RFC 8291), whose private key is kept
  closed by the Keystore; what the server is given, the address and what encrypts for it, is in the app's private files.
  Pluto acts on what opens with that key alone, and heeds only the application that knows its token: the receiver is open
  to every application of the phone. Checked by `PushKeysTest.kt` and `PushTest.kt`.
- **It is off until the owner turns it on** (owner), then the kept connection stops by itself: `keeps_connection`.

## What shows

- **On the locked screen, that an agent needs you, and nothing of what** (owner). Android obeys when it is set to hide
  sensitive content there; the page of the alerts says so.
- **A yes only to a command shown whole, on a single line** (owner). Android puts the buttons under a folded notification
  too: the server offers a yes for a command of 40 characters at most, and the phone for one that its folded line holds,
  with its width and its size of text. The reason that the agent gives comes after, and is read whole unfolded. Anything
  else is approved in the app, and so is a text that was cut or holds what does not show. Checked by
  `only_what_is_shown_whole_is_approved` and `a_yes_is_never_offered_without_what_it_allows`.
- **Every answer needs the phone unlocked** (owner). Before Android 12 the system does not ask for it: the answer is
  refused, and a notification says so.
- **One notification for a conversation, of its newest alert**, forty in all. A button answers for the alert that it
  showed: what becomes of that answer never touches a newer one. Two requests at once: the server tells the first again
  once the other is over.
- **On screen and connected, an alert is not posted**: the app shows it. A request that came and went unseen is told when
  the owner leaves the app.

## The Bot

- **What the Bot tells and asks rings under its name**, by the same way and with the same care: the locked screen says that there
  are news of it, and nothing of what. It rings once for each thing, and not for what was read before the alert left.
- **What it asks can be refused from the notification, and agreed to in the app alone.** Its asks are texts and commands that no folded
  line holds, and a yes there may write in another thread.
- **A thread that rings by itself does not ring again because the Bot follows it.** The Bot's word of it rings only where the thread
  would have been silent. Its quiet hours hold what it says, never the thread's own alerts ([why](the-bot.md#when-it-speaks)).
- **One notification for each thing followed or asked**, beside those of the conversations: a newer alert of the same thing takes its place.
- **An answer typed under what it wrote is a message of its conversation**: a pause refuses it in the Bot's words, and it goes to
  the composer, as [any message there](the-bots-conversation.md).

## Nothing is lost in silence

- **An alert that never came is named when Pluto opens** (owner). The phone tells the server which it had. It waits half a
  minute first, for its push application may still hold some. A test, and what was answered elsewhere, are not named.
- **An answer that cannot leave within 20 seconds is not sent later**, when what it answers may have changed: a
  notification says so, and what was typed goes to the conversation's composer. One that left without a reply says that
  it may have arrived. The same answer sent twice counts once.
- **An alert that Android hides did not arrive**: the permission taken back, or the category closed. The page of the
  alerts says so, and the server does not count it as had.
- **What stops the alerts is said**, on screen at once and away by a notification: the push application removed, or one
  that refuses; the keys lost; a new address that the server may not learn before Pluto opens, a notification that goes
  once it has it; a phone that the server signed out, told so by a last push. What a push
  service still held for that one shows no more.

## The owner at the computer

- **The desktop client tells the server that it is used**, once a minute at most and never by a timer: the phone then
  waits three minutes before it rings (`AtDesk`). It sees its own window alone, and that is enough (owner): one at work in
  another program is taken for one who is away. Refused: asking the compositor whether the computer is used.

## Not built yet

- **The kept connection leaves the app** (`ConnectionService.kt`, `notices.rs`) once a week on the owner's phone shows
  that every alert arrives (owner). Until then it is the way for a phone without a push application. If one alert in a
  hundred is lost, it comes back to the owner as a question.
- **An answer from outside the home network** comes with [PH2](../mobile.md): until then the notification says that the
  phone cannot reach the computer.
