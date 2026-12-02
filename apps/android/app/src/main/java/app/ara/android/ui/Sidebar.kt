package app.ara.android.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.KeyboardArrowDown
import androidx.compose.material.icons.filled.KeyboardArrowRight
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.filled.Star
import androidx.compose.material.icons.filled.List
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.ara.android.BrowserStore
import app.ara.android.PinnedNode
import app.ara.android.Space
import app.ara.android.Tab
import app.ara.android.TabState
import app.ara.android.WebHost

@Composable
fun SidebarPanel(
    store: BrowserStore,
    host: WebHost,
    onClose: () -> Unit,
    onSettings: () -> Unit,
    onNewSpace: () -> Unit,
    onActions: (Long) -> Unit,
) {
    val colors = LocalAra.current
    val snap = store.snapshot
    val space = store.space(snap.activeSpace) ?: return

    Surface(
        modifier = Modifier.fillMaxHeight().fillMaxWidth(0.88f),
        color = colors.card,
        shadowElevation = 14.dp,
    ) {
        Column(Modifier.fillMaxSize().statusBarsPadding().navigationBarsPadding()) {
            Row(
                modifier = Modifier.fillMaxWidth().padding(start = 16.dp, end = 4.dp, top = 10.dp, bottom = 4.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Mark(24.dp)
                Spacer(Modifier.width(10.dp))
                Column {
                    Text(space.name, style = MaterialTheme.typography.titleMedium, color = colors.text)
                    Text("Space", fontSize = 11.sp, color = colors.text3)
                }
                Spacer(Modifier.weight(1f))
                IconAction(Icons.Filled.Close, "Close", onClose)
            }

            Column(Modifier.weight(1f).verticalScroll(rememberScrollState())) {
                if (space.favorites.isNotEmpty()) {
                    FavoritesGrid(store, host, space, onActions)
                }

                SectionHeader(
                    label = "Bookmarks",
                    action = "New folder",
                    onAction = { store.createFolder(null, "New Folder") },
                )
                if (space.pinned.isEmpty()) {
                    Row(
                        modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Icon(Icons.Filled.Star, null, tint = colors.text3, modifier = Modifier.size(15.dp))
                        Spacer(Modifier.width(9.dp))
                        Text("Pin tabs here to keep them", fontSize = 13.sp, color = colors.text3)
                    }
                } else {
                    PinnedNodes(store, host, space.pinned, 0, onActions)
                }

                SectionHeader(
                    label = "Tabs",
                    action = if (space.today.isNotEmpty()) "Clear" else null,
                    onAction = { store.clearToday() },
                )
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 8.dp)
                        .clip(RoundedCornerShape(8.dp))
                        .clickable { store.newTab() }
                        .padding(horizontal = 9.dp, vertical = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(Icons.Filled.Add, null, tint = colors.text2, modifier = Modifier.size(16.dp))
                    Spacer(Modifier.width(10.dp))
                    Text("New Tab", fontSize = 13.sp, color = colors.text)
                }
                for (id in space.today) {
                    val tab = store.tab(id) ?: continue
                    TabRow(store, host, tab, 0, onActions)
                }
                Spacer(Modifier.height(10.dp))
            }

            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 6.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                IconAction(Icons.Filled.Settings, "Settings", onSettings)
                Row(
                    modifier = Modifier.weight(1f).horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.Center,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    for (item in snap.spaces) {
                        SpaceDot(item, item.id == space.id) { store.switchSpace(item.id) }
                    }
                }
                IconAction(Icons.Filled.Add, "New space", onNewSpace)
            }
        }
    }
}

@Composable
private fun FavoritesGrid(store: BrowserStore, host: WebHost, space: Space, onActions: (Long) -> Unit) {
    Column(Modifier.padding(horizontal = 8.dp, vertical = 6.dp)) {
        for (row in space.favorites.chunked(4)) {
            Row(Modifier.fillMaxWidth()) {
                for (id in row) {
                    val tab = store.tab(id)
                    if (tab != null) {
                        FavoriteTile(store, host, tab, Modifier.weight(1f), onActions)
                    } else {
                        Spacer(Modifier.weight(1f))
                    }
                }
                repeat(4 - row.size) { Spacer(Modifier.weight(1f)) }
            }
        }
    }
}

