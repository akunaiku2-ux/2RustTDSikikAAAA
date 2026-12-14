package app.tgcloud.drive

import android.Manifest
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.content.ContextCompat
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import app.tgcloud.drive.data.IndexBridge
import app.tgcloud.drive.data.KeyStoreVault
import app.tgcloud.drive.data.StoreDriveRepository
import app.tgcloud.drive.sync.SyncService
import app.tgcloud.drive.ui.drive.DriveScreen
import app.tgcloud.drive.ui.drive.DriveViewModel
import app.tgcloud.drive.ui.theme.TGCloudTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            TGCloudTheme {
                Surface(modifier = Modifier.fillMaxSize()) {
                    RequestNotificationPermission()
                    val vault = remember { KeyStoreVault(applicationContext) }
                    val repository = remember {
                        StoreDriveRepository(IndexBridge.path(applicationContext), vault)
                    }
                    val driveViewModel: DriveViewModel = viewModel(
                        factory = viewModelFactory {
                            initializer { DriveViewModel(repository) }
                        },
                    )
                    val state by driveViewModel.state.collectAsStateWithLifecycle()
                    DriveScreen(
                        state = state,
                        onRefresh = driveViewModel::refresh,
                        onUpload = { drivePath, localPath ->
                            driveViewModel.upload(drivePath, localPath) {
                                // The row is queued; keep the drain alive even
                                // if the user leaves the app.
                                SyncService.start(applicationContext)
                            }
                        },
                    )
                }
            }
        }
    }
}

/**
 * Asks for `POST_NOTIFICATIONS` on Android 13 and later.
 *
 * The sync service posts its progress as a notification; without the grant the
 * foreground notification is suppressed. Below Android 13 the permission is
 * granted at install time and there is nothing to ask.
 */
@Composable
private fun RequestNotificationPermission() {
    val launcher = rememberLauncherForActivityResult(
        ActivityResultContracts.RequestPermission(),
    ) { }
    val context = LocalContext.current
    LaunchedEffect(Unit) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            val granted = ContextCompat.checkSelfPermission(
                context,
                Manifest.permission.POST_NOTIFICATIONS,
            ) == PackageManager.PERMISSION_GRANTED
            if (!granted) {
                launcher.launch(Manifest.permission.POST_NOTIFICATIONS)
            }
        }
    }
}
