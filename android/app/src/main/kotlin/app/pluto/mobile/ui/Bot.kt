package app.pluto.mobile.ui

// The Bot (docs/bot.md): its page, with what it asks, what it said and what it follows, its journal,
// and what the thread's page shows of it in its conversation. The core decides all of it
// (`pluto-ffi/src/bot.rs`); the notebook is on the computer.

import androidx.compose.foundation.background
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import app.pluto.core.BotAsk
import app.pluto.core.BotBanner
import app.pluto.core.BotFollow
import app.pluto.core.BotLook
import app.pluto.core.BotMeeting
import app.pluto.core.BotNews
import app.pluto.core.BotTone
import app.pluto.core.BotView
import app.pluto.core.BotWrote
import app.pluto.mobile.LocalModel
import app.pluto.mobile.Page
import app.pluto.mobile.Sheet
import app.pluto.mobile.safeBars
import kotlinx.coroutines.flow.MutableStateFlow
import java.time.ZoneId

// How much of what it said shows first, and how much more each time.
private const val NEWS = 8

/** The phone's time zone: the Bot's hours are told on its wall. */
internal fun zone(): String = ZoneId.systemDefault().id

@Composable
fun BotPage() {
    val model = LocalModel.current
    val core = model.core
    val nav = model.nav
    DisposableEffect(Unit) {
        core.botPage(true)
        // Another may be open under this one.
        onDispose { core.botPage(Page.Bot in nav.pages) }
    }
    val view = remember(model.revision) { core.botView() }
    // Nobody reads it under another page, a sheet or an image.
    val seen = nav.pages.lastOrNull() == Page.Bot && nav.sheet == null && model.viewer == null
    LaunchedEffect(model.revision, seen) {
        // One that comes once something else covers the page does not open later.
        val conversation = core.takeBotConversation()
        // The mission that an alert tells of, or that was just made.
        val mission = if (seen && conversation != null) null else core.takeBotMission(seen)
        when {
            seen && conversation != null -> nav.openPage(Page.Thread(conversation))
            // It hides what else the Bot said, which was not seen.
            mission != null -> nav.openBotMission(mission)
            seen -> core.botSeen()
        }
    }
    val touched = remember { MutableStateFlow(false) }
    val ready = requestsReady(view.asked.takeIf { seen && view.asks.isNotEmpty() }, touched)
    val follow = {
        if (core.botFormOpen(null)) nav.openPage(Page.BotForm)
    }
    Box(Modifier.follows(touched)) {
        PageFrame(
            view.name,
            action = if (view.known && view.meeting == null) ({ DiscIcon("plus", "Follow something", enabled = view.listens) { follow() } }) else null,
        ) {
            val meeting = view.meeting
            if (!view.known) {
                view.blank?.let { EmptyPage(it.value, it.label) }
                return@PageFrame
            }
            Column(
                Modifier.fillMaxWidth().padding(top = 8.dp, bottom = 16.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                BotFaceView(view.face, 72.dp, P.canvas)
                if (meeting == null) T(view.summary, 15f, P.muted, align = TextAlign.Center)
            }
            for (banner in view.banners) Banner(banner)
            if (meeting != null) {
                Meeting(meeting)
            } else {
                Actions(view)
                view.blank?.let { EmptyPage(it.value, it.label) }
            }
            Asks(view.asks, ready)
            News(view.news)
            Missions(view)
            Follows(view)
            if (meeting == null) {
                GroupLabel("More")
                Group {
                    SetRow("history", "Journal", detail = "Each look, with what came of it.") { nav.openPage(Page.BotJournal) }
                    if (view.settings) {
                        SetRow("settings", "Settings", detail = "Its name, its quiet hours, what it may do.") {
                            if (core.botSettingsOpen(zone())) nav.openPage(Page.BotSettings)
                        }
                    }
                }
            }
        }
    }
}

@Composable
internal fun Banner(banner: BotBanner) {
    val core = LocalModel.current.core
    val color = if (banner.warning) P.warning else P.muted2
    Row(
        Modifier
            .padding(bottom = 12.dp)
            .fillMaxWidth()
            .card(P.surface, RoundedCornerShape(20.dp))
            .padding(horizontal = 16.dp, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Icon(banner.icon, color, size = 20.dp)
        T(banner.text, 14f, color, modifier = Modifier.weight(1f))
        if (banner.retry) Btn("Try again", height = 44.dp, fontSize = 14f) { core.botRetry() }
    }
}

@Composable
private fun Actions(view: BotView) {
    val core = LocalModel.current.core
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        view.talk?.let { can ->
            Btn("Write to it", Modifier.weight(1f), tone = Tone.Primary, enabled = can) { core.botTalk() }
        }
        Btn(
            if (view.paused) "Resume" else "Pause",
            Modifier.weight(1f),
            enabled = view.canPause,
            icon = if (view.paused) "play" else "pause",
        ) { core.botPause(!view.paused) }
    }
}

// The first time: who it is, and the hours when it is to leave the owner alone.
@Composable
private fun Meeting(meeting: BotMeeting) {
    val core = LocalModel.current.core
    var night by rememberSaveable { mutableIntStateOf(0) }
    Column(Modifier.fillMaxWidth(), horizontalAlignment = Alignment.CenterHorizontally) {
        T(meeting.title, 22f, weight = FontWeight.SemiBold, align = TextAlign.Center)
        T(meeting.who, 15f, P.muted2, align = TextAlign.Center, modifier = Modifier.padding(top = 8.dp))
    }
    GroupLabel("Quiet hours")
    Choices(
        meeting.hours.mapIndexed { place, hours -> place.toString() to hours },
        night.toString(),
        Modifier.padding(horizontal = 4.dp),
    ) { night = it.toInt() }
    PageNote(meeting.atNight)
    Btn(
        "Start",
        Modifier.fillMaxWidth().padding(top = 24.dp),
        tone = Tone.Primary,
        enabled = meeting.canStart,
        height = 56.dp,
        fontSize = 17f,
    ) { core.botStart(night.toUInt(), zone()) }
    PageNote(meeting.note)
}

@Composable
private fun Asks(asks: List<BotAsk>, ready: Boolean) {
    if (asks.isEmpty()) return
    GroupLabel("Waits for your yes")
    for (ask in asks) key(ask.id) { AskView(ask, ready) }
}

// What it asks: all that the act holds, then Yes and No. The yes to a mission is said in its form.
@Composable
private fun AskView(ask: BotAsk, ready: Boolean) {
    val model = LocalModel.current
    val core = model.core
    val haptic = LocalHapticFeedback.current
    AskCard(P.warning, "message-circle-question-mark", ask.title) {
        CardNote(ask.why)
        for (part in ask.parts) {
            Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp)) {
                T(part.value, 13f, P.muted)
                T(part.label, 15f)
            }
        }
        ask.unknown?.let { CardNote(it, P.warning) }
        ask.stands?.let { CardNote(it) }
        ask.thread?.let { thread ->
            Btn("Open the thread", Modifier.padding(start = 12.dp, end = 12.dp, bottom = 8.dp), Tone.Ghost, height = 44.dp, fontSize = 14f) {
                model.nav.openPage(Page.Thread(thread))
            }
        }
        val answer = { yes: Boolean ->
            haptic.performHapticFeedback(HapticFeedbackType.Confirm)
            core.botAnswer(ask.id, yes)
        }
        Row(
            Modifier.padding(start = 12.dp, end = 12.dp, bottom = 12.dp).fillMaxWidth().waiting(ready),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Btn("No", Modifier.weight(1f), enabled = ready && ask.canNo) { answer(false) }
            Btn(if (ask.opensForm) "Open the form" else "Yes", Modifier.weight(1f), tone = Tone.Primary, enabled = ready && ask.canYes) {
                if (ask.opensForm) model.nav.openBotProposal(ask.id) else answer(true)
            }
        }
    }
}

