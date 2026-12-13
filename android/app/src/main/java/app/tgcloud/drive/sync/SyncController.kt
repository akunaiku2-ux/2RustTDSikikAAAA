package app.tgcloud.drive.sync

/**
 * The sync engine's seam.
 *
 * [drain] performs one pass over the queued local changes and reports what it
 * did. The production implementation talks to Telegram; the pure scheduling
 * around it lives in [SyncScheduler], and the loop that drives both lives in
 * [SyncService]. A missing transport is represented by [None], not by a failure,
 * so the UI can show "queued" without claiming a sync happened.
 */
interface SyncController {

    /** What one drain pass did. */
    data class Outcome(
        /** Operations the sink was asked to perform. */
        val attempted: Int,
        /** Operations confirmed and dropped from the queue. */
        val done: Int,
        /** Operations that failed and were deferred. */
        val failed: Int,
        /** Earliest retry deadline, unix milliseconds, or `null` if none. */
        val nextDueMs: Long? = null,
    )

    /**
     * Runs one drain pass.
     *
     * @return the outcome; [Outcome.attempted] == 0 means there was nothing due.
     */
    suspend fun drain(): Outcome

    companion object {
        /** A controller with no transport: nothing is ever due. */
        val None: SyncController = object : SyncController {
            override suspend fun drain(): Outcome = Outcome(0, 0, 0, null)
        }
    }
}
