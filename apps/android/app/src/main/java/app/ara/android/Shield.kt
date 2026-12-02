package app.ara.android

import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.setValue

object Shield {

    @Volatile
    private var hosts: HashSet<String> = HashSet()

    @Volatile
    private var loading = false

    var blocked by mutableIntStateOf(0)
        private set

    fun load(context: Context) {
        if (loading || hosts.isNotEmpty()) return
        loading = true
        val assets = context.applicationContext.assets
        Thread {
            runCatching {
                assets.open("shield/hosts.txt").bufferedReader().useLines { lines ->
                    val set = HashSet<String>(120000)
                    lines.forEach { line ->
                        val value = line.trim()
                        if (value.isNotEmpty() && !value.startsWith("#")) set.add(value)
                    }
                    hosts = set
                }
            }
        }.start()
    }

    fun listed(host: String): Boolean {
        var current = host
        while (current.isNotEmpty()) {
            if (current in hosts) return true
            val dot = current.indexOf('.')
            if (dot < 0) return false
            current = current.substring(dot + 1)
        }
        return false
    }

    fun shouldBlock(store: BrowserStore, requestHost: String, pageHost: String): Boolean {
        if (!store.snapshot.settings.shieldEnabled) return false
        if (requestHost.isEmpty() || pageHost.isEmpty()) return false
        if (sameSite(requestHost, pageHost)) return false
        if (store.snapshot.relaxed.any { UrlKit.hostMatches(pageHost, it) }) return false
        val matched = listed(requestHost)
        if (matched) blocked += 1
        return matched
    }

    private fun sameSite(a: String, b: String): Boolean =
        a == b || a.endsWith(".$b") || b.endsWith(".$a")
}
