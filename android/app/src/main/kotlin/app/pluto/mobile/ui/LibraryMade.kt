package app.pluto.mobile.ui

// What agents made: the list under the Library's kinds, then the page of one
// of them, with its files, its versions and what it is saved as. The core
// (`library_made.rs`) decides; these draw, plainly. A page that an agent wrote
// opens in the phone's browser, never here.

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.pluto.core.MadeList
import app.pluto.core.MadeRow
import app.pluto.mobile.LocalModel
import app.pluto.mobile.Page
import app.pluto.mobile.Sheet
import java.io.File
import java.io.OutputStream
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

// The list is followed for as long as one of its pages shows.
@Composable
fun FollowMade() {
    val core = LocalModel.current.core
    DisposableEffect(Unit) {
        core.showMade(true)
        onDispose { core.showMade(false) }
    }
}

fun LazyListScope.madeList(list: MadeList) {
    item("made") { MadeHead(list) }
    val failure = list.failure
    when {
        failure != null -> item("failure") {
            val core = LocalModel.current.core
            PageNote("What was made could not be read. $failure")
            Btn("Try again", Modifier.padding(top = 8.dp)) { core.retryMade() }
        }
        list.loading -> item("loading") { LoadingNote() }
    }
    list.nothing?.let { item("nothing") { PageNote(it) } }
    items(list.rows, key = { it.id }) { row ->
        MadeRowView(row)
    }
    if (list.more) item("more") {
        val core = LocalModel.current.core
        LaunchedEffect(list.rows.size) { core.moreMade() }
        LoadingNote()
    }
}

