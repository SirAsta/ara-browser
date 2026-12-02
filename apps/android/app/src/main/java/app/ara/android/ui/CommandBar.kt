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
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Home
import androidx.compose.material.icons.filled.List
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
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
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.ara.android.BrowserStore
import app.ara.android.Ranking
import app.ara.android.UrlKit

private val commandEntries = listOf(
    Ranking.CommandEntry("new_tab", "New Tab"),
    Ranking.CommandEntry("new_space", "New Space"),
    Ranking.CommandEntry("settings", "Settings"),
    Ranking.CommandEntry("close_tab", "Close Tab"),
    Ranking.CommandEntry("shield", "Toggle Shield for This Site"),
    Ranking.CommandEntry("copy", "Copy Clean Link"),
    Ranking.CommandEntry("clear_today", "Clear Today"),
)

@Composable
fun CommandBar(store: BrowserStore, onClose: () -> Unit, onNewSpace: () -> Unit) {
    val colors = LocalAra.current
    val context = LocalContext.current
    val snap = store.snapshot
    var query by remember { mutableStateOf("") }
    var entered by remember { mutableStateOf(false) }
    val results = remember(query, snap.nonce) {
        Ranking.rank(query, store.rankingContext(commandEntries))
    }
    val focus = remember { FocusRequester() }
    val reveal by animateFloatAsState(if (entered) 1f else 0f, tween(170), label = "command")

    fun runItem(item: Ranking.Item) {
        when (item) {
            is Ranking.Item.Navigate -> store.navigate(item.url)
            is Ranking.Item.Search -> store.navigate(item.url)
            is Ranking.Item.SiteSearch -> store.navigate(item.url)
            is Ranking.Item.SwitchTab -> store.activate(item.id)
            is Ranking.Item.OpenArchived -> store.restoreArchived(item.index)
            is Ranking.Item.History -> store.navigate(item.url)
            is Ranking.Item.Command -> when (item.id) {
                "new_tab" -> store.newTab()
                "new_space" -> onNewSpace()
                "settings" -> store.openSettings()
                "close_tab" -> store.closeActive()
                "shield" -> store.activeTab()?.let { store.toggleRelax(UrlKit.hostOf(it.url)) }
                "copy" -> store.activeTab()?.let { copyCleanLink(context, it.url) }
                "clear_today" -> store.clearToday()
            }
        }
        onClose()
    }

    LaunchedEffect(Unit) {
        entered = true
        focus.requestFocus()
    }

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
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .statusBarsPadding()
                .padding(start = 12.dp, end = 12.dp, top = 48.dp),
        ) {
            Surface(
                shape = RoundedCornerShape(18.dp),
                color = colors.raised,
                shadowElevation = 20.dp,
                modifier = Modifier
                    .fillMaxWidth()
                    .graphicsLayer {
                        alpha = reveal
                        translationY = 22f * (1f - reveal)
                    }
                    .pointerInput(Unit) { awaitPointerEventScope { while (true) awaitPointerEvent() } },
            ) {
                Column {
                    Row(
                        modifier = Modifier.fillMaxWidth().height(60.dp).padding(horizontal = 16.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Icon(Icons.Filled.Search, null, tint = colors.text2, modifier = Modifier.size(19.dp))
                        Spacer(Modifier.width(12.dp))
                        BasicTextField(
                            value = query,
                            onValueChange = { query = it },
                            singleLine = true,
                            textStyle = TextStyle(fontSize = 16.5.sp, color = colors.text),
                            cursorBrush = SolidColor(colors.accent),
                            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Go),
                            keyboardActions = KeyboardActions(onGo = { results.firstOrNull()?.let { runItem(it) } }),
                            modifier = Modifier.weight(1f).focusRequester(focus),
                            decorationBox = { inner ->
                                Box {
                                    if (query.isEmpty()) {
                                        Text("Search or enter address", fontSize = 16.5.sp, color = colors.text3)
                                    }
                                    inner()
                                }
                            },
                        )
                        if (query.isNotEmpty()) {
                            IconButton(onClick = { query = "" }, modifier = Modifier.size(30.dp)) {
                                Icon(Icons.Filled.Close, "Clear", tint = colors.text3, modifier = Modifier.size(16.dp))
                            }
                        }
                    }
                    Box(Modifier.fillMaxWidth().height(1.dp).background(colors.separator))
                    LazyColumn(Modifier.fillMaxWidth().heightIn(max = 384.dp)) {
                        itemsIndexed(results) { index, item ->
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .background(if (index == 0) colors.field.copy(alpha = 0.6f) else Color.Transparent)
                                    .clickable { runItem(item) }
                                    .height(52.dp)
                                    .padding(horizontal = 16.dp),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Icon(
                                    imageVector = iconFor(item),
                                    contentDescription = null,
                                    tint = colors.text2,
                                    modifier = Modifier.size(17.dp),
                                )
                                Spacer(Modifier.width(12.dp))
                                Text(
                                    text = labelFor(item),
                                    fontSize = 14.5.sp,
                                    color = colors.text,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                    modifier = Modifier.weight(1f),
                                )
                                Spacer(Modifier.width(12.dp))
                                Text(
                                    text = metaFor(item, UrlKit.engineName(snap.settings.searchTemplate)),
                                    fontSize = 12.5.sp,
                                    color = colors.text3,
                                    maxLines = 1,
                                )
                            }
                        }
                    }
                    Box(Modifier.fillMaxWidth().height(1.dp).background(colors.separator))
                    Row(
                        modifier = Modifier.fillMaxWidth().height(44.dp).padding(horizontal = 16.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text("Return  Open", fontSize = 11.5.sp, color = colors.text3)
                        Spacer(Modifier.weight(1f))
                        Text("Back  Close", fontSize = 11.5.sp, color = colors.text3)
                    }
                }
            }
        }
    }
}

private fun labelFor(item: Ranking.Item): String = when (item) {
    is Ranking.Item.Navigate -> UrlKit.pretty(item.url)
    is Ranking.Item.Search -> item.query
    is Ranking.Item.SiteSearch -> item.query
    is Ranking.Item.SwitchTab -> item.title
    is Ranking.Item.OpenArchived -> item.title
    is Ranking.Item.History -> item.title
    is Ranking.Item.Command -> item.title
}

private fun metaFor(item: Ranking.Item, engine: String): String = when (item) {
    is Ranking.Item.Navigate -> "Open"
    is Ranking.Item.Search -> "Search $engine"
    is Ranking.Item.SiteSearch -> "Search ${item.name}"
    is Ranking.Item.SwitchTab -> "Switch to tab"
    is Ranking.Item.OpenArchived -> "Recent"
    is Ranking.Item.History -> hostLabel(item.url)
    is Ranking.Item.Command -> item.hint ?: "Command"
}

private fun iconFor(item: Ranking.Item): ImageVector = when (item) {
    is Ranking.Item.Navigate, is Ranking.Item.Search, is Ranking.Item.SiteSearch -> Icons.Filled.Search
    is Ranking.Item.SwitchTab -> Icons.Filled.List
    is Ranking.Item.OpenArchived -> Icons.Filled.Home
    is Ranking.Item.History -> Icons.Filled.Refresh
    is Ranking.Item.Command -> Icons.Filled.Settings
}
