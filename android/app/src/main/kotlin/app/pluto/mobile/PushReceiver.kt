package app.pluto.mobile

// How Android carries what `Push` says and hears: broadcasts between Pluto and
// the application that receives for it.

import android.app.BroadcastOptions
import android.app.PendingIntent
import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Binder
import android.os.Build
import android.os.IBinder
import java.io.File

private const val DISTRIBUTOR = "org.unifiedpush.android.distributor"
private const val CONNECTOR = "org.unifiedpush.android.connector"

// Any application may send these: `Push` hears only those that know its token,
// and opens only what the server encrypted.
class PushReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val action = intent.action?.removePrefix("$CONNECTOR.") ?: return
        val model = (context.applicationContext as PlutoApplication).model
        val token = intent.getStringExtra("token")
        val message = intent.getStringExtra("id")
        val pending = goAsync()
        model.work {
            try {
                when (action) {
                    "MESSAGE" -> {
                        val shown = model.push.gaveMessage(token, intent.getByteArrayExtra("bytesMessage"), message)
                        Notifications.show(context, shown)
                    }
                    "NEW_ENDPOINT" -> model.push.gaveEndpoint(token, intent.getStringExtra("endpoint"), message)
                    "REGISTRATION_FAILED" -> model.push.failed(token, intent.getStringExtra("reason"))
                    "UNREGISTERED" -> model.push.unregistered(token, intent.getStringExtra("useDistributor"))
                    // The push service is down for a while: the server says so, and sends again.
                    "TEMP_UNAVAILABLE" -> {}
                }
            } finally {
                pending.finish()
            }
        }
    }
}

// The application that receives binds to it for a moment, so that Android lets
// Pluto work while it hears a message. It does nothing.
class RaisedService : Service() {
    override fun onBind(intent: Intent?): IBinder = Binder()
}

class AndroidPushApps(private val context: Context) : PushApps {
    override fun installed(): List<PushApp> {
        val packages = context.packageManager
        val asked = Intent("$DISTRIBUTOR.REGISTER")
        val found = if (Build.VERSION.SDK_INT >= 33) {
            packages.queryBroadcastReceivers(asked, PackageManager.ResolveInfoFlags.of(0))
        } else {
            packages.queryBroadcastReceivers(asked, 0)
        }
        return found
            .map { it.activityInfo.applicationInfo }
            .distinctBy { it.packageName }
            .map { PushApp(it.packageName, it.loadLabel(packages).toString()) }
            .sortedBy { it.name }
    }

    override fun register(app: String, token: String, serverKey: String) =
        send(app, "REGISTER") { putExtra("token", token).putExtra("vapid", serverKey).putExtra("message", "Alerts") }

    override fun unregister(app: String, token: String) = send(app, "UNREGISTER") { putExtra("token", token) }

    override fun acknowledge(app: String, token: String, message: String) =
        send(app, "MESSAGE_ACK") { putExtra("token", token).putExtra("id", message) }

    private fun send(app: String, action: String, fill: Intent.() -> Intent) {
        val intent = Intent("$DISTRIBUTOR.$action").setPackage(app).fill()
        // The application is told who asks: by Android from version 14, by an
        // intent that does nothing before.
        if (Build.VERSION.SDK_INT >= 34) {
            val options = BroadcastOptions.makeBasic().setShareIdentityEnabled(true).toBundle()
            context.sendBroadcast(intent, null, options)
        } else {
            val nothing = Intent().setPackage("org.unifiedpush.dummy_app")
            intent.putExtra("pi", PendingIntent.getBroadcast(context, 0, nothing, PendingIntent.FLAG_IMMUTABLE))
            context.sendBroadcast(intent)
        }
    }
}

// The registration in the app's private files, closed by the Keystore.
class PushFile(context: Context) : PushStore {
    private val file = File(context.filesDir, "push")
    private val seal = Seal("pluto-push")

    override fun load(): Registration? =
        runCatching { seal.open(file.readLines())?.let(Registration::read) }.getOrNull()

    override fun save(registration: Registration?) {
        replaceText(file, registration?.let { seal.close(it.text()) } ?: "")
    }
}
