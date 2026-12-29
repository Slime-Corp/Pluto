package app.pluto.mobile

// Stands for ntfy or Sunup in the emulator: it registers with
// scripts/fake-push-service.mjs, on the computer, which wakes it (`PULL`, by
// adb) for each message. It keeps no connection. In debug builds alone.

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import java.util.Base64
import kotlin.concurrent.thread

class FakePushApp : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val token = intent.getStringExtra("token") ?: return
        val pending = goAsync()
        thread {
            try {
                when (intent.action?.substringAfterLast('.')) {
                    "REGISTER" -> answer(context, "NEW_ENDPOINT", token) {
                        putExtra("endpoint", ask("register/$token?vapid=${intent.getStringExtra("vapid")}")).putExtra("id", "endpoint")
                    }
                    "UNREGISTER" -> {
                        ask("unregister/$token")
                        answer(context, "UNREGISTERED", token) { this }
                    }
                    "MESSAGE_ACK" -> ask("acknowledged/$token/${intent.getStringExtra("id")}")
                    // A line for each message: its number, then its bytes.
                    "PULL" -> for (line in ask("pull/$token").lines().filter(String::isNotBlank)) {
                        val (id, bytes) = line.split(' ')
                        answer(context, "MESSAGE", token) {
                            putExtra("bytesMessage", Base64.getDecoder().decode(bytes)).putExtra("id", id)
                        }
                    }
                }
            } catch (_: IOException) {
                if (intent.action?.endsWith("REGISTER") == true) {
                    answer(context, "REGISTRATION_FAILED", token) { putExtra("reason", "NETWORK") }
                }
            } finally {
                pending.finish()
            }
        }
    }

    private fun answer(context: Context, action: String, token: String, fill: Intent.() -> Intent) = context.sendBroadcast(
        Intent("org.unifiedpush.android.connector.$action").setPackage(context.packageName).putExtra("token", token).fill(),
    )

    // The computer's loopback, from the emulator.
    private fun ask(path: String): String {
        val connection = URL("http://10.0.2.2:$PORT/phone/$path").openConnection() as HttpURLConnection
        return try {
            connection.inputStream.bufferedReader().readText()
        } finally {
            connection.disconnect()
        }
    }

    private companion object {
        const val PORT = 3998
    }
}
