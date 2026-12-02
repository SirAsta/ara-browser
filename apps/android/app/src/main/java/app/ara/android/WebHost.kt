package app.ara.android

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Bitmap
import android.util.LruCache
import android.webkit.CookieManager
import android.webkit.WebChromeClient
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.setValue
import java.io.ByteArrayInputStream

class WebHost(private val store: BrowserStore) {

    private val icons = LruCache<String, Bitmap>(64)
    private val history = HashMap<Long, MutableList<String>>()
    private val cursor = HashMap<Long, Int>()
    private var pageHost: String? = null
    private var pendingUrl: String? = null
    private var ignoreNext = false
    private var webView: WebView? = null

    var iconTick by mutableIntStateOf(0)
        private set

    var progress by mutableFloatStateOf(0f)
        private set

    fun icon(host: String): Bitmap? = icons.get(host)

    @SuppressLint("SetJavaScriptEnabled")
    fun view(context: Context): WebView {
        webView?.let { return it }
        val created = WebView(context)
        val settings = created.settings
        settings.javaScriptEnabled = true
        settings.domStorageEnabled = true
        settings.mediaPlaybackRequiresUserGesture = true
        settings.mixedContentMode = WebSettings.MIXED_CONTENT_NEVER_ALLOW
        settings.safeBrowsingEnabled = true
        settings.builtInZoomControls = false
        settings.displayZoomControls = false
        settings.useWideViewPort = true
        settings.loadWithOverviewMode = false
        CookieManager.getInstance().setAcceptCookie(true)
        CookieManager.getInstance().setAcceptThirdPartyCookies(created, false)
        created.webViewClient = client
        created.webChromeClient = chrome
        webView = created
        return created
    }

    fun show(tab: Tab?) {
        val view = webView ?: return
        val url = tab?.url ?: return
        if (UrlKit.isInternal(url)) return
        if (view.url == url || pendingUrl == url) return
        if (!url.startsWith("http://") && !url.startsWith("https://") && !url.startsWith("file:")) return
        pendingUrl = url
        view.loadUrl(url)
    }

    fun canGoBack(): Boolean {
        val id = store.snapshot.activeTab ?: return false
        return (cursor[id] ?: 0) > 1
    }

    fun goBack(): Boolean {
        val id = store.snapshot.activeTab ?: return false
        val list = history[id] ?: return false
        val position = cursor[id] ?: 0
        if (position <= 1) return false
        cursor[id] = position - 1
        ignoreNext = true
        webView?.loadUrl(list[position - 2])
        return true
    }

    fun canGoForward(): Boolean {
        val id = store.snapshot.activeTab ?: return false
        val list = history[id] ?: return false
        return (cursor[id] ?: 0) < list.size
    }

    fun goForward(): Boolean {
        val id = store.snapshot.activeTab ?: return false
        val list = history[id] ?: return false
        val position = cursor[id] ?: 0
        if (position >= list.size) return false
        cursor[id] = position + 1
        ignoreNext = true
        webView?.loadUrl(list[position])
        return true
    }

    fun reload() {
        webView?.reload()
    }

    fun stop() {
        webView?.stopLoading()
        progress = 0f
    }

    fun currentHost(): String? = pageHost

    private fun record(tabId: Long, url: String) {
        if (ignoreNext) {
            ignoreNext = false
            return
        }
        val list = history.getOrPut(tabId) { mutableListOf() }
        var position = cursor[tabId] ?: 0
        while (list.size > position) list.removeAt(list.lastIndex)
        if (list.lastOrNull() == url) return
        list.add(url)
        cursor[tabId] = list.size
        if (list.size > 120) {
            list.removeAt(0)
            cursor[tabId] = list.size
        }
    }

    private val client = object : WebViewClient() {

        override fun shouldInterceptRequest(view: WebView, request: WebResourceRequest): WebResourceResponse? {
            if (request.isForMainFrame) return null
            val requestHost = UrlKit.hostOf(request.url.toString())
            val page = pageHost ?: return null
            if (requestHost.isEmpty()) return null
            if (!Shield.shouldBlock(store, requestHost, page)) return null
            return WebResourceResponse("text/plain", "utf-8", ByteArrayInputStream(ByteArray(0)))
        }

        override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
            val tab = store.activeTab() ?: return false
            val target = request.url.toString()
            if (store.isPinned(tab.id) && target != tab.url) {
                store.openInToday(target)
                return true
            }
            return false
        }

        override fun onPageStarted(view: WebView, url: String?, favicon: Bitmap?) {
            if (url == null) return
            pageHost = UrlKit.hostOf(url)
            progress = 0.08f
        }

        override fun onPageFinished(view: WebView, url: String?) {
            if (url == null || url.startsWith("ara://")) return
            pendingUrl = null
            progress = 0f
            val tabId = store.snapshot.activeTab ?: return
            record(tabId, url)
            store.pageFinished(tabId, url, view.title ?: "")
        }

        override fun doUpdateVisitedHistory(view: WebView, url: String?, isReload: Boolean) {
            if (url == null || isReload || url.startsWith("ara://")) return
            val tabId = store.snapshot.activeTab ?: return
            store.pageStarted(tabId, url)
        }

        override fun onReceivedError(view: WebView, request: WebResourceRequest, error: WebResourceError) {
            if (request.isForMainFrame) progress = 0f
        }
    }

    private val chrome = object : WebChromeClient() {

        override fun onProgressChanged(view: WebView, newProgress: Int) {
            progress = newProgress / 100f
        }

        override fun onReceivedTitle(view: WebView, title: String?) {
            store.setTitle(store.snapshot.activeTab, title ?: "")
        }

        override fun onReceivedIcon(view: WebView, icon: Bitmap) {
            val host = pageHost ?: return
            icons.put(host, icon)
            iconTick += 1
        }
    }
}
