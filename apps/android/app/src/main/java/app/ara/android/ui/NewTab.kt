package app.ara.android.ui

import androidx.compose.foundation.BorderStroke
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
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Search
import androidx.compose.material3.Icon
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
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
    val favorites = space?.favorites?.mapNotNull { store.tab(it) }?.take(8) ?: emptyList()
    val recents = snap.archive.take(4)

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(colors.card)
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 24.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Spacer(Modifier.height(64.dp))
        Mark(54.dp)
        Spacer(Modifier.height(16.dp))
        Text("Ara", fontSize = 21.sp, fontWeight = FontWeight.SemiBold, color = colors.text)
        Spacer(Modifier.height(6.dp))
        Text("A fast, calm, private browser", fontSize = 12.5.sp, color = colors.text2)
        Spacer(Modifier.height(30.dp))

        Surface(
            onClick = onSearch,
            shape = RoundedCornerShape(25.dp),
            color = colors.raised,
            shadowElevation = 7.dp,
            modifier = Modifier.fillMaxWidth().height(50.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxSize().padding(start = 17.dp, end = 15.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(Icons.Filled.Search, null, tint = colors.text2, modifier = Modifier.size(17.dp))
                Spacer(Modifier.width(11.dp))
                Text(
                    text = "Search $engine or type a URL",
                    fontSize = 14.5.sp,
                    color = colors.text3,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }

        if (favorites.isNotEmpty()) {
            Spacer(Modifier.height(38.dp))
            SectionLabel("Shortcuts")
            Spacer(Modifier.height(14.dp))
            Column(Modifier.fillMaxWidth()) {
                for (row in favorites.chunked(4)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        for (tab in row) {
                            ShortcutTile(store, host, tab, Modifier.weight(1f))
                        }
                        repeat(4 - row.size) { Spacer(Modifier.weight(1f)) }
                    }
                    Spacer(Modifier.height(10.dp))
                }
            }
        }

        if (recents.isNotEmpty()) {
            Spacer(Modifier.height(30.dp))
            SectionLabel("Jump back in")
            Spacer(Modifier.height(14.dp))
            Column(Modifier.fillMaxWidth()) {
                for (row in recents.withIndex().chunked(2)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        for (entry in row) {
                            RecentCard(store, host, entry.value, entry.index, Modifier.weight(1f))
                        }
                        if (row.size == 1) Spacer(Modifier.weight(1f))
                    }
                    Spacer(Modifier.height(10.dp))
                }
            }
        }

        Spacer(Modifier.height(44.dp))
    }
}

@Composable
private fun SectionLabel(text: String) {
    val colors = LocalAra.current
    Text(
        text = text,
        fontSize = 12.5.sp,
        color = colors.text2,
        letterSpacing = 0.2.sp,
        modifier = Modifier.fillMaxWidth(),
    )
}

@Composable
private fun ShortcutTile(store: BrowserStore, host: WebHost, tab: app.ara.android.Tab, modifier: Modifier) {
    val colors = LocalAra.current
    val active = store.snapshot.activeTab == tab.id
    Surface(
        onClick = { store.activate(tab.id) },
        shape = RoundedCornerShape(12.dp),
        color = if (active) colors.accent.copy(alpha = 0.1f) else colors.card,
        border = BorderStroke(1.dp, if (active) colors.accent.copy(alpha = 0.35f) else colors.separator),
        shadowElevation = 2.dp,
        modifier = modifier.height(58.dp),
    ) {
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Favicon(tab.url, host, 24.dp)
            Box(
                Modifier
                    .align(Alignment.BottomCenter)
                    .padding(bottom = 7.dp)
                    .size(4.dp)
                    .clip(CircleShape)
                    .background(if (active) colors.accent else colors.text3.copy(alpha = 0.55f)),
            )
        }
    }
}

@Composable
private fun RecentCard(
    store: BrowserStore,
    host: WebHost,
    entry: Archived,
    index: Int,
    modifier: Modifier,
) {
    val colors = LocalAra.current
    Surface(
        shape = RoundedCornerShape(12.dp),
        color = colors.card,
        border = BorderStroke(1.dp, colors.separator),
        shadowElevation = 2.dp,
        modifier = modifier
            .height(112.dp)
            .clickable { store.restoreArchived(index) },
    ) {
        Column(Modifier.padding(12.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Favicon(entry.tab.url, host, 15.dp)
                Spacer(Modifier.width(7.dp))
                Text(agoLabel(entry.archivedAt), fontSize = 11.sp, color = colors.text3, maxLines = 1)
            }
            Spacer(Modifier.height(10.dp))
            Text(
                text = entry.tab.displayTitle(),
                fontSize = 13.5.sp,
                fontWeight = FontWeight.Medium,
                color = colors.text,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
            )
            Spacer(Modifier.weight(1f))
            Text(
                text = hostLabel(entry.tab.url),
                fontSize = 11.sp,
                color = colors.text3,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}
