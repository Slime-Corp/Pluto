package app.pluto.mobile.ui

// What the chats remember of the user, on a server that keeps it itself (`remembered.rs`): the
// memory's part of Personalization, and its sheets. What a sheet holds stays there until the server
// took it: `written` then rises, which closes it.

import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.unit.dp
import app.pluto.core.BroughtLine
import app.pluto.core.MemoryFile
import app.pluto.core.MemorySwitch
import app.pluto.core.MemoryText
import app.pluto.core.RememberedChange
import app.pluto.core.RememberedEntry
import app.pluto.core.RememberedView
import app.pluto.mobile.LocalModel
import app.pluto.mobile.Sheet
import java.io.OutputStream
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/// How many changes are listed before all of them are asked for.
private const val LATEST = 5

@Composable
fun RememberedPart(view: RememberedView) {
    val core = LocalModel.current.core
    LaunchedEffect(Unit) { core.watchMemory() }
    GroupLabel("Memory")
    val failure = view.failure
    if (failure != null) Failed(failure, view.loading)
    if (view.loading) {
        if (failure == null) LoadingNote("Loading memories")
        return
    }
    view.problem?.let { PageNote("Something is wrong with its file: $it") }
    Switches(view)
    for (subject in view.subjects) {
        GroupLabel(subject.name)
        Group { for (entry in subject.entries) key(entry.id) { EntryRow(entry) } }
    }
    if (view.subjects.isEmpty()) {
        EmptyPage("Nothing yet", "It notes what helps from your chats, and what you tell it here.")
    }
    if (view.forgotten.isNotEmpty()) {
        GroupLabel("Forgotten")
        Group { for (change in view.forgotten) key(change.id) { ChangeRow(change, "Bring back") } }
        PageNote(view.kept)
    }
    Changes(view)
    Bringing(view)
    Receivers(view)
    PrivateProjects(view)
    PageNote("Temporary chats never read or save memories.")
}

@Composable
private fun Failed(failure: String, nothing: Boolean) {
    val core = LocalModel.current.core
    Column(Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        T(if (nothing) "Could not read the memory" else "What follows may be old", 16f)
        T(failure, 14f, P.muted)
        Btn("Retry", height = 44.dp) { core.watchMemory() }
    }
}

@Composable
private fun Switches(view: RememberedView) {
    val model = LocalModel.current
    val core = model.core
    val nav = model.nav
    Group {
        SetToggle(
            "brain",
            "Use memory",
            view.enabled,
            "Your chats know what follows, and note what you ask them to remember. Off, nothing is used nor noted, and nothing is lost.",
        ) { core.setMemory(MemorySwitch.Enabled, it) }
        SetToggle(
            "sparkles",
            "Learn from chats",
            view.learn,
            "After a chat goes quiet, its own agent reads it and notes what it taught about you. A chat with a local model is read by a local model only." +
                view.readings?.let { " $it" }.orEmpty(),
        ) { core.setMemory(MemorySwitch.Learn, it) }
        SetToggle(
            "shield",
            "Keep private subjects too",
            view.sensitive,
            "Health, beliefs, money. Off, it does not note them.",
        ) { core.setMemory(MemorySwitch.Sensitive, it) }
        SetRow(
            "message-square",
            "Say what to change",
            detail = "“I moved to Lyon”, “Forget the cooking”: the model that writes your titles makes the change.",
        ) { nav.openSheet(Sheet.Remember(MemoryText.Sentence)) }
        SetRow("plus", "Add a memory", detail = "Write something your chats should know about you.") {
            nav.openSheet(Sheet.Remember(MemoryText.Added))
        }
        if (view.subjects.isNotEmpty()) {
            SetRow("trash-2", "Forget everything", detail = "It can be brought back for 30 days.", danger = true, chevron = false) {
                nav.openSheet(Sheet.ForgetEverything)
            }
        }
    }
}

