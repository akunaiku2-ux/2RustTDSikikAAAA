package app.tgcloud.drive

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Surface
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import app.tgcloud.drive.data.EmptyDriveRepository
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
                    val driveViewModel: DriveViewModel = viewModel(
                        factory = viewModelFactory {
                            initializer { DriveViewModel(EmptyDriveRepository) }
                        },
                    )
                    val state by driveViewModel.state.collectAsStateWithLifecycle()
                    DriveScreen(
                        state = state,
                        onRefresh = driveViewModel::refresh,
                        // The file picker and the upload queue land with the
                        // transfer wiring; the button is present from the start
                        // so the layout and the FAB action are exercised.
                        onUpload = { },
                    )
                }
            }
        }
    }
}
