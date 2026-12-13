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

    /** Reloads the list. A load already in flight is not restarted. */
    fun refresh() {
        if (_state.value.loading) return
        _state.update { it.copy(loading = true, failed = false) }
        viewModelScope.launch {
            try {
                // The index and the vault do disk and Keystore work; keep it off
                // the main dispatcher.
                val files = withContext(Dispatchers.IO) {
                    repository.files().map { it.toUi() }.sortedForDisplay()
                }
                _state.update { it.copy(loading = false, files = files) }
            } catch (_: Exception) {
                _state.update { it.copy(loading = false, failed = true) }
            }
        }
    }
}
