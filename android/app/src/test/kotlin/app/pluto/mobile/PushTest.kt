package app.pluto.mobile

import app.pluto.core.PushShown
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.IOException

class PushTest {
    private val ntfy = PushApp("ntfy", "ntfy")
    private val sunup = PushApp("sunup", "Sunup")

    private inner class Phone : PushApps, PushStore, PushCore {
        var installed = listOf(ntfy, sunup)
        // What was sent to the other applications, and told to the core.
        val sent = mutableListOf<String>()
        val told = mutableListOf<String>()
        val tokens = mutableListOf<String>()
        var kept: String? = null
        var full = false
        var state = PushState()

        override fun installed() = installed
        override fun register(app: String, token: String, serverKey: String) {
            tokens += token
            sent += "register $app $serverKey"
        }
        override fun unregister(app: String, token: String) {
            sent += "unregister $app"
        }
        override fun acknowledge(app: String, token: String, message: String) {
            sent += "acknowledge $message"
        }
        override fun load() = kept?.let(Registration::read)
        override fun save(registration: Registration?) {
            if (full) throw IOException("no room")
            kept = registration?.text()
        }
        override fun endpoint(url: String, keys: PushKeys) {
            told += "endpoint $url"
        }
        override fun hasEndpoint() = told.lastOrNull()?.startsWith("endpoint") == true
        override fun refused(why: String) {
            told += "refused $why"
        }
        override fun stopped(why: String?) {
            told += "stopped $why"
        }
        override fun came(text: String): PushShown = PushShown.Nothing.also { told += "came $text" }

        fun push() = Push(this, this, this) { state = it }
    }

    @Test
    fun anAddressIsAskedThenKeptForTheNextStart() {
        val phone = Phone()
        val push = phone.push()
        push.start(ntfy, "key")
        assertEquals(PushState(ntfy), phone.state)
        push.gaveEndpoint("of another", "https://push/x", "1")
        assertTrue(phone.told.isEmpty())
        push.gaveEndpoint(phone.tokens[0], "https://push/a", "1")
        assertEquals(PushState(ntfy, answered = true), phone.state)
        // Started again, it asks under the same name.
        phone.state = PushState()
        phone.push().renew()
        assertEquals(PushState(ntfy, answered = true), phone.state)
        assertEquals(phone.tokens[0], phone.tokens[1])
        assertEquals(listOf("register ntfy key", "acknowledge 1", "register ntfy key"), phone.sent)
        assertEquals(listOf("endpoint https://push/a"), phone.told)
    }

    @Test
    fun aMessageThatDoesNotOpenIsNoAlert() {
        val phone = Phone()
        val push = phone.push()
        push.start(ntfy, "key")
        push.gaveMessage(phone.tokens[0], byteArrayOf(1, 2, 3), "7")
        push.gaveMessage(phone.tokens[0], null, null)
        push.gaveMessage(null, ByteArray(200), "8")
        assertEquals("acknowledge 7", phone.sent.last())
        assertTrue(phone.told.isEmpty())
    }

    @Test
    fun aRefusalSaysWhyAndIsAskedAgainUnderAnotherName() {
        val phone = Phone()
        val push = phone.push()
        push.start(ntfy, "key")
        push.failed(phone.tokens[0], "ACTION_REQUIRED")
        assertTrue(phone.state.problem!!.startsWith("ntfy needs something"))
        push.renew()
        assertNull(phone.state.problem)
        assertNotEquals(phone.tokens[0], phone.tokens[1])
        push.gaveEndpoint(phone.tokens[1], "https://push/a", null)
        push.failed(phone.tokens[1], "NETWORK")
        assertNull(phone.state.problem)
        // Refused later, it says so and keeps the address that it has.
        push.renew()
        push.failed(phone.tokens[2], "NETWORK")
        assertEquals(1, phone.told.count { it.startsWith("refused") })
        push.renew()
        push.failed(phone.tokens[3], "ACTION_REQUIRED")
        assertEquals(2, phone.told.count { it.startsWith("refused") })
        assertTrue(phone.state.problem!!.startsWith("ntfy needs something"))
        assertTrue(phone.state.answered)
        push.renew()
        assertEquals(phone.tokens[1], phone.tokens[4])
    }

    @Test
    fun keysThatAreLostStopTheAlertsAndSaySo() {
        val phone = Phone()
        val push = phone.push()
        push.start(ntfy, "key")
        push.gaveEndpoint(phone.tokens[0], "https://push/a", null)
        phone.kept = null
        val again = phone.push()
        again.renew()
        assertTrue(phone.told.last().startsWith("stopped The keys of the alerts are lost"))
        assertNotNull(phone.state.problem)
        again.renew()
        assertEquals(2, phone.told.size)
    }

    @Test
    fun anApplicationThatStopsOrGoesIsSaid() {
        val phone = Phone()
        val push = phone.push()
        push.start(ntfy, "key")
        push.unregistered(phone.tokens[0], null)
        assertNull(phone.state.app)
        assertTrue(phone.told.single().startsWith("stopped ntfy stopped receiving"))

        push.start(ntfy, "key")
        push.unregistered(phone.tokens[1], "sunup")
        assertEquals(PushState(sunup), phone.state)
        phone.installed = emptyList()
        push.renew()
        assertNotNull(phone.state.problem)
        assertNull(phone.push().run { phone.state.app })
    }

    @Test
    fun itIsLeftForAnotherOrForNone() {
        val phone = Phone()
        val push = phone.push()
        push.start(ntfy, "key")
        push.start(sunup, "key")
        push.stop()
        push.stop()
        push.renew()
        assertEquals(
            listOf("register ntfy key", "unregister ntfy", "register sunup key", "unregister sunup"),
            phone.sent,
        )
        assertEquals(listOf("stopped null"), phone.told)
    }

    @Test
    fun nothingIsAskedWithKeysThatCannotBeKept() {
        val phone = Phone().apply { full = true }
        phone.push().start(ntfy, "key")
        assertTrue(phone.sent.isEmpty())
        assertTrue(phone.state.problem!!.contains("no room"))
    }

    @Test
    fun aDamagedFileIsNoRegistration() {
        assertNull(Registration.read(""))
        assertNull(Registration.read(List(9) { "1" }.joinToString("\n")))
    }
}
