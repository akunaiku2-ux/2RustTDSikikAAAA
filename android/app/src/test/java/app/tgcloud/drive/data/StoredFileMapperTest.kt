package app.tgcloud.drive.data

import org.junit.Assert.assertEquals
import org.junit.Test
import uniffi.tg_ffi.StoredFile
import uniffi.tg_ffi.StoredSyncState

class StoredFileMapperTest {

    private fun row(
        id: Long = 7,
        nameBlob: ByteArray = byteArrayOf(1),
        syncState: StoredSyncState = StoredSyncState.Pending,
    ) = StoredFile(
        id = id,
        nameBlob = nameBlob,
        pathBlob = byteArrayOf(2),
        size = 1_000,
        mtime = 5,
        sha256 = "a".repeat(64),
        partCount = 2,
        wrappedKey = byteArrayOf(3),
        syncState = syncState,
        createdAt = 1,
        updatedAt = 2,
    )

    private val decrypt = MetaDecryptor { _, rowId, _ ->
        "name-$rowId".toByteArray(Charsets.UTF_8)
    }

    @Test
    fun maps_a_row_and_converts_the_sync_state() {
        val file = toDriveFile(row(), decrypt)
        assertEquals("7", file.id)
        assertEquals("name-7", file.name)
        assertEquals(1_000L, file.sizeBytes)
        assertEquals(2, file.partCount)
        assertEquals(SyncState.PENDING, file.syncState)
    }

    @Test
    fun every_stored_state_has_a_presentation_state() {
        assertEquals(
            SyncState.SYNCED,
            toDriveFile(row(syncState = StoredSyncState.Synced), decrypt).syncState,
        )
        assertEquals(
            SyncState.ERROR,
            toDriveFile(row(syncState = StoredSyncState.Error), decrypt).syncState,
        )
    }

    @Test
    fun an_undecryptable_name_falls_back_to_the_row_id() {
        val missing = MetaDecryptor { blob, _, _ -> if (blob.isEmpty()) null else blob }
        val file = toDriveFile(row(nameBlob = byteArrayOf()), missing)
        assertEquals("7", file.name)
    }

    @Test
    fun an_empty_decrypted_name_falls_back_to_the_row_id() {
        val empty = MetaDecryptor { _, _, _ -> byteArrayOf() }
        val file = toDriveFile(row(), empty)
        assertEquals("7", file.name)
    }

    @Test
    fun the_name_column_is_passed_to_the_decryptor() {
        var seen: String? = null
        val capturing = MetaDecryptor { _, _, column ->
            seen = column
            byteArrayOf(0x78)
        }
        toDriveFile(row(), capturing)
        assertEquals(COLUMN_NAME, seen)
    }
}
