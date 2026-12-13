package app.tgcloud.drive.data

import uniffi.tg_ffi.deriveIndexKey
import uniffi.tg_ffi.openMetadata

/**
 * Reads the on-device index and decrypts file names with the vault's key.
 *
 * The master key never leaves [Vault]; only the derived index key is passed to
 * the FFI, and it is used for the single `openMetadata` call per row.
 */
class StoreDriveRepository(
    private val path: String,
    private val vault: Vault,
) : DriveRepository {

    override suspend fun files(): List<DriveFile> {
        val master = vault.masterKey() ?: error("the vault is unavailable")
        val indexKey = deriveIndexKey(master) ?: error("the index key could not be derived")
        val decrypt = MetaDecryptor { blob, rowId, column ->
            openMetadata(blob, indexKey, rowId, column)
        }
        return IndexBridge.open(path).files().map { toDriveFile(it, decrypt) }
    }
}
