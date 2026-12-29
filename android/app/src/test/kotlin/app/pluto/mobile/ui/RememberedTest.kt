package app.pluto.mobile.ui

import app.pluto.core.MemoryFile
import org.junit.Assert.assertEquals
import org.junit.Test
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.util.zip.ZipInputStream

class RememberedTest {
    @Test
    fun theZipHoldsEachFileAsItIs() {
        val files = listOf(MemoryFile("About you.md", "- Lives in Lyon\n"), MemoryFile("Project Été.md", "- Vélo, à 8 h\n"))
        val out = ByteArrayOutputStream()
        writeZip(files, out)
        val read = ZipInputStream(ByteArrayInputStream(out.toByteArray())).use { zip ->
            generateSequence { zip.nextEntry }.map { MemoryFile(it.name, zip.readBytes().decodeToString()) }.toList()
        }
        assertEquals(files, read)
    }
}
