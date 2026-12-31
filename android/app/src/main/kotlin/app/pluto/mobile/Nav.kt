package app.pluto.mobile

// What is on screen, layer over layer (the Dioxus app's `nav.rs`): the home
// draft or a thread, the pages pushed from the right, the drawer and a
// bottom sheet. Back closes the top layer. A closed page or sheet stays on
// screen for its exit animation.

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import app.pluto.core.BotMissionInput
import app.pluto.core.DesignChoice
import app.pluto.core.MemoryText
import app.pluto.core.Target
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

sealed interface Page {
    data object Settings : Page
    /** A thread opened from a page (a project's threads). */
    data class Thread(val id: String) : Page
    /** The changed files of a thread, from `focus` when a file was picked. */
    data class Diff(val thread: String, val run: String?, val focus: String?) : Page
    data object Projects : Page
    data class Project(val id: String) : Page
    data object ChatProjects : Page
    data class ChatProject(val id: String) : Page
    /** The Bot: what it asks, said and follows. */
    data object Bot : Page
    data object BotJournal : Page
    /** What the core's form has it follow. */
    data object BotForm : Page
    data object BotSettings : Page
    /** What it follows for the owner on a public list, and the form that has it do so. */
    data class BotMission(val id: String) : Page
    data object BotMissionForm : Page
    data object Tasks : Page
    /** The task editor: an existing task's id, or a new task. */
    data class TaskEdit(val id: String?) : Page
    data object Usage : Page
    /** The kinds of things that an agent can draw. */
    data object Library : Page
    /** What to say to have one drawn: the kind that the core was turned to. */
    data object Design : Page
    /** The one thing made that the core opened. */
    data object Made : Page
    /** The look that it gives a project, and what was built from it beside it. */
    data object MadeLook : Page
    data object MadePair : Page
    /** Personalization: custom instructions and memory. */
    data object Memory : Page
    /** The alerts that reach the phone, and those that did not. */
    data object Alerts : Page
    /** Whether an agent can answer, and what chats may use, show and ask. */
    data object ChatSetup : Page
    /** Read-only view of host local plugins (Settings -> Plugins). */
    data object Plugins : Page
    data object Licenses : Page
}

// A page on its way out.
data class Leaving(val index: Int, val page: Page, val serial: Long)

sealed interface Sheet {
    /** The model, the mode and the access of a composer. */
    data class Model(val composer: Target) : Sheet
    data class ThreadMenu(val id: String) : Sheet
    /** What to attach to the composer of that key. */
    data class Attach(val composer: String) : Sheet
    /** What can be chosen for a design; `title` says what it is about. */
    data class Design(val choice: DesignChoice, val title: String) : Sheet
    /** What the open thing made is saved as, and the restore of its chosen version. */
    data object MadeSaves : Sheet
    data object MadeRestore : Sheet
    /** The project that it is built in. */
    data object MadeBuild : Sheet
    /** What the project whose look a design takes says of it. */
    data object DesignLook : Sheet
    data object Project : Sheet
    data object Workspace : Sheet
    data object Branch : Sheet
    /** A Settings choice by key. */
    data class Setting(val key: String) : Sheet
    /** The key of what searches the web for chats, and the searches a month that it covers. */
    data object SearchKey : Sheet
    data object MonthlySearches : Sheet
    /** What a connector reads, by its id. */
    data class Connector(val id: String) : Sheet
    /** A project's New threads default (`model`, `access`, `workspace`). */
    data class ProjectSetting(val project: String, val field: String) : Sheet
    data class RemoveProject(val project: String) : Sheet
    data class DeleteThread(val id: String) : Sheet
    data class Rename(val id: String) : Sheet
    /** What the answer of `run` did, in a chat. */
    data class AnswerTrace(val thread: String, val run: String) : Sheet
    /** The moment of a recording that an answer cites. */
    data class Moment(val moment: app.pluto.core.RecordingMoment) : Sheet
    /** The plan of a research, or the addresses that wait in it. */
    data class Research(val id: String, val pages: Boolean) : Sheet
    data object NewChatProject : Sheet
    /** What can be done with what the Bot follows. */
    data class BotFollow(val id: String) : Sheet
    // What its form and its settings choose from.
    data object BotThread : Sheet
    data object BotEvery : Sheet
    data object BotModel : Sheet
    /** What can be done with a mission beside its buttons, and what is asked before what is for good. */
    data class BotMission(val id: String) : Sheet
    data class BotMissionFinal(val id: String, val what: app.pluto.core.BotMissionFinal) : Sheet
    /** What can be chosen for a field of its form. */
    data class BotMissionPick(val input: BotMissionInput, val title: String) : Sheet
    data class TaskMenu(val id: String) : Sheet
    /** A task editor field (`project`, `workspace`, `model`). */
    data class TaskField(val field: String) : Sheet
    /** Add a memory (`null`) or edit one. */
    data class MemoryEdit(val id: String?) : Sheet
    data class MemoryMenu(val id: String) : Sheet
    data object ClearMemories : Sheet
    // Those of a server that keeps the memory itself (`ui/Remembered.kt`).
    data class Remember(val what: MemoryText) : Sheet
    /** What another assistant answered. */
    data object BringMemories : Sheet
    data class RememberedMenu(val id: String) : Sheet
    data object ForgetEverything : Sheet
    data object MakeProjectPrivate : Sheet
    /** A license's text by key. */
    data class License(val key: String) : Sheet
}

