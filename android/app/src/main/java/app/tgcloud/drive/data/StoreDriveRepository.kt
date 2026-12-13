package app.tgcloud.drive.data

import uniffi.tg_ffi.openMetadata

/**
 * Reads the on-device index and decrypts file names with the vault's key.
 *
 * The master key never leaves [Vault]; the core derives the index key from it,
 * so the master key is the only secret passed to the FFI.
 *
 * Every refresh records its timings under the `TGCloudMetrics` logcat tag, so
 * the F5 device measurements come from a real run rather than an estimate.
 */
class StoreDriveRepository(
    private val path: String,
    private val vault: Vault,
) : DriveRepository {

    /** One handle for the process lifetime; the Rust side serialises access. */
    private val bridge by lazy { IndexBridge.open(path) }

    override suspend fun pendingCount(): Long = bridge.outboxCount()

    override suspend fun queueUpload(drivePath: String, localPath: String): Long =
        bridge.queueUpload(drivePath, localPath)

    override suspend fun files(): List<DriveFile> {
        val profiler = Profiler()

        // The core derives the index key from the master key, so the master
        // key itself is all the repository needs.
        val master = Profiler.timed("vault", profiler) { vault.masterKey() }
            ?: error("the vault is unavailable")
        val decrypt = MetaDecryptor { blob, rowId, column ->
            openMetadata(blob, master, rowId, column)
        }

        val rows = Profiler.timed("index", profiler) { bridge.files() }
        val files = Profiler.timed("decrypt", profiler) {
            rows.map { row -> toDriveFile(row, decrypt) }
        }

        DeviceMetrics.flush("drive.refresh", profiler)
        return files
    }
}
