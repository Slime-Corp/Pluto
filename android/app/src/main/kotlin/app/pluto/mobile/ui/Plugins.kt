package app.pluto.mobile.ui

// Settings → Plugins on the phone, to look at: what the server's computer has, what renders there
// and the engine that each design starts with. It is all changed on the computer.

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import app.pluto.mobile.LocalModel
import app.pluto.mobile.Page

@Composable
fun PluginsPage() {
    val model = LocalModel.current
    val core = model.core
    LaunchedEffect(Unit) { core.watchPlugins() }
    val view = remember(model.revision) { core.plugins() }
    PageFrame("Plugins") {
        view.failure?.let {
            PageNote("Local plugins could not be read. $it")
            Btn("Try again") { core.watchPlugins() }
        }
        view.problem?.let { PageNote(it) }
        val plugins = view.plugins
        when {
            plugins == null -> if (view.failure == null) LoadingNote()
            plugins.isEmpty() -> EmptyPage("No local plugins", "This server has no local plugins configured.")
            else -> {
                for (plugin in plugins) {
                    GroupLabel(plugin.name)
                    Group {
                        val status = if (plugin.enabled) plugin.status else "Turned off"
                        SetRow("wrench", "Status", status, chevron = false)
                        plugin.rendersWith?.let { SetRow("server", "Renders with", it, chevron = false) }
                        for (use in plugin.defaults) {
                            SetRow("layers", use.label, use.selected, chevron = false)
                        }
                    }
                    for (note in plugin.notes) PageNote(note)
                }
            }
        }
        PageNote("Plugins are changed in Pluto on the computer.")
    }
}
