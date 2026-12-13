package app.tgcloud.drive.sync

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class SyncSchedulerTest {

    private val now = 10_000L

    @Test
    fun an_idle_queue_stops_the_service() {
        val outcome = SyncController.Outcome(attempted = 0, done = 0, failed = 0, nextDueMs = null)

        assertNull(SyncScheduler.delayAfter(outcome, now))
    }

    @Test
    fun a_failure_waits_for_its_retry_deadline() {
        val outcome = SyncController.Outcome(attempted = 2, done = 0, failed = 2, nextDueMs = now + 60_000)

        assertEquals(60_000L, SyncScheduler.delayAfter(outcome, now))
    }

    @Test
    fun a_retry_deadline_in_the_past_does_not_busy_wait() {
        val outcome = SyncController.Outcome(attempted = 1, done = 0, failed = 1, nextDueMs = now - 5)

        assertEquals(SyncScheduler.MIN_DELAY_MS, SyncScheduler.delayAfter(outcome, now))
    }

    @Test
    fun a_very_distant_deadline_is_capped() {
        val outcome = SyncController.Outcome(attempted = 1, done = 0, failed = 1, nextDueMs = now + 10 * 60 * 60 * 1000L)

        assertEquals(SyncScheduler.MAX_DELAY_MS, SyncScheduler.delayAfter(outcome, now))
    }

    @Test
    fun progress_without_a_deadline_keeps_going() {
        val outcome = SyncController.Outcome(attempted = 3, done = 3, failed = 0, nextDueMs = null)

        assertEquals(SyncScheduler.MIN_DELAY_MS, SyncScheduler.delayAfter(outcome, now))
    }

    @Test
    fun a_failure_without_a_deadline_still_keeps_going() {
        val outcome = SyncController.Outcome(attempted = 3, done = 1, failed = 2, nextDueMs = null)

        assertEquals(SyncScheduler.MIN_DELAY_MS, SyncScheduler.delayAfter(outcome, now))
    }

    @Test
    fun the_no_transport_controller_is_idle() {
        val outcome = kotlinx.coroutines.runBlocking { SyncController.None.drain() }

        assertEquals(0, outcome.attempted)
        assertNull(SyncScheduler.delayAfter(outcome, now))
    }
}
