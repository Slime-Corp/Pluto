package app.pluto.mobile.ui

// The moment of a recording that an answer cites: what is said around it, the cited sentences
// marked, and a short part of its sound, which nothing plays unless the owner asks.

import android.content.Context
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioManager
import android.media.MediaDataSource
import android.media.MediaPlayer
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LifecycleEventEffect
import app.pluto.core.MomentLine
import app.pluto.core.RecordingMoment
import app.pluto.mobile.LocalModel

@Composable
fun MomentSheet(moment: RecordingMoment) {
    val core = LocalModel.current.core
    val context = LocalContext.current
    val player = remember(moment) {
        ExcerptPlayer(context, moment.sound) { core.toast("This sound cannot be played") }
    }
    DisposableEffect(player) { onDispose { player.stop() } }
    LifecycleEventEffect(Lifecycle.Event.ON_STOP) { player.stop() }
    if (moment.lines.isEmpty()) {
        SheetNote("What is said there was not written down yet. Its sound can be heard.")
    }
    for (line in moment.lines) MomentRow(line)
    Row(Modifier.fillMaxWidth().padding(horizontal = 24.dp, vertical = 12.dp)) {
        if (player.plays) Btn("Stop", height = 48.dp) { player.stop() }
        else Btn("Listen", height = 48.dp) { player.start() }
    }
}

// "12:34  What was said", marked where the answer cites it.
@Composable
private fun MomentRow(line: MomentLine) {
    val shape = RoundedCornerShape(10.dp)
    val marked = if (line.cited) Modifier.clip(shape).background(P.input) else Modifier
    Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp).then(marked).padding(horizontal = 8.dp, vertical = 6.dp)) {
        T(line.at, 13f, P.muted, modifier = Modifier.width(60.dp).padding(top = 2.dp))
        T(line.text, 15f, if (line.cited) P.text else P.muted2, if (line.cited) FontWeight.Medium else FontWeight.Normal)
    }
}

// Plays a short sound once, with the system's player, while no other app needs to be heard.
private class ExcerptPlayer(context: Context, private val sound: ByteArray, private val failed: () -> Unit) {
    var plays by mutableStateOf(false)
        private set
    private var player: MediaPlayer? = null
    private val audio = context.getSystemService(AudioManager::class.java)
    private val speech = AudioAttributes.Builder()
        .setUsage(AudioAttributes.USAGE_MEDIA)
        .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
        .build()
    private val focus = AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN_TRANSIENT)
        .setAudioAttributes(speech)
        .setOnAudioFocusChangeListener { change -> if (change < 0) stop() }
        .build()

    fun start() {
        stop()
        val next = MediaPlayer()
        // A call, say, that nothing may cover.
        if (audio.requestAudioFocus(focus) != AudioManager.AUDIOFOCUS_REQUEST_GRANTED) {
            next.release()
            return failed()
        }
        player = next
        plays = true
        next.setAudioAttributes(speech)
        next.setOnPreparedListener { it.start() }
        next.setOnCompletionListener { stop() }
        next.setOnErrorListener { _, _, _ ->
            stop()
            failed()
            true
        }
        runCatching {
            next.setDataSource(Bytes(sound))
            next.prepareAsync()
        }.onFailure {
            stop()
            failed()
        }
    }

    fun stop() {
        player?.release() ?: return
        player = null
        plays = false
        audio.abandonAudioFocusRequest(focus)
    }
}

private class Bytes(private val bytes: ByteArray) : MediaDataSource() {
    override fun getSize() = bytes.size.toLong()

    override fun readAt(position: Long, buffer: ByteArray, offset: Int, size: Int): Int {
        if (position >= bytes.size) return -1
        val count = minOf(size.toLong(), bytes.size - position).toInt()
        bytes.copyInto(buffer, offset, position.toInt(), position.toInt() + count)
        return count
    }

    override fun close() {}
}
