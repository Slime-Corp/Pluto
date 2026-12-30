package app.pluto.mobile.ui

// The Bot's face, a small moon with two eyes, as the desktop paints it (`bot/face.rs`). It stands
// still: nothing is drawn again for it at rest.

import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathOperation
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.pluto.core.BotFace
import app.pluto.core.BotMood
import kotlin.math.cos
import kotlin.math.sin
import kotlin.math.sqrt

// The drawing is 24 units wide.
private const val UNITS = 24f
private const val BALL = 10.5f
private val MIDDLE = Offset(12f, 12f)

// The craters: where, and how wide.
private val PITS = listOf(Offset(17.9f, 18f) to 1.3f, Offset(14.6f, 4.6f) to 1.2f, Offset(5.2f, 15.2f) to .9f)

// The left corner of each eye, their size, and what they grow and shrink from.
private val EYES = listOf(Offset(7.7f, 10.2f), Offset(13.8f, 10.2f))
private val EYE = Size(2.5f, 4.8f)
private val BETWEEN = Offset(12f, 12.6f)

// The shade lies between the ball's edge and a wider circle, towards its lower right.
private const val WIDER = 13.4f
private const val DOWN = 53.8f / 180f * Math.PI.toFloat()

// How the eyes are held: how far from their place, and how large.
private class Pose(val moved: Offset, val wide: Float, val high: Float)

private fun pose(mood: BotMood) = when (mood) {
    BotMood.WATCH -> Pose(Offset.Zero, 1f, 1f)
    BotMood.TELL -> Pose(Offset.Zero, 1.14f, 1.14f)
    BotMood.SLEEP -> Pose(Offset(0f, 1.2f), 1f, .26f)
    BotMood.THINK -> Pose(Offset(1.8f, -2.4f), 1f, 1f)
}

fun rgb(color: UInt) = Color(0xFF000000 or color.toLong())

/** The face, `size` square, over `ground`. It says nothing to a screen reader: words stand beside it. */
@Composable
fun BotFaceView(face: BotFace, size: Dp, ground: Color, modifier: Modifier = Modifier) {
    Spacer(
        modifier.size(size).drawWithCache {
            val unit = this.size.width / UNITS
            fun circle(middle: Offset, radius: Float) = Path().apply { addOval(Rect(middle * unit, radius * unit)) }
            val away = sqrt(WIDER * WIDER - BALL * BALL)
            val other = MIDDLE - Offset(cos(DOWN), sin(DOWN)) * away
            val dusk = Path.combine(PathOperation.Difference, circle(MIDDLE, BALL), circle(other, WIDER))
            val full = rgb(face.ball)
            val ball = if (face.mood == BotMood.SLEEP) lerp(ground, full, .58f) else full
            val edge = Stroke(maxOf(.7f * unit, 1.dp.toPx()))
            val shade = Color.Black.copy(alpha = if (face.dark) .24f else .1f)
            val pit = Color.Black.copy(alpha = if (face.dark) .28f else .13f)
            val held = pose(face.mood)
            val eye = Size(EYE.width * held.wide * unit, EYE.height * held.high * unit)
            val round = CornerRadius(minOf(eye.width, eye.height) / 2f)
            onDrawBehind {
                drawCircle(ball, BALL * unit, MIDDLE * unit)
                if (face.dark) drawCircle(Color.White.copy(alpha = .24f), BALL * unit, MIDDLE * unit, style = edge)
                drawPath(dusk, shade)
                for ((at, radius) in PITS) drawCircle(pit, radius * unit, at * unit)
                for (corner in EYES) {
                    val from = corner - BETWEEN
                    val at = BETWEEN + held.moved + Offset(from.x * held.wide, from.y * held.high)
                    drawRoundRect(rgb(face.eyes), at * unit, eye, round)
                }
            }
        },
    )
}
