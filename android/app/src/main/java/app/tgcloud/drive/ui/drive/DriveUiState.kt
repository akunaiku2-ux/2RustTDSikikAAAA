package app.tgcloud.drive.ui.drive

import app.tgcloud.drive.R
import app.tgcloud.drive.data.DriveFile
import app.tgcloud.drive.data.SyncState

/** Presentation-side sync state; the label lives in the string table. */
enum class SyncStateUi {
    SYNCED,
    PENDING,
    ERROR,
}

/** One row of the drive list. */
data class DriveFileUi(
    val id: String,
    val name: String,
    val sizeBytes: Long,
    val partCount: Int,
    val syncState: SyncStateUi,
)

/** Immutable screen state. */
data class DriveUiState(
    val loading: Boolean = false,
    val files: List<DriveFileUi> = emptyList(),
    val failed: Boolean = false,
    /** Local changes queued but not yet confirmed by Telegram. */
    val pendingCount: Long = 0,
)

/** String resource for a sync state, kept out of the composables for tests. */
fun SyncStateUi.labelRes(): Int = when (this) {
    SyncStateUi.SYNCED -> R.string.sync_synced
    SyncStateUi.PENDING -> R.string.sync_pending
    SyncStateUi.ERROR -> R.string.sync_error
}

/** Maps a repository row to its presentation form. */
fun DriveFile.toUi(): DriveFileUi = DriveFileUi(
    id = id,
    name = name,
    sizeBytes = sizeBytes,
    partCount = partCount,
    syncState = when (syncState) {
        SyncState.SYNCED -> SyncStateUi.SYNCED
        SyncState.PENDING -> SyncStateUi.PENDING
        SyncState.ERROR -> SyncStateUi.ERROR
    },
)

/**
 * Display order: files that failed to sync first (they need attention), then
 * largest first, then by name so the order is stable.
 */
fun List<DriveFileUi>.sortedForDisplay(): List<DriveFileUi> = sortedWith(
    compareByDescending<DriveFileUi> { it.syncState == SyncStateUi.ERROR }
        .thenByDescending { it.sizeBytes }
        .thenBy { it.name.lowercase() },
)
