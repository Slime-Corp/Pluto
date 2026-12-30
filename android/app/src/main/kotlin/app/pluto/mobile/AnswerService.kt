package app.pluto.mobile

// An answer given from a notification: it goes to the server at once, over a
// connection of its own when Pluto is not on screen. A short service keeps the
// app alive meanwhile. What cannot leave within WAIT is not sent later, when
// what it answers may have changed: a notification says it.

import android.app.KeyguardManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import androidx.core.app.NotificationCompat
import androidx.core.app.RemoteInput
import androidx.core.app.ServiceCompat
import app.pluto.core.AlertAnswer
import app.pluto.core.AlertNotice

class AnswerService : Service() {
    private val main = Handler(Looper.getMainLooper())
    private val waiting = mutableSetOf<ULong>()

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        // Android wants it at each start, whatever comes next.
        ServiceCompat.startForeground(
            this,
            ID,
            NotificationCompat.Builder(this, Notifications.CONNECTION)
                .setSmallIcon(R.drawable.ic_stat_pluto)
                .setContentTitle("Sending your answer")
                .setPriority(NotificationCompat.PRIORITY_MIN)
                .build(),
            if (Build.VERSION.SDK_INT >= 34) ServiceInfo.FOREGROUND_SERVICE_TYPE_SHORT_SERVICE else 0,
        )
        val answer = intent?.let(::answerOf)
        if (answer == null) {
            stopWhenDone()
            return START_NOT_STICKY
        }
        val model = (application as PlutoApplication).model
        model.answers = this
        // From Android 12 on, the system asks to unlock before it starts this.
        if (getSystemService(KeyguardManager::class.java).isDeviceLocked) {
            waiting += answer.id
            model.core.refuseLockedAnswer(answer)
            return START_NOT_STICKY
        }
        model.network.need(Need.Answer, true)
        // The connection that the app left behind may be dead without knowing it.
        if (!model.onScreen && waiting.isEmpty()) {
            model.secret.load()?.let { (server, token) -> model.core.connect(server, token, true) }
        }
        waiting += answer.id
        if (!model.core.isAnswerReplaced(answer)) Notifications.sending(this, answer)
        model.core.answerAlert(answer)
        main.postDelayed({ if (answer.id in waiting) model.core.giveUpAnswer(answer.id) }, WAIT)
        return START_NOT_STICKY
    }

    // The core is done with the answer to the alert `id`.
    fun ended(id: ULong) {
        waiting -= id
        stopWhenDone()
    }

    private fun stopWhenDone() {
        if (waiting.isEmpty()) stopSelf()
    }

    override fun onTimeout(startId: Int) = stopSelf()

    override fun onDestroy() {
        val model = (application as PlutoApplication).model
        if (model.answers === this) model.answers = null
        model.network.need(Need.Answer, false)
        super.onDestroy()
    }

    companion object {
        private const val ID = 2
        private const val WAIT = 20_000L
        private const val ALERT = "app.pluto.mobile.alert"
        private const val PLACE = "app.pluto.mobile.place"
        private const val TITLE = "app.pluto.mobile.title"
        private const val TEXT = "text"
        private const val APPROVE = "approve"
        private const val DECLINE = "decline"
        // A typed answer, and one that declines too.
        private const val REPLY = "reply"
        private const val INSTEAD = "instead"

        // The buttons of an alert's notification. Android asks to unlock first.
        fun actions(context: Context, notice: AlertNotice): List<NotificationCompat.Action> = buildList {
            if (notice.approve && Notifications.showsFolded(context, notice)) add(action(context, notice, APPROVE, "Approve", null))
            if (notice.decline) add(action(context, notice, DECLINE, "Decline", null))
            notice.reply?.let { hint ->
                val input = RemoteInput.Builder(TEXT).setLabel(hint).build()
                add(action(context, notice, if (notice.replyDeclines) INSTEAD else REPLY, "Reply", input))
            }
        }

        private fun action(
            context: Context,
            notice: AlertNotice,
            kind: String,
            label: String,
            input: RemoteInput?,
        ): NotificationCompat.Action {
            val intent = Intent(context, AnswerService::class.java)
                .setAction(kind)
                // Two alerts of one thread are two intents for Android: the button of an older
                // notification never answers for the newer.
                .setData(Uri.parse("pluto:alert/${notice.id}"))
                .putExtra(ALERT, notice.id.toLong())
                .putExtra(PLACE, notice.place)
                .putExtra(Notifications.THREAD, notice.threadId)
                .putExtra(TITLE, notice.title)
            // Android writes the typed text in it.
            val written = when {
                input == null -> PendingIntent.FLAG_IMMUTABLE
                Build.VERSION.SDK_INT >= 31 -> PendingIntent.FLAG_MUTABLE
                else -> 0
            }
            val pending = PendingIntent.getForegroundService(
                context,
                Notifications.idOf(notice.place),
                intent,
                PendingIntent.FLAG_UPDATE_CURRENT or written,
            )
            return NotificationCompat.Action.Builder(0, label, pending)
                .setAuthenticationRequired(true)
                .setAllowGeneratedReplies(false)
                .apply { if (input != null) addRemoteInput(input) }
                .build()
        }

        private fun answerOf(intent: Intent): AlertAnswer? {
            val text = RemoteInput.getResultsFromIntent(intent)?.getCharSequence(TEXT)?.toString()?.trim()
            val approve = when (intent.action) {
                APPROVE -> true
                DECLINE, INSTEAD -> false
                REPLY -> null
                else -> return null
            }
            if (text.isNullOrEmpty() && intent.action in listOf(REPLY, INSTEAD)) return null
            return AlertAnswer(
                id = intent.getLongExtra(ALERT, 0).toULong(),
                place = intent.getStringExtra(PLACE),
                threadId = intent.getStringExtra(Notifications.THREAD),
                title = intent.getStringExtra(TITLE).orEmpty(),
                approve = approve,
                text = text,
            )
        }
    }
}
