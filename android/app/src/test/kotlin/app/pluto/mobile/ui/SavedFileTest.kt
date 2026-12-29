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

    private class Kept(val length: Long?, val out: OutputStream) : Chosen {
        var isDeleted = false
        override fun length() = length
        override fun open() = out
        override fun delete() {
            isDeleted = true
        }
    }

    // Android gives a new document, or one that the owner had already.
    @Test
    fun aFailureDeletesOnlyWhatHeldNothing() {
        val full = object : OutputStream() {
            override fun write(byte: Int) = throw IOException("No space left")
        }
        for ((length, isDeleted, why) in listOf(
            Triple(0L, true, "No space left"),
            Triple(12L, false, "No space left. What is there is not whole"),
            Triple(-1L, false, "No space left. What is there is not whole"),
            Triple(null, false, "No space left. What is there is not whole"),
        )) {
            val file = file()
            val kept = Kept(length, full)
            assertEquals(why, put(file, kept))
            assertEquals(isDeleted, kept.isDeleted)
            file.delete()
        }
        val kept = Kept(0L, ByteArrayOutputStream())
        assertNull(put(file(), kept))
        assertFalse(kept.isDeleted)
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
