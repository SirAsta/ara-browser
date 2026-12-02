package app.ara.android.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Search
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.ara.android.BrowserStore
import app.ara.android.Shield
import app.ara.android.ThemeMode
import app.ara.android.UrlKit
import app.ara.android.WebHost

@Composable
fun SettingsPage(store: BrowserStore, host: WebHost) {
    val colors = LocalAra.current
    val snap = store.snapshot

    Column(
        Modifier
            .fillMaxSize()
            .background(colors.card)
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 20.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(top = 10.dp, bottom = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text("Settings", style = MaterialTheme.typography.titleLarge, color = colors.text)
            Spacer(Modifier.weight(1f))
            IconAction(Icons.Filled.Close, "Close", { store.closeActive() })
        }

        Group("Appearance") {
            Label("Theme")
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                ThemeMode.entries.forEach { mode ->
                    Choice(
                        label = mode.name.lowercase().replaceFirstChar { it.uppercase() },
                        selected = snap.settings.theme == mode,
                        onClick = { store.setTheme(mode) },
                    )
                }
            }
            Spacer(Modifier.height(14.dp))
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f)) {
                    Text("Reduce motion", fontSize = 14.sp, color = colors.text)
                    Text("Skip the slide and fade animations", fontSize = 11.sp, color = colors.text3)
                }
                Switch(
                    checked = snap.settings.reduceMotion,
                    onCheckedChange = { store.setReduceMotion(it) },
                )
            }
        }

        Group("Search") {
            for ((name, template) in UrlKit.engines) {
                val selected = snap.settings.searchTemplate == template
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(8.dp))
                        .clickable { store.setSearch(template) }
                        .padding(vertical = 9.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(Icons.Filled.Search, null, tint = colors.text3, modifier = Modifier.size(15.dp))
                    Spacer(Modifier.width(10.dp))
                    Text(name, fontSize = 14.sp, color = colors.text, modifier = Modifier.weight(1f))
                    if (selected) {
                        Icon(Icons.Filled.Check, "Selected", tint = colors.accent, modifier = Modifier.size(16.dp))
                    }
                }
            }
        }

        Group("Tabs") {
            Label("Archive after")
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                listOf(
                    "Off" to 0L,
                    "6h" to 6 * 60 * 60 * 1000L,
                    "12h" to 12 * 60 * 60 * 1000L,
                    "24h" to 24 * 60 * 60 * 1000L,
                ).forEach { (label, value) ->
                    Choice(
                        label = label,
                        selected = snap.settings.archiveAfterMs == value,
                        onClick = { store.setArchiveAfter(value) },
                    )
                }
            }
            Spacer(Modifier.height(6.dp))
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                TextButton(onClick = { store.clearToday() }, modifier = Modifier.padding(0.dp)) {
                    Text("Clear Today", color = colors.text2, fontSize = 13.sp)
                }
                Spacer(Modifier.weight(1f))
                TextButton(onClick = { store.clearHistory() }) {
                    Text("Clear History", color = colors.text2, fontSize = 13.sp)
                }
            }
        }

        Group("Shield") {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f)) {
                    Text("Block ads and trackers", fontSize = 14.sp, color = colors.text)
                    Text(
                        text = "EasyList and EasyPrivacy hosts · ${Shield.blocked} blocked this session",
                        fontSize = 11.sp,
                        color = colors.text3,
                    )
                }
                Switch(
                    checked = snap.settings.shieldEnabled,
                    onCheckedChange = { store.setShield(it) },
                )
            }
            if (snap.relaxed.isEmpty()) {
                Text(
                    text = "No sites allow ads through.",
                    fontSize = 12.sp,
                    color = colors.text3,
                    modifier = Modifier.padding(top = 10.dp),
                )
            } else {
                Spacer(Modifier.height(6.dp))
                for (hostName in snap.relaxed.toList().sorted()) {
                    Row(Modifier.fillMaxWidth().padding(vertical = 5.dp), verticalAlignment = Alignment.CenterVertically) {
                        Text(hostName, fontSize = 13.sp, color = colors.text2, modifier = Modifier.weight(1f))
                        TextButton(onClick = { store.unrelax(hostName) }) {
                            Text("Block again", fontSize = 12.sp, color = colors.accent)
                        }
                    }
                }
            }
        }

        Group("About") {
            Text("Ara 0.1.0 for Android", fontSize = 14.sp, color = colors.text)
            Spacer(Modifier.height(4.dp))
            Text(
                text = "No account. No telemetry. Everything lives on this device.",
                fontSize = 12.sp,
                color = colors.text3,
            )
        }

        Spacer(Modifier.height(32.dp))
    }
}

@Composable
private fun Group(title: String, content: @Composable () -> Unit) {
    val colors = LocalAra.current
    Text(
        text = title,
        fontSize = 11.sp,
        fontWeight = FontWeight.Medium,
        color = colors.text3,
        letterSpacing = 0.4.sp,
        modifier = Modifier.padding(top = 18.dp, bottom = 6.dp, start = 2.dp),
    )
    Surface(color = colors.field, shape = RoundedCornerShape(12.dp), modifier = Modifier.fillMaxWidth()) {
        Column(Modifier.padding(horizontal = 14.dp, vertical = 12.dp)) { content() }
    }
}

@Composable
private fun Label(text: String) {
    Text(
        text = text,
        fontSize = 12.sp,
        color = LocalAra.current.text2,
        modifier = Modifier.padding(bottom = 8.dp),
    )
}

@Composable
fun Choice(label: String, selected: Boolean, onClick: () -> Unit) {
    val colors = LocalAra.current
    Surface(
        onClick = onClick,
        shape = RoundedCornerShape(8.dp),
        color = if (selected) colors.accent.copy(alpha = 0.14f) else colors.card,
    ) {
        Text(
            text = label,
            fontSize = 12.sp,
            color = if (selected) colors.accent else colors.text2,
            modifier = Modifier.padding(horizontal = 12.dp, vertical = 7.dp),
        )
    }
}
