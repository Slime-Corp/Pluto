package app.pluto.mobile

// The notifications of the threads, one for each at most. Either the server
// pushes them (the core's `alerts.rs`), and some can be answered there; or,
// without a push service, the core hears of a thread that finishes, fails or
// needs the user (`notices.rs`) while `ConnectionService` keeps the process,
// and so the connection, alive.

import android.Manifest
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.PowerManager
import android.provider.Settings
import android.text.TextPaint
import android.util.TypedValue
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import app.pluto.core.AlertAnswer
import app.pluto.core.AlertNotice
import app.pluto.core.AnswerEnd
import app.pluto.core.PushShown
import app.pluto.core.ThreadNotice

object Notifications {
    const val THREADS = "threads"
    const val CONNECTION = "connection"
    // The intent extra naming the thread a notification opens, and the one that opens the Bot's page, with the
    // place of what it said there.
    const val THREAD = "app.pluto.mobile.thread"
    const val BOT = "app.pluto.mobile.bot"
    // As many as the core remembers (`alerts.rs`).
    private const val MOST = 40
    // What stands beside the text of a folded notification: the icon, the arrow
    // that unfolds it and the edges (Android 14: 140 dp).
    private const val FOLDED_MARGINS = 148

    fun channels(context: Context) {
        val manager = context.getSystemService(NotificationManager::class.java)
        manager.createNotificationChannel(
            NotificationChannel(THREADS, "Threads", NotificationManager.IMPORTANCE_HIGH).apply {
                description = "A thread finished, failed, or needs your answer"
            },
        )
        manager.createNotificationChannel(
            NotificationChannel(CONNECTION, "Connection", NotificationManager.IMPORTANCE_MIN).apply {
                description = "Shown while Pluto stays connected for notifications"
                setShowBadge(false)
            },
        )
    }

