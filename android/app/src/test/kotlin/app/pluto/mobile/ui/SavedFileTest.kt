package app.pluto.mobile.ui

import java.io.ByteArrayOutputStream
import java.io.File
import java.io.IOException
import java.io.OutputStream
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SavedFileTest {
    private fun file() = File.createTempFile("saved", ".pdf").apply { writeText("a page") }

    @Test
    fun aFileIsCopiedThenLeavesTheCache() {
        val file = file()
        val out = ByteArrayOutputStream()
        assertNull(fill(file) { out })
        assertEquals("a page", out.toString())
        assertFalse(file.exists())
    }

    // Android empties the cache when it needs room: what is replaced stays.
    @Test
    fun nothingIsOpenedForAFileThatIsGone() {
        val file = file().apply { delete() }
        var opened = false
        val error = fill(file) { opened = true; null }
        assertFalse(opened || error!!.isHalf)
    }

    @Test
    fun aFullDiskLeavesHalfAFileThatIsToldApart() {
        val file = file()
        val full = object : OutputStream() {
            override fun write(byte: Int) = throw IOException("No space left")
        }
        val error = fill(file) { full }!!
        assertTrue(error.isHalf)
        assertEquals("No space left", error.why)
        assertTrue(file.exists())
        assertFalse(fill(file) { null }!!.isHalf)
        file.delete()
    }
}
