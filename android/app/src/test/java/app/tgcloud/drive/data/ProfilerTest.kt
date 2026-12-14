package app.tgcloud.drive.data

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ProfilerTest {

    @Test
    fun records_a_section_in_completion_order() {
        val profiler = Profiler()
        profiler.start("first")
        profiler.end("first")
        profiler.start("second")
        profiler.end("second")

        assertEquals("first=0ms, second=0ms", profiler.report())
    }

    @Test
    fun an_unstarted_section_is_ignored() {
        val profiler = Profiler()
        profiler.end("never-started")

        assertEquals("", profiler.report())
    }

    @Test
    fun reset_forgets_every_section() {
        val profiler = Profiler()
        profiler.start("one")
        profiler.end("one")
        profiler.reset()

        assertEquals("", profiler.report())
    }

    @Test
    fun timed_wraps_a_block_and_records_the_section() {
        val profiler = Profiler()
        val result = Profiler.timed("work", profiler) { 21 * 2 }

        assertEquals(42, result)
        assertTrue(profiler.report().startsWith("work="))
    }

    @Test
    fun timed_ends_the_section_when_the_block_throws() {
        val profiler = Profiler()
        try {
            Profiler.timed("boom", profiler) { error("boom") }
        } catch (_: IllegalStateException) {
            // expected
        }

        assertTrue(profiler.report().startsWith("boom="))
    }

    @Test
    fun a_null_profiler_still_runs_the_block() {
        val result = Profiler.timed("skipped", null) { "value" }

        assertEquals("value", result)
    }

    @Test
    fun restarting_a_section_does_not_duplicate_it() {
        val profiler = Profiler()
        profiler.start("again")
        profiler.start("again")
        profiler.end("again")

        assertEquals("again=0ms", profiler.report())
    }
}
