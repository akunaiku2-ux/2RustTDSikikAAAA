package app.tgcloud.drive.data

import uniffi.tg_ffi.StoredFile
import uniffi.tg_ffi.StoredSyncState

/** Column tags the core recognises, mirroring `tg-core-keys`. */
const val COLUMN_NAME = "name"

/** Decrypts one metadata blob; `null` means "cannot decrypt". */
fun interface MetaDecryptor {
    fun decrypt(blob: ByteArray, rowId: Long, column: String): ByteArray?
}

/**
 * Maps an index row to a presentation row.
 *
 * A row whose name cannot be decrypted falls back to its id rather than
 * showing an empty line.
 */
fun toDriveFile(row: StoredFile, decrypt: MetaDecryptor): DriveFile {
    val name = decrypt.decrypt(row.nameBlob, row.id, COLUMN_NAME)
        ?.toString(Charsets.UTF_8)
        ?.takeIf { it.isNotEmpty() }
        ?: row.id.toString()
    return DriveFile(
        id = row.id.toString(),
        name = name,
        sizeBytes = row.size,
        partCount = row.partCount.toInt(),
        syncState = when (row.syncState) {
            StoredSyncState.SYNCED -> SyncState.SYNCED
            StoredSyncState.PENDING -> SyncState.PENDING
            StoredSyncState.ERROR -> SyncState.ERROR
        },
    )
}
