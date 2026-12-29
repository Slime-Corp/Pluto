package app.pluto.mobile

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Test
import java.util.Base64

class PushKeysTest {
    private fun bytes(text: String) = Base64.getUrlDecoder().decode(text)

    // RFC 8291's example, appendix A.
    private val keys = PushKeys(
        secret = bytes("q1dXpw3UpT5VOmu_cf_v6ih07Aems3njxI-JWgLcM94"),
        point = bytes("BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4"),
        auth = bytes("BTBZMqHH6r4Tts7J_aSIgg"),
    )
    private val message = bytes(
        "DGv6ra1nlYgDCS1FRnbzlwAAEABBBP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27mlmlMoZIIgDll6e3vCYLocInmYWAmS6Tlz" +
            "AC8wEqKK6PBru3jl7A_yl95bQpu6cVPTpK4Mqgkf1CXztLVBSt2Ks3oZwbuwXPXLWyouBWLVWGNWQexSgSxsj_Qulcy4a-fN",
    )

    @Test
    fun theExampleOfTheStandardOpens() {
        assertEquals("When I grow up, I want to be a watermelon", keys.open(message))
    }

    @Test
    fun aMessageThatWasChangedOrCutDoesNot() {
        for (at in message.indices) {
            val changed = message.copyOf().also { it[at] = (it[at].toInt() xor 1).toByte() }
            // The record's length alone may be longer than it needs to be.
            if (at !in 16..19) assertNull("byte $at", keys.open(changed))
        }
        for (length in message.indices) assertNull("$length bytes", keys.open(message.copyOf(length)))
        assertNull(PushKeys.make().open(message))
    }

    @Test
    fun aPhoneHasKeysOfItsOwn() {
        val (one, other) = List(2) { PushKeys.make() }
        assertNotEquals(one.p256dh, other.p256dh)
        assertEquals(listOf(32, 65, 16), listOf(one.secret.size, one.point.size, one.auth.size))
        assertEquals(87, one.p256dh.length)
    }
}
