package app.tgcloud.drive.data

import android.util.Log

/**
 * One logcat line per measured stage, tagged `TGCloudMetrics`.
 *
 * Device numbers are [BELUM DIVERIFIKASI DI PERANGKAT] until this is read from a
 * real arm64-v8a device; see `docs/DEVICE_TEST_PLAN.md`.
 */
object DeviceMetrics {

    private const val TAG = "TGCloudMetrics"

    /** Emits the recorded sections for [stage] and clears them. */
    fun flush(stage: String, profiler: Profiler) {
        val report = profiler.report()
        if (report.isNotEmpty()) {
            Log.i(TAG, "$stage: $report")
        }
        profiler.reset()
    }
}
