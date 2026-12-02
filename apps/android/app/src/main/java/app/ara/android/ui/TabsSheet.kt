package app.ara.android.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Close
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.ara.android.BrowserStore
import app.ara.android.Tab
import app.ara.android.WebHost

@Composable
fun TabsSheet(store: BrowserStore, host: WebHost, onClose: () -> Unit) {
    val colors = LocalAra.current
    val space = store.activeSpace()
    val tabs = space?.today?.mapNotNull { store.tab(it) } ?: emptyList()

    Box(Modifier.fillMaxSize()) {
        Box(
            Modifier
                .fillMaxSize()
                .background(colors.scrim)
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                ) { onClose() },
        )
        Surface(
            modifier = Modifier.align(Alignment.BottomCenter).fillMaxWidth().navigationBarsPadding(),
            color = colors.raised,
            shape = RoundedCornerShape(topStart = 22.dp, topEnd = 22.dp),
            shadowElevation = 18.dp,
        ) {
            Column(Modifier.padding(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 10.dp)) {
                Box(
                    Modifier
                        .padding(top = 2.dp, bottom = 10.dp)
                        .size(width = 38.dp, height = 4.dp)
                        .clip(RoundedCornerShape(2.dp))
                        .background(colors.text3.copy(alpha = 0.4f))
                        .align(Alignment.CenterHorizontally),
                )
                Row(Modifier.fillMaxWidth().height(44.dp), verticalAlignment = Alignment.CenterVertically) {
                    Text("Tabs", fontSize = 18.sp, fontWeight = FontWeight.SemiBold, color = colors.text)
                    Spacer(Modifier.weight(1f))
                    TextButton(onClick = {
                        store.newTab()
                        onClose()
                    }) {
                        Text("New Tab", fontSize = 14.sp, color = colors.accent)
                    }
                }
                Spacer(Modifier.height(6.dp))
                Column(
                    Modifier
                        .heightIn(max = 440.dp)
                        .verticalScroll(rememberScrollState()),
                ) {
                    for (row in tabs.chunked(2)) {
                        Row(
                            modifier = Modifier.fillMaxWidth().padding(bottom = 10.dp),
                            horizontalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            for (tab in row) {
                                TabCard(store, host, tab, Modifier.weight(1f), onClose)
                            }
                            if (row.size == 1) Spacer(Modifier.weight(1f))
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun TabCard(
    store: BrowserStore,
    host: WebHost,
    tab: Tab,
    modifier: Modifier,
    onClose: () -> Unit,
) {
    val colors = LocalAra.current
    val active = store.snapshot.activeTab == tab.id
    Surface(
        modifier = modifier.height(104.dp).clickable {
            store.activate(tab.id)
            onClose()
        },
        color = if (active) colors.accent.copy(alpha = 0.1f) else colors.field,
        shape = RoundedCornerShape(14.dp),
        border = BorderStroke(1.dp, if (active) colors.accent.copy(alpha = 0.3f) else colors.separator),
    ) {
        Column(Modifier.padding(12.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Favicon(tab.url, host, 18.dp)
                Spacer(Modifier.weight(1f))
                IconButton(
                    onClick = { store.closeTab(tab.id) },
                    modifier = Modifier.size(28.dp),
                ) {
                    Icon(Icons.Filled.Close, "Close tab", tint = colors.text3, modifier = Modifier.size(15.dp))
                }
            }
            Spacer(Modifier.height(8.dp))
            Text(
                text = tab.displayTitle(),
                fontSize = 13.5.sp,
                fontWeight = FontWeight.Medium,
                color = colors.text,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
            )
            Spacer(Modifier.weight(1f))
            Text(
                text = if (tab.internal) tab.url else hostLabel(tab.url),
                fontSize = 11.sp,
                color = colors.text3,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}
