package app.tgcloud.drive

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Surface
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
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
