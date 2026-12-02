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
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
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
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.ArrowBack
import androidx.compose.material.icons.filled.ArrowForward
import androidx.compose.material.icons.filled.Home
import androidx.compose.material.icons.filled.Menu
import androidx.compose.material.icons.filled.MoreVert
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material3.Button
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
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
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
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
        val motion = snap.settings.reduceMotion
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
            Column(Modifier.fillMaxSize()) {
                TopBar(
                    store = store,
                    host = host,
                    onMenu = { drawer = true },
                    onAddress = { command = true },
                    onNewSpace = { newSpace = true },
                    onSettings = { store.openSettings() },
                )
                Box(Modifier.weight(1f).fillMaxWidth().background(colors.card)) {
                    WebSurface(
                        host = host,
                        tab = active,
                        visible = active != null && !active.internal,
                        modifier = Modifier.fillMaxSize(),
                    )
                    val page = when {
                        active == null || active.url == NEW_TAB_URL -> "new"
                        active.url == SETTINGS_URL -> "settings"
                        else -> null
                    }
                    Pages(
                        store = store,
                        host = host,
                        page = page,
                        motion = motion,
                        onSearch = { command = true },
                        onSidebar = { drawer = true },
                    )
                }
                BottomBar(
                    store = store,
                    host = host,
                    onHome = { store.navigate(NEW_TAB_URL) },
                    onTabs = { tabsOpen = true },
                )
            }

            AnimatedVisibility(
                visible = drawer,
                enter = if (motion) EnterTransition.None else fadeIn(tween(200)),
                exit = if (motion) ExitTransition.None else fadeOut(tween(160)),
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
                enter = if (motion) EnterTransition.None else slideInHorizontally(tween(280)) { -it } + fadeIn(tween(180)),
                exit = if (motion) ExitTransition.None else slideOutHorizontally(tween(220)) { -it } + fadeOut(tween(160)),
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

            AnimatedVisibility(
                visible = command,
                enter = if (motion) EnterTransition.None else fadeIn(tween(160)),
                exit = if (motion) ExitTransition.None else fadeOut(tween(120)),
            ) {
                CommandBar(
                    store = store,
                    onClose = { command = false },
                    onNewSpace = { newSpace = true },
                )
            }
            AnimatedVisibility(
                visible = tabsOpen,
                enter = if (motion) EnterTransition.None else fadeIn(tween(180)) + slideInVertically(tween(260)) { it / 3 },
                exit = if (motion) ExitTransition.None else fadeOut(tween(140)) + slideOutVertically(tween(220)) { it / 3 },
            ) {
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
private fun Pages(
    store: BrowserStore,
    host: WebHost,
    page: String?,
    motion: Boolean,
    onSearch: () -> Unit,
    onSidebar: () -> Unit,
) {
    AnimatedVisibility(
        visible = page == "new",
        enter = if (motion) EnterTransition.None else fadeIn(tween(180)) + slideInVertically(tween(240)) { it / 28 },
        exit = if (motion) ExitTransition.None else fadeOut(tween(120)),
        modifier = Modifier.fillMaxSize(),
    ) {
        NewTab(store = store, host = host, onSearch = onSearch, onSidebar = onSidebar)
    }
    AnimatedVisibility(
        visible = page == "settings",
        enter = if (motion) EnterTransition.None else fadeIn(tween(180)) + slideInVertically(tween(240)) { it / 28 },
        exit = if (motion) ExitTransition.None else fadeOut(tween(120)),
        modifier = Modifier.fillMaxSize(),
    ) {
        SettingsPage(store = store, host = host)
    }
}

@Composable
private fun TopBar(
    store: BrowserStore,
    host: WebHost,
    onMenu: () -> Unit,
    onAddress: () -> Unit,
    onNewSpace: () -> Unit,
    onSettings: () -> Unit,
) {
    val colors = LocalAra.current
    val context = LocalContext.current
    val active = store.activeTab()
    val url = active?.url ?: ""
    val internal = active == null || UrlKit.isInternal(url)
    var menu by remember { mutableStateOf(false) }

    Surface(color = colors.card) {
        Column(Modifier.statusBarsPadding()) {
            Row(
                modifier = Modifier.fillMaxWidth().height(56.dp).padding(horizontal = 4.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                IconAction(Icons.Filled.Menu, "Spaces", onMenu)
                Surface(
                    onClick = onAddress,
                    shape = RoundedCornerShape(50),
                    color = colors.field,
                    modifier = Modifier.weight(1f).height(42.dp),
                ) {
                    Row(
                        modifier = Modifier.fillMaxSize().padding(start = 15.dp, end = 13.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Icon(
                            imageVector = if (url == SETTINGS_URL) Icons.Filled.Settings else Icons.Filled.Search,
                            contentDescription = null,
                            tint = colors.text2,
                            modifier = Modifier.size(16.dp),
                        )
                        Spacer(Modifier.width(9.dp))
                        if (internal) {
                            Text(
                                text = if (url == SETTINGS_URL) "Settings" else "Search or enter address",
                                fontSize = 14.5.sp,
                                color = colors.text3,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        } else {
                            Text(
                                text = buildAnnotatedString {
                                    withStyle(SpanStyle(color = colors.text, fontWeight = FontWeight.Medium)) {
                                        append(hostLabel(url))
                                    }
                                    val path = pathLabel(url)
                                    if (path.isNotEmpty()) {
                                        append("  ")
                                        withStyle(SpanStyle(color = colors.text3)) { append(path) }
                                    }
                                },
                                fontSize = 14.5.sp,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }
                }
                Box {
                    IconAction(Icons.Filled.MoreVert, "Menu", onClick = { menu = true })
                    DropdownMenu(expanded = menu, onDismissRequest = { menu = false }) {
                        MenuRow("New tab") {
                            menu = false
                            store.newTab()
                        }
                        MenuRow("New space") {
                            menu = false
                            onNewSpace()
                        }
                        MenuRow("Reload") {
                            menu = false
                            host.reload()
                        }
                        MenuRow("Copy clean link") {
                            menu = false
                            active?.let { copyCleanLink(context, it.url) }
                        }
                        MenuRow("Settings") {
                            menu = false
                            onSettings()
                        }
                    }
                }
            }
            LoadBar(host.progress)
        }
    }
}

@Composable
private fun MenuRow(label: String, onClick: () -> Unit) {
    DropdownMenuItem(
        text = { Text(label, fontSize = 14.5.sp) },
        onClick = onClick,
    )
}

@Composable
private fun LoadBar(progress: Float) {
    val colors = LocalAra.current
    val running = progress > 0.01f && progress < 0.99f
    val value by animateFloatAsState(if (running) progress else 0f, tween(280), label = "load")
    val alpha by animateFloatAsState(if (running) 1f else 0f, tween(180), label = "loadAlpha")
    Box(Modifier.fillMaxWidth().height(2.dp)) {
        if (alpha > 0.02f && value > 0.01f) {
            Box(
                Modifier
                    .fillMaxWidth(value.coerceIn(0f, 1f))
                    .height(2.dp)
                    .background(colors.accent.copy(alpha = alpha)),
            )
        }
    }
}

@Composable
private fun BottomBar(store: BrowserStore, host: WebHost, onHome: () -> Unit, onTabs: () -> Unit) {
    val colors = LocalAra.current
    val active = store.activeTab()
    val space = store.activeSpace()
    val count = space?.today?.size ?: 0
    val url = active?.url ?: ""
    val internal = active == null || UrlKit.isInternal(url)
    val pageHost = if (internal) null else UrlKit.hostOf(url)
    val relaxed = pageHost != null && store.snapshot.relaxed.contains(pageHost)

    Surface(color = colors.card) {
        Column {
            Box(Modifier.fillMaxWidth().height(1.dp).background(colors.separator))
            Row(
                modifier = Modifier.fillMaxWidth().navigationBarsPadding().height(58.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                BottomAction(Icons.Filled.ArrowBack, "Back", host.canGoBack()) { host.goBack() }
                BottomAction(Icons.Filled.ArrowForward, "Forward", host.canGoForward()) { host.goForward() }
                BottomAction(Icons.Filled.Home, "New tab", true, onClick = onHome)
                BottomShield(
                    enabled = pageHost != null,
                    relaxed = relaxed,
                    onClick = { pageHost?.let { store.toggleRelax(it) } },
                )
                BottomTabs(count = count, onClick = onTabs)
            }
        }
    }
}

@Composable
private fun RowScope.BottomAction(
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    label: String,
    enabled: Boolean,
    tint: Color? = null,
    onClick: () -> Unit,
) {
    val colors = LocalAra.current
    Box(
        modifier = Modifier.weight(1f).fillMaxHeight().clickable(enabled = enabled, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Icon(
            imageVector = icon,
            contentDescription = label,
            tint = when {
                !enabled -> colors.text3.copy(alpha = 0.5f)
                else -> tint ?: colors.text
            },
            modifier = Modifier.size(22.dp),
        )
    }
}

@Composable
private fun RowScope.BottomShield(enabled: Boolean, relaxed: Boolean, onClick: () -> Unit) {
    val colors = LocalAra.current
    Box(
        modifier = Modifier.weight(1f).fillMaxHeight().clickable(enabled = enabled, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        ShieldGlyph(
            size = 21.dp,
            tint = when {
                !enabled -> colors.text3.copy(alpha = 0.5f)
                relaxed -> colors.text3
                else -> colors.text
            },
            relaxed = relaxed,
        )
    }
}

@Composable
private fun RowScope.BottomTabs(count: Int, onClick: () -> Unit) {
    val colors = LocalAra.current
    Box(
        modifier = Modifier.weight(1f).fillMaxHeight().clickable(onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Box(
            modifier = Modifier
                .size(27.dp)
                .clip(RoundedCornerShape(9.dp))
                .border(1.6.dp, colors.text, RoundedCornerShape(9.dp)),
            contentAlignment = Alignment.Center,
        ) {
            Text(
                text = count.toString(),
                fontSize = 12.sp,
                fontWeight = FontWeight.SemiBold,
                color = colors.text,
            )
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
        Surface(shape = RoundedCornerShape(20.dp), color = colors.raised, shadowElevation = 18.dp) {
            Column(Modifier.padding(horizontal = 20.dp, vertical = 22.dp)) {
                Text(title, style = MaterialTheme.typography.titleMedium, color = colors.text)
                Spacer(Modifier.height(16.dp))
                BasicTextField(
                    value = value,
                    onValueChange = { value = it },
                    singleLine = true,
                    textStyle = TextStyle(fontSize = 16.sp, color = colors.text),
                    cursorBrush = SolidColor(colors.accent),
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                    keyboardActions = KeyboardActions(onDone = { onConfirm(value) }),
                    modifier = Modifier
                        .fillMaxWidth()
                        .focusRequester(focus)
                        .background(colors.field, RoundedCornerShape(12.dp))
                        .padding(horizontal = 14.dp, vertical = 13.dp),
                )
                Spacer(Modifier.height(18.dp))
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                    TextButton(onClick = onDismiss) { Text("Cancel", color = colors.text2, fontSize = 14.5.sp) }
                    Spacer(Modifier.width(6.dp))
                    Button(onClick = { onConfirm(value) }) { Text(confirm, fontSize = 14.5.sp) }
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
