package app.tgcloud.drive

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import app.tgcloud.drive.ui.theme.TGCloudTheme
import app.tgcloud.drive.util.Format
import uniffi.tg_ffi.add
import uniffi.tg_ffi.appInfo

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            TGCloudTheme {
                Surface(modifier = Modifier.fillMaxSize()) {
                    Home()
                }
            }
        }
    }
}

@Composable
private fun Home() {
    val info = appInfo()
    Scaffold { padding ->
        Column(
            modifier = Modifier
                .padding(padding)
                .padding(24.dp)
                .fillMaxSize(),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text(text = info.name, style = MaterialTheme.typography.headlineMedium)
            Text(
                text = "Version ${info.version}",
                style = MaterialTheme.typography.bodyLarge,
            )
            Text(
                text = "Max upload part: ${Format.bytes(info.maxPartBytes)}",
                style = MaterialTheme.typography.bodyMedium,
            )
            Text(
                text = "Rust bridge check: 2 + 3 = ${add(2, 3)}",
                style = MaterialTheme.typography.bodyMedium,
            )
        }
    }
}

@Preview(showBackground = true)
@Composable
private fun HomePreview() {
    TGCloudTheme {
        Home()
    }
}
