package app.tgcloud.drive.util

import org.junit.Assert.assertEquals
import org.junit.Test

class UploadNamesTest {

    @Test
    fun a_plain_name_is_kept() {
        assertEquals("clip.mp4", UploadNames.safeName("clip.mp4"))
    }

    @Test
    fun a_name_with_a_slash_keeps_only_the_last_segment() {
        assertEquals("clip.mp4", UploadNames.safeName("download/clip.mp4"))
        assertEquals("evil.bin", UploadNames.safeName("../../evil.bin"))
    }

    @Test
    fun a_name_with_a_backslash_keeps_only_the_last_segment() {
        assertEquals("notes.txt", UploadNames.safeName("folder\\notes.txt"))
    }

    @Test
    fun a_missing_name_falls_back() {
        assertEquals(UploadNames.FALLBACK, UploadNames.safeName(null))
        assertEquals(UploadNames.FALLBACK, UploadNames.safeName(""))
        assertEquals(UploadNames.FALLBACK, UploadNames.safeName("   "))
    }

    @Test
    fun a_name_that_is_only_separators_falls_back() {
        assertEquals(UploadNames.FALLBACK, UploadNames.safeName(".."))
        assertEquals(UploadNames.FALLBACK, UploadNames.safeName("/"))
    }
}
