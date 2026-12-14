package app.tgcloud.drive.sync

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.Context
import android.content.Intent
import android.os.IBinder
import android.os.PowerManager
import androidx.core.app.NotificationCompat
import app.tgcloud.drive.R
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch

/**
 * Keeps the outbox draining while the app is backgrounded.
 *
 * A foreground service is the only way to guarantee the process is not killed
 * mid-transfer. The loop itself is thin: it asks the [SyncController] for one
 * pass, sleeps for [SyncScheduler]'s delay, and stops when the queue is idle.
 */
class SyncService : Service() {

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private var loop: Job? = null
    private var wakeLock: PowerManager.WakeLock? = null

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onCreate() {
        super.onCreate()
        createChannel()
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        startForeground(NOTIFICATION_ID, notification(getString(R.string.sync_notification_body)))
        acquireWakeLock()
        if (loop == null) {
            loop = scope.launch { drainLoop() }
        }
        return START_NOT_STICKY
    }

    override fun onDestroy() {
        loop?.cancel()
        scope.cancel()
        releaseWakeLock()
        super.onDestroy()
    }

    private suspend fun drainLoop() {
        val controller = resolver()
        while (scope.isActive) {
            val outcome = controller.drain()
            updateNotification(outcome)
            val delay = SyncScheduler.delayAfter(outcome, System.currentTimeMillis())
            if (delay == null) break
            delay(delay)
        }
        stopSelf()
    }

    /**
     * The controller to drain with.
     *
     * There is no Telegram transport behind the app's FFI yet, so this is
     * [SyncController.None] and the loop stops at once. Wiring a real
     * controller is the device-pending step; the loop and its scheduling do
     * not change.
     */
    private fun resolver(): SyncController = SyncController.None

    private fun updateNotification(outcome: SyncController.Outcome) {
        val text = when {
            outcome.attempted == 0 -> getString(R.string.sync_notification_body)
            outcome.failed > 0 -> getString(R.string.sync_notification_failed, outcome.failed)
            else -> getString(R.string.sync_notification_progress, outcome.done)
        }
        getSystemService(NotificationManager::class.java)
            .notify(NOTIFICATION_ID, notification(text))
    }

    private fun notification(text: String): Notification =
        NotificationCompat.Builder(this, CHANNEL_ID)
            .setSmallIcon(android.R.drawable.stat_sys_upload)
            .setContentTitle(getString(R.string.sync_notification_title))
            .setContentText(text)
            .setOngoing(true)
            .build()

    private fun createChannel() {
        val channel = NotificationChannel(
            CHANNEL_ID,
            getString(R.string.sync_channel_name),
            NotificationManager.IMPORTANCE_LOW,
        )
        getSystemService(NotificationManager::class.java).createNotificationChannel(channel)
    }

    private fun acquireWakeLock() {
        val power = getSystemService(Context.POWER_SERVICE) as PowerManager
        wakeLock = power.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, WAKE_LOCK_TAG).apply {
            setReferenceCounted(false)
            acquire(MAX_WAKE_LOCK_MS)
        }
    }

    private fun releaseWakeLock() {
        wakeLock?.let { if (it.isHeld) it.release() }
        wakeLock = null
    }

    companion object {
        private const val CHANNEL_ID = "tgcloud.sync"
        private const val NOTIFICATION_ID = 1
        private const val WAKE_LOCK_TAG = "tgcloud:sync"
        private const val MAX_WAKE_LOCK_MS = 30 * 60 * 1000L

        /** Starts the service, keeping any queued transfer alive. */
        fun start(context: Context) {
            val intent = Intent(context, SyncService::class.java)
            context.startForegroundService(intent)
        }
    }
}