/** What the base view shows: a thread, or the draft of a place. */
private data class Base(val thread: String?, val chat: Boolean)

private sealed interface Layer {
    data object Drawer : Layer
    /** The base view changed; going back opens `prev` again. */
    data class View(val prev: Base) : Layer
    /** A page; a thread page gives back the base view it replaced. */
    data class Page(val prev: Base?) : Layer
    data object Sheet : Layer
}

// Whether the conversation of the thread `id` is what the user sees: that of its own page (`page`),
// or of the base view. A sheet leaves some of it in sight.
fun inSight(id: String, page: Boolean, pages: List<Page>, drawer: Boolean): Boolean =
    if (page) pages.lastOrNull() == Page.Thread(id) else pages.isEmpty() && !drawer

// How long a closed page or sheet stays for its exit.
const val EXIT_MS = 240L

class Nav(private val model: Model) {
    var drawer by mutableStateOf(false)
        private set
    val pages = mutableStateListOf<Page>()
    var sheet by mutableStateOf<Sheet?>(null)
        private set
    // The page and the sheet on their way out.
    // Pages sliding out, each at the index it had (its composition's key):
    // two closed quickly both play their exit.
    val leavingPages = mutableStateListOf<Leaving>()
    var leavingSheet by mutableStateOf<Sheet?>(null)
        private set
    private var exits = 0L
    private var restore: Pair<Long, Base>? = null
    private val layers = mutableStateListOf<Layer>()
    private val scope = CoroutineScope(Dispatchers.Main)

    private val core get() = model.core
    private fun base(): Base = core.shell().let { Base(it.selected, it.chat) }
    private fun give(base: Base) = core.goBack(base.thread, base.chat)

    val canGoBack get() = layers.isNotEmpty()

    // The back gesture's progress over the top layer, 0 to 1, while the
    // finger holds it (predictive back): the layer follows it.
    var backProgress by mutableFloatStateOf(0f)

    // The top layer's kind: `drawer`, `page`, `sheet` or `view`.
    val top: String?
        get() = when (layers.lastOrNull()) {
            Layer.Drawer -> "drawer"
            is Layer.Page -> "page"
            Layer.Sheet -> "sheet"
            is Layer.View -> "view"
            null -> null
        }

    // Closes the top layer, the way the back gesture does.
    fun back() {
        // The form of a mission has two steps: the second gives the first back.
        if (top == "page" && pages.lastOrNull() == Page.BotMissionForm && core.botMissionFormBack()) return
        when (val layer = layers.removeLastOrNull() ?: return) {
            Layer.Drawer -> drawer = false
            is Layer.View -> {
                // What a page still had to give back is above this one: too late.
                restore = null
                give(layer.prev)
            }
            is Layer.Page -> {
                val serial = ++exits
                pages.removeLastOrNull()?.let { leavingPages.add(Leaving(pages.size, it, serial)) }
                // A thread page keeps its thread while it slides out, whatever closes after it.
                restore = layer.prev?.let { serial to it } ?: restore
                finishExit(serial)
            }
            Layer.Sheet -> {
                val serial = ++exits
                leavingSheet = sheet
                sheet = null
                finishExit(serial)
            }
        }
    }

    // Drops the leaving page or sheet once its exit played, and gives a
    // thread page's replaced selection back.
    private fun finishExit(serial: Long) {
        scope.launch {
            delay(EXIT_MS)
            leavingPages.removeAll { it.serial == serial }
            if (exits == serial) leavingSheet = null
            restore?.takeIf { it.first == serial }?.let {
                restore = null
                give(it.second)
            }
        }
    }

