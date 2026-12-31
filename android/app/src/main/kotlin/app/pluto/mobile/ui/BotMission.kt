package app.pluto.mobile.ui

// A mission of the Bot's (docs/bot-missions.md): its row on the Bot's page, its page in each of its states, and
// what is asked before it is ended or erased. The core decides all of it (`pluto-ffi/src/bot/mission.rs`).
// What an item says comes from a page that anyone may write: it is a text, and a button opens its address.

import androidx.compose.foundation.background
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import app.pluto.core.BotJudge
import app.pluto.core.BotListRead
import app.pluto.core.BotMissionAct
import app.pluto.core.BotMissionEntry
import app.pluto.core.BotMissionFinal
import app.pluto.core.BotMissionItem
import app.pluto.core.BotMissionPart
import app.pluto.core.BotMissionRow
import app.pluto.core.BotMissionView
import app.pluto.core.BotMissionYes
import app.pluto.core.BotModelNow
import app.pluto.core.BotPageNow
import app.pluto.core.BotView
import app.pluto.mobile.LocalModel
import app.pluto.mobile.Page
import app.pluto.mobile.Sheet
import app.pluto.mobile.safeBars
import kotlinx.coroutines.flow.MutableStateFlow

/** The missions on the Bot's page, and the way to a new one. Nothing on a server that has none. */
@Composable
internal fun Missions(view: BotView) {
    val model = LocalModel.current
    val missions = view.missions ?: return
    GroupLabel("Missions")
    Group {
        for (mission in missions) key(mission.id) { MissionRow(mission) }
        SetRow("plus", "New mission", enabled = view.listens) {
            model.nav.openBotMissionForm(null)
        }
    }
    view.noMission?.let { PageNote(it) }
}

@Composable
private fun MissionRow(mission: BotMissionRow) {
    val nav = LocalModel.current.nav
    val interaction = remember { MutableInteractionSource() }
    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = 56.dp)
            .graphicsLayer { alpha = if (mission.ended) .6f else 1f }
            .pressRow(interaction, P.overlay)
            .tap(interaction = interaction) { nav.openBotMission(mission.id) }
            .padding(start = 18.dp, end = 16.dp, top = 12.dp, bottom = 12.dp),
        horizontalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        Icon("target", P.muted2, Modifier.padding(top = 2.dp))
        Column(Modifier.weight(1f)) {
            T(mission.title, 16f, lines = 2)
            mission.found?.let { T(it, 14f, P.info) }
            T(mission.stands, 13f, if (mission.wrong) P.warning else P.muted, modifier = Modifier.padding(top = 2.dp))
        }
        Icon("chevron-right", P.icon, Modifier.align(Alignment.CenterVertically), size = 18.dp)
    }
}

@Composable
fun BotMissionPage(id: String) {
    val model = LocalModel.current
    val core = model.core
    val nav = model.nav
    val own = Page.BotMission(id)
    val view = rememberForm(own, { core.botMission(id) }) { core.botMissionClose(id) } ?: return
    // Nobody reads it under another page, a sheet or an image.
    val seen = nav.pages.lastOrNull() == own && nav.sheet == null && model.viewer == null
    LaunchedEffect(model.revision, seen) { if (seen) core.botMissionSeen(id) }
    val asks = view.pageNow != null || view.modelNow != null || view.longer != null
    val touched = remember { MutableStateFlow(false) }
    val ready = requestsReady(view.asked.takeIf { seen && asks }, touched)
    Column(Modifier.fillMaxSize().background(P.canvas).safeBars().follows(touched)) {
        PageHead("Mission", { DiscIcon("ellipsis-vertical", "End or erase") { nav.openSheet(Sheet.BotMission(id)) } })
        LazyColumn(Modifier.weight(1f).fillMaxWidth().padding(horizontal = 16.dp)) {
            item(key = "about") { About(view) }
            view.pageNow?.let { now -> item(key = "page") { PageNow(view, now, ready) } }
            view.modelNow?.let { now -> item(key = "model") { ModelNow(view, now, ready) } }
            view.longer?.let { text -> item(key = "longer") { Longer(view, text, ready) } }
            for (part in view.parts) part(view, part)
            item(key = "end") { Spacer(height = 32.dp) }
        }
    }
}

