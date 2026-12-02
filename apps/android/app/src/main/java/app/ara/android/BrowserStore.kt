package app.ara.android

import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.util.UUID
import java.util.concurrent.Executors

class BrowserStore(private val context: Context) {

    private val file = File(context.filesDir, "ara.json")
    private val io = Executors.newSingleThreadExecutor()

    var snapshot: Snapshot by mutableStateOf(load())
        private set

    fun commit() {
        snapshot = snapshot.copy(nonce = snapshot.nonce + 1)
        val text = encode(snapshot)
        io.execute { runCatching { write(text) } }
    }

    fun persistNow() {
        runCatching { write(encode(snapshot)) }
    }

    fun space(id: Long): Space? = snapshot.spaces.firstOrNull { it.id == id }

    fun tab(id: Long?): Tab? = id?.let { snapshot.tabs[it] }

    fun activeTab(): Tab? = tab(snapshot.activeTab)

    fun activeSpace(): Space? = space(snapshot.activeSpace) ?: snapshot.spaces.firstOrNull()

    fun newTab(
        url: String = NEW_TAB_URL,
        spaceId: Long = snapshot.activeSpace,
        homeUrl: String? = null,
        title: String = "",
    ): Tab {
        val space = space(spaceId) ?: activeSpace() ?: return initialTab()
        val tab = Tab(snapshot.nextId++, space.id, url, title, homeUrl = homeUrl)
        snapshot.tabs[tab.id] = tab
        space.today.add(0, tab.id)
        activateInternal(tab)
        commit()
        return tab
    }

    fun openInput(raw: String) {
        val text = raw.trim()
        if (text.isEmpty()) return
        val url = when (val input = UrlKit.classify(text)) {
            is UrlKit.Input.Link -> input.url
            is UrlKit.Input.Query -> UrlKit.searchUrl(snapshot.settings.searchTemplate, input.text)
            null -> return
        }
        navigate(url)
    }

    fun navigate(url: String) {
        if (url == SETTINGS_URL) {
            newTab(SETTINGS_URL)
            return
        }
        if (url == NEW_TAB_URL) {
            newTab(NEW_TAB_URL)
            return
        }
        val current = activeTab()
        if (current != null && current.url == NEW_TAB_URL) {
            current.url = url
            current.title = ""
            current.state = TabState.LIVE
            current.lastActive = now()
            commit()
            return
        }
        if (current == null || current.internal) {
            newTab(url)
            return
        }
        current.url = url
        current.title = ""
        current.state = TabState.LIVE
        current.lastActive = now()
        commit()
    }

    fun openSettings() {
        newTab(SETTINGS_URL)
    }

    fun openInToday(url: String) {
        newTab(url)
    }

    fun activate(tabId: Long) {
        val target = tab(tabId) ?: return
        val space = space(target.space) ?: return
        snapshot.activeSpace = space.id
        snapshot.activeTab = target.id
        space.active = target.id
        target.state = TabState.LIVE
        target.lastActive = now()
        commit()
    }

    fun closeTab(tabId: Long) {
        val target = snapshot.tabs[tabId] ?: return
        val space = space(target.space) ?: return
        val wasActive = snapshot.activeTab == tabId
        when {
            space.favorites.remove(tabId) -> snapshot.tabs.remove(tabId)
            removePinned(space.pinned, tabId) -> target.state = TabState.SLEEPING
            else -> {
                space.today.remove(tabId)
                snapshot.tabs.remove(tabId)
            }
        }
        if (wasActive) {
            space.active = null
            snapshot.activeTab = null
            val next = space.today.firstOrNull() ?: firstPinnedId(space.pinned) ?: space.favorites.firstOrNull()
            if (next != null) tab(next)?.let { activateInternal(it) }
        }
        commit()
    }

    fun closeActive() {
        snapshot.activeTab?.let { closeTab(it) }
    }

    fun resetTab(tabId: Long) {
        val target = tab(tabId) ?: return
        target.url = target.homeUrl ?: NEW_TAB_URL
        target.title = ""
        target.state = TabState.LIVE
        target.lastActive = now()
        commit()
    }

