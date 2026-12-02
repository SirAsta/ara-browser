package app.ara.android

object Ranking {

    data class TabEntry(val id: Long, val title: String, val url: String, val space: String)
    data class ArchiveEntry(val index: Int, val title: String, val url: String)
    data class HistoryEntry(val title: String, val url: String)
    data class CommandEntry(val id: String, val title: String, val hint: String? = null)

    data class Context(
        val tabs: List<TabEntry>,
        val archive: List<ArchiveEntry>,
        val history: List<HistoryEntry>,
        val siteSearches: List<UrlKit.SiteSearch>,
        val searchTemplate: String,
        val commands: List<CommandEntry>,
    )

    sealed interface Item {
        data class Navigate(val url: String) : Item
        data class Search(val query: String, val url: String) : Item
        data class SiteSearch(val keyword: String, val name: String, val query: String, val url: String) : Item
        data class SwitchTab(val id: Long, val title: String, val url: String, val space: String) : Item
        data class OpenArchived(val index: Int, val title: String, val url: String) : Item
        data class History(val title: String, val url: String) : Item
        data class Command(val id: String, val title: String, val hint: String?) : Item
    }

    fun rank(query: String, context: Context): List<Item> {
        val tabIndex = query.indexOf('\t')
        if (tabIndex >= 0) {
            val keyword = query.substring(0, tabIndex).trim()
            val rest = query.substring(tabIndex + 1).trim()
            val site = context.siteSearches.firstOrNull { it.keyword == keyword }
            return when {
                site == null -> rank("$keyword $rest", context)
                rest.isEmpty() -> emptyList()
                else -> listOf(
                    Item.SiteSearch(
                        site.keyword,
                        site.name,
                        rest,
                        UrlKit.searchUrl(site.template, rest),
                    ),
                )
            }
        }

        val text = query.trim()
        if (text.isEmpty()) {
            return context.tabs.take(12).map { Item.SwitchTab(it.id, it.title, it.url, it.space) }
        }

        val out = mutableListOf<Item>()
        when (val input = UrlKit.classify(text)) {
            is UrlKit.Input.Link -> out.add(Item.Navigate(input.url))
            else -> {
                out.add(Item.Search(text, UrlKit.searchUrl(context.searchTemplate, text)))
                val space = text.indexOf(' ')
                if (space > 0) {
                    val keyword = text.substring(0, space)
                    val rest = text.substring(space + 1).trim()
                    val site = context.siteSearches.firstOrNull { it.keyword == keyword }
                    if (site != null && rest.isNotEmpty()) {
                        out.add(
                            Item.SiteSearch(
                                site.keyword,
                                site.name,
                                rest,
                                UrlKit.searchUrl(site.template, rest),
                            ),
                        )
                    }
                }
            }
        }

        context.tabs
            .mapNotNull { tab -> score(text, tab.title + " " + tab.url)?.let { it to tab } }
            .sortedByDescending { it.first }
            .take(6)
            .forEach { (_, tab) -> out.add(Item.SwitchTab(tab.id, tab.title, tab.url, tab.space)) }

        context.commands
            .mapNotNull { command -> score(text, command.title)?.let { it to command } }
            .sortedByDescending { it.first }
            .take(4)
            .forEach { (_, command) -> out.add(Item.Command(command.id, command.title, command.hint)) }

        context.archive
            .mapNotNull { entry -> score(text, entry.title + " " + entry.url)?.let { it to entry } }
            .sortedByDescending { it.first }
            .take(3)
            .forEach { (_, entry) -> out.add(Item.OpenArchived(entry.index, entry.title, entry.url)) }

        val open = context.tabs.map { it.url }.toSet()
        context.history
            .withIndex()
            .filter { it.value.url !in open }
            .mapNotNull { (index, entry) -> score(text, entry.title + " " + entry.url)?.let { Triple(it, index, entry) } }
            .sortedWith(compareByDescending<Triple<Int, Int, HistoryEntry>> { it.first }.thenBy { it.second })
            .take(4)
            .forEach { (_, _, entry) -> out.add(Item.History(entry.title, entry.url)) }

        return out.take(12)
    }

    private fun score(pattern: String, text: String): Int? {
        var index = 0
        var total = 0
        var streak = 0
        for (char in text.lowercase()) {
            if (index < pattern.length && char == pattern[index].lowercaseChar()) {
                index++
                streak++
                total += 8 + streak * 4
            } else {
                streak = 0
            }
        }
        return if (index == pattern.length) total else null
    }
}
