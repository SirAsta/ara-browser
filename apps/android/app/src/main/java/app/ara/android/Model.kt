package app.ara.android

const val NEW_TAB_URL = "ara://newtab"
const val SETTINGS_URL = "ara://settings"
const val DEFAULT_SEARCH = "https://www.google.com/search?q={q}"
const val DEFAULT_ACCENT = "#5B8DEF"
const val MAX_ARCHIVE = 1000
const val MAX_HISTORY = 500

enum class ThemeMode { SYSTEM, LIGHT, DARK }

enum class TabState { LIVE, SLEEPING }

data class Profile(val id: Long, val name: String, val dataKey: String)

data class Tab(
    val id: Long,
    var space: Long,
    var url: String,
    var title: String = "",
    var customTitle: String? = null,
    var homeUrl: String? = null,
    var favicon: String? = null,
    var lastActive: Long = System.currentTimeMillis(),
    var state: TabState = TabState.LIVE,
    var audible: Boolean = false,
) {
    val internal: Boolean get() = url.startsWith("ara://")

    fun displayTitle(): String = when {
        url == NEW_TAB_URL -> "New Tab"
        url == SETTINGS_URL -> "Settings"
        !customTitle.isNullOrBlank() -> customTitle!!
        title.isNotBlank() -> title
        else -> url
    }
}

sealed class PinnedNode {
    data class Item(val id: Long) : PinnedNode()

    data class Folder(
        val id: Long,
        var name: String,
        var collapsed: Boolean = false,
        val children: MutableList<PinnedNode> = mutableListOf(),
    ) : PinnedNode()
}

data class Space(
    val id: Long,
    var name: String,
    var icon: String = "",
    var accent: String = DEFAULT_ACCENT,
    var profile: Long = 1,
    val favorites: MutableList<Long> = mutableListOf(),
    val pinned: MutableList<PinnedNode> = mutableListOf(),
    val today: MutableList<Long> = mutableListOf(),
    var active: Long? = null,
)

data class Settings(
    var theme: ThemeMode = ThemeMode.SYSTEM,
    var archiveAfterMs: Long = 12 * 60 * 60 * 1000,
    var sleepAfterMs: Long = 10 * 60 * 1000,
    var searchTemplate: String = DEFAULT_SEARCH,
    var reduceMotion: Boolean = false,
    var shieldEnabled: Boolean = true,
)

data class HistoryEntry(
    val url: String,
    var title: String,
    var hits: Int = 1,
    var last: Long = System.currentTimeMillis(),
)

data class Archived(val tab: Tab, val archivedAt: Long)

data class Snapshot(
    val profiles: MutableList<Profile>,
    val spaces: MutableList<Space>,
    val tabs: MutableMap<Long, Tab>,
    var activeSpace: Long,
    var activeTab: Long?,
    val archive: MutableList<Archived>,
    val settings: Settings,
    val history: MutableList<HistoryEntry>,
    val relaxed: MutableSet<String>,
    var nextId: Long,
    val nonce: Long = 0,
)

sealed interface Zone {
    data object Favorites : Zone
    data class Pinned(val folder: Long?) : Zone
    data object Today : Zone
}