    fun renameTab(tabId: Long, name: String?) {
        val target = tab(tabId) ?: return
        target.customTitle = name?.trim()?.takeIf { it.isNotEmpty() }
        commit()
    }

    fun setTitle(tabId: Long?, title: String) {
        val target = tab(tabId) ?: return
        if (title.isBlank() || target.title == title) return
        target.title = title
        commit()
    }

    fun pageStarted(tabId: Long, url: String) {
        if (url.startsWith("ara://")) return
        val target = tab(tabId) ?: return
        if (target.url == url) return
        target.url = url
        target.state = TabState.LIVE
        target.lastActive = now()
        commit()
    }

    fun pageFinished(tabId: Long, url: String, title: String) {
        if (url.startsWith("ara://")) return
        val target = tab(tabId) ?: return
        target.url = url
        if (title.isNotBlank()) target.title = title
        target.state = TabState.LIVE
        target.lastActive = now()
        recordHistory(url, title.ifBlank { target.displayTitle() })
        commit()
    }

    fun isPinned(tabId: Long): Boolean {
        val target = tab(tabId) ?: return false
        val space = space(target.space) ?: return false
        return containsPinned(space.pinned, tabId)
    }

    fun isFavorite(tabId: Long): Boolean {
        val target = tab(tabId) ?: return false
        return space(target.space)?.favorites?.contains(tabId) == true
    }

    fun moveTabToFavorites(tabId: Long) {
        val target = snapshot.tabs[tabId] ?: return
        val space = space(target.space) ?: return
        removePinned(space.pinned, tabId)
        space.today.remove(tabId)
        if (!space.favorites.contains(tabId)) space.favorites.add(tabId)
        target.homeUrl = target.url
        target.state = TabState.SLEEPING
        commit()
    }

    fun moveTabToPinned(tabId: Long, folder: Long? = null) {
        val target = snapshot.tabs[tabId] ?: return
        val space = space(target.space) ?: return
        space.favorites.remove(tabId)
        space.today.remove(tabId)
        removePinned(space.pinned, tabId)
        val node = PinnedNode.Item(tabId)
        val parent = folder?.let { findFolder(space.pinned, it) }
        if (parent != null) parent.children.add(node) else space.pinned.add(node)
        target.homeUrl = target.url
        target.state = TabState.SLEEPING
        commit()
    }

    fun moveTabToToday(tabId: Long) {
        val target = snapshot.tabs[tabId] ?: return
        val space = space(target.space) ?: return
        space.favorites.remove(tabId)
        removePinned(space.pinned, tabId)
        space.today.remove(tabId)
        space.today.add(0, tabId)
        target.homeUrl = null
        target.state = TabState.LIVE
        target.lastActive = now()
        commit()
    }

    fun createFolder(parent: Long?, name: String): Long {
        val space = activeSpace() ?: return -1
        val folder = PinnedNode.Folder(snapshot.nextId++, name.trim().ifEmpty { "New Folder" })
        val target = parent?.let { findFolder(space.pinned, it) }
        if (target != null) target.children.add(folder) else space.pinned.add(folder)
        commit()
        return folder.id
    }

    fun renameFolder(folderId: Long, name: String) {
        val space = activeSpace() ?: return
        val folder = findFolder(space.pinned, folderId) ?: return
        folder.name = name.trim().ifEmpty { folder.name }
        commit()
    }

    fun deleteFolder(folderId: Long) {
        val space = activeSpace() ?: return
        if (!deleteFolder(space.pinned, folderId)) return
        commit()
    }

    fun toggleFolder(folderId: Long) {
        val space = activeSpace() ?: return
        val folder = findFolder(space.pinned, folderId) ?: return
        folder.collapsed = !folder.collapsed
        commit()
    }

    fun clearToday() {
        val space = activeSpace() ?: return
        val ids = space.today.toList()
        space.today.clear()
        ids.forEach { snapshot.tabs.remove(it) }
        if (snapshot.activeTab in ids) {
            space.active = null
            snapshot.activeTab = null
        }
        commit()
    }

