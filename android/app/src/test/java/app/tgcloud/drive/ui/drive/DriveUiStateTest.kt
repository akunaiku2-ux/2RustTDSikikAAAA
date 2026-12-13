package app.tgcloud.drive.ui.drive

import app.tgcloud.drive.data.DriveFile
import app.tgcloud.drive.data.SyncState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class DriveUiStateTest {

    private fun file(id: String, name: String, size: Long, parts: Int, state: SyncState) =
        DriveFile(id, name, size, parts, state)

    @Test
    fun mapping_preserves_fields_and_converts_the_sync_state() {
        val ui = file("1", "a.mp4", 10, 1, SyncState.PENDING).toUi()
        assertEquals("1", ui.id)
        assertEquals("a.mp4", ui.name)
        assertEquals(10L, ui.sizeBytes)
        assertEquals(1, ui.partCount)
        assertEquals(SyncStateUi.PENDING, ui.syncState)
    }

    @Test
    fun errors_sort_first_then_largest_then_name() {
        val files = listOf(
            file("1", "a", 100, 1, SyncState.SYNCED),
            file("2", "b", 900, 1, SyncState.ERROR),
            file("3", "c", 500, 1, SyncState.SYNCED),
            file("4", "d", 900, 1, SyncState.SYNCED),
        )
        val sorted = files.map { it.toUi() }.sortedForDisplay()
        assertEquals(listOf("2", "4", "3", "1"), sorted.map { it.id })
    }

    @Test
    fun names_are_ordered_case_insensitively() {
        val files = listOf(
            file("1", "banana", 1, 1, SyncState.SYNCED),
            file("2", "Apple", 1, 1, SyncState.SYNCED),
        )
        val sorted = files.map { it.toUi() }.sortedForDisplay()
        assertEquals(listOf("2", "1"), sorted.map { it.id })
    }

    @Test
    fun initial_state_has_no_files_and_is_not_loading() {
        val state = DriveUiState()
        assertTrue(state.files.isEmpty())
        assertTrue(!state.loading)
        assertTrue(!state.failed)
    }

    @Test
    fun a_pending_count_is_kept_even_when_the_list_is_empty() {
        val state = DriveUiState(pendingCount = 3)
        assertTrue(state.files.isEmpty())
        assertEquals(3, state.pendingCount)
    }
}
