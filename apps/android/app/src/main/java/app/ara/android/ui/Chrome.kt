package app.ara.android.ui

import android.app.Activity
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.view.View
import android.widget.Toast
import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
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
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Lock
import androidx.compose.material.icons.filled.Menu
import androidx.compose.material.icons.filled.Search
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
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
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.compose.ui.window.Dialog
import app.ara.android.BrowserStore
import app.ara.android.NEW_TAB_URL
import app.ara.android.SETTINGS_URL
import app.ara.android.TabState
import app.ara.android.UrlKit
import app.ara.android.WebHost
import kotlinx.coroutines.delay

@Composable
fun AraApp(store: BrowserStore, host: WebHost) {
    val snap = store.snapshot
    AraTheme(snap.settings.theme) {
        val colors = LocalAra.current
        val context = LocalContext.current
        var drawer by remember { mutableStateOf(false) }
        var command by remember { mutableStateOf(false) }
        var tabsOpen by remember { mutableStateOf(false) }
        var actions by remember { mutableStateOf<Long?>(null) }
        var newSpace by remember { mutableStateOf(false) }
        var renameTab by remember { mutableStateOf<Long?>(null) }
        val active = store.activeTab()

        LaunchedEffect(active?.id, active?.url) {
            host.show(active)
        }
        LaunchedEffect(Unit) {
            while (true) {
                delay(60_000L)
                store.archiveIdle()
                store.sleepIdle()
            }
        }

        BackHandler {
            when {
                command -> command = false
                tabsOpen -> tabsOpen = false
                actions != null -> actions = null
                drawer -> drawer = false
                host.goBack() -> Unit
                else -> {
                    (context as? Activity)?.moveTaskToBack(true)
                    Unit
                }
            }
        }

        Box(Modifier.fillMaxSize().background(colors.backdrop)) {
            Column(Modifier.fillMaxSize().statusBarsPadding().navigationBarsPadding()) {
                TopBar(
                    store = store,
                    host = host,
                    onMenu = { drawer = true },
                    onAddress = { command = true },
                    onTabs = { tabsOpen = true },
                    onNewTab = { store.newTab() },
                )
                Box(Modifier.weight(1f).fillMaxWidth().padding(6.dp)) {
                    Surface(
                        shape = RoundedCornerShape(14.dp),
                        color = colors.card,
                        modifier = Modifier.fillMaxSize(),
                    ) {
                        Box(Modifier.fillMaxSize()) {
                            WebSurface(
                                host = host,
                                tab = active,
                                visible = active != null && !active.internal,
                                modifier = Modifier.fillMaxSize(),
                            )
                            when {
                                active == null || active.url == NEW_TAB_URL -> NewTab(
                                    store = store,
                                    host = host,
                                    onSearch = { command = true },
                                    onSidebar = { drawer = true },
                                )
                                active.url == SETTINGS_URL -> SettingsPage(store = store, host = host)
                            }
                        }
                    }
                }
            }

            AnimatedVisibility(
                visible = drawer,
                enter = if (snap.settings.reduceMotion) EnterTransition.None else fadeIn(),
                exit = if (snap.settings.reduceMotion) ExitTransition.None else fadeOut(),
            ) {
                Box(
                    Modifier
                        .fillMaxSize()
                        .background(colors.scrim)
                        .clickable(
                            interactionSource = remember { MutableInteractionSource() },
                            indication = null,
                        ) { drawer = false },
                )
            }
            AnimatedVisibility(
                visible = drawer,
                enter = if (snap.settings.reduceMotion) EnterTransition.None else slideInHorizontally { -it },
                exit = if (snap.settings.reduceMotion) ExitTransition.None else slideOutHorizontally { -it },
                modifier = Modifier.align(Alignment.CenterStart),
            ) {
                SidebarPanel(
                    store = store,
                    host = host,
                    onClose = { drawer = false },
                    onSettings = {
                        drawer = false
                        store.openSettings()
                    },
                    onNewSpace = { newSpace = true },
                    onActions = { actions = it },
                )
            }

            if (command) {
                CommandBar(
                    store = store,
                    onClose = { command = false },
                    onNewSpace = { newSpace = true },
                )
            }
            if (tabsOpen) {
                TabsSheet(store = store, host = host, onClose = { tabsOpen = false })
            }
            actions?.let { tabId ->
                TabActionsSheet(
                    store = store,
                    host = host,
                    tabId = tabId,
                    onClose = { actions = null },
                    onRename = {
                        actions = null
                        renameTab = tabId
                    },
                )
            }

            if (newSpace) {
                TextDialog(
                    title = "New Space",
                    initial = "",
                    confirm = "Create",
                    onDismiss = { newSpace = false },
                    onConfirm = { name ->
                        newSpace = false
                        if (name.isNotBlank()) store.addSpace(name, false)
                    },
                )
            }
            renameTab?.let { tabId ->
                val tab = store.tab(tabId)
                if (tab != null) {
                    TextDialog(
                        title = "Rename Tab",
                        initial = tab.displayTitle(),
                        confirm = "Rename",
                        onDismiss = { renameTab = null },
                        onConfirm = { name ->
                            renameTab = null
                            store.renameTab(tabId, name)
                        },
                    )
                }
            }
        }
    }
}