    fun archiveIdle() {
        val after = snapshot.settings.archiveAfterMs
        if (after <= 0) return
        val at = now()
        var changed = false
        for (space in snapshot.spaces) {
            val idle = space.today.filter { id ->
                val target = snapshot.tabs[id] ?: return@filter false
                id != snapshot.activeTab && target.url != NEW_TAB_URL && at - target.lastActive >= after
            }
            for (id in idle) {
                val target = snapshot.tabs.remove(id) ?: continue
                space.today.remove(id)
                snapshot.archive.add(0, Archived(target, at))
                if (snapshot.archive.size > MAX_ARCHIVE) snapshot.archive.removeAt(snapshot.archive.lastIndex)
                changed = true
            }
        }
        if (changed) commit()
    }

    fun sleepIdle() {
        val after = snapshot.settings.sleepAfterMs
        if (after <= 0) return
        val at = now()
        var changed = false
        for (space in snapshot.spaces) {
            for (id in space.today + space.favorites + pinnedIds(space.pinned)) {
                if (id == snapshot.activeTab) continue
                val target = snapshot.tabs[id] ?: continue
                if (target.state == TabState.LIVE && at - target.lastActive >= after) {
                    target.state = TabState.SLEEPING
                    changed = true
                }
            }
        }
        if (changed) commit()
    }

    fun restoreArchived(index: Int) {
        if (index !in snapshot.archive.indices) return
        val entry = snapshot.archive.removeAt(index)
        val space = activeSpace() ?: return
        val target = Tab(snapshot.nextId++, space.id, entry.tab.url, entry.tab.title, favicon = entry.tab.favicon)
        snapshot.tabs[target.id] = target
        space.today.add(0, target.id)
        activateInternal(target)
        commit()
    }

    fun recordHistory(url: String, title: String) {
        if (url.isBlank() || url.startsWith("ara://")) return
        val existing = snapshot.history.firstOrNull { it.url == url }
        if (existing != null) {
            existing.hits += 1
            existing.last = now()
            if (title.isNotBlank()) existing.title = title
            snapshot.history.remove(existing)
            snapshot.history.add(0, existing)
            return
        }
        snapshot.history.add(0, HistoryEntry(url, title.ifBlank { url }))
        if (snapshot.history.size > MAX_HISTORY) snapshot.history.removeAt(snapshot.history.lastIndex)
    }

    fun clearHistory() {
        snapshot.history.clear()
        commit()
    }

    fun addSpace(name: String, ownProfile: Boolean) {
        val label = name.trim().ifEmpty { "Space" }
        val profile = if (ownProfile) {
            val created = Profile(snapshot.nextId++, label, UUID.randomUUID().toString())
            snapshot.profiles.add(created)
            created.id
        } else {
            snapshot.profiles.firstOrNull()?.id ?: 1
        }
        val accents = listOf("#5B8DEF", "#6FA8DC", "#8BC48A", "#D98F8F", "#B48FD9", "#D9B45C")
        val created = Space(
            id = snapshot.nextId++,
            name = label,
            accent = accents[snapshot.spaces.size % accents.size],
            profile = profile,
        )
        snapshot.spaces.add(created)
        snapshot.activeSpace = created.id
        snapshot.activeTab = null
        commit()
    }

    fun updateSpace(spaceId: Long, name: String, accent: String? = null) {
        val space = space(spaceId) ?: return
        space.name = name.trim().ifEmpty { space.name }
        if (accent != null) space.accent = accent
        commit()
    }

    fun removeSpace(spaceId: Long) {
        if (snapshot.spaces.size <= 1) return
        val space = space(spaceId) ?: return
        val target = snapshot.spaces.first { it.id != spaceId }
        val ids = mutableListOf<Long>()
        ids.addAll(space.favorites)
        ids.addAll(space.today)
        ids.addAll(pinnedIds(space.pinned))
        for (id in ids) {
            val tab = snapshot.tabs[id] ?: continue
            tab.space = target.id
            target.today.add(tab.id)
        }
        snapshot.spaces.remove(space)
        if (snapshot.activeSpace == spaceId) {
            snapshot.activeSpace = target.id
            snapshot.activeTab = target.active
        }
        commit()
    }

