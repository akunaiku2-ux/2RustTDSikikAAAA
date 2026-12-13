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
    fun bytes_scale_to_gigabytes() {
        assertEquals("1.0 GB", Format.bytes(1L shl 30))
    }

    @Test
    fun bytes_scale_to_terabytes() {
        assertEquals("1.0 TB", Format.bytes(1L shl 40))
    }

    @Test
    fun bytes_scale_to_petabytes() {
        // Long.MAX_VALUE = 2^63-1 bytes = 8 EiB - 1 B = 8192 PiB - 1 B.
        assertEquals("8192.0 PB", Format.bytes(Long.MAX_VALUE))
    }
}