@Composable
private fun TopBar(
    store: BrowserStore,
    host: WebHost,
    onMenu: () -> Unit,
    onAddress: () -> Unit,
    onTabs: () -> Unit,
    onNewTab: () -> Unit,
) {
    val colors = LocalAra.current
    val active = store.activeTab()
    val url = active?.url ?: ""
    val internal = active == null || UrlKit.isInternal(url)
    val count = store.activeSpace()?.today?.size ?: 0

    Column {
        Row(
            modifier = Modifier.fillMaxWidth().height(52.dp).padding(horizontal = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            IconAction(Icons.Filled.Menu, "Spaces and tabs", onMenu)
            Spacer(Modifier.width(2.dp))
            Surface(
                onClick = onAddress,
                shape = RoundedCornerShape(11.dp),
                color = colors.field,
                modifier = Modifier.weight(1f).height(38.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxSize().padding(horizontal = 11.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(
                        imageVector = if (!internal && url.startsWith("https")) Icons.Filled.Lock else Icons.Filled.Search,
                        contentDescription = null,
                        tint = colors.text2,
                        modifier = Modifier.size(13.dp),
                    )
                    Spacer(Modifier.width(7.dp))
                    if (internal) {
                        Text(
                            text = if (url == SETTINGS_URL) "Settings" else "New Tab",
                            fontSize = 13.sp,
                            color = colors.text2,
                            maxLines = 1,
                        )
                    } else {
                        Text(
                            text = hostLabel(url),
                            fontSize = 13.sp,
                            color = colors.text,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Text(
                            text = pathLabel(url),
                            fontSize = 13.sp,
                            color = colors.text3,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
            }
            Spacer(Modifier.width(2.dp))
            IconAction(Icons.Filled.Add, "New tab", onNewTab)
            Surface(
                onClick = onTabs,
                shape = RoundedCornerShape(9.dp),
                color = colors.field,
            ) {
                Box(Modifier.size(38.dp), contentAlignment = Alignment.Center) {
                    Text(
                        text = count.toString(),
                        fontSize = 13.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = colors.text,
                    )
                }
            }
            Spacer(Modifier.width(4.dp))
        }
        if (host.progress > 0.01f && host.progress < 0.99f) {
            LinearProgressIndicator(
                progress = { host.progress },
                modifier = Modifier.fillMaxWidth().height(2.dp),
                color = colors.accent,
                trackColor = Color.Transparent,
            )
        } else {
            Spacer(Modifier.height(2.dp))
        }
    }
}

@Composable
fun WebSurface(host: WebHost, tab: app.ara.android.Tab?, visible: Boolean, modifier: Modifier) {
    AndroidView(
        factory = { context -> host.view(context) },
        modifier = modifier,
        update = { view ->
            view.visibility = if (visible) View.VISIBLE else View.INVISIBLE
            host.show(tab)
        },
    )
}

@Composable
fun TextDialog(
    title: String,
    initial: String,
    confirm: String,
    onDismiss: () -> Unit,
    onConfirm: (String) -> Unit,
) {
    val colors = LocalAra.current
    var value by remember { mutableStateOf(initial) }
    val focus = remember { FocusRequester() }
    Dialog(onDismissRequest = onDismiss) {
        Surface(shape = RoundedCornerShape(16.dp), color = colors.raised) {
            Column(Modifier.padding(20.dp)) {
                Text(title, style = MaterialTheme.typography.titleMedium, color = colors.text)
                Spacer(Modifier.height(14.dp))
                BasicTextField(
                    value = value,
                    onValueChange = { value = it },
                    singleLine = true,
                    textStyle = TextStyle(fontSize = 15.sp, color = colors.text),
                    cursorBrush = SolidColor(colors.accent),
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                    keyboardActions = KeyboardActions(onDone = { onConfirm(value) }),
                    modifier = Modifier
                        .fillMaxWidth()
                        .focusRequester(focus)
                        .background(colors.field, RoundedCornerShape(10.dp))
                        .padding(horizontal = 12.dp, vertical = 11.dp),
                )
                Spacer(Modifier.height(14.dp))
                Row(Modifier.fillMaxWidth(), horizontalArrangement = androidx.compose.foundation.layout.Arrangement.End) {
                    TextButton(onClick = onDismiss) { Text("Cancel", color = colors.text2) }
                    Spacer(Modifier.width(6.dp))
                    Button(onClick = { onConfirm(value) }) { Text(confirm) }
                }
            }
        }
    }
    LaunchedEffect(Unit) { focus.requestFocus() }
}

fun copyCleanLink(context: Context, url: String) {
    val manager = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
    manager.setPrimaryClip(ClipData.newPlainText("Ara", UrlKit.cleanUrl(url)))
    Toast.makeText(context, "Copied clean link", Toast.LENGTH_SHORT).show()
}
