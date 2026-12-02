package app.ara.android

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import app.ara.android.ui.AraApp

class MainActivity : ComponentActivity() {

    private lateinit var store: BrowserStore
    private lateinit var host: WebHost

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        Shield.load(this)
        store = BrowserStore(this)
        host = WebHost(store)
        setContent { AraApp(store, host) }
        store.archiveIdle()
        handle(intent)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        handle(intent)
    }

    override fun onPause() {
        super.onPause()
        store.persistNow()
        store.sleepIdle()
    }

    private fun handle(intent: Intent?) {
        val data = intent?.data ?: return
        val scheme = data.scheme ?: return
        if (scheme == "http" || scheme == "https") store.openInToday(data.toString())
    }
}
