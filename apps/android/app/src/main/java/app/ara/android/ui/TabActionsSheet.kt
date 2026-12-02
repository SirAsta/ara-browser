package app.ara.android.ui

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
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
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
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
    var entered by remember { mutableStateOf(false) }
    val reveal by animateFloatAsState(if (entered) 1f else 0f, tween(200), label = "actions")

    LaunchedEffect(Unit) { entered = true }

    Box(Modifier.fillMaxSize()) {
        Box(
            Modifier
                .fillMaxSize()
                .background(colors.scrim.copy(alpha = colors.scrim.alpha * reveal))
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                ) { onClose() },
        )
        Surface(
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .fillMaxWidth()
                .navigationBarsPadding()
                .graphicsLayer {
                    alpha = reveal
                    translationY = 64f * (1f - reveal)
                },
            color = colors.raised,
            shape = RoundedCornerShape(topStart = 22.dp, topEnd = 22.dp),
            shadowElevation = 18.dp,
        ) {
            Column(Modifier.padding(start = 14.dp, end = 14.dp, top = 8.dp, bottom = 12.dp)) {
                Box(
                    Modifier
                        .padding(top = 2.dp, bottom = 12.dp)
                        .size(width = 38.dp, height = 4.dp)
                        .clip(RoundedCornerShape(2.dp))
                        .background(colors.text3.copy(alpha = 0.4f))
                        .align(Alignment.CenterHorizontally),
                )
                Row(
                    modifier = Modifier.padding(start = 8.dp, end = 8.dp, bottom = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Favicon(tab.url, host, 30.dp)
                    Spacer(Modifier.width(12.dp))
                    Column(Modifier.weight(1f)) {
                        Text(
                            text = tab.displayTitle(),
                            fontSize = 15.5.sp,
                            fontWeight = FontWeight.Medium,
                            color = colors.text,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Text(
                            text = if (tab.internal) tab.url else hostLabel(tab.url),
                            fontSize = 12.sp,
                            color = colors.text3,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
                Spacer(Modifier.height(4.dp))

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
            .height(52.dp)
            .clip(RoundedCornerShape(10.dp))
            .clickable { onClick() }
            .padding(horizontal = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(icon, null, tint = colors.text2, modifier = Modifier.size(20.dp))
        Spacer(Modifier.width(14.dp))
        Text(label, fontSize = 15.sp, color = colors.text)
    }
}
