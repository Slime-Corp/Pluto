package app.pluto.mobile.ui

// The chat projects (`chat_spaces.rs`): their list, and the page of one, with its chats and what
// they alone remember. Its instructions and its files are on the computer.

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import app.pluto.core.MemoryText
import app.pluto.core.RememberedEntry
import app.pluto.mobile.LocalModel
import app.pluto.mobile.Page
import app.pluto.mobile.Sheet

@Composable
fun ChatProjectsPage() {
    val model = LocalModel.current
    val rows = remember(model.revision) { model.core.chatProjects() }
    PageFrame("Projects") {
        if (rows.isEmpty()) {
            EmptyPage("No projects", "The chats of a project share its instructions, its files and its memories.")
        } else {
            Group {
                for (row in rows) key(row.id) {
                    PRow(null, row.name, row.chats) { model.nav.openPage(Page.ChatProject(row.id)) }
                }
            }
        }
        Btn("New project", Modifier.fillMaxWidth().padding(top = 12.dp), icon = "plus") { model.nav.openSheet(Sheet.NewChatProject) }
    }
}

@Composable
fun ChatProjectPage(id: String) {
    val model = LocalModel.current
    val nav = model.nav
    val core = model.core
    LaunchedEffect(id) { core.watchMemory() }
    val view = remember(model.revision, id) { core.chatProject(id) }
    if (view == null) {
        PageFrame("Project") { EmptyPage("No such project", "The server does not have it, or no longer.") }
        return
    }
    PageFrame(view.name) {
        Btn("New chat", Modifier.fillMaxWidth(), tone = Tone.Primary, height = 56.dp, fontSize = 17f, icon = "square-pen") {
            nav.reset()
            core.newChatIn(id)
        }
        GroupLabel("Chats")
        val older = view.older
        if (view.chats.isEmpty() && older == null) PageNote("No chats yet.")
        if (view.chats.isNotEmpty()) {
            Group {
                for (chat in view.chats) key(chat.id) {
                    PRow(null, chat.title, chat.line, titleLines = 2) { nav.openPage(Page.Thread(chat.id)) }
                }
            }
        }
        if (older != null) MoreThreads(older) { core.loadOlder(id) }
        GroupLabel("Memory")
        view.memories?.let { ProjectMemories(id, it) }
            ?: PageNote("What its chats remember shows in Pluto on the computer.")
        PageNote("Its instructions and its files are in Pluto on the computer.")
    }
}

@Composable
private fun ProjectMemories(project: String, memories: List<RememberedEntry>) {
    val nav = LocalModel.current.nav
    Group {
        for (memory in memories) key(memory.id) { EntryRow(memory) }
        SetRow("plus", "Add a memory", detail = "Only the chats of this project know it.") {
            nav.openSheet(Sheet.Remember(MemoryText.Added(project)))
        }
    }
}

@Composable
fun NewChatProjectSheet() {
    val model = LocalModel.current
    val core = model.core
    val nav = model.nav
    var name by remember { mutableStateOf("") }
    var made by remember { mutableStateOf<String?>(null) }
    val outcome = rememberOutcome { made?.let { nav.openPage(Page.ChatProject(it)) } }
    // The server made it, though its answer was lost with the connection.
    LaunchedEffect(model.revision, outcome.error) {
        val project = made?.takeIf { outcome.error != null && core.chatProject(it) != null }
        project?.let { nav.openPage(Page.ChatProject(it)) }
    }
    SField(name, { name = it }, "Name")
    outcome.error?.let { SheetError(it) }
    SheetActions {
        Btn("Cancel", Modifier.weight(1f)) { nav.back() }
        Btn(
            if (outcome.busy) "Creating…" else "Create",
            Modifier.weight(1f),
            tone = Tone.Primary,
            enabled = !outcome.busy && name.isNotBlank(),
        ) {
            outcome.error = null
            outcome.once {
                val project = core.newChatProject(name)
                made = project?.id
                if (project == null) outcome.error = "This server has no place for chats."
                project?.key
            }
        }
    }
}
