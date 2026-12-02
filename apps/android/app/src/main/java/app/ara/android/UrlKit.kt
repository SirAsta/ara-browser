package app.ara.android

import java.net.URLDecoder
import java.net.URLEncoder

object UrlKit {

    sealed interface Input {
        data class Link(val url: String) : Input
        data class Query(val text: String) : Input
    }

    data class SiteSearch(val keyword: String, val name: String, val template: String)

    private val directSchemes = setOf(
        "http", "https", "file", "about", "data", "view-source", "ara", "mailto", "ftp", "blob",
    )

    private val trackingParams = setOf(
        "fbclid", "gclid", "gclsrc", "dclid", "gbraid", "wbraid", "msclkid", "mc_eid", "mc_cid",
        "igshid", "yclid", "_hsenc", "_hsmi", "ref_src", "twclid", "ttclid", "li_fat_id",
        "mkt_tok", "oly_anon_id", "oly_enc_id", "vero_id", "wickedid", "_openstat", "srsltid",
    )

    private val siHosts = listOf("youtube.com", "youtu.be", "open.spotify.com")

    val engines = listOf(
        "Google" to "https://www.google.com/search?q={q}",
        "DuckDuckGo" to "https://duckduckgo.com/?q={q}",
        "Bing" to "https://www.bing.com/search?q={q}",
        "Brave" to "https://search.brave.com/search?q={q}",
        "Kagi" to "https://kagi.com/search?q={q}",
        "Ecosia" to "https://www.ecosia.org/search?q={q}",
    )

    val siteSearches = listOf(
        SiteSearch("g", "Google", "https://www.google.com/search?q={q}"),
        SiteSearch("ddg", "DuckDuckGo", "https://duckduckgo.com/?q={q}"),
        SiteSearch("b", "Brave Search", "https://search.brave.com/search?q={q}"),
        SiteSearch("k", "Kagi", "https://kagi.com/search?q={q}"),
        SiteSearch("yt", "YouTube", "https://www.youtube.com/results?search_query={q}"),
        SiteSearch("gh", "GitHub", "https://github.com/search?q={q}"),
        SiteSearch("w", "Wikipedia", "https://en.wikipedia.org/w/index.php?search={q}"),
        SiteSearch("maps", "Google Maps", "https://www.google.com/maps/search/{q}"),
        SiteSearch("mdn", "MDN", "https://developer.mozilla.org/en-US/search?q={q}"),
        SiteSearch("npm", "npm", "https://www.npmjs.com/search?q={q}"),
        SiteSearch("crates", "crates.io", "https://crates.io/search?q={q}"),
        SiteSearch("r", "Reddit", "https://www.reddit.com/search/?q={q}"),
        SiteSearch("x", "X", "https://x.com/search?q={q}"),
        SiteSearch("a", "Amazon", "https://www.amazon.com/s?k={q}"),
    )

    fun classify(raw: String): Input? {
        val text = raw.trim()
        if (text.isEmpty()) return null
        if (text.any { it.isWhitespace() }) return Input.Query(text)
        val colon = text.indexOf(':')
        if (colon > 0) {
            val scheme = text.substring(0, colon).lowercase()
            if (scheme in directSchemes) {
                val rest = text.substring(colon + 1)
                if (rest.startsWith("//") || scheme in setOf("about", "data", "mailto", "ara", "blob", "view-source", "file")) {
                    return Input.Link(text)
                }
            }
        }
        val host = hostPart(text)
        val scheme = when {
            isLocalHost(host) -> "http"
            looksLikeDomain(host) -> "https"
            else -> null
        }
        return if (scheme != null) Input.Link("$scheme://$text") else Input.Query(text)
    }

    fun isInternal(url: String): Boolean = url.startsWith("ara://")

    fun hostOf(url: String): String {
        val schemeEnd = url.indexOf("://")
        val start = if (schemeEnd >= 0) schemeEnd + 3 else 0
        var end = url.length
        for (index in start until url.length) {
            val char = url[index]
            if (char == '/' || char == '?' || char == '#') {
                end = index
                break
            }
        }
        var authority = url.substring(start, end)
        val at = authority.lastIndexOf('@')
        if (at >= 0) authority = authority.substring(at + 1)
        if (authority.startsWith("[")) {
            val close = authority.indexOf(']')
            if (close >= 0) return authority.substring(0, close + 1).lowercase()
        }
        val colon = authority.lastIndexOf(':')
        if (colon > 0 && authority.length > colon + 1 && authority.substring(colon + 1).all { it.isDigit() }) {
            authority = authority.substring(0, colon)
        }
        return authority.lowercase()
    }