/// A memory, where it comes from, and its actions.
@Composable
private fun EntryRow(entry: RememberedEntry) {
    val nav = LocalModel.current.nav
    Row(
        Modifier.fillMaxWidth().background(P.overlay).padding(start = 18.dp, end = 4.dp, top = 14.dp, bottom = 14.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Column(Modifier.weight(1f)) {
            T(entry.text, 15f, line = 1.45f)
            T(entry.from, 12f, P.muted, modifier = Modifier.padding(top = 4.dp))
        }
        Box(
            Modifier.offset(y = (-8).dp).size(44.dp).clip(CircleShape).tap(name = "Actions for this memory") {
                nav.openSheet(Sheet.RememberedMenu(entry.id))
            },
            contentAlignment = Alignment.Center,
        ) { Icon("ellipsis-vertical", P.muted) }
    }
}

/// A change, and what undoes it.
@Composable
private fun ChangeRow(change: RememberedChange, undo: String) {
    val core = LocalModel.current.core
    Row(
        Modifier.fillMaxWidth().background(P.overlay).padding(start = 18.dp, end = 12.dp, top = 12.dp, bottom = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Column(Modifier.weight(1f)) {
            T(change.text, 15f, line = 1.45f)
            T(change.from, 12f, P.muted, modifier = Modifier.padding(top = 4.dp))
        }
        Btn(undo, height = 44.dp, fontSize = 14f) { core.undoMemory(change.id) }
    }
}

@Composable
private fun Changes(view: RememberedView) {
    if (view.changes.isEmpty()) return
    var all by remember { mutableStateOf(false) }
    GroupLabel("Latest changes")
    Group {
        for (change in if (all) view.changes else view.changes.take(LATEST)) key(change.id) { ChangeRow(change, "Undo") }
        val more = view.changes.size - LATEST
        if (!all && more > 0) SetRow("chevron-down", "Show $more more", chevron = false) { all = true }
    }
}

/// What another assistant knows of the user, and the memory taken elsewhere.
@Composable
private fun Bringing(view: RememberedView) {
    val model = LocalModel.current
    val core = model.core
    val clipboard = LocalClipboardManager.current
    GroupLabel("Bring it, take it")
    Group {
        SetRow("copy", "From another assistant", detail = "Copy this question for it, then paste its answer: ${view.question}", chevron = false) {
            clipboard.setText(AnnotatedString(view.question))
            core.toast("Question copied")
        }
        SetRow("square-pen", "Its answer", detail = "You then choose what to keep, line by line.") {
            model.nav.openSheet(Sheet.BringMemories)
        }
        for ((place, line) in view.brought.withIndex()) BroughtRow(place, line)
        if (view.subjects.isNotEmpty()) TakeRow()
    }
    if (view.brought.isNotEmpty()) {
        PageNote("${view.brought.count { it.kept }} of ${view.brought.size} to keep")
        Row(Modifier.fillMaxWidth().padding(top = 8.dp), horizontalArrangement = Arrangement.spacedBy(10.dp, Alignment.End)) {
            Btn("Discard", height = 44.dp) { core.endBringing(false) }
            Btn("Keep them", tone = Tone.Primary, height = 44.dp) { core.endBringing(true) }
        }
    }
}

@Composable
private fun BroughtRow(place: Int, line: BroughtLine) {
    val core = LocalModel.current.core
    SetToggle(null, line.text, line.kept, if (line.kept) "Kept" else "Refused") { core.keepBroughtLine(place.toUInt(), it) }
}

/// Saves the whole where the user chooses, one Markdown file for each subject and each project.
@Composable
private fun TakeRow() {
    val core = LocalModel.current.core
    val resolver = LocalContext.current.applicationContext.contentResolver
    val scope = rememberCoroutineScope()
    val save = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("application/zip")) { place: Uri? ->
        if (place == null) return@rememberLauncherForActivityResult
        val files = core.memoryFiles()
        scope.launch {
            val saved = withContext(Dispatchers.IO) {
                runCatching { resolver.openOutputStream(place, "wt")?.use { writeZip(files, it) } ?: error("The file cannot be written.") }
            }
            val failure = saved.exceptionOrNull()
            if (failure is CancellationException) throw failure
            core.toast(failure?.let { "The memory was not saved: ${it.message}" } ?: "Memory saved")
        }
    }
    SetRow("folder", "Take it elsewhere", detail = "A zip with a Markdown file for each subject and each project.") {
        runCatching { save.launch("Pluto memory.zip") }.onFailure { core.toast("This phone has no app to save files with.") }
    }
}

fun writeZip(files: List<MemoryFile>, out: OutputStream) {
    ZipOutputStream(out).use { zip ->
        for (file in files) {
            zip.putNextEntry(ZipEntry(file.name))
            zip.write(file.text.toByteArray())
            zip.closeEntry()
        }
    }
}

@Composable
private fun Receivers(view: RememberedView) {
    if (view.agents.isEmpty()) return
    val core = LocalModel.current.core
    GroupLabel("Who receives it")
    Group {
        for (agent in view.agents) key(agent.id) {
            SetToggle(null, agent.name, agent.on) { core.setMemory(MemorySwitch.Agent(agent.id), it) }
        }
    }
    PageNote("An agent that receives it has its chats read too.")
}

@Composable
private fun PrivateProjects(view: RememberedView) {
    if (view.projects.isEmpty()) return
    val model = LocalModel.current
    GroupLabel("Private projects")
    Group {
        for (project in view.projects.filter { it.on }) key(project.id) {
            SetToggle("lock", project.name, true) { model.core.setMemory(MemorySwitch.Private(project.id), it) }
        }
        if (view.projects.any { !it.on }) {
            SetRow("plus", "Make a project private") { model.nav.openSheet(Sheet.MakeProjectPrivate) }
        }
    }
    PageNote("Your chats can look up the names, dates and threads of your projects, but for these.")
}

@Composable
fun MakeProjectPrivateSheet() {
    val model = LocalModel.current
    val view = remember(model.revision) { model.core.remembered() }
    SheetNote("Nothing said there reaches your other chats.")
    for (project in view?.projects.orEmpty().filter { !it.on }) key(project.id) {
        SRow("folder", project.name) {
            model.core.setMemory(MemorySwitch.Private(project.id), true)
            model.nav.back()
        }
    }
}

fun rememberTitle(what: MemoryText): String = when (what) {
    is MemoryText.Added -> "Add a memory"
    is MemoryText.Correction -> "Edit memory"
    is MemoryText.Sentence -> "Say what to change"
}

/// Adds a memory, corrects one, or says in a sentence what to change.
@Composable
fun RememberSheet(what: MemoryText) {
    val model = LocalModel.current
    val core = model.core
    val view = remember(model.revision) { core.remembered() }
    val initial = remember(what) {
        val entries = core.remembered()?.subjects.orEmpty().flatMap { it.entries }
        (what as? MemoryText.Correction)?.let { wanted -> entries.find { it.id == wanted.id }?.text }.orEmpty()
    }
    val (placeholder, done) = when (what) {
        is MemoryText.Sentence -> "I moved to Lyon" to "Change it"
        is MemoryText.Correction -> "What to remember" to "Save"
        is MemoryText.Added -> "What to remember" to "Add memory"
    }
    val before = remember(what) {
        core.openMemoryText()
        core.remembered()?.written
    }
    val taken = view != null && view.written != before
    LaunchedEffect(taken) { if (taken) model.nav.back() }
    TextSheet(what, initial, placeholder, done, view) { core.writeMemory(what, it) }
}

/// Takes what another assistant answered; the page then shows its lines.
@Composable
fun BringMemoriesSheet() {
    val model = LocalModel.current
    val core = model.core
    remember { core.openMemoryText() }
    val view = remember(model.revision) { core.remembered() }
    TextSheet(Unit, "", "Paste its answer", "Continue", view) { if (core.bringMemories(it)) model.nav.back() }
}

@Composable
private fun TextSheet(about: Any, initial: String, placeholder: String, done: String, view: RememberedView?, send: (String) -> Unit) {
    val nav = LocalModel.current.nav
    var text by remember(about) { mutableStateOf(initial) }
    val focus = remember { FocusRequester() }
    LaunchedEffect(Unit) { runCatching { focus.requestFocus() } }
    Box(Modifier.padding(start = 20.dp, end = 20.dp, bottom = 8.dp)) {
        BigField(text, { text = it }, placeholder, Modifier.focusRequester(focus))
    }
    view?.refusal?.let { SheetError(it) }
    val writing = view?.writing == true
    SheetActions {
        Btn("Cancel", Modifier.weight(1f)) { nav.back() }
        Btn(if (writing) "Saving…" else done, Modifier.weight(1f), tone = Tone.Primary, enabled = view != null && !writing && text.isNotBlank()) {
            send(text)
        }
    }
}

@Composable
fun RememberedMenuSheet(id: String) {
    val model = LocalModel.current
    val view = remember(model.revision) { model.core.remembered() }
    val entry = view?.subjects.orEmpty().flatMap { it.entries }.find { it.id == id }
    SRow("pencil", "Edit", enabled = entry != null) {
        entry?.let { model.nav.openSheet(Sheet.Remember(MemoryText.Correction(it.id, it.version))) }
    }
    SRow("trash-2", "Forget", "It can be brought back for 30 days.", danger = true, enabled = entry != null) {
        model.core.forgetMemory(id)
        model.nav.back()
    }
}

@Composable
fun ForgetEverythingSheet() {
    val model = LocalModel.current
    SheetConfirm("Your chats will know nothing more of you. This page can bring it back for 30 days.")
    SheetActions {
        Btn("Cancel", Modifier.weight(1f)) { model.nav.back() }
        Btn("Forget all", Modifier.weight(1f), tone = Tone.Danger) {
            model.core.forgetEveryMemory()
            model.nav.back()
        }
    }
}