    fun switchSpace(spaceId: Long) {
        val target = space(spaceId) ?: return
        snapshot.activeSpace = target.id
        snapshot.activeTab = target.active
        target.active?.let { tab(it)?.state = TabState.LIVE }
        commit()
    }

    fun stepSpace(delta: Int) {
        val spaces = snapshot.spaces
        if (spaces.size <= 1) return
        val index = spaces.indexOfFirst { it.id == snapshot.activeSpace }
        if (index < 0) return
        val next = spaces[Math.floorMod(index + delta, spaces.size)]
        snapshot.activeSpace = next.id
        snapshot.activeTab = next.active
        next.active?.let { tab(it)?.state = TabState.LIVE }
        commit()
    }

    fun setTheme(mode: ThemeMode) {
        snapshot.settings.theme = mode
        commit()
    }

    fun setSearch(template: String) {
        snapshot.settings.searchTemplate = template
        commit()
    }

    fun setArchiveAfter(ms: Long) {
        snapshot.settings.archiveAfterMs = ms
        commit()
    }

    fun setReduceMotion(enabled: Boolean) {
        snapshot.settings.reduceMotion = enabled
        commit()
    }

    fun setShield(enabled: Boolean) {
        snapshot.settings.shieldEnabled = enabled
        commit()
    }

    fun relax(host: String) {
        if (host.isBlank()) return
        snapshot.relaxed.add(host)
        commit()
    }

    fun unrelax(host: String) {
        snapshot.relaxed.remove(host)
        commit()
    }

    fun toggleRelax(host: String) {
        if (host.isBlank()) return
        if (snapshot.relaxed.any { UrlKit.hostMatches(host, it) }) {
            snapshot.relaxed.removeAll { UrlKit.hostMatches(host, it) }
        } else {
            snapshot.relaxed.add(host)
        }
        commit()
    }

    fun rankingContext(commands: List<Ranking.CommandEntry>): Ranking.Context {
        val tabs = snapshot.tabs.values
            .sortedByDescending { it.lastActive }
            .map { Ranking.TabEntry(it.id, it.displayTitle(), it.url, space(it.space)?.name ?: "") }
        val archive = snapshot.archive.take(100).mapIndexed { index, entry ->
            Ranking.ArchiveEntry(index, entry.tab.displayTitle(), entry.tab.url)
        }
        val history = snapshot.history
            .sortedByDescending { it.last }
            .map { Ranking.HistoryEntry(it.title, it.url) }
        return Ranking.Context(tabs, archive, history, UrlKit.siteSearches, snapshot.settings.searchTemplate, commands)
    }

    private fun activateInternal(target: Tab) {
        val space = space(target.space) ?: return
        snapshot.activeSpace = space.id
        snapshot.activeTab = target.id
        space.active = target.id
        target.state = TabState.LIVE
        target.lastActive = now()
    }

    private fun containsPinned(nodes: List<PinnedNode>, tabId: Long): Boolean = nodes.any { node ->
        when (node) {
            is PinnedNode.Item -> node.id == tabId
            is PinnedNode.Folder -> containsPinned(node.children, tabId)
        }
    }

    private fun removePinned(nodes: MutableList<PinnedNode>, tabId: Long): Boolean {
        val index = nodes.indexOfFirst { it is PinnedNode.Item && it.id == tabId }
        if (index >= 0) {
            nodes.removeAt(index)
            return true
        }
        return nodes.filterIsInstance<PinnedNode.Folder>().any { removePinned(it.children, tabId) }
    }

    private fun findFolder(nodes: List<PinnedNode>, folderId: Long): PinnedNode.Folder? {
        for (node in nodes) {
            if (node !is PinnedNode.Folder) continue
            if (node.id == folderId) return node
            findFolder(node.children, folderId)?.let { return it }
        }
        return null
    }

    private fun deleteFolder(nodes: MutableList<PinnedNode>, folderId: Long): Boolean {
        val index = nodes.indexOfFirst { it is PinnedNode.Folder && it.id == folderId }
        if (index >= 0) {
            val folder = nodes[index] as PinnedNode.Folder
            nodes.removeAt(index)
            nodes.addAll(index, folder.children)
            return true
        }
        return nodes.filterIsInstance<PinnedNode.Folder>().any { deleteFolder(it.children, folderId) }
    }