    fun hostMatches(host: String, domain: String): Boolean =
        host == domain || host.endsWith(".$domain")

    fun pathOf(url: String): String {
        val schemeEnd = url.indexOf("://")
        val start = if (schemeEnd >= 0) schemeEnd + 3 else 0
        val slash = url.indexOf('/', start)
        if (slash < 0) return "/"
        val end = listOf(url.indexOf('?', slash), url.indexOf('#', slash)).filter { it > slash }.minOrNull() ?: url.length
        return url.substring(slash, end)
    }

    fun cleanUrl(raw: String): String {
        val target = unwrapRedirect(raw)
        if (target != null) return cleanUrl(target)
        val hash = raw.indexOf('#')
        val fragment = if (hash >= 0) raw.substring(hash) else ""
        val before = if (hash >= 0) raw.substring(0, hash) else raw
        val question = before.indexOf('?')
        if (question < 0) return raw
        val base = before.substring(0, question)
        val host = hostOf(base)
        val kept = before.substring(question + 1)
            .split('&')
            .filter { it.isNotEmpty() }
            .filter { pair ->
                val key = decode(pair.substringBefore('='))
                !isTracking(key, host)
            }
        return base + if (kept.isEmpty()) "" else "?" + kept.joinToString("&") + fragment
    }

    fun searchUrl(template: String, query: String): String =
        template.replace("{q}", URLEncoder.encode(query, "UTF-8").replace("+", "%20"))

    fun engineName(template: String): String =
        engines.firstOrNull { it.second == template }?.first ?: "Search"

    fun pretty(url: String): String {
        if (!url.startsWith("http://") && !url.startsWith("https://")) return url
        val host = hostOf(url).removePrefix("www.")
        val path = pathOf(url)
        return if (path == "/") host else host + decode(path)
    }

    private fun isTracking(key: String, host: String): Boolean {
        val lower = key.lowercase()
        if (lower.startsWith("utm_") || lower in trackingParams) return true
        return lower == "si" && siHosts.any { hostMatches(host, it) }
    }

    private fun unwrapRedirect(raw: String): String? {
        val host = hostOf(raw)
        val path = pathOf(raw)
        val keys = when {
            host.split('.').contains("google") && path == "/url" -> listOf("q", "url")
            (host == "l.facebook.com" || host == "lm.facebook.com") && path == "/l.php" -> listOf("u")
            else -> return null
        }
        val query = raw.substringAfter('?', "").substringBefore('#')
        for (pair in query.split('&')) {
            if (decode(pair.substringBefore('=')) !in keys) continue
            val value = decode(pair.substringAfter('=', ""))
            if (value.startsWith("http://") || value.startsWith("https://")) return value
        }
        return null
    }

    private fun hostPart(text: String): String {
        val end = listOf(text.indexOf('/'), text.indexOf('?'), text.indexOf('#'))
            .filter { it >= 0 }
            .minOrNull() ?: text.length
        var hostPort = text.substring(0, end)
        val at = hostPort.lastIndexOf('@')
        if (at >= 0) hostPort = hostPort.substring(at + 1)
        val colon = hostPort.lastIndexOf(':')
        if (colon > 0 && hostPort.substring(colon + 1).all { it.isDigit() }) hostPort = hostPort.substring(0, colon)
        return hostPort
    }

    private fun isLocalHost(host: String): Boolean =
        host.equals("localhost", ignoreCase = true) ||
            host.endsWith(".localhost", ignoreCase = true) ||
            Regex("^(\\d{1,3}\\.){3}\\d{1,3}$").matches(host)

    private fun looksLikeDomain(host: String): Boolean {
        val labels = host.split('.')
        if (labels.size < 2 || labels.any { it.isEmpty() }) return false
        val tld = labels.last()
        return tld.length >= 2 &&
            tld.all { it.isLetter() } &&
            labels.all { it.all { char -> char.isLetterOrDigit() || char == '-' } }
    }

    private fun decode(value: String): String =
        runCatching { URLDecoder.decode(value, "UTF-8") }.getOrDefault(value)
}
