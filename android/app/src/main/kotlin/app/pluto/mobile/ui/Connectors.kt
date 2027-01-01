package app.pluto.mobile.ui

// Settings → Agents, search and tools: what the chats may read besides themselves. The list and its
// words are the core's (`pluto_core::connectors`); the folders are the computer's, the feeds the web's.

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import app.pluto.core.ConnectorRow
import app.pluto.core.ConnectorSource
import app.pluto.mobile.LocalModel
import app.pluto.mobile.Sheet

@Composable
fun ConnectorsGroup() {
    val model = LocalModel.current
    val core = model.core
    val hasConnectors = remember(model.revision) { core.hasConnectors() }
    LaunchedEffect(hasConnectors) { core.lookAtConnectors() }
    if (!hasConnectors) return
    val view = remember(model.revision) { core.connectors() }
    // A reconnection forgets them.
    LaunchedEffect(view.isToAsk) { if (view.isToAsk) core.lookAtConnectors() }
    GroupLabel("What chats may read")
    Group {
        val connectors = view.connectors
        val unknown = view.unknown
        when {
            unknown != null -> SetRow("file-text", "Unknown", detail = unknown)
            connectors == null -> SetRow("file-text", "Looking…")
            else -> for (one in connectors) {
                SetRow(
                    one.icon,
                    one.name,
                    when {
                        !one.isConnected -> "Connect"
                        one.isInTrouble -> "Cannot be read"
                        else -> "Connected"
                    },
                    detail = (if (one.isMany) namesOf(one.sources) else one.says).ifEmpty { null },
                ) { model.nav.openSheet(Sheet.Connector(one.id)) }
            }
        }
    }
}

/** The first of them, since there may be thirty. */
private fun namesOf(sources: List<ConnectorSource>): String {
    val more = sources.size - 3
    return sources.take(3).joinToString { it.name } + if (more > 0) ", and $more more" else ""
}

@Composable
private fun connector(id: String): ConnectorRow? {
    val model = LocalModel.current
    return remember(model.revision, id) { model.core.connectors().connectors?.find { it.id == id } }
}

@Composable
fun connectorTitle(id: String): String = connector(id)?.name.orEmpty()

@Composable
fun ConnectorSheet(id: String) {
    val model = LocalModel.current
    val core = model.core
    val one = connector(id) ?: return
    val place = one.place
    if (place != null) {
        Group { SetRow(one.icon, one.says, detail = place) }
        one.failure?.let { SheetError(it) }
        SheetNote(
            if (one.placeLabel.isEmpty()) {
                "Once disconnected, no chat asks it for anything any more."
            } else {
                "Once disconnected, the server forgets what it had written down of what is there. Nothing changes in the folder."
            },
        )
        SheetActions {
            Btn(
                if (one.isChanging) "Waiting…" else "Disconnect",
                Modifier.weight(1f),
                tone = Tone.Danger,
                enabled = !one.isChanging,
            ) { core.disconnectConnector(id) }
        }
        return
    }
    if (one.placeLabel.isEmpty()) {
        SheetNote(one.about)
        one.failure?.let { SheetError(it) }
        SheetActions {
            Btn(
                if (one.isChanging) "Waiting…" else "Connect",
                Modifier.weight(1f),
                tone = Tone.Primary,
                enabled = one.onlyPlace != null && !one.isChanging,
            ) { one.onlyPlace?.let { core.connectConnector(id, it) } }
        }
        return
    }
    var written by rememberSaveable { mutableStateOf("") }
    // One more was added: the next is written from nothing.
    var count by rememberSaveable { mutableStateOf(one.sources.size) }
    LaunchedEffect(one.sources.size) {
        if (one.sources.size > count) written = ""
        count = one.sources.size
    }
    SheetNote(one.about)
    if (one.sources.isNotEmpty()) {
        Group {
            for (source in one.sources) {
                SetRow(
                    one.icon,
                    source.name,
                    if (source.isLeaving) "Waiting…" else "Disconnect",
                    detail = "${source.says} · ${source.place}",
                    chevron = false,
                    enabled = !one.isChanging,
                ) { core.removeConnectorSource(id, source.place) }
            }
        }
    }
    if (one.suggested.isNotEmpty()) {
        Group {
            for (path in one.suggested) {
                val name = path.trimEnd('/', '\\').substringAfterLast('/').substringAfterLast('\\')
                SetRow("folder", name.ifEmpty { path }, detail = path, enabled = !one.isChanging) {
                    core.connectConnector(id, path)
                }
            }
        }
    }
    val connect = { if (written.isNotBlank()) core.connectConnector(id, written) }
    Box(Modifier.padding(horizontal = 20.dp, vertical = 12.dp)) {
        Inbox(
            written,
            { written = it },
            mono = true,
            hint = one.placeHint,
            keyboard = KeyboardOptions(
                capitalization = KeyboardCapitalization.None,
                autoCorrectEnabled = false,
                imeAction = ImeAction.Done,
            ),
            onDone = connect,
        )
    }
    one.failure?.let { SheetError(it) }
    SheetNote("${one.placeLabel}. ${one.whereabouts}")
    SheetActions {
        Btn(
            if (one.isChanging) "Waiting…" else "Connect",
            Modifier.weight(1f),
            tone = Tone.Primary,
            enabled = written.isNotBlank() && !one.isChanging,
            onClick = connect,
        )
    }
}
