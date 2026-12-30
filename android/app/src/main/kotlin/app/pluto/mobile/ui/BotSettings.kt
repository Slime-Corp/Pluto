package app.pluto.mobile.ui

// What the owner sets of the Bot (`pluto-ffi/src/bot/settings.rs`): its name and its colour, its
// quiet hours, the projects entrusted to it, the model that it may wake and how often. What changed
// is sent at once, by Save.

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.pluto.core.BotChoice
import app.pluto.core.BotLooks
import app.pluto.core.BotSetting
import app.pluto.core.BotWaking
import app.pluto.mobile.LocalModel
import app.pluto.mobile.Page
import app.pluto.mobile.Sheet

@Composable
fun BotSettingsPage() {
    val model = LocalModel.current
    val core = model.core
    val view = rememberForm(Page.BotSettings, remember(model.revision) { core.botSettings() }) { core.botSettingsClose() } ?: return
    PageFrame("Settings") {
        view.looks?.let { looks -> key(view.serial) { Looks(looks, view.busy) } }
        GroupLabel("Quiet hours")
        Chips(view.hours, BotSetting.QUIET)
        PageNote(view.hoursAbout)
        view.projects?.let { projects ->
            GroupLabel("Projects entrusted to it")
            if (projects.isNotEmpty()) {
                Group {
                    for (project in projects) {
                        key(project.value) {
                            SetToggle(null, project.label, project.chosen) { core.botSettingsSet(BotSetting.PROJECT, project.value) }
                        }
                    }
                }
            }
            PageNote(view.projectsAbout)
        }
        view.waking?.let { Waking(it) }
        FormEnd(view.note, view.problem, if (view.busy) "Saving…" else "Save", view.canSave) { core.botSettingsSave() }
    }
}

@Composable
private fun Chips(choices: List<BotChoice>, setting: BotSetting) {
    val core = LocalModel.current.core
    val chosen = choices.find { it.chosen }?.value.orEmpty()
    Choices(choices.map { it.value to it.label }, chosen, Modifier.padding(horizontal = 4.dp)) { core.botSettingsSet(setting, it) }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Looks(looks: BotLooks, busy: Boolean) {
    val core = LocalModel.current.core
    var name by remember { mutableStateOf(looks.name) }
    Column {
        FieldLabel("Name (${looks.hint})")
        FormField(
            name,
            {
                name = it
                core.botSettingsSet(BotSetting.NAME, it)
            },
            looks.example,
            // What is on its way is no longer changed.
            enabled = !busy,
        )
    }
    GroupLabel("Colour")
    FlowRow {
        for (colour in looks.colours) {
            val chosen = colour.choice.chosen
            val shape = RoundedCornerShape(16.dp)
            Box(
                Modifier
                    .size(56.dp)
                    .card(if (chosen) P.rowActive else Color.Transparent, shape, if (chosen) P.muted else Color.Transparent)
                    .semantics { selected = chosen }
                    .tap(role = Role.RadioButton, name = colour.choice.label) { core.botSettingsSet(BotSetting.COLOUR, colour.choice.value) },
                contentAlignment = Alignment.Center,
            ) { BotFaceView(colour.face, 36.dp, P.canvas) }
        }
    }
}

@Composable
private fun Waking(waking: BotWaking) {
    val nav = LocalModel.current.nav
    GroupLabel("The model that it may wake")
    Chips(waking.choices, BotSetting.WAKES)
    PageNote(waking.about)
    val model = waking.model ?: return
    Box(Modifier.padding(top = 12.dp)) {
        Group {
            SetRow("bot", "Model", model, stacked = true, enabled = waking.listed) { nav.openSheet(Sheet.BotModel) }
        }
    }
    waking.problem?.let { PageNote(it, P.warning) }
    for (line in waking.pays) PageNote(line)
    if (waking.levels.isNotEmpty() || waking.levelsAbout.isNotEmpty()) GroupLabel("When it writes first")
    if (waking.levels.isNotEmpty()) Chips(waking.levels, BotSetting.LEVEL)
    for (line in waking.levelsAbout) PageNote(line)
    if (waking.limits.isNotEmpty()) {
        GroupLabel("Limit for a day (wakes in any 24 hours)")
        Chips(waking.limits, BotSetting.LIMIT)
    }
    PageNote(waking.used)
}

@Composable
fun BotModelSheet() {
    val model = LocalModel.current
    val core = model.core
    val readers = remember(model.revision) { core.botReaders() }
    if (readers.isEmpty()) SheetNote("No agent can be woken by it on this server.")
    for (reader in readers) {
        SheetLabel(reader.name)
        if (reader.pays.isNotEmpty()) SheetNote(reader.pays)
        reader.refusal?.let { SheetNote(it) }
        for (choice in reader.models) {
            Choice(choice.label, choice.checked, mark = reader.mark, enabled = reader.refusal == null) {
                core.botSettingsModel(choice.instanceId, choice.slug)
                model.nav.back()
            }
        }
    }
}
