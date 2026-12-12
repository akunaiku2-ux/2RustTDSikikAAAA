package app.tgcloud.drive.util

import org.junit.Assert.assertEquals
import org.junit.Test

class FormatTest {
    @Test
    fun bytes_below_one_kilobyte_stays_plain() {
        assertEquals("512 B", Format.bytes(512))
    }

    @Test
    fun bytes_scale_to_megabytes() {
        assertEquals("1.5 MB", Format.bytes(1_572_864))
    }

    @Test
    fun bytes_cap_at_terabytes() {
        assertEquals("1024.0 TB", Format.bytes(Long.MAX_VALUE))
    }
}
