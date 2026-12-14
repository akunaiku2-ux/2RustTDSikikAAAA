package app.tgcloud.drive.ui.drive

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import app.tgcloud.drive.data.DriveRepository
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/**
 * Holds the drive list.
 *
 * The screen state is exposed as a [StateFlow] so it survives configuration
 * changes and can be collected with `collectAsStateWithLifecycle`.
 */
class DriveViewModel(private val repository: DriveRepository) : ViewModel() {

    private val _state = MutableStateFlow(DriveUiState())
    val state: StateFlow<DriveUiState> = _state.asStateFlow()

    init {
        refresh()
    }

    /**
     * Queues a local file for upload, then shows the new pending count.
     *
     * [onQueued] runs once the row is in the outbox, so a caller can start a
     * drain that sees it.
     */
    fun upload(drivePath: String, localPath: String, onQueued: () -> Unit = {}) {
        if (_state.value.loading) return
        _state.update { it.copy(loading = true, failed = false) }
        viewModelScope.launch {
            try {
                withContext(Dispatchers.IO) {
                    repository.queueUpload(drivePath, localPath)
                }
                onQueued()
                val pending = withContext(Dispatchers.IO) {
                    runCatching { repository.pendingCount() }.getOrDefault(0L)
                }
                _state.update { it.copy(loading = false, pendingCount = pending) }
            } catch (_: Exception) {
                _state.update { it.copy(loading = false, failed = true) }
            }
        }
    }

    /** Reloads the list. A load already in flight is not restarted. */
    fun refresh() {
        if (_state.value.loading) return
        _state.update { it.copy(loading = true, failed = false) }
        viewModelScope.launch {
            try {
                // The index and the vault do disk and Keystore work; keep it off
                // the main dispatcher.
                val (files, pending) = withContext(Dispatchers.IO) {
                    val rows = repository.files()
                    val pending = runCatching { repository.pendingCount() }
                        .getOrDefault(0L)
                    rows.map { it.toUi() }.sortedForDisplay() to pending
                }
                _state.update {
                    it.copy(loading = false, files = files, pendingCount = pending)
                }
            } catch (_: Exception) {
                _state.update { it.copy(loading = false, failed = true) }
            }
        }
    }
}
