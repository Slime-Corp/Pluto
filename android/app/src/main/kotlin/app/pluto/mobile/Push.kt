package app.pluto.mobile

// Alerts that arrive while Pluto does not run (docs/rules/phone-alerts.md):
// another application of the phone, such as ntfy or Sunup, keeps the one
// connection to a push service and wakes Pluto for each message (UnifiedPush,
// AND_3.1.0). Pluto asks it for an address, gives that to the server, and opens
// what comes with keys that never leave the phone.
//
// Everything here runs on the model's worker, one call after the other.

import app.pluto.core.PushShown
import java.util.UUID

// An application of the phone that receives for the others.
data class PushApp(val id: String, val name: String)

// What was asked of `app`. It names Pluto by `token`, that nobody else knows.
class Registration(
    val app: PushApp,
    val token: String,
    val serverKey: String,
    val keys: PushKeys,
    // It gave an address.
    val answered: Boolean = false,
) {
    fun with(token: String = this.token, answered: Boolean = this.answered) =
        Registration(app, token, serverKey, keys, answered)

    fun text(): String =
        listOf("1", app.id, app.name, token, serverKey, hex(keys.secret), hex(keys.point), hex(keys.auth), "$answered")
            .joinToString("\n") { it.replace('\n', ' ') }

    companion object {
        // None for a text that is damaged or of another version.
        fun read(text: String): Registration? {
            val lines = text.split('\n')
            if (lines.size != 9 || lines[0] != "1") return null
            val (secret, point, auth) = lines.subList(5, 8).map { unhex(it) ?: return null }
            return Registration(PushApp(lines[1], lines[2]), lines[3], lines[4], PushKeys(secret, point, auth), lines[8] == "true")
        }
    }
}

// What shows of it: the application asked, if one was, and what stands in the way.
data class PushState(val app: PushApp? = null, val answered: Boolean = false, val problem: String? = null)

// The applications that receive, as Android reaches them.
interface PushApps {
    fun installed(): List<PushApp>
    fun register(app: String, token: String, serverKey: String)
    fun unregister(app: String, token: String)
    fun acknowledge(app: String, token: String, message: String)
}

// Where the registration is kept; none forgets it. Saving fails with an exception.
interface PushStore {
    fun load(): Registration?
    fun save(registration: Registration?)
}

// What the core does of it (`alerts.rs`).
interface PushCore {
    fun endpoint(url: String, keys: PushKeys)
    // The core believes that this phone has an address.
    fun hasEndpoint(): Boolean
    // The application refuses, for `why`.
    fun refused(why: String)
    // No address any more, for `why` when the owner did not ask for it.
    fun stopped(why: String?)
    fun came(text: String): PushShown
}

class Push(
    private val apps: PushApps,
    private val store: PushStore,
    private val core: PushCore,
    private val changed: (PushState) -> Unit,
) {
    private var current: Registration? = store.load()
    // Asked, and not answered yet.
    private var asking = false

    init {
        tell(null)
    }

    private fun tell(problem: String?) =
        changed(PushState(current?.app, current?.answered == true, problem))

    // Keeps `next`; false when the phone cannot, and then nothing is asked: what
    // came after a restart would open with keys that are gone.
    private fun keep(next: Registration?): Boolean {
        val failure = runCatching { store.save(next) }.exceptionOrNull()
        if (failure != null && next != null) {
            tell("The keys of the alerts could not be saved: ${failure.message}")
            return false
        }
        current = next
        return true
    }

    private fun leave() = current?.let { apps.unregister(it.app.id, it.token) }

    // Receives with `app`, for the server that signs with `serverKey`.
    fun start(app: PushApp, serverKey: String) {
        leave()
        if (!keep(Registration(app, UUID.randomUUID().toString(), serverKey, PushKeys.make()))) return
        ask()
    }

    private fun ask() {
        val asked = current ?: return
        asking = true
        tell(null)
        apps.register(asked.app.id, asked.token, asked.serverKey)
    }

    // Pluto comes on screen: asked again, the application answers with the
    // address of now. It is the only way to hear that it lost its registration.
    fun renew() {
        val app = current?.app
        if (app == null) {
            // Its file or the Keystore's key is gone: nothing that comes would open.
            if (core.hasEndpoint()) end("The keys of the alerts are lost on this phone. Turn the alerts on again in Pluto's settings.")
            return
        }
        if (apps.installed().none { it.id == app.id }) {
            end("${app.name} is no longer on this phone, or no longer receives for other apps.")
        } else {
            ask()
        }
    }

    // The owner turns the alerts off, or leaves the server.
    fun stop() {
        if (current == null) return
        leave()
        end(null)
    }

    private fun end(why: String?) {
        keep(null)
        core.stopped(why)
        tell(why)
    }

    // What the application says. A token that Pluto did not choose is another's.
    private fun named(token: String?) = current?.takeIf { it.token == token }

    fun gaveEndpoint(token: String?, url: String?, message: String?) {
        val asked = named(token) ?: return
        if (url == null || url.length > MAX_ENDPOINT) return
        asking = false
        if (!asked.answered && !keep(asked.with(answered = true))) return
        core.endpoint(url, asked.keys)
        if (message != null) apps.acknowledge(asked.app.id, asked.token, message)
        tell(null)
    }

    // What changes on the phone; it is kept once this returns.
    fun gaveMessage(token: String?, bytes: ByteArray?, message: String?): PushShown {
        val asked = named(token) ?: return PushShown.Nothing
        // One that does not open is acknowledged too: it would not open later.
        val shown = bytes?.let(asked.keys::open)?.let(core::came) ?: PushShown.Nothing
        if (message != null) apps.acknowledge(asked.app.id, asked.token, message)
        return shown
    }

    fun failed(token: String?, reason: String?) {
        val asked = named(token) ?: return
        // Late: it was asked twice and answered since.
        if (asked.answered && !asking) return
        asking = false
        // The token that failed serves no more, but for one that has its address: that one
        // stays, as the protocol wants, and its owner knows that the application refuses now.
        if (!asked.answered && !keep(asked.with(token = UUID.randomUUID().toString()))) return
        val name = asked.app.name
        val why = when (reason) {
            "ACTION_REQUIRED" -> "$name needs something from you first: open it, then come back."
            "NETWORK" -> "$name has no network now. Pluto asks it again when you come back."
            else -> "$name did not accept to receive for Pluto. Pluto asks it again when you come back."
        }
        tell(why)
        // Without a network nothing comes anyway, and the address that it has still serves.
        if (!asked.answered || reason != "NETWORK") core.refused(why)
    }

    fun unregistered(token: String?, next: String?) {
        val asked = named(token) ?: return
        val other = next?.let { id -> apps.installed().find { it.id == id } }
        if (other == null) {
            end("${asked.app.name} stopped receiving for Pluto. Turn the alerts on again in Pluto's settings.")
        } else {
            keep(null)
            core.stopped(null)
            start(other, asked.serverKey)
        }
    }

    private companion object {
        const val MAX_ENDPOINT = 1_000
    }
}