    // Replaces the drawer or a sheet on top with `layer`, else pushes it.
    private fun place(layer: Layer) {
        when (layers.lastOrNull()) {
            Layer.Drawer -> {
                drawer = false
                layers[layers.lastIndex] = layer
            }
            Layer.Sheet -> {
                sheet = null
                layers[layers.lastIndex] = layer
            }
            else -> layers.add(layer)
        }
    }

    // The drawer opens over the base views only: a page over them would
    // stay in front of the thread it opens.
    fun openDrawer() {
        if (drawer || pages.isNotEmpty() || sheet != null) return
        drawer = true
        layers.add(Layer.Drawer)
    }

    // A page still leaving gives its place, and its selection, at once.
    private fun settle() {
        leavingPages.clear()
        restore?.let {
            restore = null
            give(it.second)
        }
    }

    // Opens `id` as the base view (from the drawer, the home chips).
    fun openThread(id: String) {
        settle()
        val prev = base()
        if (prev.thread == id) {
            if (layers.lastOrNull() == Layer.Drawer) back()
            return
        }
        place(Layer.View(prev))
        core.select(id)
    }

    // The home draft of the current space.
    fun goHome() {
        settle()
        val prev = base()
        core.openDraft()
        if (prev.thread != null) place(Layer.View(prev))
        else if (layers.lastOrNull() == Layer.Drawer) back()
    }

    fun openPage(page: Page) {
        settle()
        val layer = if (page is Page.Thread) {
            val prev = base()
            core.select(page.id)
            Layer.Page(prev)
        } else {
            Layer.Page(null)
        }
        place(layer)
        pages.add(page)
    }

    // The Bot's page: the one under what is shown, when it is there.
    fun openBot() {
        if (sheet != null) back()
        when (Page.Bot) {
            pages.lastOrNull() -> {}
            // What was typed of a mission stays under it.
            pages.getOrNull(pages.size - 2) -> if (pages.last() == Page.BotMissionForm) openPage(Page.Bot) else back()
            else -> openPage(Page.Bot)
        }
    }

    // The page of a mission: the core opens it first, or it would seem to be gone.
    fun openBotMission(id: String) {
        core.botMissionOpen(id)
        if (pages.lastOrNull() != Page.BotMission(id)) openPage(Page.BotMission(id))
    }

    // The form of a new mission, or of the mission `id`. The core holds one: what was typed in the one that is
    // still open, under a page that an alert opened, is not lost for another, but shown again.
    fun openBotMissionForm(id: String?) = openBotMissionForm { core.botMissionFormOpen(id) }

    // The same, of the mission that the Bot proposes by its ask `ask`.
    fun openBotProposal(ask: String) = openBotMissionForm { core.botMissionFormOpenProposed(ask) }

    private fun openBotMissionForm(open: () -> Boolean) {
        if (pages.lastOrNull() == Page.BotMissionForm) return
        val isUnder = Page.BotMissionForm in pages
        if (isUnder && core.botMissionForm() != null) {
            core.toast("This form was still open. Finish it or go back, then open another.")
        } else if (!open()) return
        if (sheet != null) back()
        if (isUnder) while (pages.last() != Page.BotMissionForm) back() else openPage(Page.BotMissionForm)
    }

    // Its form, filled by the core. One that is open already shows what the core has now.
    fun openBotForm() {
        if (sheet != null) back()
        if (pages.lastOrNull() != Page.BotForm) openPage(Page.BotForm)
    }

    fun openSheet(next: Sheet) {
        leavingSheet = null
        if (sheet != null) {
            sheet = next
            return
        }
        sheet = next
        layers.add(Layer.Sheet)
    }

    // Leaves every layer at once (Disconnect, a project's New thread).
    fun reset() {
        layers.clear()
        drawer = false
        pages.clear()
        sheet = null
        leavingPages.clear()
        leavingSheet = null
        restore = null
    }

    // Leaves the server: the layers, the drafts and the session's data of
    // that server go; the next server starts clean.
    fun disconnect() {
        reset()
        model.texts.clear()
        model.keepTexts()
        model.viewer = null
        app.pluto.mobile.ui.clearImages()
        app.pluto.mobile.ui.clearFavicons()
        core.disconnect()
        model.work { model.push.stop() }
    }
}
