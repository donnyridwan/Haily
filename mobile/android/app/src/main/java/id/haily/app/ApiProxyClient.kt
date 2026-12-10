package id.haily.app

import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebView
import com.getcapacitor.Bridge
import com.getcapacitor.BridgeWebViewClient
import java.net.HttpURLConnection
import java.net.URL

/**
 * The web app runs from https://localhost. Its API calls go straight to the
 * business server (fetch with a Bearer token), but images and files are plain
 * `<img src="/api/v1/...">` links: those GET requests are forwarded here to the
 * business server with the token, so the same markup works in the browser and the app.
 */
class ApiProxyClient(bridge: Bridge) : BridgeWebViewClient(bridge) {
    override fun shouldInterceptRequest(view: WebView, request: WebResourceRequest): WebResourceResponse? {
        val url = request.url
        val isApiGet = request.method == "GET" && url.host == "localhost" &&
            (url.path ?: "").startsWith("/api/")
        if (!isApiGet) return super.shouldInterceptRequest(view, request)
        val session = Session.load(view.context) ?: return super.shouldInterceptRequest(view, request)
        return try {
            val target = session.server.trimEnd('/') + url.encodedPath + (url.encodedQuery?.let { "?$it" } ?: "")
            val conn = URL(target).openConnection() as HttpURLConnection
            conn.connectTimeout = 15_000
            conn.readTimeout = 30_000
            session.token?.let { conn.setRequestProperty("Authorization", "Bearer $it") }
            val status = conn.responseCode
            val type = (conn.contentType ?: "application/octet-stream").substringBefore(';').trim()
            val body = if (status < 400) conn.inputStream else conn.errorStream
            val headers = mapOf("Cache-Control" to (conn.getHeaderField("Cache-Control") ?: "no-cache"))
            WebResourceResponse(type, null, status, conn.responseMessage ?: "OK", headers, body)
        } catch (e: Exception) {
            WebResourceResponse("text/plain", "utf-8", 502, "Bad Gateway", emptyMap(), null)
        }
    }
}