    // Whether Pluto may post (Android 13 asks).
    fun allowed(context: Context): Boolean =
        Build.VERSION.SDK_INT < 33 ||
            ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS) ==
            PackageManager.PERMISSION_GRANTED

    // Whether Android shows what is posted of the threads: its owner may have
    // taken the permission back, or closed that channel alone.
    fun canPost(context: Context): Boolean {
        val manager = NotificationManagerCompat.from(context)
        return manager.areNotificationsEnabled() &&
            manager.getNotificationChannelCompat(THREADS)?.importance != NotificationManager.IMPORTANCE_NONE
    }

    // Opens Pluto, on `thread` when given, else on the Bot's page for what it says (`bot`). Each
    // `place` has its own.
    fun open(context: Context, thread: String?, bot: Boolean = false, place: String? = thread): PendingIntent {
        val intent = Intent(context, MainActivity::class.java)
            .addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP)
        if (thread != null) intent.putExtra(THREAD, thread) else if (bot) intent.putExtra(BOT, place)
        return PendingIntent.getActivity(
            context,
            place?.hashCode() ?: 0,
            intent,
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
    }

    // The notification of `place`, a thread or something of the Bot's, or that of what concerns
    // Pluto itself.
    fun idOf(place: String?): Int = (place ?: CONNECTION).hashCode()

    // What a push changes. On a locked screen Android shows `locked` alone,
    // when it is set to hide what is sensitive.
    fun show(context: Context, shown: PushShown) {
        when (shown) {
            is PushShown.Post -> post(context, shown.notice)
            is PushShown.Cancel -> NotificationManagerCompat.from(context).cancel(idOf(shown.place))
            PushShown.Nothing -> {}
        }
    }

    fun post(context: Context, notice: AlertNotice) {
        channels(context)
        val opens = open(context, notice.threadId, notice.bot != null, notice.place)
        val public = builder(context, opens, "Pluto", notice.locked).build()
        val notification = builder(context, opens, notice.title, notice.folded)
            .setSubText(notice.bot)
            .setStyle(NotificationCompat.BigTextStyle().bigText(listOfNotNull(notice.say, notice.text).joinToString("\n")))
            .setCategory(if (notice.attention) NotificationCompat.CATEGORY_REMINDER else NotificationCompat.CATEGORY_STATUS)
            .setVisibility(NotificationCompat.VISIBILITY_PRIVATE)
            .setPublicVersion(public)
        AnswerService.actions(context, notice).forEach(notification::addAction)
        notify(context, idOf(notice.place), notification)
    }

    // Whether the command of `notice` is seen whole while the notification is
    // folded, where Android puts the buttons too: with a large text or on a
    // narrow phone, less holds on its line. The reason may follow and be cut.
    fun showsFolded(context: Context, notice: AlertNotice): Boolean {
        val metrics = context.resources.displayMetrics
        val room = minOf(metrics.widthPixels, metrics.heightPixels) - FOLDED_MARGINS * metrics.density
        val text = TextPaint().apply { textSize = TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_SP, 14f, metrics) }
        return text.measureText(notice.folded.substringBefore(" ↵ ")) <= room
    }

    // The answer is on its way: its notification can be answered no more.
    fun sending(context: Context, answer: AlertAnswer) =
        notify(context, idOf(answer.place), builder(context, opens(context, answer), answer.title, "Sending your answer…").setSilent(true))

    // Where the notification of `answer` leads: only the Bot's has a place without a thread.
    private fun opens(context: Context, answer: AlertAnswer) =
        open(context, answer.threadId, bot = answer.place != null, place = answer.place)

    fun answered(context: Context, end: AnswerEnd) {
        val (answer, error) = end.answer to end.error
        if (error == null) {
            if (!end.replaced) NotificationManagerCompat.from(context).cancel(idOf(answer.place))
        } else {
            // Beside the newer alert of its thread, which waits for its own answer.
            val id = if (end.replaced) "answer ${answer.id}".hashCode() else idOf(answer.place)
            val style = NotificationCompat.BigTextStyle().bigText(error)
            notify(context, id, builder(context, opens(context, answer), answer.title, error).setStyle(style))
        }
    }

    private fun builder(context: Context, opens: PendingIntent, title: String, text: String) =
        NotificationCompat.Builder(context, THREADS)
            .setSmallIcon(R.drawable.ic_stat_pluto)
            .setContentTitle(title)
            .setContentText(text)
            .setPriority(NotificationCompat.PRIORITY_HIGH)
            .setAutoCancel(true)
            .setContentIntent(opens)

    private fun notify(context: Context, id: Int, notification: NotificationCompat.Builder) {
        if (!allowed(context)) return
        val manager = NotificationManagerCompat.from(context)
        makeRoom(manager, id)
        @Suppress("MissingPermission")
        manager.notify(id, notification.build())
    }

    // What was said of the alerts themselves is so no more.
    fun clearAboutAlerts(context: Context) = NotificationManagerCompat.from(context).cancel(idOf(null))

    // Beyond fifty notifications of an app, Android drops the next one without
    // a word: the oldest leaves instead.
    private fun makeRoom(manager: NotificationManagerCompat, id: Int) {
        val others = manager.activeNotifications.filter { it.id != id && !it.isOngoing }
        others.sortedBy { it.postTime }.dropLast(MOST - 1).forEach { manager.cancel(it.id) }
    }

    // One notification per thread, and one for the connection: a newer event
    // replaces the last.
    fun post(context: Context, notices: List<ThreadNotice>) {
        for (notice in notices) {
            val notification = builder(context, open(context, notice.threadId), notice.title, notice.body)
                .setStyle(NotificationCompat.BigTextStyle().bigText(notice.body))
                .setCategory(if (notice.attention) NotificationCompat.CATEGORY_REMINDER else NotificationCompat.CATEGORY_STATUS)
            notify(context, idOf(notice.threadId), notification)
        }
    }

    // Back in Pluto: what it told about is on screen now.
    fun clear(context: Context) {
        NotificationManagerCompat.from(context).cancelAll()
    }

    fun clear(context: Context, places: List<String>) =
        places.forEach { NotificationManagerCompat.from(context).cancel(idOf(it)) }

    // Whether the system lets `app` run without battery limits, which keeps
    // its connection through the phone's sleep.
    fun unrestricted(context: Context, app: String = context.packageName): Boolean =
        context.getSystemService(PowerManager::class.java).isIgnoringBatteryOptimizations(app)

    fun askUnrestricted(context: Context) {
        val intent = Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, Uri.parse("package:${context.packageName}"))
        runCatching { context.startActivity(intent) }
            .onFailure { context.startActivity(Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS)) }
    }

    // Android's page of Pluto's own notifications.
    fun openSettings(context: Context) {
        val intent = Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, context.packageName)
        runCatching { context.startActivity(intent) }
    }

    // Android's page of another application, whose limits only its owner lifts.
    fun openAppPage(context: Context, app: String) {
        runCatching { context.startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:$app"))) }
    }
}
