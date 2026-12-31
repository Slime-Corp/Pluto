package app.pluto.mobile.ui

// Has the Bot follow a list, or changes what a mission asks: what is asked first, then what the page shows, who
// judges it and who pays. The core holds what is typed and says what each step shows
// (`pluto-ffi/src/bot/mission_form.rs`).

import android.app.DatePickerDialog
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.unit.dp
import app.pluto.core.BotAgreement
import app.pluto.core.BotMissionField
import app.pluto.core.BotMissionInput
import app.pluto.mobile.LocalModel
import app.pluto.mobile.Page
import app.pluto.mobile.Sheet
import kotlinx.coroutines.flow.MutableStateFlow
import java.time.LocalDate
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle

@Composable
fun BotMissionFormPage() {
    val model = LocalModel.current
    val core = model.core
    val nav = model.nav
    val focus = LocalFocusManager.current
    val own = Page.BotMissionForm
    val form = rememberForm(own, core::botMissionForm, core::botMissionFormClose) ?: return
    // A yes is to what was there to be read.
    val seen = nav.pages.lastOrNull() == own && nav.sheet == null
    val touched = remember { MutableStateFlow(false) }
    val ready = requestsReady(form.asked.takeIf { seen && form.isYes }, touched)
    Box(Modifier.follows(touched)) {
        // The second step is read from its top.
        key(form.agreement != null) {
            PageFrame(form.title) {
                T(form.about, 14f, P.muted, modifier = Modifier.padding(start = 8.dp, end = 8.dp, bottom = 16.dp))
                for (field in form.fields) key(form.serial, keyOf(field)) { MissionField(field, form.busy) }
                form.agreement?.let { Agreement(it) }
                FormEnd(form.note, form.problem, form.button, form.canPress && (ready || !form.isYes)) {
                    focus.clearFocus()
                    if (!form.settings) core.botMissionFormPress(form.asked)
                    else if (core.botSettingsOpen(zone())) nav.openPage(Page.BotSettings)
                }
            }
        }
    }
}

/** Another field, or one whose text the core changed itself: the screen no longer keeps what it held. */
private fun keyOf(field: BotMissionField): Any = when (field) {
    is BotMissionField.Line -> field.input to field.turn
    is BotMissionField.Pick -> field.input
    is BotMissionField.Choice -> field.input
    is BotMissionField.Day -> BotMissionInput.DAY
    is BotMissionField.Note -> field.text
}

private fun labeled(label: String, hint: String) = if (hint.isEmpty()) label else "$label ($hint)"

@Composable
private fun MissionField(field: BotMissionField, busy: Boolean) {
    val core = LocalModel.current.core
    when (field) {
        is BotMissionField.Line -> {
            // What is typed stays here: fast typing outran a round trip through the core.
            var value by remember { mutableStateOf(field.value) }
            val address = field.input == BotMissionInput.ADDRESS
            Column(
                Modifier
                    .padding(bottom = 14.dp)
                    .then(if (address) Modifier.onFocusChanged { core.botMissionFormAddress(it.hasFocus) } else Modifier),
            ) {
                FieldLabel(labeled(field.label, field.hint))
                FormField(
                    value,
                    {
                        value = it
                        core.botMissionFormSet(field.input, it)
                    },
                    field.example,
                    area = field.tall,
                    // What is on its way is no longer changed.
                    enabled = !busy,
                    keyboard = keyboardOf(field.keys),
                )
            }
        }
        is BotMissionField.Pick -> Column(Modifier.padding(bottom = 14.dp)) {
            Group {
                val nav = LocalModel.current.nav
                SetRow(null, field.label, field.value, stacked = true, enabled = !busy) { nav.openSheet(Sheet.BotMissionPick(field.input, field.label)) }
            }
            if (field.hint.isNotEmpty()) PageNote(field.hint)
        }
        is BotMissionField.Choice -> Column {
            FieldLabel(labeled(field.label, field.hint))
            Choices(field.options.map { it.value to it.label }, field.chosen, Modifier) { core.botMissionFormSet(field.input, it) }
        }
        is BotMissionField.Day -> LastDay(field, busy)
        is BotMissionField.Note -> Column(Modifier.padding(bottom = 14.dp)) { PageNote(field.text) }
    }
}

@Composable
private fun LastDay(field: BotMissionField.Day, busy: Boolean) {
    val core = LocalModel.current.core
    val context = LocalContext.current
    val day = runCatching { LocalDate.parse(field.day) }.getOrNull()
    Column(Modifier.padding(bottom = 14.dp)) {
        FieldLabel(field.label)
        Btn(day?.format(DateTimeFormatter.ofLocalizedDate(FormatStyle.LONG)) ?: "Choose a day", Modifier.fillMaxWidth(), icon = "calendar", enabled = !busy) {
            val from = day ?: LocalDate.now()
            val picked = DatePickerDialog.OnDateSetListener { _, year, month, date ->
                core.botMissionFormSet(BotMissionInput.DAY, LocalDate.of(year, month + 1, date).toString())
            }
            DatePickerDialog(context, picked, from.year, from.monthValue - 1, from.dayOfMonth).show()
        }
    }
}

/** What its page shows, and who judges it: what the owner says yes to. */
@Composable
private fun Agreement(agreement: BotAgreement) {
    val card = Modifier.fillMaxWidth().card(P.surface, RoundedCornerShape(20.dp)).padding(16.dp)
    FieldLabel("What its page shows")
    Column(card) { ListShown(agreement.list) }
    agreement.takes?.let { PageNote(it) }
    Spacer(height = 16.dp)
    FieldLabel("The model that judges")
    Column(card) { Judge(agreement.judge) }
}

/** What can be chosen for a field of the form; the currencies are many, and searched. */
@Composable
fun BotMissionPickSheet(input: BotMissionInput) {
    val model = LocalModel.current
    val core = model.core
    var query by remember { mutableStateOf("") }
    val choices = remember(model.revision, query) { core.botMissionFormChoices(input, query) }
    if (input == BotMissionInput.CURRENCY) {
        SField(query, { query = it }, "Search currencies…", icon = "search")
        if (choices.isEmpty()) SheetNote("No currency is named so.")
    }
    for (choice in choices) {
        key(choice.value) {
            Choice(choice.label, choice.chosen) {
                core.botMissionFormSet(input, choice.value)
                model.nav.back()
            }
        }
    }
}
