package app.tgcloud.drive.data

/** Reads the indexed drive contents. */
interface DriveRepository {
    /** Every indexed file, in any order. */
    suspend fun files(): List<DriveFile>
}

/**
 * Stand-in used by the F4 shell.
 *
 * The real implementation reads `tg-store` through the UniFFI bridge; that
 * bridge is added with the store wiring. Until then the drive list starts
 * empty rather than showing invented content.
 */
object EmptyDriveRepository : DriveRepository {
    override suspend fun files(): List<DriveFile> = emptyList()
}