/** What was asked of it, how it stands, and what there is to do with it. */
@Composable
private fun About(view: BotMissionView) {
    val core = LocalModel.current.core
    val nav = LocalModel.current.nav
    Column {
        for (banner in view.banners) Banner(banner)
        Column(Modifier.padding(horizontal = 8.dp)) {
            T(view.title, 22f, weight = FontWeight.SemiBold, line = 1.3f, modifier = Modifier.padding(top = 8.dp, bottom = 8.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                if (view.wrong) Icon("triangle-alert", P.warning, Modifier.padding(top = 2.dp), size = 18.dp)
                T(view.stands, 15f, if (view.wrong) P.warning else P.text, FontWeight.Medium)
            }
            view.near?.let { T(it, 14f, P.warning) }
            view.pace?.let { T(it, 13f, P.muted) }
            view.question?.let { T(it, 16f, modifier = Modifier.padding(top = 12.dp)) }
            view.inMind?.let { T(it, 14f, P.muted2, modifier = Modifier.padding(top = 4.dp)) }
            view.terms?.let { T(it, 13f, P.muted, modifier = Modifier.padding(top = 4.dp)) }
        }
        view.paused?.let { paused ->
            Row(Modifier.fillMaxWidth().padding(top = 16.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Btn(
                    if (paused) "Resume" else "Pause",
                    Modifier.weight(1f),
                    enabled = view.may,
                    icon = if (paused) "play" else "pause",
                ) { core.botMissionAct(view.id, if (paused) BotMissionAct.RESUME else BotMissionAct.PAUSE) }
                Btn("Change", Modifier.weight(1f), enabled = view.canChange, icon = "pencil") {
                    nav.openBotMissionForm(view.id)
                }
            }
        }
        view.url?.let { url -> Web(url, "Open the list", Modifier.fillMaxWidth().padding(top = 8.dp)) }
        view.failure?.let { Failed(view, it) }
    }
}

/** A button that opens a web address in the phone's browser. */
@Composable
private fun Web(url: String, label: String, modifier: Modifier = Modifier) {
    val core = LocalModel.current.core
    val links = LocalUriHandler.current
    Btn(label, modifier, tone = Tone.Ghost, fontSize = 14f, icon = "external-link") {
        runCatching { links.openUri(url) }.onFailure { core.toast("No app opens this page") }
    }
}

@Composable
private fun Failed(view: BotMissionView, why: String) {
    val core = LocalModel.current.core
    Column(Modifier.padding(horizontal = 8.dp, vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        T(why, 14f, P.warning)
        Btn("Try again", enabled = view.listens, fontSize = 14f) { core.botMissionRetry(view.id) }
    }
}

/** What a page shows of its list: how much, and its first items. */
@Composable
internal fun ListShown(list: BotListRead) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        list.title?.let { T(it, 15f, weight = FontWeight.Medium, lines = 2) }
        T(list.found, 14f, P.muted2)
        for (item in list.first) {
            Column {
                T(item.value, 15f, lines = 2)
                if (item.label.isNotEmpty()) T(item.label, 13f, P.muted, lines = 2)
            }
        }
    }
}

/** Who judges, who pays for it, and what goes to it. */
@Composable
internal fun Judge(judge: BotJudge) {
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        judge.name?.let { T(it, 15f, weight = FontWeight.Medium) }
        for (line in judge.lines) T(line, 13f, P.muted)
        judge.problem?.let { T(it, 14f, P.warning) }
    }
}

/** The buttons under a question, one under another: their words do not hold side by side. */
@Composable
private fun Answers(ready: Boolean, content: @Composable () -> Unit) {
    Column(
        Modifier.padding(start = 12.dp, end = 12.dp, top = 4.dp, bottom = 12.dp).fillMaxWidth().waiting(ready),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) { content() }
}

