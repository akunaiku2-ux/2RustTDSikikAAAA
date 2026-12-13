package app.tgcloud.drive.data

import android.content.Context
import uniffi.tg_ffi.IndexHandle
import uniffi.tg_ffi.StoredFile
import uniffi.tg_ffi.StoredOutboxOp
import java.io.File

/**
 * Owns the UniFFI index handle.
 *
 * One handle is opened for the process lifetime; the Rust side serialises
 * access with a mutex.
 */
class IndexBridge private constructor(private val handle: IndexHandle) {

    /** Number of indexed files. */
    fun count(): Long = handle.count()

    /** Number of queued local changes. */
    fun outboxCount(): Long = handle.outboxCount()

    /** Queues an upload of [localPath] under the drive path [drivePath]. */
    fun queueUpload(drivePath: String, localPath: String): Long =
        handle.pushOutbox(StoredOutboxOp.UPLOAD, drivePath, localPath)

    /** One row, or `null` when it does not exist. */
    fun file(id: Long): StoredFile? = handle.file(id)

    /** Every indexed file, newest modification first. */
    fun files(): List<StoredFile> = handle.listFiles()

    companion object {
        /** The default index location inside the app's private storage. */
        fun path(context: Context): String =
            File(context.filesDir, "index.sqlite").absolutePath

        /** Opens (and migrates) the index, enabling WAL. */
        fun open(path: String): IndexBridge {
            val handle = IndexHandle.open(path)
            handle.enableWal()
            return IndexBridge(handle)
        }
    }
}
