package app.tgcloud.drive.sync

/**
 * Decides how long the sync loop sleeps between passes.
 *
 * Pure, so the timing policy is unit-tested without a device: an idle queue
 * stops the service, a failure waits for the retry deadline, and a pass that
 * made progress keeps going.
 */
object SyncScheduler {

    /** Floor for any sleep, so a tight retry loop cannot spin the CPU. */
    const val MIN_DELAY_MS = 250L

    /** Ceiling for a single sleep, so a stale deadline cannot hide progress. */
    const val MAX_DELAY_MS = 15 * 60 * 1000L

    /**
     * The delay before the next pass, or `null` when the service should stop.
     *
     * @param outcome what the last pass did
     * @param nowMs the clock, unix milliseconds
     */
    fun delayAfter(outcome: SyncController.Outcome, nowMs: Long): Long? {
        if (outcome.attempted == 0) return null
        val deadline = outcome.nextDueMs
        if (outcome.failed > 0 && deadline != null) {
            val wait = deadline - nowMs
            return wait.coerceIn(MIN_DELAY_MS, MAX_DELAY_MS)
        }
        return MIN_DELAY_MS
    }
}
