package app.tgcloud.drive.util

import java.util.Locale

/** Formats byte counts for display. Presentation only; no business rules. */
object Format {
    private val units = listOf("KB", "MB", "GB", "TB", "PB")

    fun bytes(value: Long, locale: Locale = Locale.US): String {
        if (value < 1024) return "$value B"
        var scaled = value.toDouble()
        var unit = -1
        do {
            scaled /= 1024.0
            unit += 1
        } while (scaled >= 1024.0 && unit < units.size - 1)
        return String.format(locale, "%.1f %s", scaled, units[unit])
    }
}
