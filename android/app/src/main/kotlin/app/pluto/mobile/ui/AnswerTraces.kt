package app.pluto.mobile.ui

// What a chat's answer did (`answer_traces.rs`): the line under it, and the sheet that it opens,
// with each thing used, made or kept, then each source.

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.unit.dp
import app.pluto.core.AnswerLine
import app.pluto.core.AnswerOpens
import app.pluto.core.AnswerSource
import app.pluto.core.AnswerStep
import app.pluto.mobile.LocalModel
import app.pluto.mobile.Page
import app.pluto.mobile.Sheet
import java.io.File

@Composable
fun AnswerLineRow(thread: String, line: AnswerLine) {
    val nav = LocalModel.current.nav
    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = 44.dp)
            .tap(label = "What this answer did") { nav.openSheet(Sheet.AnswerTrace(thread, line.run)) },
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        T(line.text, 14f, P.muted, modifier = Modifier.weight(1f, fill = false))
        Icon("chevron-right", P.muted, size = 16.dp)
    }
}

@Composable
fun AnswerTraceSheet(thread: String, run: String) {
    val model = LocalModel.current
    // Its memories can be corrected and undone from here.
    LaunchedEffect(Unit) { model.core.watchMemory() }
    val trace = remember(model.revision, thread, run) { model.core.answerTrace(thread, run) }
    if (trace == null) {
        SheetNote("This chat is closed.")
        return
    }
    for (step in trace.steps) Step(thread, step)
    if (trace.sources.isNotEmpty()) SheetLabel("Sources")
    for (source in trace.sources) Source(source)
}

@Composable
private fun Step(thread: String, step: AnswerStep) {
    val model = LocalModel.current
    val context = LocalContext.current
    val cache = context.cacheDir
    val memory = step.memory
    val open: (() -> Unit)? = when (val opens = step.opens) {
        is AnswerOpens.Chat -> ({ model.nav.openPage(Page.Thread(opens.id)) })
        is AnswerOpens.File -> ({ model.core.saveAnswerFile(thread, opens.path, File(cache, "answers").path) })
        is AnswerOpens.Place -> ({ model.core.openDocumentPlace(thread, opens.link) })
        is AnswerOpens.Made -> ({
            model.core.openMadePage(opens.id, savedFrom(context).path)
            model.nav.openPage(Page.Made)
        })
        is AnswerOpens.Pages -> ({ model.nav.openSheet(Sheet.Research(opens.research, pages = true)) })
        is AnswerOpens.LookAgain -> ({
            model.core.lookForQuotesAgain(opens.research)
            model.nav.back()
        })
        null -> memory?.let { { model.nav.openSheet(Sheet.RememberedMenu(it)) } }
    }
    SFact(step.word, step.text, open) {
        step.undo?.let { change ->
            Btn(step.undoLabel, height = 44.dp, fontSize = 14f) { model.core.undoMemory(change) }
        }
    }
}

@Composable
private fun Source(source: AnswerSource) {
    val core = LocalModel.current.core
    val links = LocalUriHandler.current
    val about = listOfNotNull(source.about, source.extract).joinToString("\n")
    SRow(null, source.title, about) {
        runCatching { links.openUri(source.url) }.onFailure { core.toast("No app opens this page") }
    }
}