@Composable
private fun News(news: List<BotNews>) {
    if (news.isEmpty()) return
    var shown by rememberSaveable { mutableIntStateOf(NEWS) }
    GroupLabel("What it said")
    Group {
        for (one in news.take(shown)) key(one.id) { NewsRow(one) }
        if (news.size > shown) SetRow(null, "Show more", chevron = false) { shown += NEWS }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun NewsRow(news: BotNews) {
    val model = LocalModel.current
    val core = model.core
    val links = LocalUriHandler.current
    Row(
        Modifier.fillMaxWidth().background(P.overlay).padding(start = 18.dp, end = 16.dp, top = 12.dp, bottom = 12.dp),
        horizontalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        Icon(news.icon, if (news.bad) P.warning else P.muted2, Modifier.padding(top = 2.dp))
        Column(Modifier.weight(1f)) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                T(news.source, 13f, P.muted, lines = 1, modifier = Modifier.weight(1f, fill = false))
                T("· ${news.`when`}", 13f, P.muted, lines = 1)
                if (news.bad) T("Problem", 13f, P.warning, FontWeight.Medium, lines = 1)
                if (news.unread) T("New", 13f, P.info, FontWeight.Medium, lines = 1)
            }
            T(news.title, 16f, weight = FontWeight.Medium)
            news.text?.let { T(it, 15f, P.muted2, modifier = Modifier.padding(top = 2.dp)) }
            if (news.thread != null || news.url != null || news.talk || news.mission != null) {
                FlowRow(
                    Modifier.padding(top = 8.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    if (news.talk) Go("Read its message") { core.botTalk() }
                    news.mission?.let { mission -> Go("Open the mission") { model.nav.openBotMission(mission) } }
                    news.thread?.let { thread -> Go("Open the thread") { model.nav.openPage(Page.Thread(thread)) } }
                    news.url?.let { url ->
                        Go("Open the page") {
                            runCatching { links.openUri(url) }.onFailure { core.toast("No app opens this page") }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun Go(label: String, onClick: () -> Unit) = Btn(label, tone = Tone.Ghost, height = 44.dp, fontSize = 14f, onClick = onClick)

@Composable
private fun Follows(view: BotView) {
    val core = LocalModel.current.core
    if (view.follows.isEmpty() && view.left == null) return
    GroupLabel("What it follows")
    Group {
        view.left?.let { title ->
            Row(
                Modifier.fillMaxWidth().background(P.overlay).padding(start = 18.dp, end = 12.dp, top = 6.dp, bottom = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                T("No longer follows: $title", 14f, P.muted2, lines = 2, modifier = Modifier.weight(1f))
                Btn("Undo", enabled = view.listens, height = 44.dp, fontSize = 14f) { core.botUndo() }
            }
        }
        for (follow in view.follows) key(follow.id) { FollowRow(follow) }
    }
}

private fun toneColor(tone: BotTone) = when (tone) {
    BotTone.PLAIN -> P.muted
    BotTone.NEWS -> P.info
    BotTone.WARNING -> P.warning
}

// One thing that it follows; tapped, what can be done with it.
@Composable
private fun FollowRow(follow: BotFollow) {
    val nav = LocalModel.current.nav
    val interaction = remember { MutableInteractionSource() }
    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = 56.dp)
            .graphicsLayer { alpha = if (follow.ended) .6f else 1f }
            .pressRow(interaction, P.overlay)
            .tap(label = "Actions", interaction = interaction) { nav.openSheet(Sheet.BotFollow(follow.id)) }
            .padding(start = 18.dp, end = 16.dp, top = 12.dp, bottom = 12.dp),
        horizontalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        Icon(follow.icon, P.muted2, Modifier.padding(top = 2.dp))
        Column(Modifier.weight(1f)) {
            T(follow.source, 13f, P.muted, lines = 1)
            T(follow.title, 16f, lines = 2)
            if (follow.say.isNotEmpty()) T(follow.say, 14f, P.muted2, lines = 3)
            T(follow.stands, 13f, toneColor(follow.tone), modifier = Modifier.padding(top = 2.dp))
        }
        Icon("ellipsis-vertical", P.icon, Modifier.align(Alignment.CenterVertically), size = 18.dp)
    }
}

@Composable
fun botFollowTitle(id: String): String {
    val model = LocalModel.current
    return remember(model.revision, id) { model.core.botView().follows.find { it.id == id }?.title }.orEmpty()
}

@Composable
fun BotFollowSheet(id: String) {
    val model = LocalModel.current
    val core = model.core
    val nav = model.nav
    val follow = remember(model.revision, id) { core.botView().follows.find { it.id == id } }
    if (follow == null) {
        SheetNote("It is no longer followed.")
        return
    }
    SheetNote(follow.stands)
    follow.look?.let { can ->
        SRow("refresh-cw", "Look now", enabled = can) {
            core.botLook(id)
            nav.back()
        }
    }
    SRow("pencil", "Edit…", enabled = follow.canEdit) {
        if (core.botFormOpen(id)) nav.openPage(Page.BotForm)
    }
    SRow("eye-off", "Stop following", danger = true, enabled = follow.canLeave) {
        core.botUnfollow(id)
        nav.back()
    }
}

// What it looked at, the latest first.
@Composable
fun BotJournalPage() {
    val model = LocalModel.current
    val days = remember(model.revision) { model.core.botJournal() }
    Column(Modifier.fillMaxSize().background(P.canvas).safeBars()) {
        PageHead("Journal")
        if (days.isEmpty()) {
            EmptyPage("It has not looked at anything yet", "Each look shows here, with what came of it.")
            return@Column
        }
        LazyColumn(Modifier.weight(1f).fillMaxWidth().padding(horizontal = 16.dp)) {
            for (day in days) {
                item { GroupLabel(day.name) }
                items(day.looks) { LookRow(it) }
            }
            item { Spacer(height = 32.dp) }
        }
    }
}

@Composable
private fun LookRow(look: BotLook) {
    Row(
        Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Icon(look.icon, toneColor(look.tone), Modifier.padding(top = 3.dp), size = 18.dp)
        Column(Modifier.weight(1f)) {
            T(look.title, 15f, lines = 2)
            T(look.said, 14f, P.muted2)
            look.read?.let { T(it, 13f, P.muted) }
        }
        T(look.hour, 13f, P.muted, lines = 1, modifier = Modifier.padding(top = 2.dp))
    }
}

// Under what it wrote by itself: why, opened by a tap, and for an idea what the owner says to it.
@Composable
fun BotWroteRow(wrote: BotWrote) {
    val model = LocalModel.current
    val core = model.core
    var open by rememberSaveable(wrote.id) { mutableStateOf(false) }
    Column(Modifier.padding(bottom = 8.dp)) {
        Row(
            Modifier.fillMaxWidth().heightIn(min = 44.dp).tap(label = if (open) "Hide why" else "Say why") { open = !open },
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            T("${wrote.what} · ${wrote.`when`} · Why", 14f, P.muted, modifier = Modifier.weight(1f, fill = false))
            Icon(if (open) "chevron-down" else "chevron-right", P.muted, size = 16.dp)
        }
        if (open) {
            for (line in wrote.origin) {
                Column(Modifier.padding(bottom = 8.dp)) {
                    T(line.value, 13f, P.muted)
                    T(line.label, 14f, P.muted2)
                }
            }
        }
        if (wrote.idea) IdeaAnswers(wrote) { core.botFewer(wrote.id) }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun IdeaAnswers(wrote: BotWrote, fewer: () -> Unit) {
    val nav = LocalModel.current.nav
    FlowRow(
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
        itemVerticalAlignment = Alignment.CenterVertically,
    ) {
        wrote.thread?.let { thread -> Go("Open the thread") { nav.openPage(Page.Thread(thread)) } }
        if (wrote.fewer) {
            T("Noted: fewer ideas like this", 14f, P.muted)
        } else {
            Btn("Fewer like this", tone = Tone.Ghost, enabled = wrote.canSay, height = 44.dp, fontSize = 14f, onClick = fewer)
        }
    }
}
