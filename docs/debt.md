# Known debt

What is known to fall short, each item with why it stays and what follows it. The PLAN's
[*Known debt*](PLAN.md#known-debt) links here. The debt of the harness archived on 2026-12-24
([ADR-0087](adr/0087-pluto-follows-t3-code-with-its-own-client.md)) left this list with it: it is in
this file under the tag `archive/new-foundation-2026-12-24`. The milestones M1 and M2 that some items name
ended before that day ([what they were](https://github.com/Slime-Corp/Pluto/blob/907c89787ccc643511246b7b3ab751f313b6eb43/docs/history.md)).

## Waits for the owner's desktop

What could not be done without the desktop, back since 2026-12-18. The recordings' stamp is written
only by a replay through the server, on that machine (`scripts/check.sh --fork`): a change to
`crates/pluto-recording/src/` or to its dependencies needs that run.

- The client has not run against a server since M1.7, whose server, the fork, is on the desktop:
  once it is back, run it against the fixture server and check each fix of M1.7 on screen (the
  paste, the drafts during a queued edit, the toasts of a failed write, the CSP on a real page,
  the palette unchanged), and the lightbox's texture limit on a real GPU.
- The root workspace's rules in two steps
  ([ADR-0054](adr/0054-the-root-workspaces-rules.md)): `pluto-recording` has two `expect` outside
  tests (`format.rs`) and public items without documentation, and keeps its own package fields
  and dependency lines. To do: bring it to the rules, move `missing_docs`, `unsafe_code`
  and `clippy::expect_used` into the root's lint table, remove each crate's own line for them, and
  give `pluto-recording` the workspace's fields and versions.
- The masker's limits that mutation testing brought out (M1.7): a secret key's value that starts
  with `<masked:` and ends with `>` is left whole, since `is_masked` checks only both ends; two
  learned values that overlap in a text are not both masked whole, a character of one stays.
- The scan reports a web token followed by a sentence's full stop one character too long, the
  stop included (found by M1.7's review of the mutation tests).

## The clients and the tools

- Tests that measure time fail now and then on a loaded machine, and pass when run again:
  `pluto-fake-model`'s `many_pieces_take_the_paced_time_without_drift` took 660 ms for a paced
  500 ms (15 % allowed) on GitHub's macOS machine on 2026-12-25, on a commit of documents alone;
  in the client, `ui::voice`'s `the_shortcut_is_the_active_threads` and `side_by_side`'s
  `two_answers_that_grow_together_take_turns` failed once each under many builds; a real Chromium did not open
  `a_site_over_plain_http_opens_after_the_browsers_question` within 30 s in one of GitHub's two runs of a commit, on
  2026-12-30. Their bounds
  are not loosened: each needs a clock of its own, or a measure that a slow machine cannot bend.
- The egui client and the Android app keep ADR-0022's rule for an answer's icons (from the hosts of the turn's
  searches, fetches and MCP tools), where [ADR-0072](adr/0072-privacy-secrets-and-the-sandbox.md) wants the exact URL.
  An icon's path is not the model's to write; its choice among those hosts is. An image loads by itself only at a page's
  own address, since the clients do not receive the text that was read: one that a page shows waits for a click. The
  uwui client applies the whole rule from its first screen.
- `pluto_core::durable::write`, which the clients use today, flushes a folder's entry by opening
  the folder, which works on Linux and Android alone; M2.0's durable write is designed for
  Windows and macOS too.
- The answers typed for a question of a deleted thread stay in `drafts.json`.
- The JSON sent with a secret answer is not erased from memory after sending, where the typed value is.
- An approval's command is drawn whole, however long: one of a megabyte slows its frames. T3 cuts the
  middle of a text past 100,000 characters.
- The words left in a thread deleted elsewhere are found by the lists this client has read
  (`ui/deleted_threads.rs`): drafts and panels of threads that none has shown since stay where they
  are, and the side chats of a thread deleted here still leave their words in the stash.
- T3 waits five seconds, or for a monitor's end, before it notifies the end of a run that background
  work woke; Pluto and its Android app notify at once.
- An open terminal's Ctrl+V pastes on Linux, where T3's leaves it to the program.
- The upload of images or a new thread that the server never answers waits for a cut or for "Take
  back", and holds what is written after it in its thread.
- Messages that wait for the server live in memory: the desktop writes them back as drafts when it
  closes, Android stopping the app loses them. A secret, a link's answer or the deletion of a
  temporary chat that a cut took is not sent again.
- `checkpoint_rollback_row` in the desktop client's `ui/chat.rs` is dead: the timeline skips every
  checkpoint item.
- `frozen/deny.toml` ignores eight advisories of unmaintained crates with no maintained release
  their parents accept: bincode (syntect), ttf-parser and rustybuzz (resvg 0.45, which egui_extras
  requires), zvariant, zvariant_derive and zbus_names (AccessKit's zbus 5), all still required by
  their newest parents at Stage 1's audit; basic-toml, through uniffi 0.32's code generator, which
  the policy saw first at M2.0a, when it began to check `pluto-ffi`'s graph; and chrono,
  unmaintained since 2026-11-17, a direct dependency of the egui client, `pluto-core` and
  `pluto-ffi`, ignored by the owner's decision of 2026-11-18. The others leave with the egui
  client.
- The HP's figures wait for the owner's hand: its commands are in
  [`measurements.md`](measurements.md#the-hp) (M1.2).

## The egui client and the Android app

- The Android app keeps on the phone what is typed in a composer (`pluto-ffi`'s `texts.rs`), but not
  its attachments, nor an answer typed to an agent's question: both go when Android stops the app.
  The texts are plain in the app's private files; they are to be encrypted with the offline copy
  ([ADR-0018](adr/0018-the-markets-features-and-the-triage.md)). A message on its way when Android
  stops the app is lost too: an outbox would keep it.
- A run that ended, but whose background work went on, is not notified on Android when the app was
  stopped meanwhile and another run ended after it (`pluto_core::notifications::Heard`).
- Pairing a phone by a QR code has never run on a phone: the camera, its permission, a real
  keyboard's paste and HTTPS wait for the owner's trial. A pairing code pasted alone in the app's
  Token field is sent as a token, since nothing tells one from the other, and refused. On the
  desktop, a code that was used stays shown until it expires when the server cannot say so.
- What the composer's files leave open: a HEIC picture is not converted, and a WebP or an animated
  image over 2,000 pixels a side goes whole when it is under 10 MiB, as in T3; a picture that cannot
  be drawn is attached as a file when dropped or chosen, but refused when pasted; a read that never
  ends (a lost mount) can be taken back but not stopped, its thread stays until the disk answers,
  which is why at most 16 files are read at once for a window. The time and the memory of making a
  picture smaller were not measured. A subagent's row shows the `**` of its Markdown. At 360 pixels
  of width the title bar, a toast and the settings are cut.
- Files added to an answer: a question of a side chat that is deleted leaves its files being read
  and uploaded to the end; `/side` alone opens an empty side chat while a file is still read; the
  notice that an answer waits for a file names neither the file nor the question it is on. A slow
  file dropped on a queued message being edited shows nothing until it is read or the edit ends.
  The bound of 100 waiting files is for one queue, and picking an option starts a new one.
- Fuzzing ([ADR-0048](adr/0048-fuzzing-with-cargo-fuzz-replayed-as-tests.md)) leaves out what needs
  more than text to call: mermaid's renderer (`md_mermaid::render`, five seconds a diagram),
  syntect's highlighting, the preview's screencast frames (`preview::decode_frame`, from the
  client's own Chromium), the copy of a selection (`md_copy`, which needs a laid-out galley) and the
  decoding of the server's JSON into the model (`pluto-core`'s `model`), and of the Library's kinds and
  of what agents made (`library_kinds.rs`, `library_made.rs`), which leaves out what it cannot read. The `terminal` target runs
  some 40 inputs a second, a new Alacritty terminal each. No fuzzing runs in CI, and
  `scripts/check.sh` never builds `frozen/fuzz/`.
- Two long answers growing at once, one in each thread on screen, while scrolling: the frame bench
  gave 5.5 ms at p99 for a budget of 4.17. The two threads now take turns, which halves the most
  that one frame lays out; the bench has not run again on a quiet machine.
- A request waits before it takes a press (`frozen/src/ui/request_wait.rs`) when it comes or when
  another request moves it, not when the rows of an answer that grows push its card under a pointer
  at rest. Once the last question is submitted, the composer's Stop may come under a second click:
  it stops the turn, but answers nothing. The phone's wait ran on an emulator, never on a phone.
- Context menus (`frozen/src/ui/context_menu.rs`) open from the keyboard but take no arrow keys: an
  entry is chosen with the pointer.
- The client does not warn when an MCP app declares external origins, which the MCP Apps
  specification recommends, and offers no click to load the rest of a page's external content
  (ADR-0022's rule), which the owner left to the client on uwui.
- An MCP app that declares frames of its own (`frameDomains`) keeps the network without the closed
  proxy of [ADR-0109](adr/0109-one-chromium-a-closed-proxy-for-pages.md): what those frames load is
  their site's affair, so only its requests and its policy hold it.
- The browser: a title that a script changes after the page has loaded is not shown, since Chromium
  does not tell of it; a PDF does not show; the search engine is T3's, DuckDuckGo, with no setting; a
  window opened by a page of the client's own browser is not followed; a link to write a mail shows
  an error there, since the profile it shares with agents' pages forbids `mailto:`.
- The server's browser: a new tab that the owner asks for may open twice when the answer to its
  opening is lost: only a tab
  opened again after a restart is told apart.
- The server's browser of the owner's profile goes on running once its last tab is closed
  ([its memory](measurements.md#the-servers-browser-on-the-graphics-card)): T3 stops only the agents'
  one, after five minutes. Stopping it would sign the owner out of the sites whose log-in lasts as
  long as the browser.
- The machine's own Chromium policies apply to both browsers. One that asks for HTTPS has them ask
  before every site over plain `http`, a device of the home's network included; without it, they ask
  before public sites only, and in some profiles only: Chromium 157 draws lots in each new one.
- An address typed without its scheme is asked by `https`, except on this machine and at an address
  of the home's network: a device named by a word, such as `nas`, needs its `http://` when it has no
  certificate.
- The server's browser, rare and not repaired: an animated tab may stay on its first picture when it
  opens in a new browser (5 times in 424), until the page is reloaded; a tab that opens while the
  profile is cleared may stay on "Loading". Both are in T3's code too.
- The test of T3's `ServerBrowserPage.test.ts` whose browser call is refused fails on a machine whose
  Chromium policies ask for HTTPS, before DW2 as after.
- An agent's page whose own files are put in it (DW2, `pageFiles.ts` on the server) has no file that
  a script of its imports by a relative path.
- The server's browser, by the client: a download is held whole in memory, up to 1 GiB, before it is
  saved; an animated page goes on costing while Pluto's window is hidden behind others; what an
  input method is composing is not shown in the page, only what it writes; AltGr is told to a page as
  Alt, and a dead circumflex as `[`; the notice of a finished download covers a corner of the box
  that says a page asks for a file.
- In an agent's page, a link marked `download` shows the file in place of the page.
- A tall page in the chat scrolled faster than the browser draws shows its background for a moment.
  An earlier version of a file in the studio keeps the fit measured on the present one.
- The desktop client's settings file carries no version.
- The egui client misses every accessibility need of the bar: its text is painted, many
  controls outside the settings have no name, most draw no focus ring, a thread is renamed, archived or deleted only by
  the pointer, its primary button's label is at 2.7:1, reduced motion is not followed. The Android
  app's switches and radio buttons do not announce their state and its toasts are not read. The
  uwui client meets the bar ([`uwui-needs.md`](uwui-needs.md)), by the owner's decision of
  2026-11-18.
- The budgets M1.2 found missed ([`measurements.md`](measurements.md)), kept as debt by the owner's
  decision of 2026-11-07: the client at rest, 143 MB against 100 and 3.2 wake-ups a second against
  0; its warm start, 125 ms against 100; the 5,000-message thread, p99 8.5 ms a frame against 4.17.
  M1.4's start and Stage 1's audit's figures were taken on a loaded machine and wait for an idle one.
- The desktop does not learn that the machine's network came back: a lost server is then tried at the
  next delay, five minutes at most, or as soon as the window gets the focus. The phone does learn it.
- Before several servers show on the desktop, the sidebar's order (`ui/sidebar.rs`,
  `thread_groups/order.rs`) moves to the core: it is keyed by the thread's id alone, which two
  servers may share.
- AccessKit's D-Bus thread (`blocking-1`, zbus) wakes the client twice a second at rest, the
  largest of its wake-ups (M1.2). It comes with eframe's accessibility, which the screen reader
  needs.
- The egui client still draws 2 frames a minute at rest, its 30-second tick of relative times
  (`frozen/src/app.rs`). And egui shortens every delayed repaint by a predicted frame, so a
  countdown that asks again on each frame (a tooltip's delay, a draft's save) ends in a burst of a
  few frames rather than one.
- What is left of a wheel step egui spreads over frames reaches whatever the pointer is over next.
  The timeline drops what began before its thread opened (2026-11-07). The terminal
  (`frozen/src/ui/terminal_surface.rs`) and the context menus (`frozen/src/ui/context_menu.rs`) read
  it too and may scroll a terminal or menu shown during the glide; not reproduced. A trackpad's
  kinetic events after a thread opens still stop the view following its end.
- Three cuts of the triage stay in the egui client, by the owner's decision of 2026-11-10
  ([ADR-0024](adr/0024-cuts-kept-in-the-egui-client-until-uwui.md)): the action editor
  (`frozen/src/ui/action_editor.rs`), the evaluation of the bindings' when-clauses
  (`frozen/src/ui/shortcuts.rs`) and the custom model editor's option descriptors
  (`frozen/src/ui/custom_model_editor.rs`).
- A manual connection to the same server does not ask again for the streams the client had open
  (`connect_now` in `frozen/src/app.rs`): the sidebar's running-terminal badge, the scheduled tasks
  and the others stay on the old connection. A dropped connection resumes them; a change of server
  does too since M1.4.
- The settings' dialogs and buttons are drawn by two sets of parts, `tools_settings/parts.rs` and
  `settings_parts.rs`, and by `providers/text_generators/dialogs.rs`: lots built side by side. To
  merge when one of them next changes.
- Three windows of the settings have a fixed width and are cut in a very narrow window: the usage
  prices (768 px), "Publish" and the task editor (576 px).
- `pluto-core` sends a `POST` with a token in two places, `http.rs` and `access/calls.rs`.
- The commit dialog and the question about the default branch have a fixed width, 512 and 576 pixels: a
  narrower window cuts them.
- One Git action runs at a time for the whole client. A repository's result, in a project of several,
  offers no "next action" button: its state is followed only while the details card shows it.
- Runs of empty lines are named in a worktree command to approve, but not in the chat's approval card
  nor on Android.
- A pull request's merge dialog reads the forge again as it opens, and blocks when the target branch
  changed. One that changes while the dialog stays open is not seen: the merge then goes where the
  forge says, since the server never checks the target. The picks of reviewers and labels that wait
  for another write are lost when the page is left. GitLab's tool gives no reason for most
  failures: a refused approval reads "not known". Seen on screen against a Forgejo made for the
  trial only, never against a real forge.
- The code of a pull request: unchanged lines do not expand and images are not previewed. Neither
  the reading nor the merge of a stack was tried on a real forge. A mark or a pending comment made
  less than a second before a crash is lost. Pending comments are kept for 256 pages and never
  pruned when a pull request is merged; past that the oldest go, with a notice. In a narrow panel
  the reason why a comment is held is cut before its commit.
- Issues: read and written against a made-up tracker only, never a real one. GitHub seems to drop,
  without a word, the labels and people of a new issue whose author may not set them: the form says
  "may". A title or a description edited over an issue read long ago goes without a new read, as in
  T3; the characters that a description hides are named for a new issue, not while an existing one is
  edited. A comment on its way when Pluto stops comes back as a draft, without a word that it may have
  been sent. A field that a later version adds to a saved issue or pull request tab is lost when this
  one saves the panel (`ui/issues/opened.rs`).
- A pull request's page still names the threads that a tag hides (`ui/pull_requests/view.rs`), and
  the link of one whose source is not known reads "Linked by you" (`ui/linked_pull_requests.rs`).
  The issues do neither.
- Force stop: a task that begins between the press and the kill ends too, unnamed, since the
  server's request holds only the thread and the run.
- A task sent to a linked machine is a row that opens nothing, and does not say when work began again
  there: the client holds one connection (inventory, 3.17). The Agents panel shows its last task
  rather than the one at work (`ui/subagents/overview.rs`).
- Mathematics: a frame that brings 100 formulas never seen takes 5.1 ms, over the 4.2 ms of a
  240 Hz frame; of it the words take 2.2 ms ([figures](measurements.md#mathematics-in-an-answer)).
  Past 160 KB of LaTeX in one paragraph, or in all, the rest stays as it was written. One short
  formula among the slowest takes 2 to 5 ms: RaTeX cannot be stopped midway. Checked on Linux only.
- A selection dragged past a block of code leaves it out when the line it starts on is narrower than
  the code's indentation, such as a lone "i": egui extends a selection only to texts in the same
  column.
- Long texts are heavy, with mathematics or without: some 400 bytes a character, 2.4 GB for an
  answer of 6.3 MB. Part of it is `center_rows` (`ui/widgets.rs`), which keeps up to 256 old layouts
  whatever they weigh.
- A key pasted in the middle of a sentence is not recognised, as in T3: only one alone on its line,
  or as `NAME=key`. Keys pasted in a message are kept out of it in the composer alone: not in the design brief, the
  comments on a quote or a diff, a pull request's or an issue's fields, a commit message, the
  settings or the Android app. A server that never answers "Secure key" leaves the chip waiting. The
  copies that egui, the socket and the clipboard made of a key are freed, not wiped. A large paste
  still being searched when Pluto quits is lost, and two found in one frame may bear the same name.
  The search of 384 KiB takes 0.1 to 1.3 ms, taken on a busy machine: to measure at rest.
- A screen reader hears the state of answers and requests, the toasts and a thread's error, as T3's
  "Status only"; not yet the messages and steps themselves (a setting of T3's), nor most errors
  inside dialogs and forms. Some controls have neither a name nor a focus ring. No real screen
  reader has been listened to.
- The keys of the older server bind none of F6, Shift+F6, the previous and next turn, and "Cite the
  selection": until the new one, only the palette reaches them.
- The commands shown before an agent's program is installed are copied from T3 v0.1.17's sources: a
  later server that changes a script would run another than the one shown. An addition to
  `pluto-server` that sends the command would settle it.
- What is typed in a sign-in's terminal is wiped where Pluto holds it; the copies of egui, the
  clipboard, the request's JSON and the socket are not. A browser sign-in, or one whose server was
  left before it began, runs until the server's limit. No real sign-in or installation was tried,
  only a made-up agent's.
- When an agent's own sign-in program fails, T3's server says why with the last lines it printed. A
  code that the program showed as it was typed is then in that message, on the page until the next
  try, and in the server's trace (`logs/server.trace.ndjson`).
- After "Change server", a terminal opened on the first server stays still once back on it, and a
  file attached to words not sent yet keeps the upload of the server left. What was typed in a file
  and not saved waits for its own server in memory only: quitting loses it, as it loses what was
  typed in the last 500 ms.
- The client's settings file holds every key, the ones never touched included
  (`save_client_settings`). A default that changes later reaches new installs only: an install
  that saved its settings once keeps the old value, as if chosen. Seen with the follow-up
  behaviour, which became "Steer" on 2026-12-25. To fix by saving only what differs from the
  defaults.
- Reading aloud was never heard: it was tried with stand-ins for the voice service and for
  `pw-play`. What an output may hold and not have played yet (0.15 s for `pw-play`, 0.6 s for
  PulseAudio, `read_aloud/player.rs`) is reasoned, not measured: were it wrong, the marked word
  would run ahead of the voice or trail it. To do: a listen by the owner, then a measure of both.
- Find in thread counts and steps through what the server's search reads (messages, plans,
  questions): a word that is only in a text the agent sent with `send_to_user` is highlighted but not
  counted. The repair is the server's (`ThreadFind.ts`).
- The folds do not follow T3 v0.1.17 on "Continued for…" after a steer, nor on stopped and failed
  turns, which stay open; a cancelled interrupt request still shows; a subagent's wake run stands as
  a turn of its own, where T3 folds it into the turn that launched the subagent.
- "Fork from this response" is not offered under a turn that only sent a text; `/fork` works.
- A turn's diff over 10 MB comes cut from the server, and neither app says so; T3's web app does.
- The phone's lists do not show a failed thread, and it cannot ask for a new title. What waits names the
  kind of request, not its content. Older threads are searched by title only.
- The check of the names for screen readers (`NamesTest.kt`) reads the sources: it skips text fields
  and selected states.
- The alarm that wakes the phone for a finished thread has never run on a phone. After a restart the
  phone remembers only the last request told per thread: an earlier one that comes back is told again.
- [Alerts on the phone](rules/phone-alerts.md) ran on an emulator alone, with a push service of the bench's own: neither
  ntfy nor Sunup has carried one ([the week that checks it](mobile.md#checked-by-hand)).
- What a subagent of Claude Code wants to run is approved in the app alone: its request is in the main thread and its
  command in its own, which nothing ties together. A phone signed out then in again may hear of the first afterwards, when
  its push service kept that word: no alert comes until Pluto opens, as the notification asks.
- A request that came while the app was on screen, and that its owner left unanswered, is told by a notification without
  buttons: it opens the thread.
- A damaged file of the chat space that holds bytes that are no text, or over 1 MB, cannot be copied
  through the server: Pluto never replaces it, and it must be moved by hand.
- The Bot's page ([BT1](bot.md), redrawn with uwui): something new to follow that is sent again
  after a cut may be followed twice, since nothing tells the server that it is the same; the page
  then shows both. A form that is not sent, or a correction of the notebook that is not saved, is
  lost when Pluto closes. The day and the hour of a reminder are typed, without a calendar. Tab goes
  through each notice that opens something, 200 at most, before it reaches the lists. An alert of a
  thread that was archived since says that it is gone, as of a deleted one: the list of threads says
  the same of both. An ask names its project by its title alone: two of the same name look the same
  there.
- The Bot's server ([BT1](bot.md)): a release published first as a preview, and made the latest after
  another, is never told. The whole state goes to the client twice at each look: to weigh before the
  phone reads it. Two sites that no longer exist, followed alone, read as a computer without a network.
- The Bot's readings ([step 2 of BT2](bot.md#its-steps)): OpenCode 1, Antigravity, Cursor, Grok, Pi and the agents of
  the ACP registry are not offered, since nothing that they document keeps their tools away. OpenCode's free models
  refuse a session whose tools are all denied, so they are offered and fail, which counts. The log of a job over 2 MB
  has no summary. A reading cut before its news were told is asked again at the next look, and counts twice. One that
  ends in the instant when a pause is saved counts, and the journal does not say it. The clock of the computer put ahead
  by a day then back lets the limit be passed once, and a wake dated ahead counts until the server starts again. No
  reading was made by a real model: only by the fake one.
- OpenCode reads a page or a log for the Bot with the owner's OpenCode plugins running: what one adds goes to the model with the
  text. A chat keeps them out by the settings of its folder; the reading, which runs in the server's own, does not yet.
  `scripts/chat-agents.mjs opencode --bot` shows it.
- The conversation with the Bot ([step 4 of BT2](bot.md#its-steps)): a chat that read no page may repeat, in a memory of
  its own or corrected, one that another chat saved after a page: the Bot is then told it as clean. What was remembered
  in a chat that was deleted since is no longer told to it, even when no page was read there: nothing is left to tell. A
  project that its conversation or one of its wakes once looked into and that becomes private hides from the chats all
  that the Bot remembered since; a Bot that looks for ideas soon looked into most of them. A message that an agent sends
  there starts no new session, whatever its length. When every session of a day read a page, the next one starts from
  the questions without their answers. Tried with the fake model alone: how a real one follows its instructions is not
  known.
- What the Bot writes first ([step 5 of BT2](bot.md#its-steps)): how a real model chooses between a message and silence
  is not known. Its cost in dollars is missing where the agent gives none and the prices could not be fetched: the
  tokens are said. An idea told "Fewer like this" cannot be taken back. Why it wrote is kept for the last hundred
  messages: an older one says only that it is the Bot's. An answer over ten minutes no longer holds its message back,
  which then comes in the middle of it. The thread of a wake goes with it, but T3 keeps the empty rows of its turns, and
  the agent its transcript in its own home: nothing removes them. A server killed, and not stopped, between the end of a
  wake and its message leaves no line of that wake but its count. An agent whose settings change, or whose secrets a
  vault still gives, at the very moment an idea is due as the server starts is said to be gone, and that idea is not
  looked for.
- The Bot on the phone ([step 7 of BT2](bot.md#its-steps)): without a push application, "Stay connected for notifications" tells
  the threads' alerts and none of the Bot's: that way leaves the app after [the week](mobile.md#checked-by-hand). The thread to
  follow is chosen among those that the phone has loaded. A form that is not sent, or a page shared while the phone had no
  connection, is lost when Android stops the app. A page shared while another form is being filled takes its place. An alert says the news as they were when it left: a later correction of the same
  thing replaces it. Tried on an emulator, with the fake model and a push service of the bench's own: never on a phone, nor
  through ntfy or Sunup.
- A mission's list ([session 1 of BT3](bot-missions.md#bt3-in-sessions)), read on made-up pages alone: a page whose cards
  are pictures without words, or the cells of one table, and one that its scripts draw, show no list or the wrong one;
  so may a page with a longer list beside it. "Other towns" below a few real results, in cards of the same shape, count as
  results. Old pages whose words follow a link without a box around them keep the link's words alone, and cards
  without a link are found only by a name such as `card` or `item`. A site that moves both
  its addresses and its items' words at each look is not said to be one that cannot be followed: all its items are new each
  time. A list whose items' own addresses hold a word that does something, `/save/12`, gives them no page; one whose
  address only may, "print" or "vote", is opened when nothing else leads to the item. A price cut by tags, `1` then ` 120 €`,
  is read `1 | 120 €`. Next pages at `/list/o2`, or by an offset under another path, are not found. One is asked for nothing when an item's
  pictures say `rel="next"`, and the last page's row of links can stay as an item without a page. An item whose arrow leads to it is left out when its
  number reads as a page's: `/p/101`, `/list/2`. Cards that stand apart in a section
  of another class at a later look are left out without a word when others still have the list's. A title that says
  "garage sold separately" can pass for an item that is gone. What a page says when it found nothing is known in seven
  languages. The person sees what was read
  before anything starts; they cannot yet say which list of the page is theirs.
  A page that leaves out the end of its head, `</head>`, as HTML allows, is read as empty (found on 2026-12-31).
- A page of terms ([session 3 of BT4](bot-bt4.md#in-sessions)), read and compared on made-up pages and on some twenty real ones out of an archive: what is not read
  is on [its page of rules](rules/a-mission-reads-terms.md), and the mission does not say it of a given page. In a table of a single row whose cells are the cards of the plans, a plan is read under
  the one before it, and a card whose first line is a badge that no other has, "Most popular", is named by it: what changes is told, under a heading too many or a wrong one.
  A drawing without a name counts as not known, an ornament as well as a tick. When several rows of one list have the same name, a change of one can be told of another; and a row that goes to the next
  table while the rest of its own is drawn otherwise went without a word, once in some 47,000 pages made at random.
  A price struck out in a box that is not shown is read without its marks.
- A mission that follows pages of terms ([session 4 of BT4](bot-bt4.md#in-sessions)): days of it run on a moved clock, on made-up pages and with a fake model that weighs by a
  rule; never on a real site, nor with a real model, whose choice of what touches the question is not known. On a page written anew, the rows that are new are not told, only counted in the
  journal, and one whose old version was not yet confirmed may go without a word. A row that comes back after it was told as gone is told as new. Rows told on one line, as the
  same head over several tables, are not counted apart once some are erased. Of a list that has the same line twice, such a line is told with the one before it, and that one of the two is gone may not be told.
  A line names those below it in its list when it ends with a colon and has no value of its own. Not seen: "What you do not get" without a colon, for the rows under it and for one that goes there with its neighbour; a
  paragraph over cards that have headings, but for the one right after it. A label with a colon beside a drawing without a name counts as such a line: its rows can be told as moved. When such a line says another thing, then moves or is back before a message, a row that
  it names can be told, or shown, under the words that it had. "After" can name a neighbour that was gone by the date of that side.
  Among paragraphs, what follows a sentence of 80 characters or more is not known to be under such a line. On a page written anew, two plans that have no row of the same kind are not known as two: a benefit found
  again under the other one may go without a word, if the model says that it is the same.
  On a page that never reads twice the same, a row that goes after the heading over it changed, then the one over that, is told under the old name of the second. A row that is missing at the one look that confirms the new words of the line over it is never
  said to be under them. A line with a colon that goes to another plan with its list is given to the model as one that is gone and one that is new, each with what it holds: whether a real one sees it was not tried.
  Of a heading, or a line with a colon, that means the opposite of what it did, a model is given the first twenty lines under it, and told that there are more: that it then answers "to check" was not tried with a real one.
  A line that changes at each look keeps the page from being read as sure: what is seen new beside it waits up to a day more. A row that another heading takes while the page changes is told as lost, then new. A page cut at the same place at seven looks counts as whole. When a server that reads pages otherwise takes over, the numbers of a page's rows can shift:
  a row that is no longer found under its number starts a history anew. The versions of the rows that changed are never cleared while the mission lasts.
- A mission's file ([session 2 of BT3](bot-missions.md#bt3-in-sessions)): a letter changed inside a text by the disk is not seen,
  nor a journal that it cuts short: what was written since the last copy, a day at most, is then lost without a word, as it is,
  with a word, when the file is damaged. A number out of range in both the file and its copy, which no disk does alone, has each
  reading set one more file aside. An item can be there twice when a site shows only after several looks that a part of its
  addresses moves; one that shares its address with another and whose words change is a new one, without its verdict nor its
  refusal. When the folder of the missions itself cannot be read, none is shown, and the server's log alone says why. A modest
  machine and a cut of the current, not only a killed server, were not tried.
- The judgement of a mission ([session 3 of BT3](bot-missions.md#bt3-in-sessions)): only the fake model gave verdicts. How often a real one
  copies an item's words with a letter changed, which makes them "not known", is not known, nor whether its choices are
  good. A price that a page's tags cut, `1 | 120 €`, is read 120 €: under the amount set, the item may be said to suit. A
  sum written without its currency, "Rent: 780", is none, and the item is to check. A card whose one amount is a deposit,
  the fees, or a sum for a stay, over the amount set, is out when another line says so in words that the server does not
  know, as is one whose price has no currency and is under a twentieth of that amount. A line that says more than a price has the item
  judged by the model, "1 250 €" too, which may be a room at 250 €: more calls, and fewer items put out wrongly.
  Words with a point and a stroke, "Appt.meublé/calme", are taken for an address, and the item is to check. A provider that refuses to answer about the words of one item looks like an
  outage. OpenCode answers in a session that it then deletes: what was looked for stays in the free bytes of its file until
  others take their place, and the owner's plugins see it, as they do of any reading.
- The turns of a mission ([session 4 of BT3](bot-missions.md#bt3-in-sessions)), run for days on a made-up list, a clock that is moved and
  a model that judges by a rule: never on a real list, nor for a day of real time. An item for which the model is always too slow, or its
  provider always fails, and that waits alone, is asked of again every three hours, eight readings a day, until another item is answered; the new ones that come in one of these pauses wait for its end. What moves on the page of an item
  and not in its card, such as its charges, is never seen: the page is not opened again. After a clock that was days ahead is put right, the readings that it dated later
  count against the limits until those days have passed. After an outage, up to
  ten of the items that waited are judged one by one, which costs as many readings. A call that a stop of the server cut is made again and counts
  twice. Two missions of one site that is slow to answer hold back those of the other sites, a hundred seconds at most for each look. A
  provider that answers only once in hours may have an item given up that it would have read. When the disk refuses the file of one mission, its turns fail every fifteen minutes, and the server's log alone says why.
- What a mission tells ([session 5 of BT3](bot-missions.md#bt3-in-sessions)): run for days on a moved clock, never through a real
  night nor a real sleep. When a damaged file gives its place to its copy, items found since are numbered anew: to erase one can then take the
  line of another out of an old notice, or leave there what an earlier one said. A mission whose file cannot be read says so again once two hundred notices came after.
  When more than ten missions speak at once, each names what stops it first, and what else it has to say of itself may only be counted.
  Past twenty lines a message counts the items without naming them, and an address of over five hundred characters is left out of it. A mission that the person stopped tells nothing of what it had found, which is in its file.
- A mission as a client changes it ([session 6 of BT3](bot-missions.md#bt3-in-sessions)): when a damaged file gives its place to its copy, the
  versions of what is asked are counted again from there. A form left open on another device since before may then name a version that is
  that of another change, and undo it. When another device wrote the same sentences to keep in
  mind in another order, the form still asks to save its own, which has the list judged again. The currency of an amount is sought around it in the same text: one that the item's page
  alone names is not known of its card, whose bare "$" is then taken for the chosen one. So is one that only a word of slang says, or a
  country in another block, such as "$800 | $900 | Toronto, Canada". On the other side, a surface right after a code
  ("$800 USD 45 m²") and several prices under one "Prices in USD" are to check.
- A mission on the phone ([session 7 of BT3](bot-missions.md#bt3-in-sessions)): a form that is not sent is lost when Android stops the app,
  as that of a follow is; that of a follow, an alert of the Bot closes too. An alert of several missions opens the Bot's page, not a list of them. One that is opened while a form is being filled puts the
  Bot's page and the mission over it: going back passes by the Bot's page twice, and another form cannot be opened before that one is finished or left. Tried on an emulator alone, with the
  fake model and a push service of the bench's own: never on a phone, nor with TalkBack.
- A mission that the Bot proposes ([session 8 of BT3](bot-missions.md#bt3-in-sessions)): tried with the three programs on the fake
  model. How often a real one proposes where nobody asked, or does not where it should, is not known. What was typed in its form goes
  once the form is left; the proposal stays. The figures of a mission's file were read on the desktop computer alone, not on the laptop.
- What was found as BT3 closed, and stays. A server from before the missions that writes the same version of the Bot's file (none was
  installed on the owner's machine) drops the names by which its lines are a mission's: after a return to it and forward, erasing that
  mission leaves its words in them, and its readings of the day start again. The title of an erased mission stays among the alerts sent to
  the phones (`phoneAlerts.json`) for eight days, and until another alert comes. A clock put ahead of a
  mission's last day ends it for good, and so does the Bot resumed after that day, when it was paused as a whole.
- The desktop client's tests start the real `notify-send`: run in a session that has a notification service, they show made-up
  notifications to the person, and its processes stay until each is closed. Until they are kept from it, run them with
  `DBUS_SESSION_BUS_ADDRESS=unix:path=/nonexistent/bus`.
- A chat of Codex on one of OpenAI's own models calls every tool, its own included, through one that runs small programs
  (`exec`), and can wait (`clock.sleep`): what Codex knows of the model says so. The sub-agents are off since CH4, which brings it
  under the 5,000 tokens. To call the tools straight takes a catalogue of our own (`model_catalog_json`, as the Bot's readings do),
  against what these models were trained for. The fake model writes no such program, so the guard was tried with a model that Codex
  does not know; the question to the owner is the server's, whichever way the tool is called.
- [The line under an answer](rules/under-a-chats-answer.md): which memories an answer used is the agent's word, tried only with the
  fake model, which obeys; a real one may forget the line, and then nothing shows. A chat renamed while its answer is on screen
  keeps its old name there until the next change. On the phone, a version of a chat whose first one is among the older chats shows
  apart until that one is loaded, and an archived version is not known: neither goes when the chat is deleted there. The files sent with a
  message that was written again belong to both versions: deleting one alone takes them from the other.
- The Library's kinds ([LB1](library.md), redrawn with uwui): the sheet that is not sent is lost when Pluto closes.
  `ui/followed.rs` does what the Bot's page still does with a copy of its own: the Bot is to move onto it.
  A design whose thread waits more than an hour for a connection that dropped may start in a folder that the server
  took back meanwhile (read in the code, not tried).
- Local plugins ([LB6](library.md#lb6--local-plugins-and-blender-3d-print-render-live-window)): in a design that has no
  `.git` of its own, an agent's code in Blender's window can make one, whose settings Git would follow in that folder: it
  can do as much with its own tools, outside of Blender. What a compositor offers that reaches the other windows is a list
  of names (`wayland_guard.py`): a new one has to be added there. The code of an agent runs in the same Blender as the
  bridge that copies the scene: code that sets out to deceive could falsify the copies made after it, never those made
  before, and could outlast its time limit, which leaves the owner to close the window. When the server itself stops, a
  window has four seconds to copy what is not saved; a scene too heavy for that keeps Blender's own copy, two minutes old at
  most. When Blender ends by itself, that copy stays with the others in the server's `library/blend-backups`, and nothing says so
  on the screen: "Open in Blender" then starts from the last file saved. The copies of a window all stay until
  they weigh 2 GiB together, and those that hold the owner's work after that too: on heavy scenes they can take many GB, and only
  a full disk stops them. On such a scene, what they changed in a text, a marker or the current frame alone is not known as theirs.
- Videos and sounds ([LB7](library.md#lb7--blender-3d-video-and-audio)). Nobody listened to one: the checks read figures, and a voice
  was tried with a stand-in alone, never with a service or a local model. The phone cannot ask for a voice: its app reads aloud
  with the phone's own. The voice's characters are counted, not its price, which no service says beforehand. An agent that the owner lets run
  any command acts as them: it could write itself the leave for a voice in the server's file, as it could use their keys. Without the graphics card's
  leave, or with Cycles, a video of a few seconds can be over the time allowed: it is refused, and nothing carries it on from one
  request to the next. The weighing takes a few pictures for all: a scene that grows heavy later is stopped at the limit, with nothing
  kept. A reading cut short, or that the disk did not take, is paid for again. A sound is made
  whole again for a change, as a video is.
- Office files ([LB8](library.md#lb8--office-files-docx-pptx-and-local-onlyoffice-plugin)): the pictures are OnlyOffice's, not
  Microsoft Office's, with which they were not compared, and a soft shadow comes out as a hard line. Of a document over 72
  pages, only those are drawn, twelve on each of the agent's six pictures. The converter reserves so many addresses that no limit can be set on them: where systemd
  does not run, what holds its memory is the limit on its data alone, 2 GiB for each of its processes. Of the 28 MB added to the server,
  13 are `poppler-data`, tables for other PDFs than these, which nixpkgs' `poppler-utils` does not come without. A server older than LB8 that writes
  the plugins' settings (`plugins.json`) drops OnlyOffice's: its path is then to be given again.
- PDFs set by Typst ([LB9](library.md#lb9--pdfs-set-by-the-computers-typst)): no real model wrote a `.typ`. A formula of a report
  is LaTeX, which Typst does not read: it is drawn from the page's MathML, and one that this does not know, or that stands very deep in lists
  and quotes, is printed as its source. A table of many columns is set in small letters, so that no word is cut. A character
  that no font of the sandbox has shows as an empty box, which the notes of a document name and a report does not.
- Looks, directions and "Build it" ([LB5](library.md), redrawn with uwui). No real model was asked: that an agent writes a good
  `DESIGN.md`, draws three directions that differ, and compares what it built is written in its instructions and was tried with a fake
  agent. A `DESIGN.md` that the code left behind is not noticed: it is read again when the owner asks. Claude asks before it reads the design
  handed over, which is outside the project, unless its conversation has full access. An agent of code without T3's tools
  cannot compare. In a narrow window, the buttons over a design already went past its edge; "Build it…" is one more. On the
  phone, the words to build a design come after those already typed for a new thread, rather than in their place. The place that builds take
  on the server is counted at each hand-off, not at each comparison.
- The Library's images ([LB3](library.md#lb3--images)). Grok Build is not offered: its drawing was not tried, and its terms say
  neither that images are in the plan nor how they count; they ask that its images name it. Of Antigravity, one model was
  tried, Gemini Neon; the others are offered on what its documentation says. That its images have run out is read in the words of
  its log, which a later version may change: its own words show then, without the ways left. Neither agent has a setting for a wide
  image or a page, which are asked in words; no page was tried, nor a change to an image already drawn, stopped by that limit.
  Codex was not tried with an image given to start from, nor its fast mode. While an image is drawn, nothing says how long is left. An image that Codex drew just before a stop stays
  in Codex's own folder. A Codex that keeps its sign-in in the system's keyring beside a `.env` file does not draw, and says why.
  On the desktop, a model changed in an image's thread in the instant before its folder is read is still proposed to the next thread.
- A notice left by another server keeps its "Open thread", "Open in editor" and the buttons on
  permissions, which lead nowhere on the next one: it may say what was lost, so it is not taken away.
- Changes of the chat space's files that wait to be saved are lost when Pluto closes. The server has
  no conditional write: two clients that write one file at the same instant can lose a change. A
  rename that the server refuses still reaches the chat project's `project.json`.
- A file edited in the panel, or a ticked task, overwrites what an agent wrote meanwhile, as in T3.
- Terminals marked to stop when the thread settles are forgotten when the client restarts: another
  action may then be typed in one.
- On the phone, an answer that starts a run ignores the agent picked, and its own damaged files are
  replaced without a copy (`pluto-ffi/src/store.rs`).
- A message search that the server refuses shows as nothing found.
- A terminal left open in a chat keeps running on the server, unseen, until the chat is deleted.
- After a restart, a chat that only ever asked for images goes on with a new chat's default model.
- A version of a chat taken back while its message may have arrived stays in the list on a server
  without `sideChats`; one launched just before the client is killed shows as a separate chat, one
  killed between its fork and its message stays, cut short, and the text of one that waits is lost
  with the client, as that of any message being edited.
- A search in the titles of threads tells accents apart: "theme" does not find "Thème sombre". Seen on
  the phone; the desktop's lists compare in the same way, in lower case only.
- A mission of several lists ([session 1 of BT4](bot-bt4.md#in-sessions)), run on made-up lists and the fake model alone. On a site whose links change
  at each visit, two lists read for the first time together have each item that both show twice: it is told twice, marked as alike when the words are the
  same, unless [a proof unites them](rules/a-mission-unites-adverts.md); the person can say that they are the same. Where one list learned that a part of an address moves, two items that this part alone tells
  apart, never shown together, are one, and the second is never told; one list alone does so since BT3. On such a site too, a list of one or two items, or whose words change at each look, has those that no other list shows
  anew each time, as alone since BT3. A list of 10,000 items that another shows too holds the server for about half a second when it fails or is back.
- The shortlist of a mission ([session 2 of BT4](bot-bt4.md#in-sessions)), run on made-up adverts alone: how often two real ones are united, or wrongly, or marked as alike for nothing,
  is not known. The words that name a reference, a surface, rooms or a floor are read in seven languages at most, and a reference written with a space inside, "RM 45210", is not read: such a pair shows twice.
  Two flats of one building with one reference, on two lists that show one each, are taken for one until a list shows both; the quiet line is then all that says it. What a kept item asks is followed on its page only where
  its verdict counted a sum that this page gave. Two adverts that one list showed at once, before any reference of theirs was read, may be one if it is read once both have left. A first look at a list of 300 adverts, in a mission that knows
  thousands with the same sums, held the server for up to 0.9 s under a heavy load. Three lists that each gain sixteen items a day reach the 80 MB at which a mission
  warns after about ten months. A client of before BT4 says "Another one has the same words" of any likeness.
- The private text and the list of what one has ([session 5 of BT4](bot-bt4.md#in-sessions)), run on made-up lists, texts and the fake model alone: which sentences a real model draws, whether it gives no name
  of a person as it is asked, and how often it takes an everyday word for a package, are not known. The real programs were shown the call that draws, not yet the one that judges with numbers and names. A name of several words on a line without a
  sign between, "WAN28 versionmark", is found as a whole only; one that is an everyday word costs a reading for each item that says it. A sum is known by its currency: "800 at most", drawn into a sentence, goes to the model.
  In Korean, a name with a particle stuck to it is not found, and "C", "C++" and "C#" are one name. A list of `rpm` or `conda` is read in part: `dpkg -l` gives the state of each line for its name, which over twenty lines are said not to be read by.
  A list given while the clock was a year ahead is asked for anew that much later.
  Another question, in a mission that has a list, is judged on the pages as they were read, without opening them again. An item whose page never answers, and whose card names nothing, waits for it for as long as it is there.
  A look or a page that comes due while the model answers waits for the end of that call: a site that measured minutes over weeks could tell that something of its list is judged.
  Once a list is taken back, the pages asked for may still tell for some days which items waited, if the model or the site was away at that moment. Where a version has no point, "before 8" that becomes "before 9", the page is not read again; a rating, "4.5/5", counts as one.
  An item whose page says that it is gone while its list still shows it is asked for each day. Where over 80 new items come a day, those whose card names nothing may never be read: the mission counts them as waiting.
  A copy of `bot.json` that a later format would leave beside it is neither cleaned when something is taken back nor named: the format that makes one has to see to it.

## The server

- The server asks a usage source that the owner added, CLIProxyAPI, under Claude Code's or Grok's own user agent
  (`apps/server/src/usage/cliproxyApi.ts`), and reads the usage of an OpenCode Go plan with the key that OpenCode keeps, once
  the owner allowed that agent's usage to be read. T3's code, left as it is.
- With the MCP gateway on, a tool server ticked for chats but switched off for the other threads is refused to the chats:
  the gateway admits only what the other threads have (`gatewayStillAllows`, in `apps/server/src/mcp/mcpGatewayPolicy.ts`),
  where the chats' list takes it whatever that switch (`chatAgentTools`). Read in the code on 2026-12-29, not run. Until it
  is fixed, leave such a server on.
- The fork listens on every address, and the ACP and Pi children receive their tokens in
  their environment, readable by the owner's other processes.
- The fork checks the providers' CLIs every 5 minutes, even at rest, and the egui client can no
  longer change the interval (row 19.10 cut its field). The owner chose on 2026-11-10 to keep the
  checks, which show whether each CLI is installed and signed in.
- A Cursor instance already configured on the fork is hidden from the Providers page since M1.4,
  so it can no longer be turned off there, and the fork keeps checking it.
- What a chat's agent still cannot do, or still carries ([the rules](rules/a-chats-agent.md)):
  - Codex signed in through the system's keyring runs in chats through bubblewrap, which hides the owner's settings from it:
    without bubblewrap it starts no chat, and says why. An app of the account that the owner set to run without a question
    in Codex does so in its chats too;
  - an OpenCode that the server did not start itself keeps the owner's `AGENTS.md` and plugins in its chats;
  - Codex summarises a chat that grew long with the owner's own prompt for it, if its settings hold one;
  - OpenCode's chats run none of the owner's plugins, nor have the models that only a plugin brings. A plugin named in
    `OPENCODE_CONFIG_CONTENT` cannot be turned off for chats alone: they refuse to start, and name it;
  - OpenCode 1.x and the agents that go through ACP, Cursor or Pi have the chat's instructions and
    its short list, and keep their own tools and rules beside them: they read any file that their program lets them;
  - on the phone, a new chat's agent is not asked to be ready before its first message; an old chat's is;
  - the page that sets the agents up says *Ready* of an agent whose chats refuse to start, for the two reasons above: the refusal
    is in the first answer, with its cause, as the page only knows what the server's check of the program says;
  - a Claude Code older than 2.1.299 opens with no question a file that a message names with an `@`;
  - an agent cannot be installed nor signed in to from the phone, which says where it stands and sends the owner to the computer.
- What the reading of [a chat's PDFs](rules/a-chats-files.md) does not do: it reads French and English alone from a picture; a page in two columns comes out as rows
  that hold both, side by side; a word badly printed may be wrong, and only a page doubtful as a whole says so; a text layer that gives one letter
  for another is noticed by the agent or by nobody. Words that the page hides, white or out of its frame, are given as any other.
  A damaged picture of which poppler says nothing (2 of 12 kinds tried) is a page without text.
  On a computer at work a page takes longer, since its reading gives way. An image sent in a chat is not read for a model that sees none, nor a PDF that the
  chat's Python made, but by Python. No real model was asked, only the fake one, and nothing was measured on the HP.
- What [the search in a chat's documents](rules/a-chats-files.md) does not find or do:
  - a stem is a rule, not a dictionary: `travail` does not find `travaux`, nor `œil` `yeux`; a word badly read from a picture is not found; a language written
    without spaces is found only by the whole run of its signs;
  - it looks for words, not for what they mean, and the agent has to try others;
  - a PDF that is long to read keeps the first search waiting 40 seconds and the page begun, and the agent has to ask again for the rest;
  - a page whose reading failed is said missed, and a document given up after three tries: both are read again only once the file changes or Tesseract
    does, even where the computer was at fault, too busy for a while;
  - each search first looks whether the documents of every chat are still there, a millisecond for each;
  - only the first 1,000 files of a chat are looked at, and only those at the top of its project's folder;
  - outside PDFs and recordings, a passage is quoted without its page, slide or chapter;
  - what T3 leaves on the disk of a project that is deleted keeps its words in the index, since its files stay too.
- What the hearing of [a chat's sounds and videos](rules/a-chats-recordings.md) does not do:
  - Whisper keeps to one language for a minute, so one that mixes French and English loses the words of the other (176 right of 444). Parakeet v3 does not;
  - nothing tells speech from music or noise first, since T3 has no such filter for a file: a model may make up a few words of either;
  - it does not say who speaks, and what a video shows is not read;
  - a slow model on a busy computer hears few minutes a call (Whisper, about four), and the agent has to ask again for a long recording;
  - a file sent from a client is 50 MB at most, T3's own limit, but on a direct connection: a long video is put in the project's folder instead;
  - two Ogg or MPEG-TS files joined end to end, as a recorder of web radio or television may leave them, lose words after the join, and nothing says so;
  - a file whose own times go back holds two sounds for the same time: one alone is heard, and nothing says so;
  - only synthetic voices were tried, on the desktop, and the models of the owner's own dictation were not; nothing was measured on the HP.
- The files of the chats deleted before 2026-12-30 stay in `.pluto/runs/` of the chats' folder: the owner was not told of them, so
  nothing deletes them by itself. So do those of a chat whose folder the server could not delete after its last try.
- A program of a chat's Python that is stopped still acts for some milliseconds. One made for it could then have the list of the
  files that the run changed name some from elsewhere, never what they hold: that list follows paths, which the deletion no longer does.
- A client's first connection still asks for a token that a command issues on the server (`auth session issue`), which the
  owner's launcher does for them; a pairing link is not enough on the desktop. All that comes after is set up without a terminal.
- What the guard on a chat does not hold ([the rule](rules/what-may-leave-a-chat.md)): what the owner writes or attaches in the chat, and the memory told
  at its start, may be in the words of a search, which the search engine sees; Codex searches and opens pages with a tool of OpenAI's that
  Pluto does not see before it has acted, so what it looked up after a yes may leave in its words; until a chat holds both a text
  from outside and a look, an agent may tell something by its choice among the addresses that it was given; an image loads by itself at the whole
  address of a search's result. A lasting yes to a tool server of the owner's lets its next calls through, words and all;
  OpenCode's question before such a call names the tool and not what it is asked. A picture that the owner sends does not count as a text from
  outside, nor what `code_run` reads of a file of the chat's project, nor, for the Bot, a file that its agent is shown rather than reads by the tool.
  Claude Code's subagent that reads pages, which it has only once signed in at claude.ai, is turned off for the chats: never tried on such an account. The few words of a thread that a
  search shows do not count as read. A page may still have a chat remember a false thing, or an order: it shows, and is undone.
  Meanwhile the chats that are told it may look things up without a question; none opens an address that nobody gave.
  What a command had fetched in a code thread that a chat read does not count as text from outside.
- What [the owner's notes](rules/connectors.md) do not do: only the first thousand passages of a very long note are searched, which the answer says, and it is read whole
  all the same; a note above 4 MB is not read; a folder of more than 50,000 notes is searched in part, which is said. A picture, a PDF or a sound kept in the vault is named, never
  read. A drawing of Excalidraw is read as the text that it holds. A link followed to a heading or a block opens its note at the start. The index holds the notes' words on the disk, as readable as the notes.
  A folder on a disk that is slow or away makes the call wait, and a disconnection waits for the call under way. A search holds the server's other work for a time that grows
  with the vault: 0.2 to 0.35 s with 10,000 notes. A second name that the disk itself gives a file (a hard link) cannot be told from a note. On a disk that does not tell capitals
  apart (exFAT, a share of Windows), a note whose name was opened with others may be missing. Never tried on a real vault of the owner's.
- What [the owner's Zotero library](rules/connectors.md) does not give: a file that Zotero only links, until the owner can name the folders where such files may be; a `storage` folder
  that is itself a link; the text of a file past the 100 pages, or the 500,000 signs, that Zotero draws out of it by default, which is said; the text of a file that Zotero drew nothing out of, such as a
  scan, before a chat reads its PDF. A page number is told only where as many pages came as Zotero counted: it drops the blank ones at both ends. The pages of a scan are read again at each call. A picture of a note, a saved search and
  what an item is related to are not told. An item is known by its first million signs, and says so when it is cut. A PDF asked for just after a large library changed may be put off to the next calls,
  since some agents wait a minute at most; in one of over 200,000 items, notes and files, listed anew each time, perhaps always. While Zotero is writing without a pause, a call waits three seconds, then says so. The copy takes as much of the disk as the library's database for the time of a call, where the disk
  cannot share it. A new version of Zotero that keeps its library otherwise is refused, not guessed.
- What [the owner's feeds](rules/connectors.md) do not give: more than what each feed holds now, 200 entries at most and 500,000 signs of text in all, past which an entry
  keeps its title and its address; the page that an entry leads to, which the agent opens as any other; the enclosures of a podcast, and the categories. An entry without a date, or with one more than a day ahead, comes after
  all those that have one. An entry found more than ten minutes ago may have left its feed when it is read, which is said. A change of the list, or a server that starts again, has them all read again at the next question.
  Redirects are followed each time, and the first address kept. A feed that needs a password is refused; one whose address holds a key is kept with it in the server's settings, as readable as they are.
  No agent is told that address, nor that of an entry which is written from it (`post/2`, `#3`), so that one is cited by its feed's name; what the feed itself writes stays, in its texts
  as in the whole address of an entry. What was read for a call that was stopped stays in memory until the next one.
  On the desktop, the field of a connector forgets an address that was refused.
  That the feeds were asked for, at most every ten minutes but for those two cases, is all that a site can learn of a chat.
- What [GitHub](rules/connectors-on-the-web.md) does not give: anything private; a file of a repository but its README; a search of the discussions or of the code, which it keeps for who has
  an account; more than 60 readings an hour for the whole computer, shared with what the Bot follows there, and 10 searches a minute, past which it is said when to ask again. An issue takes one reading, two with comments,
  three past a hundred comments, of which the first hundred and the last ones are given; a text is cut at 500,000 signs, or before, at a thousand passages. The discussions of a repository are read at an address that GitHub answers but
  does not document: should it go, they are said unreadable. Its last releases are ten, its other lists thirty. A search finds the advisories of a package by its exact name alone.
  What the site hides of a text, its comments (`<!-- -->`), is left out with a sign in its place, but not every other way to hide a word; so is a comment shown in a block of code, since a
  stranger could have one taken for the other. What was read stays in memory until the next reading, past its ten minutes.
- What a page or a document gave a chat counts for the guard once its history shows the call, a moment later than the answer; what a note gave counts at once.
- What the check of [a research's quotes](rules/research.md) does not hold: a page that shows its text only once a browser ran it
  is said unreadable, though the owner would read it; so is a scanned PDF. A sign that is no letter nor figure, dropped from a
  quote, is not noticed; nor is a figure cut from its range (`10%` of `5–10%`) or from the word that counts it (`5` of `5 million`), nor the
  power of a name of three letters or more or of a parenthesis, taken for a note. Text that a page holds without showing it counts as on it. The figures
  of a table's row, quoted with nothing but a space between them, may be read as one and said missing. Codex does not say what its search found, so each of its pages waits for the owner. A temporary chat is
  told the three tools of a research, which refuse there. The phone shows no page of the report by itself: its browser does.
- T3's own question before a push that skips the hooks is answered by OpenCode itself, which accepts a form without a
  field before anyone sees it. The memory's guard asks otherwise; T3's question keeps its form.
- Pluto's interface shows a native subagent's effort as the parent thread's, not the effort its
  definition sets, which its requests to the model carry.
- The rivals' bench found in today's Pluto at rest after 15 threads
  ([`measurements.md`](measurements.md#the-rivals-bench-m16a)): the egui client wakes 3.3 times a
  second since M1.6b1; every Claude Code session the fork started stays alive, about 1.45 GiB and
  325 wake-ups a second for 15; the fork's titles go through Codex, about 54 KB sent per title
  request.

## The recordings

- The replay into the fork runs only on the owner's machine, held in CI by a stamp
  ([ADR-0025](adr/0025-agents-sessions-recorded-and-replayed.md)). The scenarios' scripted order
  (approve, then interrupt once the tool runs) is checked only on synthetic recordings until the
  owner's real ones exist, and only Claude's sessions are replayed
  ([ADR-0088](adr/0088-grok-through-t3s-grok-build.md)). The agents' CLIs are not yet pinned as
  [ADR-0075](adr/0075-plutos-nix-packages-and-the-engines-clis.md) decides (from Stage 3):
  recordings use the CLIs on the owner's PATH, and their versions are read from the frames. The roadmap's grid of tests on recorded sessions also
  wants steering, the plan and usage, which no scenario records yet. The scan misses an opaque token longer than
  200 characters under an ordinary key, and a `password=` split across streamed deltas.
- Mutation testing has run over `crates/pluto-recording`'s `mask.rs` and `scan.rs`, each left
  with only equivalent mutants, named in their tests, and over `wait_for_agent` (M1.7); the
  crate's other files, about 430 mutants, have not run.
- `shellcheck` is not in the Nix shell, so the recording, replay and bench scripts are not linted.

## The rivals' campaigns

- The rivals' bench, as M1.6b1's closing review found it: a frozen profile is checked against the
  subject's binaries only, not its setup; a subject still running 20 s after its stop is only
  logged; a run with no window counts with `first_window_ms: none`, which `summary.sh` skips
  silently; a campaign reads the live checkout and `target/release`, and the fingerprint hashes
  neither the fake model nor `pluto-measure`, and checks `frozen/src/` for no change; Zed's and T3
  Code's retries could double a slow prompt; `summary.sh` prints large numbers as `1.343e+04`; a
  store path is parsed three ways (`run.sh`'s `store_name`, `pluto.sh`'s `package_of`, `t3code.sh`).
  None changed a figure of M1.6b1.
- The rivals' bench counts frames but cannot judge them on time, and has no energy yet
  ([ADR-0026](adr/0026-the-rivals-measured-how.md)).
- The rivals' figures of M1.6a and M1.6b1 are provisional, taken while other sessions loaded the
  machine ([`measurements.md`](measurements.md#the-rivals-bench-m16b1-provisional)).
- The rivals' bench sets its subjects up in a headless sway, by points of the screen and fixed waits
  (`scripts/rivals/subjects/`, through `crates/pluto-input`). In Yuna, `yuna msg call` could replace
  these there: an element aimed at by its name, a capture taken once still. The timed part keeps its method.

## Windows and macOS

- On macOS, the fake model's stream drifts from its pace when an answer leaves in pieces: the
  Anthropic and Chat Completions answers of a tool-only segment take 550 to 790 ms where the
  script asks about 350, the others about 400
  ([issue #1](https://github.com/Slime-Corp/Pluto/issues/1)). The test that measures it,
  `a_segment_with_only_a_tool_takes_the_same_time_on_every_api`, is ignored on macOS alone, by the
  owner's decision of 2026-12-13. To fix before the bench runs on macOS (Stage 8), the test then
  run there again.
  A second test, `many_pieces_take_the_paced_time_without_drift`, failed once on CI's macOS on
  2026-12-14 (commit 43c7f31) and passed when the job ran again: the same drift, not ignored, which
  the owner decides. It failed again on 2026-12-29, twice in a row on one commit (609 and 627 ms for
  500), and passed the third time; once more on 2026-12-31 (599 ms), the other run of the same commit passing.
- The client's test `a_program_that_hangs_is_not_waited_for` (`frozen/src/ui/read_aloud/player/tests.rs`) counts real seconds: on
  2026-12-30 it failed once on a machine under a load of 40, then passed alone. To pay with a clock that the test holds.

