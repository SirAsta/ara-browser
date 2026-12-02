package app.ara.android.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Edit
import androidx.compose.material.icons.filled.Home
import androidx.compose.material.icons.filled.List
import androidx.compose.material.icons.filled.Share
import androidx.compose.material.icons.filled.Star
import androidx.compose.material3.Icon
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.ara.android.BrowserStore
import app.ara.android.WebHost

@Composable
fun TabActionsSheet(
    store: BrowserStore,
    host: WebHost,
    tabId: Long,
    onClose: () -> Unit,
    onRename: () -> Unit,
) {
    val colors = LocalAra.current
    val tab = store.tab(tabId) ?: return
    val context = LocalContext.current
    val pinned = store.isPinned(tabId)
    val favorite = store.isFavorite(tabId)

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
            shape = RoundedCornerShape(topStart = 18.dp, topEnd = 18.dp),
        ) {
            Column(Modifier.padding(horizontal = 10.dp, vertical = 14.dp)) {
                Row(
                    modifier = Modifier.padding(horizontal = 10.dp, vertical = 4.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Favicon(tab.url, host, 26.dp)
                    Spacer(Modifier.width(10.dp))
                    Column(Modifier.weight(1f)) {
                        Text(
                            text = tab.displayTitle(),
                            fontSize = 14.sp,
                            color = colors.text,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Text(
                            text = if (tab.internal) tab.url else hostLabel(tab.url),
                            fontSize = 11.sp,
                            color = colors.text3,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
                Spacer(Modifier.height(6.dp))

                Action(Icons.Filled.List, "Open") {
                    store.activate(tabId)
                    onClose()
                }
                if (pinned) {
                    Action(Icons.Filled.Home, "Move to Tabs") {
                        store.moveTabToToday(tabId)
                        onClose()
                    }
                } else {
                    Action(Icons.Filled.Star, "Pin to Bookmarks") {
                        store.moveTabToPinned(tabId)
                        onClose()
                    }
                }
                if (!favorite && !pinned) {
                    Action(Icons.Filled.Star, "Add to Favorites") {
                        store.moveTabToFavorites(tabId)
                        onClose()
                    }
                }
                Action(Icons.Filled.Edit, "Rename") { onRename() }
                Action(Icons.Filled.Share, "Copy Clean Link") {
                    copyCleanLink(context, tab.url)
                    onClose()
                }
                Action(Icons.Filled.Close, "Close") {
                    store.closeTab(tabId)
                    onClose()
                }
            }
        }
    }
}

@Composable
private fun Action(icon: ImageVector, label: String, onClick: () -> Unit) {
    val colors = LocalAra.current
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clickable { onClick() }
            .padding(horizontal = 10.dp, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(icon, null, tint = colors.text2, modifier = Modifier.size(18.dp))
        Spacer(Modifier.width(12.dp))
        Text(label, fontSize = 14.sp, color = colors.text)
    }
}
