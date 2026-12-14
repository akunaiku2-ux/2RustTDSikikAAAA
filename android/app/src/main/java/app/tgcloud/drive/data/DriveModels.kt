package app.tgcloud.drive.data

/** Where a file stands with respect to the Telegram channel. */
enum class SyncState {
    /** Local and remote agree. */
    SYNCED,

    /** A change is queued but not confirmed. */
    PENDING,

    /** The last attempt failed. */
    ERROR,
}

/**
 * One indexed file, as the repository sees it.
 *
 * Names are plaintext here: the index stores them encrypted, and decryption
 * happens above this layer (the store bridge lands with F5).
 */
data class DriveFile(
    val id: String,
    val name: String,
    val sizeBytes: Long,
    val partCount: Int,
    val syncState: SyncState,
)
