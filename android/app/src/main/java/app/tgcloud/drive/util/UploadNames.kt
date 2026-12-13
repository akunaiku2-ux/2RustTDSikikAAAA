package app.tgcloud.drive.util

/**
 * Turns a picked document's display name into a single safe path segment.
 *
 * `OpenableColumns.DISPLAY_NAME` comes from another app and may contain `/`,
 * `\` or `..`. It is used both as the drive path and as a cache file name, so
 * it must be one segment: no separator, and never empty.
 */
object UploadNames {

    /** Fallback when a name is missing or sanitizes to nothing. */
    const val FALLBACK = "upload.bin"

    /** The last path segment of [name], or [FALLBACK]. */
    fun safeName(name: String?): String {
        if (name.isNullOrBlank()) return FALLBACK
        val segment = name
            .substringAfterLast('/')
            .substringAfterLast('\\')
            .trim()
        if (segment.isBlank() || segment == "." || segment == "..") return FALLBACK
        return segment
    }
}
