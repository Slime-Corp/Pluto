package app.pluto.mobile.ui

import app.pluto.core.Item
import app.pluto.core.ResearchCard
import app.pluto.core.SendingMessage
import app.pluto.core.ThreadView
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

// Where a message found by a search is in the timeline, whose first row is the lowest.
class PlaceOfTest {
    private fun view(
        waits: List<String>,
        sending: List<SendingMessage>,
        research: ResearchCard? = null,
    ) = ThreadView(
        listed = true, title = "", chat = true, day = "", modelLabel = "", project = null, branch = null,
        worktree = false, items = listOf(Item.Note("a", ""), Item.Note("b", ""), Item.Note("c", "")),
        sending = sending, approvals = emptyList(), questions = emptyList(), secrets = emptyList(),
        requests = emptyList(), subagent = null, research = research, waits = waits, loaded = true, failure = null,
        launching = false, gone = false, partial = false, loadingHistory = false, historyError = null, online = true, running = false, bot = null,
    )

    @Test
    fun theLastRowIsTheFirst() {
        val view = view(emptyList(), emptyList())
        assertEquals(listOf(2, 1, 0), listOf("a", "b", "c").map { placeOf(it, view) })
        assertNull(placeOf("d", view))
    }

    @Test
    fun whatIsBelowTheConversationCounts() {
        val sending = SendingMessage(key = "", row = "u:1", text = "", attachments = null, waits = false)
        assertEquals(4, placeOf("b", view(listOf("Sign in"), listOf(sending, sending))))
        val research = ResearchCard(id = "r", title = "", about = null, press = null, label = "")
        assertEquals(2, placeOf("b", view(emptyList(), emptyList(), research)))
    }
}
