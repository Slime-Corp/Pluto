package app.pluto.mobile.ui

// Has the Bot follow something: a page shared from another app too. The core holds what is typed and
// says which fields there are (`pluto-ffi/src/bot/form.rs`); the day and the hour are picked with the
// phone's own calendar and clock.

import android.app.DatePickerDialog
import android.app.TimePickerDialog
import android.text.format.DateFormat
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import app.pluto.core.BotField
import app.pluto.core.BotFormView
import app.pluto.core.BotInput
import app.pluto.core.BotKeys
import app.pluto.mobile.LocalModel
import app.pluto.mobile.Page
import app.pluto.mobile.Sheet
import java.time.LocalDate
import java.time.LocalTime
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle

/**
 * What a form's page draws: the form that `read` gives, and as it slides out the one that it was. The page
 * `own` closes once that is gone, and `close` drops one that is left; the screen made again keeps it.
 */
@Composable
internal fun <F : Any> rememberForm(own: Page, read: () -> F?, close: () -> Unit): F? {
    val model = LocalModel.current
    val nav = model.nav
    val now = remember(model.revision, own) { read() }
    var last by remember { mutableStateOf(now) }
    if (now != null && now != last) last = now
    val top = nav.pages.lastOrNull() == own
    LaunchedEffect(now == null, top, nav.sheet) {
        // Both are read again: another page may have come over it, or another form have taken its place.
        if (now == null && nav.pages.lastOrNull() == own && read() == null) nav.back()
    }
    // Under another page, what is typed would go to a field that nobody sees.
    val focus = LocalFocusManager.current
    LaunchedEffect(top) { if (!top) focus.clearFocus() }
    DisposableEffect(Unit) {
        onDispose { if (own !in nav.pages) close() }
    }
    return last
}

@Composable
fun BotFormPage() {
    val model = LocalModel.current
    val core = model.core
    val form = rememberForm(Page.BotForm, core::botForm, core::botFormClose) ?: return
    PageFrame(form.title) {
        for (field in form.fields) key(form.serial, inputOf(field)) { Field(form, field) }
        FormEnd(form.note, form.problem, form.button, form.canSend) { core.botFormSend(zone()) }
    }
}

internal fun keyboardOf(keys: BotKeys) = when (keys) {
    BotKeys.WORDS -> KeyboardOptions(capitalization = KeyboardCapitalization.Sentences)
    BotKeys.ADDRESS -> KeyboardOptions(keyboardType = KeyboardType.Uri, autoCorrectEnabled = false)
    BotKeys.NUMBER -> KeyboardOptions(keyboardType = KeyboardType.Decimal)
}

private fun inputOf(field: BotField): BotInput = when (field) {
    is BotField.Line -> field.input
    is BotField.Choice -> field.input
    is BotField.Switch -> field.input
    is BotField.Pick -> field.input
    is BotField.Moment -> BotInput.DAY
}

/** What is to know of a form, why it was not taken, and its button. */
@Composable
internal fun FormEnd(note: String?, problem: String?, button: String, enabled: Boolean, send: () -> Unit) {
    note?.let { PageNote(it) }
    problem?.let { PageNote(it, P.error) }
    Btn(
        button,
        Modifier.fillMaxWidth().padding(top = 16.dp),
        tone = Tone.Primary,
        enabled = enabled,
        height = 56.dp,
        fontSize = 17f,
        onClick = send,
    )
}

@Composable
private fun Field(form: BotFormView, field: BotField) {
    val model = LocalModel.current
    val core = model.core
    val nav = model.nav
    Column(Modifier.padding(bottom = 14.dp)) {
        when (field) {
            is BotField.Line -> {
                // What is typed stays here: fast typing outran a round trip through the core.
                var value by remember { mutableStateOf(field.value) }
                Label(field.label, field.hint)
                FormField(
                    value,
                    {
                        value = it
                        core.botFormSet(field.input, it)
                    },
                    field.example,
                    // What is on its way is no longer changed.
                    enabled = !form.busy,
                    keyboard = keyboardOf(field.keys),
                )
            }
            is BotField.Choice -> {
                Label(field.label, field.hint)
                Choices(field.options.map { it.value to it.label }, field.chosen, Modifier) { core.botFormSet(field.input, it) }
                if (field.input == BotInput.KIND) PageNote(form.about)
            }
            is BotField.Switch -> Group {
                SetToggle(null, field.label, field.on, detail = field.about) { core.botFormSet(field.input, it.toString()) }
            }
            is BotField.Pick -> {
                Group {
                    SetRow(null, field.label, field.value, stacked = true) {
                        nav.openSheet(if (field.input == BotInput.THREAD) Sheet.BotThread else Sheet.BotEvery)
                    }
                }
                if (field.hint.isNotEmpty()) PageNote(field.hint)
            }
            is BotField.Moment -> Moment(field)
        }
    }
}

@Composable
private fun Label(label: String, hint: String) = FieldLabel(if (hint.isEmpty()) label else "$label ($hint)")

// The day and the hour of a reminder. What the core keeps is not always one: the pickers start then
// from now.
@Composable
private fun Moment(moment: BotField.Moment) {
    val core = LocalModel.current.core
    val context = LocalContext.current
    val day = runCatching { LocalDate.parse(moment.day) }.getOrNull()
    val hour = runCatching { LocalTime.parse(moment.hour) }.getOrNull()
    val clock = if (DateFormat.is24HourFormat(context)) "HH:mm" else "h:mm a"
    FieldLabel("When")
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        Btn(day?.format(DateTimeFormatter.ofLocalizedDate(FormatStyle.MEDIUM)) ?: "Day", Modifier.weight(1f), icon = "calendar") {
            val from = day ?: LocalDate.now()
            val picked = DatePickerDialog.OnDateSetListener { _, year, month, date ->
                core.botFormSet(BotInput.DAY, LocalDate.of(year, month + 1, date).toString())
            }
            DatePickerDialog(context, picked, from.year, from.monthValue - 1, from.dayOfMonth).show()
        }
        Btn(hour?.format(DateTimeFormatter.ofPattern(clock)) ?: "Hour", Modifier.weight(1f), icon = "clock") {
            val from = hour ?: LocalTime.now()
            val picked = TimePickerDialog.OnTimeSetListener { _, h, m ->
                core.botFormSet(BotInput.HOUR, LocalTime.of(h, m).toString())
            }
            TimePickerDialog(context, picked, from.hour, from.minute, DateFormat.is24HourFormat(context)).show()
        }
    }
}

@Composable
fun BotThreadSheet() {
    val model = LocalModel.current
    val core = model.core
    var query by remember { mutableStateOf("") }
    val threads = remember(model.revision, query) { core.botFormThreads(query) }
    SField(query, { query = it }, "Search threads or projects…", icon = "search")
    if (threads.isEmpty()) SheetNote("No thread is named so.")
    for (thread in threads) {
        key(thread.id) {
            Choice(thread.title, thread.chosen, thread.about, enabled = thread.enabled) {
                core.botFormSet(BotInput.THREAD, thread.id)
                model.nav.back()
            }
        }
    }
}

@Composable
fun BotEverySheet() {
    val model = LocalModel.current
    val core = model.core
    val times = remember(model.revision) { core.botFormTimes() }
    val now = remember(model.revision) {
        val picks = core.botForm()?.fields.orEmpty().filterIsInstance<BotField.Pick>()
        picks.find { it.input == BotInput.EVERY }?.value
    }
    for (time in times) {
        Choice(time.label, time.label == now) {
            core.botFormSet(BotInput.EVERY, time.value)
            model.nav.back()
        }
    }
}