    private fun firstPinnedId(nodes: List<PinnedNode>): Long? {
        for (node in nodes) {
            when (node) {
                is PinnedNode.Item -> return node.id
                is PinnedNode.Folder -> firstPinnedId(node.children)?.let { return it }
            }
        }
        return null
    }

    private fun pinnedIds(nodes: List<PinnedNode>, out: MutableList<Long> = mutableListOf()): List<Long> {
        for (node in nodes) {
            when (node) {
                is PinnedNode.Item -> out.add(node.id)
                is PinnedNode.Folder -> pinnedIds(node.children, out)
            }
        }
        return out
    }

    private fun load(): Snapshot {
        if (!file.exists()) return initial()
        return runCatching { decode(file.readText()) }.getOrElse {
            runCatching { file.renameTo(File(file.parentFile, "ara.json.bad")) }
            initial()
        }
    }

    private fun write(text: String) {
        val temp = File(file.parentFile, "ara.json.tmp")
        temp.writeText(text)
        if (!temp.renameTo(file)) {
            file.delete()
            temp.renameTo(file)
        }
    }

    private fun initial(): Snapshot {
        val profile = Profile(1, "Personal", "default")
        val space = Space(id = 2, name = "Personal", profile = profile.id)
        val tab = Tab(100, space.id, NEW_TAB_URL, "New Tab")
        space.today.add(tab.id)
        space.active = tab.id
        return Snapshot(
            profiles = mutableListOf(profile),
            spaces = mutableListOf(space),
            tabs = mutableMapOf(tab.id to tab),
            activeSpace = space.id,
            activeTab = tab.id,
            archive = mutableListOf(),
            settings = Settings(),
            history = mutableListOf(),
            relaxed = mutableSetOf(),
            nextId = 101,
        )
    }

    private fun initialTab(): Tab {
        val space = activeSpace() ?: return Tab(0, 0, NEW_TAB_URL)
        val target = Tab(snapshot.nextId++, space.id, NEW_TAB_URL)
        snapshot.tabs[target.id] = target
        space.today.add(0, target.id)
        activateInternal(target)
        return target
    }

    private fun encode(state: Snapshot): String {
        val root = JSONObject()
        root.put("version", 1)
        root.put("nextId", state.nextId)
        root.put("activeSpace", state.activeSpace)
        root.put("activeTab", state.activeTab ?: JSONObject.NULL)
        root.put(
            "settings",
            JSONObject()
                .put("theme", state.settings.theme.name)
                .put("archiveAfterMs", state.settings.archiveAfterMs)
                .put("sleepAfterMs", state.settings.sleepAfterMs)
                .put("searchTemplate", state.settings.searchTemplate)
                .put("reduceMotion", state.settings.reduceMotion)
                .put("shieldEnabled", state.settings.shieldEnabled),
        )
        root.put("relaxed", JSONArray(state.relaxed.toList()))
        root.put(
            "profiles",
            JSONArray().apply {
                state.profiles.forEach { profile ->
                    put(JSONObject().put("id", profile.id).put("name", profile.name).put("key", profile.dataKey))
                }
            },
        )
        root.put(
            "spaces",
            JSONArray().apply {
                state.spaces.forEach { space ->
                    put(
                        JSONObject()
                            .put("id", space.id)
                            .put("name", space.name)
                            .put("icon", space.icon)
                            .put("accent", space.accent)
                            .put("profile", space.profile)
                            .put("favorites", JSONArray(space.favorites))
                            .put("today", JSONArray(space.today))
                            .put("active", space.active ?: JSONObject.NULL)
                            .put("pinned", JSONArray().apply { space.pinned.forEach { put(nodeJson(it)) } }),
                    )
                }
            },
        )
        root.put(
            "tabs",
            JSONArray().apply { state.tabs.values.forEach { put(tabJson(it)) } },
        )
        root.put(
            "archive",
            JSONArray().apply {
                state.archive.forEach { entry ->
                    put(JSONObject().put("archivedAt", entry.archivedAt).put("tab", tabJson(entry.tab)))
                }
            },
        )
        root.put(
            "history",
            JSONArray().apply {
                state.history.forEach { entry ->
                    put(
                        JSONObject()
                            .put("url", entry.url)
                            .put("title", entry.title)
                            .put("hits", entry.hits)
                            .put("last", entry.last),
                    )
                }
            },
        )
        return root.toString()
    }

