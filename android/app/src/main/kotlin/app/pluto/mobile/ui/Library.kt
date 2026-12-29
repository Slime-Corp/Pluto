package app.pluto.mobile.ui

// The Library: the kinds of things that an agent can draw, and the page that
// one is asked for on: a sentence, the words of it that can be chosen, who
// draws it when it is an image, and the composer. The server makes the design ready, then its thread opens.
// The core (`library.rs`) decides; these draw, plainly.

import androidx.compose.foundation.background
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import app.pluto.core.DesignChoice
import app.pluto.core.DesignLook
import app.pluto.core.DesignWord
import app.pluto.core.LibraryView
import app.pluto.core.Target
import app.pluto.mobile.LocalModel
import app.pluto.mobile.Page
import app.pluto.mobile.Sheet
import app.pluto.mobile.safeBars

@Composable
fun LibraryPage() {
    val model = LocalModel.current
    val view = remember(model.revision) { model.core.library() }
    val made = remember(model.revision) { model.core.made() }
    FollowMade()
    Column(Modifier.fillMaxSize().background(P.canvas).safeBars().imePadding()) {
        PageHead("Library")
        LazyColumn(
            Modifier.weight(1f).fillMaxWidth(),
            contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 32.dp),
        ) {
            item("kinds") { Kinds(view) }
            made?.let { madeList(it) }
        }
    }
}

@Composable
private fun Kinds(view: LibraryView) {
    val model = LocalModel.current
    Column {
        view.failure?.let {
            PageNote("The Library could not be read. $it")
            Btn("Try again") { model.core.watchLibrary() }
        }
        view.problem?.let { PageNote(it) }
        val kinds = view.kinds
        when {
            kinds == null -> if (view.failure == null) LoadingNote()
            kinds.isEmpty() -> EmptyPage("Nothing to make", "Put a kind back in the Library on the computer.")
            else -> {
                GroupLabel("Make something new")
                Group {
                    for (kind in kinds) {
                        SetRow(kind.icon, kind.name) {
                            model.core.openDesign(kind.id)
                            model.nav.openPage(Page.Design)
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun DesignPage() {
    val model = LocalModel.current
    val nav = model.nav
    val view = remember(model.revision) { model.core.design() }
    // Going back from the thread comes here, to ask for something else.
    LaunchedEffect(model.revision) {
        model.core.takeDesign()?.let { nav.openPage(Page.Thread(it)) }
    }
    Column(Modifier.fillMaxSize().background(P.canvas).safeBars().imePadding()) {
        PageHead(view?.name.orEmpty())
        if (view == null) {
            LoadingNote()
            return@Column
        }
        Box(Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) {
            Column(
                Modifier.verticalScroll(rememberScrollState()).padding(horizontal = 24.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(16.dp),
            ) {
                Icon(view.icon, P.muted2, size = 32.dp)
                T(view.sentence, 22f, weight = FontWeight.Medium, line = 1.3f, track = -.015f, align = TextAlign.Center)
            }
        }
        if (view.busy) {
            LoadingNote("Making it ready…")
            return@Column
        }
        view.notice?.let { T(it, 14f, P.muted2, line = 1.4f, modifier = Modifier.padding(start = 20.dp, end = 20.dp, bottom = 10.dp)) }
        view.look?.let { LookLine(it) }
        Words(view.words, view.icon)
        Words(view.drawing, view.icon)
        Composer(Target.Design, view.hint.ifEmpty { "Describe it" })
        Spacer(height = 8.dp)
    }
}

// Where the look of the project that the design takes is told, and what can be done about it.
@Composable
private fun LookLine(look: DesignLook) {
    val model = LocalModel.current
    Row(
        Modifier.fillMaxWidth().padding(start = 20.dp, end = 16.dp, bottom = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        T(look.about, 14f, P.muted2, line = 1.4f, modifier = Modifier.weight(1f))
        when {
            look.busy -> Spinner(P.icon)
            look.isFailure -> Btn("Try again", height = 40.dp, fontSize = 14f) { model.core.lookAgain() }
            look.text != null -> Btn("See it", height = 40.dp, fontSize = 14f) { model.nav.openSheet(Sheet.DesignLook) }
            look.canRead -> Btn("Read its look", height = 40.dp, fontSize = 14f) { model.core.readLook() }
        }
    }
}

@Composable
fun DesignLookSheet() {
    val model = LocalModel.current
    val look = remember(model.revision) { model.core.design()?.look } ?: return
    look.text?.let { LookText(it, Modifier.padding(horizontal = 16.dp)) }
    if (look.isCut) Box(Modifier.padding(horizontal = 16.dp)) { PageNote("This is its start alone.") }
    SheetActions {
        Btn("Read it again", Modifier.weight(1f), enabled = look.canRead && !look.busy) {
            model.nav.back()
            model.core.readLook()
        }
        Btn("Close", Modifier.weight(1f), tone = Tone.Primary) { model.nav.back() }
    }
}

// What can be chosen, on a line that scrolls: what it is about shows on its sheet.
@Composable
private fun Words(words: List<DesignWord>, icon: String) {
    val nav = LocalModel.current.nav
    if (words.isEmpty()) return
    Row(
        Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(start = 16.dp, end = 16.dp, bottom = 10.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        for (word in words) {
            val shown = when (word.choice) {
                is DesignChoice.Size, is DesignChoice.Own -> icon
                is DesignChoice.Look -> "palette"
                is DesignChoice.Engine -> "wrench"
                is DesignChoice.Drawer -> "sparkles"
                is DesignChoice.Setting -> "brain"
            }
            Chip(shown, word.text) { nav.openSheet(Sheet.Design(word.choice, word.title)) }
        }
    }
}

@Composable
fun DesignChoiceSheet(choice: DesignChoice) {
    val model = LocalModel.current
    val options = remember(model.revision, choice) { model.core.designOptions(choice) }
    options.forEachIndexed { place, option ->
        option.group?.takeIf { it != options.getOrNull(place - 1)?.group }?.let {
            Box(Modifier.padding(horizontal = 16.dp)) { GroupLabel(it) }
        }
        Choice(option.name, option.chosen) {
            model.core.chooseDesign(choice, place.toUInt())
            model.nav.back()
        }
    }
}
