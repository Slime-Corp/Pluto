package app.pluto.mobile.ui

// Where the last research of a chat is (`research.rs`): its card at the end of the conversation, and
// the sheet where its plan is corrected before it starts, or where the pages that wait are let open.

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import app.pluto.core.ResearchCard
import app.pluto.core.ResearchPress
import app.pluto.mobile.LocalModel
import app.pluto.mobile.Sheet

@Composable
fun ResearchCardView(thread: String, research: ResearchCard, online: Boolean) {
    val model = LocalModel.current
    AskCard(P.info, "file-search", research.title) {
        research.about?.let { CardNote(it) }
        research.press?.let { press ->
            Btn(
                research.label,
                Modifier.padding(start = 12.dp, end = 12.dp, bottom = 12.dp).fillMaxWidth(),
                tone = Tone.Primary,
                enabled = online,
            ) {
                when (press) {
                    ResearchPress.PLAN -> model.nav.openSheet(Sheet.Research(research.id, pages = false))
                    ResearchPress.PAGES -> model.nav.openSheet(Sheet.Research(research.id, pages = true))
                    ResearchPress.GO_ON -> model.core.goOnWithResearch(thread)
                }
            }
        }
    }
}

@Composable
fun ResearchSheet(id: String, pages: Boolean) {
    val model = LocalModel.current
    val core = model.core
    val shown = remember(id, pages) { core.openResearch(id, pages) }
    if (shown == null) {
        SheetNote("This research is no longer here.")
        return
    }
    var text by rememberSaveable(id, pages) { mutableStateOf(shown.text) }
    val before = remember(id, pages) { core.researchWriting().written }
    val state = remember(model.revision) { core.researchWriting() }
    val taken = state.written != before
    LaunchedEffect(taken) { if (taken) model.nav.back() }
    SheetNote(shown.about)
    Box(Modifier.padding(start = 20.dp, end = 20.dp, bottom = 8.dp)) {
        BigField(text, { text = it }, shown.placeholder, minHeight = 180.dp)
    }
    state.refusal?.let { SheetError(it) }
    SheetActions {
        Btn("Cancel", Modifier.weight(1f)) { model.nav.back() }
        Btn(
            if (state.writing) "Sending…" else shown.send,
            Modifier.weight(1f),
            tone = Tone.Primary,
            enabled = !state.writing && text.isNotBlank(),
        ) { core.writeResearch(text) }
    }
}
