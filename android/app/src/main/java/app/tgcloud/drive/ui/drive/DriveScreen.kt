package app.tgcloud.drive.ui.drive

import android.content.Context
import android.net.Uri
import android.provider.OpenableColumns
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExtendedFloatingActionButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalLocale
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.tgcloud.drive.R
import app.tgcloud.drive.util.Format
import app.tgcloud.drive.util.UploadNames
import uniffi.tg_ffi.appInfo
import java.io.File

/**
 * The drive list.
 *
 * @param state current screen state.
 * @param onRefresh reloads the list.
 * @param onUpload queues a picked file; the pair is the drive path and the
 *   local cached copy to read from.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DriveScreen(
    state: DriveUiState,
    onRefresh: () -> Unit,
    onUpload: (String, String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val context = LocalContext.current
    val picker = rememberLauncherForActivityResult(
        ActivityResultContracts.OpenDocument(),
    ) { uri ->
        if (uri != null) {
            val name = UploadNames.safeName(displayName(context, uri))
            val cached = copyToCache(context, uri, name)
            if (cached != null) onUpload(name, cached)
        }
    }
    Scaffold(
        modifier = modifier,
        topBar = {
            TopAppBar(
                title = { Text(stringResource(R.string.drive_title)) },
                actions = {
                    if (state.pendingCount > 0) {
                        Text(
                            text = stringResource(
                                R.string.pending_count,
                                state.pendingCount,
                            ),
                            style = MaterialTheme.typography.labelLarge,
                            color = MaterialTheme.colorScheme.secondary,
                            modifier = Modifier
                                .clip(RoundedCornerShape(12.dp))
                                .background(MaterialTheme.colorScheme.secondaryContainer)
                                .padding(horizontal = 8.dp, vertical = 4.dp),
                        )
                    }
                    TextButton(onClick = onRefresh, enabled = !state.loading) {
                        Text(stringResource(R.string.action_refresh))
                    }
                },
            )
        },
        floatingActionButton = {
            ExtendedFloatingActionButton(
                onClick = { picker.launch(arrayOf("*/*")) },
            ) {
                Text(stringResource(R.string.action_upload))
            }
        },
    ) { padding ->
        Box(
            modifier = Modifier
                .padding(padding)
                .fillMaxSize(),
        ) {
            when {
                state.loading -> CircularProgressIndicator(
                    modifier = Modifier.align(Alignment.Center),
                )

                state.files.isEmpty() -> EmptyState(modifier = Modifier.align(Alignment.Center))

                else -> LazyColumn(modifier = Modifier.fillMaxSize()) {
                    items(state.files, key = { it.id }) { file -> FileRow(file) }
                    item { Spacer(Modifier.height(96.dp)) }
                }
            }

            if (state.failed) {
                Text(
                    text = stringResource(R.string.load_error),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.error,
                    modifier = Modifier
                        .align(Alignment.BottomCenter)
                        .padding(16.dp),
                )
            }
        }
    }
}

/** The display name of a picked document, falling back to a stable default. */
private fun displayName(context: Context, uri: Uri): String {
    context.contentResolver.query(uri, null, null, null, null)?.use { cursor ->
        val index = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
        if (index >= 0 && cursor.moveToFirst()) {
            val name = cursor.getString(index)
            if (!name.isNullOrBlank()) return name
        }
    }
    return uri.lastPathSegment ?: UploadNames.FALLBACK
}

/** Copies a picked document into the cache so the uploader owns the bytes. */
private fun copyToCache(context: Context, uri: Uri, name: String): String? = try {
    val file = File(context.cacheDir, "upload-$name")
    val input = context.contentResolver.openInputStream(uri) ?: return null
    input.use { source ->
        file.outputStream().use { sink -> source.copyTo(sink) }
    }
    file.absolutePath
} catch (_: Exception) {
    null
}

@Composable
private fun EmptyState(modifier: Modifier = Modifier) {
    Column(
        modifier = modifier.padding(32.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Text(
            text = stringResource(R.string.empty_title),
            style = MaterialTheme.typography.titleLarge,
        )
        Spacer(Modifier.height(8.dp))
        Text(
            text = stringResource(R.string.empty_body),
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            textAlign = TextAlign.Center,
        )
        Spacer(Modifier.height(24.dp))
        // Confirms at runtime that the UniFFI bridge is loaded and callable.
        val info = appInfo()
        Text(
            text = stringResource(R.string.bridge_version, info.name, info.version),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.outline,
        )
    }
}

@Composable
private fun FileRow(file: DriveFileUi) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 16.dp, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier
                .size(40.dp)
                .clip(RoundedCornerShape(12.dp))
                .background(file.syncState.color()),
        )
        Spacer(Modifier.width(16.dp))
        Column(modifier = Modifier.weight(1f)) {
            Text(
                text = file.name,
                style = MaterialTheme.typography.titleMedium,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Text(
                text = stringResource(
                    R.string.file_details,
                    Format.bytes(file.sizeBytes, LocalLocale.current.platformLocale),
                    stringResource(R.string.parts_count, file.partCount),
                    stringResource(file.syncState.labelRes()),
                ),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

@Composable
private fun SyncStateUi.color() = when (this) {
    SyncStateUi.SYNCED -> MaterialTheme.colorScheme.tertiary
    SyncStateUi.PENDING -> MaterialTheme.colorScheme.secondary
    SyncStateUi.ERROR -> MaterialTheme.colorScheme.error
}
