package app.pluto.mobile.ui

// Alerts (Settings → Alerts): the application of the phone that receives them
// for Pluto, a test, what came of those of the last days, and what stands in the
// way. The core says what became of each (frozen/crates/pluto-ffi/src/alerts.rs).

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import app.pluto.core.AlertsView
import app.pluto.mobile.AndroidPushApps
import app.pluto.mobile.LocalModel
import app.pluto.mobile.Notifications
import app.pluto.mobile.Page
import app.pluto.mobile.PushApp
import app.pluto.mobile.PushState

@Composable
fun AlertsPage() {
    val model = LocalModel.current
    val core = model.core
    val context = LocalContext.current
    val view = remember(model.revision) { core.alertsView() }
    val push = model.pushState
    // Read again when the page shows: one may have been installed meanwhile.
    var installed by remember { mutableStateOf<List<PushApp>?>(null) }
    LaunchedEffect(model.revision) {
        model.work { installed = AndroidPushApps(context.applicationContext).installed() }
    }
    LaunchedEffect(Unit) { core.refreshAlerts() }
    var wanted by remember { mutableStateOf<PushApp?>(null) }
    val start = rememberAllowed {
        val (app, key) = wanted to core.alertsView().serverKey
        if (app != null && key != null) model.work { model.push.start(app, key) }
    }
    PageFrame("Alerts") {
        GroupLabel("Received by")
        Group {
            val app = push.app
            if (app != null) {
                SetToggle("bell", app.name, true, detail = statusOf(view, push)) { model.work { model.push.stop() } }
                if (!remember(model.revision) { Notifications.canPost(context) }) {
                    SetRow("bell-off", "Android hides Pluto's notifications", detail = "Allow them and their “Threads” category, or no alert shows", danger = true) {
                        Notifications.openSettings(context)
                    }
                }
                if (!remember(model.revision, app) { Notifications.unrestricted(context, app.id) }) {
                    SetRow("battery", "Battery limits", detail = "Let ${app.name} run without them, or Android may stop it while the phone sleeps") {
                        Notifications.openAppPage(context, app.id)
                    }
                }
            } else {
                for (choice in installed.orEmpty()) {
                    SetToggle("bell", choice.name, false, enabled = view.serverKey != null, detail = offDetail(view)) {
                        wanted = choice
                        start()
                    }
                }
                if (installed?.isEmpty() == true) {
                    SetRow("bell-off", "No push app on this phone", detail = "Install ntfy or Sunup, from F-Droid for example, then come back here")
                }
            }
        }
        (push.problem ?: view.problem)?.let { PageNote(it) }
        PageNote("The push app wakes Pluto for each alert. Its service carries them without reading them: the server encrypts them for this phone.")
        PageNote("An answer from a notification needs this phone to reach the computer. When it cannot, a notification says that nothing was sent.")
        PageNote("On the locked screen Pluto says only that an agent needs you, when Android is set to hide sensitive content there.")
        if (view.registered) {
            GroupLabel("Do they arrive?")
            Group {
                SetRow("send", "Send a test", detail = view.test, chevron = false, enabled = view.online && !view.testing) { core.testAlert() }
                view.week?.let { SetRow("calendar", "The last 7 days", detail = listOfNotNull(it, view.delays).joinToString("\n")) }
            }
        }
        if (view.alerts.isNotEmpty()) {
            GroupLabel("Last alerts")
            Group {
                for (alert in view.alerts) {
                    val thread = alert.threadId
                    SetRow(
                        null,
                        alert.title,
                        detail = "${alert.detail} · ${alert.outcome}",
                        danger = alert.lost,
                        chevron = thread != null || alert.opensBot,
                        onClick = when {
                            thread != null -> ({ model.nav.openPage(Page.Thread(thread)) })
                            alert.opensBot -> ({ model.nav.openBot() })
                            else -> null
                        },
                    )
                }
            }
        }
    }
}

private fun statusOf(view: AlertsView, push: PushState): String = when {
    !push.answered -> "Waiting for its answer"
    view.registered -> "On: the server alerts this phone"
    !view.online -> "On once this phone reaches the computer"
    else -> "The server does not alert this phone yet"
}

private fun offDetail(view: AlertsView): String = when {
    !view.online -> "Connect to the computer first"
    !view.supported -> "The server on the computer is too old: update it first"
    else -> "Off"
}