@Composable
private fun MadeHead(list: MadeList) {
    val core = LocalModel.current.core
    // What is typed is the field's own: the core hears it, and answers later.
    var typed by rememberSaveable { mutableStateOf(list.query) }
    GroupLabel("What was made")
    SField(
        typed,
        {
            typed = it
            core.lookForMade(it)
        },
        "Search",
        icon = "search",
        modifier = Modifier.padding(bottom = 8.dp),
    )
    Row(
        Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(bottom = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        list.filters.forEachIndexed { place, filter ->
            Btn(filter.name, tone = if (filter.chosen) Tone.Plain else Tone.Ghost, height = 40.dp, fontSize = 14f) {
                core.filterMade(place.toUInt())
            }
        }
    }
}

@Composable
private fun MadeRowView(row: MadeRow) {
    val model = LocalModel.current
    val context = LocalContext.current
    val interaction = remember { MutableInteractionSource() }
    Row(
        Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(16.dp))
            .pressRow(interaction)
            .tap(interaction = interaction) {
                model.core.openMade(row.id, savedFrom(context).path)
                model.nav.openPage(Page.Made)
            }
            .padding(horizontal = 8.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        MadePicture(row, Modifier.size(width = 96.dp, height = 60.dp), 10.dp)
        Column(Modifier.weight(1f)) {
            T(row.title, 16f, weight = FontWeight.Medium, lines = 1)
            T(row.about, 13f, P.muted, lines = 1, modifier = Modifier.padding(top = 2.dp))
        }
    }
}

// Its picture, which the server draws the first time; its icon until then.
@Composable
private fun MadePicture(row: MadeRow, modifier: Modifier, corner: Dp) {
    val core = LocalModel.current.core
    val shape = RoundedCornerShape(corner)
    Box(modifier.card(P.surface, shape).clip(shape), contentAlignment = Alignment.Center) {
        val picture = row.picture?.let { name ->
            rememberImage("made:${row.id}:$name", row.title) { core.madePicture(row.id, name) }
        }
        if (picture == null) Icon(row.icon, P.icon)
        else Image(picture.bitmap, null, Modifier.fillMaxSize(), alignment = Alignment.TopCenter, contentScale = ContentScale.Crop)
    }
}

@Composable
fun MadePage() {
    FollowMade()
    val model = LocalModel.current
    val core = model.core
    val nav = model.nav
    val view = remember(model.revision) { core.madeOpen() }
    val parts = remember(model.revision) { core.madeParts() }
    PageFrame(view?.row?.title.orEmpty()) {
        if (view == null) {
            EmptyPage("Not here any more", "Go back to the Library and open it again.")
            return@PageFrame
        }
        OpenMadePage()
        MadePicture(view.row, Modifier.fillMaxWidth().aspectRatio(1.6f), 24.dp)
        PageNote(view.row.about)
        view.about.forEachIndexed { place, line -> PageNote(line, if (place == 0 && view.isWrong) P.warning else P.muted) }
        view.failure?.let {
            PageNote("It could not be read. $it")
            Btn("Try again", Modifier.padding(top = 8.dp)) { core.readMadeAgain() }
        }
        val free = view.busy == null
        Row(Modifier.fillMaxWidth().padding(top = 16.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Btn("Open", Modifier.weight(1f), tone = Tone.Primary, enabled = free && view.failure == null, icon = "external-link") {
                core.showMadePage()
            }
            Btn("Save as…", Modifier.weight(1f), enabled = free && view.saves.isNotEmpty(), icon = "download") {
                nav.openSheet(Sheet.MadeSaves)
            }
        }
        view.busy?.let { PageNote(it) }
        for (note in view.notes) PageNote(note)
        parts?.let { MadeBeside(it) }
        view.thread?.let { thread ->
            GroupLabel("Where it comes from")
            Group { SetRow("message-square", "Open its conversation") { nav.openPage(Page.Thread(thread)) } }
        }
        if (view.files.isNotEmpty()) {
            GroupLabel("Files")
            Group {
                view.files.forEachIndexed { place, file ->
                    SetRow(if (file.chosen) "check" else "file-text", file.name, chevron = false) { core.chooseMadeFile(place.toUInt()) }
                }
            }
        }
        if (view.versions.isNotEmpty()) {
            GroupLabel("Versions")
            Group {
                view.versions.forEachIndexed { place, version ->
                    SetRow(if (version.chosen) "check" else "clock", version.name, version.detail, chevron = false) {
                        core.chooseMadeVersion(place.toUInt())
                    }
                }
            }
            view.older?.let { PageNote(it) }
        }
        if (view.canRestore) {
            Btn("Restore this version", Modifier.fillMaxWidth().padding(top = 12.dp), enabled = free, icon = "rotate-ccw") {
                nav.openSheet(Sheet.MadeRestore)
            }
        }
    }
}

// Opens a page in the phone's browser once the core has its address, unless
// something else came over the page that asked for it.
@Composable
private fun OpenMadePage() {
    val model = LocalModel.current
    val links = LocalUriHandler.current
    LaunchedEffect(model.revision) {
        val page = model.core.takeMadePage()
        if (page == null || model.nav.pages.lastOrNull() != Page.Made) return@LaunchedEffect
        runCatching { links.openUri(page) }.onFailure { model.core.toast("No app opens this page") }
    }
}

// Asks where a file that the core brought goes, and puts it there. It stands
// under the whole app: Android may stop Pluto while the owner chooses, and the
// answer comes to what is there when Pluto starts again.
@Composable
fun SaveMadeFile() {
    val model = LocalModel.current
    val core = model.core
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var waiting by rememberSaveable { mutableStateOf<String?>(null) }
    val place = rememberLauncherForActivityResult(ActivityResultContracts.StartActivityForResult()) { answer ->
        val file = waiting?.let(::File)
        waiting = null
        val to = answer.data?.data
        if (file == null || to == null) return@rememberLauncherForActivityResult
        scope.launch {
            val error = withContext(Dispatchers.IO) { put(file, Place(context, to)) }
            core.toast(error?.let { "Could not save ${file.name}: $it" } ?: "Saved")
        }
    }
    // One place is asked at a time: the answer does not say which file it is for.
    LaunchedEffect(model.revision, waiting) {
        if (waiting != null) return@LaunchedEffect
        val file = core.takeMadeFile() ?: return@LaunchedEffect
        waiting = file.path
        val ask = Intent(Intent.ACTION_CREATE_DOCUMENT)
            .addCategory(Intent.CATEGORY_OPENABLE)
            .setType(file.mime)
            .putExtra(Intent.EXTRA_TITLE, file.name)
        runCatching { place.launch(ask) }.onFailure {
            waiting = null
            core.toast("No app can keep this file")
        }
    }
}

// Where a file waits for its place, in the cache, which Android may empty.
private fun savedFrom(context: Context) = File(context.cacheDir, "library")

// The document that the owner chose: one that Android made just now, or one of theirs.
internal interface Chosen {
    // In bytes; null or less than 0 where the app that keeps it does not say.
    fun length(): Long?
    fun open(): OutputStream?
    fun delete()
}

private class Place(context: Context, private val at: Uri) : Chosen {
    private val resolver = context.contentResolver
    override fun length() = runCatching { resolver.openAssetFileDescriptor(at, "r")?.use { it.length } }.getOrNull()
    override fun open() = resolver.openOutputStream(at, "wt")
    override fun delete() {
        runCatching { DocumentsContract.deleteDocument(resolver, at) }
    }
}

// Why it could not, or null. A failure deletes the document only when it is known to
// have held nothing.
internal fun put(file: File, to: Chosen): String? {
    val wasEmpty = to.length() == 0L
    val error = fill(file, to::open) ?: return null
    if (wasEmpty) to.delete()
    return if (error.isHalf && !wasEmpty) "${error.why}. What is there is not whole" else error.why
}

internal class NotSaved(val why: String, val isHalf: Boolean)

// Copies `file`, then deletes it. Nothing is opened to be written, which empties
// what was there, before `file` is found.
internal fun fill(file: File, open: () -> OutputStream?): NotSaved? {
    var isHalf = false
    return try {
        file.inputStream().use { from ->
            val out = open() ?: return NotSaved("its place cannot be written", false)
            isHalf = true
            out.use { from.copyTo(it) }
        }
        file.delete()
        null
    } catch (error: Exception) {
        val isGone = !file.exists()
        NotSaved(if (isGone) "the phone emptied its cache. Save it again" else error.message ?: "it could not be written", isHalf)
    }
}

@Composable
fun MadeSavesSheet() {
    val model = LocalModel.current
    val saves = remember(model.revision) { model.core.madeOpen()?.saves.orEmpty() }
    saves.forEachIndexed { place, name ->
        SRow("download", name) {
            model.nav.back()
            model.core.saveMade(place.toUInt())
        }
    }
}

@Composable
fun MadeRestoreSheet() {
    val model = LocalModel.current
    SheetConfirm("The design’s files become what they were then. What they are now is kept as a version, and can be restored too.")
    SheetActions {
        Btn("Cancel", Modifier.weight(1f)) { model.nav.back() }
        Btn("Restore", Modifier.weight(1f), tone = Tone.Primary) {
            model.nav.back()
            model.core.restoreMade()
        }
    }
}
