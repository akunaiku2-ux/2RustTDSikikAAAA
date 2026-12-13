package app.tgcloud.drive.data

/** Reads the indexed drive contents. */
interface DriveRepository {
    /** Every indexed file, in any order. */
    suspend fun files(): List<DriveFile>

    /** Local changes queued but not yet confirmed by Telegram. */
    suspend fun pendingCount(): Long = 0
}

/**
 * An empty source, used by previews and tests.
 *
 * `StoreDriveRepository` is the production implementation.
 */
object EmptyDriveRepository : DriveRepository {
    override suspend fun files(): List<DriveFile> = emptyList()
}
