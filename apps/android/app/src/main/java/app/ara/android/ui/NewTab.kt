package app.ara.android.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.List
import androidx.compose.material.icons.filled.Lock
import androidx.compose.material.icons.filled.Search
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.ara.android.Archived
import app.ara.android.BrowserStore
import app.ara.android.UrlKit
import app.ara.android.WebHost

@Composable
fun NewTab(
    store: BrowserStore,
    host: WebHost,
    onSearch: () -> Unit,
    onSidebar: () -> Unit,
) {
    val colors = LocalAra.current
    val snap = store.snapshot
    val space = store.space(snap.activeSpace)
    val engine = UrlKit.engineName(snap.settings.searchTemplate)
    var engineMenu by remember { mutableStateOf(false) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(colors.card)
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 22.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Spacer(Modifier.height(34.dp))
        Mark(62.dp)
        Spacer(Modifier.height(12.dp))
        Text("Ara", style = MaterialTheme.typography.titleLarge, color = colors.text)
        Spacer(Modifier.height(2.dp))
        Text("A fast, calm, private browser", fontSize = 12.sp, color = colors.text2)
        Spacer(Modifier.height(24.dp))

        Surface(
            onClick = onSearch,
            shape = RoundedCornerShape(12.dp),
            color = colors.field,
            modifier = Modifier.fillMaxWidth().height(46.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxSize().padding(horizontal = 14.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(Icons.Filled.Search, null, tint = colors.text2, modifier = Modifier.size(16.dp))
                Spacer(Modifier.width(9.dp))
                Text(
                    text = "Search $engine or type a URL",
                    fontSize = 14.sp,
                    color = colors.text2,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }

        Spacer(Modifier.height(10.dp))
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Pill(
                label = space?.name ?: "Space",
                icon = Icons.Filled.List,
                active = false,
                onClick = onSidebar,
            )
            Pill(
                label = if (snap.settings.shieldEnabled) "Shield" else "Shield off",
                icon = Icons.Filled.Lock,
                active = snap.settings.shieldEnabled,
                onClick = { store.setShield(!snap.settings.shieldEnabled) },
            )
            Box {
                Pill(
                    label = engine,
                    icon = Icons.Filled.Search,
                    active = false,
                    onClick = { engineMenu = true },
                )
                DropdownMenu(expanded = engineMenu, onDismissRequest = { engineMenu = false }) {
                    for ((name, template) in UrlKit.engines) {
                        DropdownMenuItem(
                            text = { Text(name) },
                            onClick = {
                                engineMenu = false
                                store.setSearch(template)
                            },
                        )
                    }
                }
            }
        }

        if (snap.archive.isNotEmpty()) {
            Spacer(Modifier.height(32.dp))
            Text(
                text = "Recent",
                fontSize = 11.sp,
                fontWeight = FontWeight.Medium,
                color = colors.text3,
                modifier = Modifier.fillMaxWidth(),
            )
            Spacer(Modifier.height(8.dp))
            snap.archive.take(3).forEachIndexed { index, entry ->
                RecentCard(store, host, entry, index)
            }
        }
        Spacer(Modifier.height(26.dp))
    }
}

@Composable
private fun Pill(label: String, icon: ImageVector, active: Boolean, onClick: () -> Unit) {
    val colors = LocalAra.current
    Surface(
        onClick = onClick,
        shape = RoundedCornerShape(9.dp),
        color = if (active) colors.accent.copy(alpha = 0.12f) else colors.field,
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 10.dp, vertical = 7.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(
                imageVector = icon,
                contentDescription = null,
                tint = if (active) colors.accent else colors.text2,
                modifier = Modifier.size(14.dp),
            )
            Spacer(Modifier.width(6.dp))
            Text(
                text = label,
                fontSize = 12.sp,
                color = if (active) colors.accent else colors.text2,
                maxLines = 1,
            )
        }
    }
}

@Composable
private fun RecentCard(store: BrowserStore, host: WebHost, entry: Archived, index: Int) {
    val colors = LocalAra.current
    Surface(
        color = colors.field,
        shape = RoundedCornerShape(10.dp),
        modifier = Modifier
            .fillMaxWidth()
            .padding(bottom = 8.dp)
            .clickable { store.restoreArchived(index) },
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 12.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Favicon(entry.tab.url, host, 26.dp)
            Spacer(Modifier.width(10.dp))
            Column(Modifier.weight(1f)) {
                Text(
                    text = entry.tab.displayTitle(),
                    fontSize = 13.sp,
                    color = colors.text,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Text(
                    text = agoLabel(entry.archivedAt) + " · " + hostLabel(entry.tab.url),
                    fontSize = 11.sp,
                    color = colors.text3,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}