    private fun decode(text: String): Snapshot {
        val root = JSONObject(text)
        val profiles = mutableListOf<Profile>()
        root.optJSONArray("profiles")?.let { array ->
            for (index in 0 until array.length()) {
                val item = array.optJSONObject(index) ?: continue
                profiles.add(Profile(item.optLong("id"), item.optString("name", "Personal"), item.optString("key", "default")))
            }
        }
        val tabs = mutableMapOf<Long, Tab>()
        root.optJSONArray("tabs")?.let { array ->
            for (index in 0 until array.length()) {
                val item = array.optJSONObject(index) ?: continue
                val tab = decodeTab(item)
                tabs[tab.id] = tab
            }
        }
        val spaces = mutableListOf<Space>()
        root.optJSONArray("spaces")?.let { array ->
            for (index in 0 until array.length()) {
                val item = array.optJSONObject(index) ?: continue
                spaces.add(
                    Space(
                        id = item.optLong("id"),
                        name = item.optString("name", "Space"),
                        icon = item.optString("icon", ""),
                        accent = item.optString("accent", DEFAULT_ACCENT),
                        profile = item.optLong("profile", 1),
                        favorites = readIds(item.optJSONArray("favorites")),
                        pinned = readNodes(item.optJSONArray("pinned")),
                        today = readIds(item.optJSONArray("today")),
                        active = if (item.isNull("active")) null else item.optLong("active"),
                    ),
                )
            }
        }
        val archive = mutableListOf<Archived>()
        root.optJSONArray("archive")?.let { array ->
            for (index in 0 until array.length()) {
                val item = array.optJSONObject(index) ?: continue
                val tab = item.optJSONObject("tab")?.let { decodeTab(it) } ?: continue
                archive.add(Archived(tab, item.optLong("archivedAt")))
            }
        }
        val history = mutableListOf<HistoryEntry>()
        root.optJSONArray("history")?.let { array ->
            for (index in 0 until array.length()) {
                val item = array.optJSONObject(index) ?: continue
                history.add(
                    HistoryEntry(
                        url = item.optString("url"),
                        title = item.optString("title"),
                        hits = item.optInt("hits", 1),
                        last = item.optLong("last"),
                    ),
                )
            }
        }
        val relaxed = mutableSetOf<String>()
        root.optJSONArray("relaxed")?.let { array ->
            for (index in 0 until array.length()) array.optString(index).takeIf { it.isNotEmpty() }?.let { relaxed.add(it) }
        }
        val settings = Settings()
        root.optJSONObject("settings")?.let { item ->
            settings.theme = runCatching { ThemeMode.valueOf(item.optString("theme", ThemeMode.SYSTEM.name)) }.getOrDefault(ThemeMode.SYSTEM)
            settings.archiveAfterMs = item.optLong("archiveAfterMs", settings.archiveAfterMs)
            settings.sleepAfterMs = item.optLong("sleepAfterMs", settings.sleepAfterMs)
            settings.searchTemplate = item.optString("searchTemplate", settings.searchTemplate)
            settings.reduceMotion = item.optBoolean("reduceMotion", false)
            settings.shieldEnabled = item.optBoolean("shieldEnabled", true)
        }

        if (profiles.isEmpty()) profiles.add(Profile(1, "Personal", "default"))
        if (spaces.isEmpty()) {
            val created = Space(id = 2, name = "Personal", profile = profiles.first().id)
            spaces.add(created)
        }
        var activeTab: Long? = if (root.isNull("activeTab")) null else root.optLong("activeTab").takeIf { it in tabs }
        var nextId = root.optLong("nextId", 100)
        if (tabs.isEmpty()) {
            val space = spaces.first()
            val tab = Tab(maxOf(nextId, 100), space.id, NEW_TAB_URL, "New Tab")
            nextId = tab.id + 1
            tabs[tab.id] = tab
            space.today.add(tab.id)
            space.active = tab.id
            activeTab = tab.id
        }
        val activeSpace = root.optLong("activeSpace", spaces.first().id).takeIf { id -> spaces.any { it.id == id } } ?: spaces.first().id
        val used = mutableListOf<Long>()
        used.addAll(profiles.map { it.id })
        used.addAll(spaces.map { it.id })
        used.addAll(tabs.keys)
        used.addAll(spaces.flatMap { group -> idsIn(group.pinned) })
        val minimum = (used.maxOrNull() ?: 0) + 1
        return Snapshot(
            profiles = profiles,
            spaces = spaces,
            tabs = tabs,
            activeSpace = activeSpace,
            activeTab = activeTab,
            archive = archive,
            settings = settings,
            history = history,
            relaxed = relaxed,
            nextId = maxOf(nextId, minimum),
        )
    }

