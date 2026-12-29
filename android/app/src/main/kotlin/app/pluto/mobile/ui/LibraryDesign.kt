package app.pluto.mobile.ui

// What there is of a design beside its page: the directions drawn for one
// request, the look that it gives a project, what was built from it and how it
// compares. The core (`library_design.rs`) decides; these draw, plainly. All of
// it is pictures and words: no page of an agent's lives here.

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import app.pluto.core.MadeDirection
import app.pluto.core.MadeParts
import app.pluto.mobile.LocalModel
import app.pluto.mobile.Page
import app.pluto.mobile.Sheet

@Composable
fun ColumnScope.MadeBeside(parts: MadeParts) {
    val model = LocalModel.current
    val nav = model.nav
    OpenBuild()
    parts.busy?.let { PageNote(it) }
    parts.failure?.let { PageNote("What was done with it could not be read. $it", P.warning) }
    if (parts.directions.isNotEmpty()) {
        GroupLabel("${parts.directions.size} directions")
        Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            parts.directions.forEachIndexed { place, one -> Direction(one, place, parts.busy == null) }
        }
        PageNote(parts.directionsAbout)
    }
    parts.look?.let { look ->
        GroupLabel("Its look")
        Group { SetRow("palette", look) { nav.openPage(Page.MadeLook) } }
    }
    if (parts.canBuild) {
        Btn("Build it…", Modifier.fillMaxWidth().padding(top = 16.dp), enabled = parts.busy == null, icon = "hammer") {
            nav.openSheet(Sheet.MadeBuild)
        }
    }
    for (build in parts.builds) {
        GroupLabel("Built in ${build.title}")
        Group {
            build.thread?.let { thread ->
                SetRow("message-square", "Open its conversation") { nav.openPage(Page.Thread(thread)) }
            }
            for (one in build.comparisons) {
                SetRow("columns-2", one.name, detail = one.note) {
                    model.core.openComparison(one.id)
                    nav.openPage(Page.MadePair)
                }
            }
        }
        build.nothing?.let { PageNote(it) }
    }
}

// One of them: its picture, all at one width, opens its page.
@Composable
private fun Direction(one: MadeDirection, place: Int, free: Boolean) {
    val core = LocalModel.current.core
    Column(Modifier.width(220.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        val shape = RoundedCornerShape(16.dp)
        Box(
            Modifier.fillMaxWidth().aspectRatio(1.6f).card(P.surface, shape).clip(shape).tap(name = "Open ${one.name}") { core.showDirection(place.toUInt()) },
            contentAlignment = Alignment.Center,
        ) {
            val open = remember(LocalModel.current.revision) { core.madeOpen()?.row?.id }
            val picture = one.picture?.let { name ->
                rememberImage("made:still:$open:$place:${one.name}:$name", one.name) { core.directionPicture(place.toUInt()) }
            }
            if (picture == null) Icon("panels-top-left", P.icon)
            else Image(picture.bitmap, null, Modifier.fillMaxSize(), alignment = Alignment.TopCenter, contentScale = ContentScale.Crop)
        }
        T(one.name, 16f, weight = FontWeight.Medium, lines = 1)
        one.about?.let { T(it, 13f, P.muted, lines = 3, line = 1.4f) }
        Btn(
            if (one.kept) "Kept" else "Keep it",
            tone = if (one.kept) Tone.Primary else Tone.Plain,
            enabled = free,
            height = 40.dp,
            fontSize = 14f,
            icon = if (one.kept) "check" else null,
        ) { core.keepDirection(place.toUInt()) }
    }
}

// Once the core has what to ask, the composer of a new thread of the project
// holds it, unless something else came over the page that asked for it.
@Composable
private fun OpenBuild() {
    val model = LocalModel.current
    LaunchedEffect(model.revision) {
        val isHere = model.nav.pages.lastOrNull() == Page.Made
        val project = model.core.takeBuild(isHere) ?: return@LaunchedEffect
        model.nav.reset()
        model.core.projectNewThread(project)
    }
}

@Composable
fun MadeBuildSheet() {
    val model = LocalModel.current
    val projects = remember(model.revision) { model.core.buildProjects() }
    projects.forEachIndexed { place, name ->
        SRow("folder", name) {
            model.nav.back()
            model.core.buildMade(place.toUInt())
        }
    }
}

// Both texts whole, and the button that writes after them.
@Composable
fun MadeLookPage() {
    FollowMade()
    val model = LocalModel.current
    val look = remember(model.revision) { model.core.madeLook() }
    PageFrame("Its look") {
        if (look == null) {
            EmptyPage("Not here any more", "Go back to the Library and open it again.")
            return@PageFrame
        }
        PageNote(look.about)
        look.problem?.let { PageNote(it, P.warning) }
        if (look.busy && look.proposed == null) LoadingNote()
        look.proposed?.let {
            GroupLabel("As it was read")
            LookText(it)
        }
        look.now?.let {
            GroupLabel("DESIGN.md now")
            LookText(it)
        }
        look.verb?.let {
            Btn(it, Modifier.fillMaxWidth().padding(top = 20.dp), tone = Tone.Primary, enabled = !look.busy) { model.core.keepMadeLook() }
        }
    }
}

@Composable
fun LookText(text: String, modifier: Modifier = Modifier) {
    val shape = RoundedCornerShape(16.dp)
    SelectionContainer(modifier.fillMaxWidth().clip(shape).background(P.surface).padding(14.dp)) {
        T(text, 13f, mono = true, line = 1.5f)
    }
}

// The design beside what was built, at one width.
@Composable
fun MadePairPage() {
    FollowMade()
    val model = LocalModel.current
    val core = model.core
    val pair = remember(model.revision) { core.comparison() }
    PageFrame(pair?.title.orEmpty()) {
        if (pair == null) {
            EmptyPage("Not here any more", "Go back to the Library and open it again.")
            return@PageFrame
        }
        pair.note?.let { PageNote(it) }
        pair.failure?.let { PageNote("It could not be read. $it", P.warning) }
        val pictures = pair.pictures
        if (pictures == null) {
            if (pair.failure == null) LoadingNote()
            return@PageFrame
        }
        Row(Modifier.fillMaxWidth().padding(top = 16.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            pictures.forEachIndexed { place, one ->
                val name = one.name
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    T(name, 14f, weight = FontWeight.Medium, lines = 1)
                    val picture = rememberImage("made:pair:${pair.id}:$place", name) { core.comparisonPicture(place.toUInt()) }
                    if (picture == null && one.isMissing) PageNote("This picture could not be read.")
                    else if (picture == null) LoadingNote()
                    else Image(
                        picture.bitmap,
                        null,
                        Modifier.fillMaxWidth().aspectRatio(picture.bitmap.width.toFloat() / picture.bitmap.height).tap(name = "Open $name") { model.viewer = picture },
                        contentScale = ContentScale.Fit,
                    )
                }
            }
        }
    }
}