private val Told = Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp)
private val Wide = Modifier.fillMaxWidth()

/** What its page shows now, for the owner to say whether that is still its list. */
@Composable
private fun PageNow(view: BotMissionView, now: BotPageNow, ready: Boolean) {
    val core = LocalModel.current.core
    val nav = LocalModel.current.nav
    AskCard(P.warning, "message-circle-question-mark", "Is this still your list?") {
        CardNote(now.about)
        now.stands?.let { CardNote(it, if (now.failed) P.warning else P.muted) }
        now.read?.let { list -> Column(Told) { ListShown(list) } }
        Answers(ready) {
            Btn(now.keep, Wide, tone = Tone.Primary, enabled = ready && now.canKeep) {
                core.botMissionYes(view.id, BotMissionYes.KEEP, view.asked)
            }
            now.again?.let { can -> Btn("Read it again", Wide, enabled = can) { core.botMissionLookAgain(view.id) } }
            Btn("End the mission…", Wide, tone = Tone.Ghost, enabled = view.may) {
                nav.openSheet(Sheet.BotMissionFinal(view.id, BotMissionFinal.End))
            }
        }
    }
}

/** The Bot's model of now, to say yes to. */
@Composable
private fun ModelNow(view: BotMissionView, now: BotModelNow, ready: Boolean) {
    val core = LocalModel.current.core
    val nav = LocalModel.current.nav
    AskCard(P.warning, "message-circle-question-mark", "Who judges from now on?") {
        now.about?.let { CardNote(it) }
        Column(Told) { Judge(now.judge) }
        Answers(ready) {
            now.button?.let { label ->
                Btn(label, Wide, tone = Tone.Primary, enabled = ready && now.canPress) {
                    core.botMissionYes(view.id, BotMissionYes.JUDGE, view.asked)
                }
            }
            if (now.retry) Btn("Try again", Wide) { core.botJudgesAgain() }
            Btn("Bot settings", Wide, enabled = view.listens) {
                if (core.botSettingsOpen(zone())) nav.openPage(Page.BotSettings)
            }
        }
    }
}

/** Its end is near, and can be put off. */
@Composable
private fun Longer(view: BotMissionView, text: String, ready: Boolean) {
    val core = LocalModel.current.core
    AskCard(P.info, "clock", "It ends soon") {
        CardNote(text)
        Answers(ready) {
            Btn("Three more months", Wide, enabled = ready && view.may) {
                core.botMissionYes(view.id, BotMissionYes.LONGER, view.asked)
            }
        }
    }
}

/** A part that opens and closes: its items by where they stand, or its journal. */
private fun LazyListScope.part(view: BotMissionView, part: BotMissionPart) {
    item(key = part.key, contentType = "heading") { Heading(view, part) }
    if (!part.open) return
    part.failure?.let { why -> item(key = "${part.key} failed") { Failed(view, why) } }
    part.says?.let { says -> item(key = "${part.key} says") { Quiet(says) } }
    // An item that has just moved is in two parts, until both are read again.
    items(part.items, key = { "${part.key} ${it.id}" }, contentType = { "item" }) { ItemRow(view.id, it) }
    items(part.entries, key = { "${part.key} ${it.id}" }, contentType = { "entry" }) { EntryRow(it) }
    part.more?.let { can ->
        item(key = "${part.key} more") {
            val core = LocalModel.current.core
            Btn("Show 50 more", Modifier.fillMaxWidth(), enabled = can, fontSize = 14f) {
                core.botMissionFurther(view.id, part.key)
            }
        }
    }
    part.cut?.let { says -> item(key = "${part.key} cut") { Quiet(says) } }
}

@Composable
private fun Quiet(text: String) = T(text, 14f, P.muted, modifier = Modifier.padding(horizontal = 8.dp, vertical = 8.dp))