    private fun tabJson(tab: Tab): JSONObject = JSONObject()
        .put("id", tab.id)
        .put("space", tab.space)
        .put("url", tab.url)
        .put("title", tab.title)
        .put("custom", tab.customTitle ?: JSONObject.NULL)
        .put("home", tab.homeUrl ?: JSONObject.NULL)
        .put("favicon", tab.favicon ?: JSONObject.NULL)
        .put("last", tab.lastActive)
        .put("state", tab.state.name)
        .put("audible", tab.audible)

    private fun decodeTab(item: JSONObject): Tab = Tab(
        id = item.optLong("id"),
        space = item.optLong("space"),
        url = item.optString("url", NEW_TAB_URL),
        title = item.optString("title", ""),
        customTitle = if (item.isNull("custom")) null else item.optString("custom"),
        homeUrl = if (item.isNull("home")) null else item.optString("home"),
        favicon = if (item.isNull("favicon")) null else item.optString("favicon"),
        lastActive = item.optLong("last", System.currentTimeMillis()),
        state = runCatching { TabState.valueOf(item.optString("state", TabState.LIVE.name)) }.getOrDefault(TabState.LIVE),
        audible = item.optBoolean("audible", false),
    )

    private fun nodeJson(node: PinnedNode): JSONObject = when (node) {
        is PinnedNode.Item -> JSONObject().put("kind", "item").put("id", node.id)
        is PinnedNode.Folder -> JSONObject()
            .put("kind", "folder")
            .put("id", node.id)
            .put("name", node.name)
            .put("collapsed", node.collapsed)
            .put("children", JSONArray().apply { node.children.forEach { put(nodeJson(it)) } })
    }

    private fun readIds(array: JSONArray?): MutableList<Long> {
        val ids = mutableListOf<Long>()
        if (array == null) return ids
        for (index in 0 until array.length()) ids.add(array.optLong(index))
        return ids
    }

    private fun readNodes(array: JSONArray?): MutableList<PinnedNode> {
        val nodes = mutableListOf<PinnedNode>()
        if (array == null) return nodes
        for (index in 0 until array.length()) {
            val item = array.optJSONObject(index) ?: continue
            if (item.optString("kind") == "folder") {
                nodes.add(
                    PinnedNode.Folder(
                        id = item.optLong("id"),
                        name = item.optString("name", "Folder"),
                        collapsed = item.optBoolean("collapsed", false),
                        children = readNodes(item.optJSONArray("children")),
                    ),
                )
            } else {
                nodes.add(PinnedNode.Item(item.optLong("id")))
            }
        }
        return nodes
    }

    private fun idsIn(nodes: List<PinnedNode>, out: MutableList<Long> = mutableListOf()): List<Long> {
        for (node in nodes) {
            when (node) {
                is PinnedNode.Item -> out.add(node.id)
                is PinnedNode.Folder -> idsIn(node.children, out)
            }
        }
        return out
    }

    private fun now(): Long = System.currentTimeMillis()
}
