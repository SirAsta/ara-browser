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
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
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
            modifier = Modifier.fillMaxWidth().padding(top = 18.dp, bottom = 4.dp).height(52.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text("Settings", fontSize = 26.sp, fontWeight = FontWeight.SemiBold, color = colors.text)
            Spacer(Modifier.weight(1f))
            IconAction(Icons.Filled.Close, "Close", { store.closeActive() }, tint = colors.text2)
        }

        Group("Appearance") {
            Label("Theme")
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                ThemeMode.entries.forEach { mode ->
                    Choice(
                        label = mode.name.lowercase().replaceFirstChar { it.uppercase() },
                        selected = snap.settings.theme == mode,
                        onClick = { store.setTheme(mode) },
                        modifier = Modifier.weight(1f),
                    )
                }
            }
            Spacer(Modifier.height(16.dp))
            Divider()
            Toggle(
                title = "Reduce motion",
                subtitle = "Skip the slide and fade animations",
                checked = snap.settings.reduceMotion,
                onChange = { store.setReduceMotion(it) },
            )
        }

        Group("Search") {
            for ((name, template) in UrlKit.engines) {
                val selected = snap.settings.searchTemplate == template
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(52.dp)
                        .clickable { store.setSearch(template) },
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(Icons.Filled.Search, null, tint = colors.text3, modifier = Modifier.size(16.dp))
                    Spacer(Modifier.width(12.dp))
                    Text(name, fontSize = 15.sp, color = colors.text, modifier = Modifier.weight(1f))
                    if (selected) {
                        Icon(Icons.Filled.Check, "Selected", tint = colors.accent, modifier = Modifier.size(17.dp))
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
                        modifier = Modifier.weight(1f),
                    )
                }
            }
            Spacer(Modifier.height(14.dp))
            Divider()
            Row(Modifier.fillMaxWidth().height(52.dp), verticalAlignment = Alignment.CenterVertically) {
                TextButton(onClick = { store.clearToday() }) {
                    Text("Clear Today", color = colors.text2, fontSize = 14.sp)
                }
                Spacer(Modifier.weight(1f))
                TextButton(onClick = { store.clearHistory() }) {
                    Text("Clear History", color = colors.text2, fontSize = 14.sp)
                }
            }
        }

        Group("Shield") {
            Toggle(
                title = "Block ads and trackers",
                subtitle = "EasyList and EasyPrivacy · ${Shield.blocked} blocked",
                checked = snap.settings.shieldEnabled,
                onChange = { store.setShield(it) },
            )
            if (snap.relaxed.isNotEmpty()) {
                Divider()
                for (hostName in snap.relaxed.toList().sorted()) {
                    Row(
                        Modifier.fillMaxWidth().height(50.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(hostName, fontSize = 14.sp, color = colors.text2, modifier = Modifier.weight(1f))
                        TextButton(onClick = { store.unrelax(hostName) }) {
                            Text("Block again", fontSize = 13.sp, color = colors.accent)
                        }
                    }
                }
            }
        }

        Group("About") {
            Column(Modifier.padding(vertical = 14.dp)) {
                Text("Ara 0.1.0 for Android", fontSize = 15.sp, color = colors.text)
                Spacer(Modifier.height(6.dp))
                Text(
                    text = "No account. No telemetry. Everything lives on this device.",
                    fontSize = 12.5.sp,
                    color = colors.text3,
                )
            }
        }

        Spacer(Modifier.height(40.dp))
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
        letterSpacing = 0.6.sp,
        modifier = Modifier.padding(top = 26.dp, bottom = 10.dp, start = 2.dp),
    )
    Surface(
        color = colors.card,
        shape = RoundedCornerShape(16.dp),
        border = androidx.compose.foundation.BorderStroke(1.dp, colors.separator),
        modifier = Modifier.fillMaxWidth(),
    ) {
        Column(Modifier.padding(horizontal = 16.dp, vertical = 6.dp)) { content() }
    }
}

@Composable
private fun Label(text: String) {
    Text(
        text = text,
        fontSize = 13.sp,
        color = LocalAra.current.text2,
        modifier = Modifier.padding(top = 12.dp, bottom = 10.dp),
    )
}

@Composable
private fun Divider() {
    Box1()
}

@Composable
private fun Box1() {
    androidx.compose.foundation.layout.Box(
        Modifier.fillMaxWidth().height(1.dp).background(LocalAra.current.separator),
    )
}

@Composable
private fun Toggle(title: String, subtitle: String, checked: Boolean, onChange: (Boolean) -> Unit) {
    val colors = LocalAra.current
    Row(Modifier.fillMaxWidth().height(62.dp), verticalAlignment = Alignment.CenterVertically) {
        Column(Modifier.weight(1f)) {
            Text(title, fontSize = 15.sp, color = colors.text)
            Spacer(Modifier.height(3.dp))
            Text(subtitle, fontSize = 12.sp, color = colors.text3)
        }
        Switch(checked = checked, onCheckedChange = onChange)
    }
}

@Composable
fun Choice(
    label: String,
    selected: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = LocalAra.current
    Surface(
        onClick = onClick,
        shape = RoundedCornerShape(10.dp),
        color = if (selected) colors.accent.copy(alpha = 0.14f) else colors.field,
        modifier = modifier,
    ) {
        Text(
            text = label,
            fontSize = 13.sp,
            color = if (selected) colors.accent else colors.text2,
            modifier = Modifier.padding(vertical = 10.dp),
            textAlign = androidx.compose.ui.text.style.TextAlign.Center,
        )
    }
}