@Composable
private fun Heading(view: BotMissionView, part: BotMissionPart) {
    val core = LocalModel.current.core
    val interaction = remember { MutableInteractionSource() }
    Row(
        Modifier
            .fillMaxWidth()
            .padding(top = 8.dp)
            .heightIn(min = 48.dp)
            .semantics { stateDescription = if (part.open) "Open" else "Closed" }
            .pressRow(interaction)
            .tap(label = if (part.open) "Close" else "Open", interaction = interaction) { core.botMissionToggle(view.id, part.key) }
            .padding(horizontal = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        T(part.label, 15f, weight = FontWeight.SemiBold, modifier = Modifier.weight(1f))
        Icon(if (part.open) "chevron-down" else "chevron-right", P.icon, size = 18.dp)
    }
}

/** One thing that the list showed, why it stands there, and what to say of it. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ItemRow(mission: String, item: BotMissionItem) {
    val model = LocalModel.current
    val core = model.core
    val named = { label: String -> Modifier.semantics { contentDescription = "$label, ${item.title}" } }
    val faded = Modifier.graphicsLayer { alpha = if (item.gone) .7f else 1f }
    Column(Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 12.dp)) {
        T(item.title, 16f, weight = FontWeight.Medium, lines = 2, modifier = faded)
        if (item.about.isNotEmpty()) T(item.about, 14f, P.muted2, lines = 3, modifier = faded)
        item.why?.let { T(it, 14f, lines = 6, modifier = Modifier.padding(top = 4.dp)) }
        T(item.seen, 13f, P.muted, modifier = Modifier.padding(top = 4.dp))
        FlowRow(
            Modifier.padding(top = 8.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            item.url?.let { Web(it, "Open", named("Open")) }
            if (item.keeps) {
                Btn("This one suits", named("This one suits"), enabled = item.may, fontSize = 14f) { core.botMissionCorrect(mission, item.id, true) }
            }
            if (item.refuses) {
                Btn("Not this one", named("Not this one"), enabled = item.may, fontSize = 14f) { core.botMissionCorrect(mission, item.id, false) }
            }
            DiscIcon("trash-2", "Erase, ${item.title}", enabled = item.may) {
                model.nav.openSheet(Sheet.BotMissionFinal(mission, BotMissionFinal.EraseItem(item.id, item.title)))
            }
        }
    }
}

@Composable
private fun EntryRow(entry: BotMissionEntry) {
    Column(Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 6.dp)) {
        T(entry.says, 14f)
        T(entry.`when`, 13f, P.muted)
    }
}

@Composable
fun BotMissionSheet(id: String) {
    val model = LocalModel.current
    val view = remember(model.revision, id) { model.core.botMission(id) }
    if (view == null) {
        SheetNote("This mission is no longer there.")
        return
    }
    val final = { what: BotMissionFinal -> model.nav.openSheet(Sheet.BotMissionFinal(id, what)) }
    if (view.paused != null) SRow("square", "End…", enabled = view.may) { final(BotMissionFinal.End) }
    SRow("trash-2", "Erase…", danger = true, enabled = view.may) { final(BotMissionFinal.Erase) }
}

/** Asks before what cannot be taken back. */
@Composable
fun BotMissionFinalSheet(id: String, what: BotMissionFinal) {
    val model = LocalModel.current
    val said = remember(model.revision, id, what) { model.core.botMissionFinal(id, what) }
    if (said == null) {
        SheetNote("This mission is no longer there.")
        return
    }
    // The row that opened this sheet stood where its button is: a second tap comes too soon to be a yes.
    val ready = requestsReady(what, remember { MutableStateFlow(false) })
    SheetConfirm(said.about)
    SheetActions {
        Btn("Cancel", Modifier.weight(1f)) { model.nav.back() }
        Btn(said.button, Modifier.weight(1f), tone = Tone.Danger, enabled = ready) {
            model.nav.back()
            model.core.botMissionDo(id, what)
        }
    }
}

@Composable
fun botMissionFinalTitle(id: String, what: BotMissionFinal): String {
    val model = LocalModel.current
    return remember(id, what) { model.core.botMissionFinal(id, what)?.title }.orEmpty()
}