@Composable
private fun FavoriteTile(
    store: BrowserStore,
    host: WebHost,
    tab: Tab,
    modifier: Modifier,
    onActions: (Long) -> Unit,
) {
    val colors = LocalAra.current
    val active = store.snapshot.activeTab == tab.id
    Column(
        modifier = modifier
            .clip(RoundedCornerShape(10.dp))
            .background(if (active) colors.hover else Color.Transparent)
            .pointerInput(tab.id) {
                detectTapGestures(
                    onTap = { store.activate(tab.id) },
                    onLongPress = { onActions(tab.id) },
                )
            }
            .padding(vertical = 7.dp, horizontal = 4.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Favicon(tab.url, host, 40.dp)
        Spacer(Modifier.height(5.dp))
        Text(
            text = tab.displayTitle(),
            fontSize = 11.sp,
            color = if (tab.state == TabState.SLEEPING) colors.text2 else colors.text,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

@Composable
private fun PinnedNodes(
    store: BrowserStore,
    host: WebHost,
    nodes: List<PinnedNode>,
    depth: Int,
    onActions: (Long) -> Unit,
) {
    val colors = LocalAra.current
    for (node in nodes) {
        when (node) {
            is PinnedNode.Item -> {
                val tab = store.tab(node.id)
                if (tab != null) TabRow(store, host, tab, depth, onActions)
            }
            is PinnedNode.Folder -> {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(start = (8 + depth * 14).dp, end = 6.dp)
                        .clip(RoundedCornerShape(8.dp))
                        .clickable { store.toggleFolder(node.id) }
                        .padding(horizontal = 8.dp, vertical = 7.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(
                        imageVector = if (node.collapsed) Icons.Filled.KeyboardArrowRight else Icons.Filled.KeyboardArrowDown,
                        contentDescription = null,
                        tint = colors.text3,
                        modifier = Modifier.size(16.dp),
                    )
                    Spacer(Modifier.width(6.dp))
                    Text(
                        text = node.name,
                        fontSize = 13.sp,
                        color = colors.text,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                if (!node.collapsed) {
                    PinnedNodes(store, host, node.children, depth + 1, onActions)
                }
            }
        }
    }
}

@Composable
private fun TabRow(
    store: BrowserStore,
    host: WebHost,
    tab: Tab,
    depth: Int,
    onActions: (Long) -> Unit,
) {
    val colors = LocalAra.current
    val active = store.snapshot.activeTab == tab.id
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(start = (8 + depth * 14).dp, end = 6.dp, top = 1.dp, bottom = 1.dp)
            .clip(RoundedCornerShape(8.dp))
            .background(if (active) colors.hover else Color.Transparent)
            .pointerInput(tab.id) {
                detectTapGestures(
                    onTap = { store.activate(tab.id) },
                    onLongPress = { onActions(tab.id) },
                )
            }
            .padding(start = 9.dp, end = 2.dp, top = 5.dp, bottom = 5.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (tab.internal) {
            Icon(Icons.Filled.List, null, tint = colors.text2, modifier = Modifier.size(18.dp))
        } else {
            Favicon(tab.url, host, 18.dp)
        }
        Spacer(Modifier.width(9.dp))
        Text(
            text = tab.displayTitle(),
            fontSize = 13.sp,
            color = if (tab.state == TabState.SLEEPING) colors.text2 else colors.text,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(1f),
        )
        if (tab.homeUrl != null && tab.homeUrl != tab.url) {
            IconButton(onClick = { store.resetTab(tab.id) }, modifier = Modifier.size(26.dp)) {
                Icon(Icons.Filled.Refresh, "Back to pinned page", tint = colors.text3, modifier = Modifier.size(14.dp))
            }
        }
        IconButton(onClick = { store.closeTab(tab.id) }, modifier = Modifier.size(26.dp)) {
            Icon(Icons.Filled.Close, "Close", tint = colors.text3, modifier = Modifier.size(14.dp))
        }
    }
}

@Composable
private fun SectionHeader(label: String, action: String?, onAction: () -> Unit) {
    val colors = LocalAra.current
    Row(
        modifier = Modifier.fillMaxWidth().padding(start = 16.dp, end = 8.dp, top = 14.dp, bottom = 2.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = label,
            fontSize = 11.sp,
            fontWeight = FontWeight.Medium,
            color = colors.text3,
            letterSpacing = 0.4.sp,
        )
        Spacer(Modifier.weight(1f))
        if (action != null) {
            TextButton(onClick = onAction, modifier = Modifier.height(30.dp)) {
                Text(action, fontSize = 12.sp, color = colors.text2)
            }
        }
    }
}

@Composable
private fun SpaceDot(space: Space, active: Boolean, onClick: () -> Unit) {
    val colors = LocalAra.current
    val accent = parseAccent(space.accent, colors.accent)
    Box(
        modifier = Modifier
            .padding(horizontal = 3.dp)
            .size(26.dp)
            .clip(CircleShape)
            .background(if (active) accent.copy(alpha = 0.16f) else Color.Transparent)
            .clickable { onClick() },
        contentAlignment = Alignment.Center,
    ) {
        Box(
            Modifier
                .size(if (active) 13.dp else 10.dp)
                .clip(CircleShape)
                .background(if (active) accent else colors.text3),
        )
    }
}
