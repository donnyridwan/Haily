package id.haily.app

import android.app.DownloadManager
import android.net.Uri
import android.os.Bundle
import android.os.Environment
import android.webkit.URLUtil
import com.getcapacitor.BridgeActivity

class MainActivity : BridgeActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        registerPlugin(HailyPlugin::class.java)
        super.onCreate(savedInstanceState)
        bridge.setWebViewClient(ApiProxyClient(bridge))
        // Payslip PDFs and exports: download from the business server with the token.
        bridge.webView.setDownloadListener { url, _, disposition, mime, _ ->
            val session = Session.load(this) ?: return@setDownloadListener
            val uri = Uri.parse(url)
            val target = if (uri.host == "localhost") {
                Uri.parse(session.server.trimEnd('/') + uri.encodedPath + (uri.encodedQuery?.let { "?$it" } ?: ""))
            } else {
                uri
            }
            val name = URLUtil.guessFileName(url, disposition, mime)
            val request = DownloadManager.Request(target)
                .setMimeType(mime)
                .setTitle(name)
                .setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED)
                .setDestinationInExternalPublicDir(Environment.DIRECTORY_DOWNLOADS, name)
            if (target.host == Uri.parse(session.server).host) {
                session.token?.let { request.addRequestHeader("Authorization", "Bearer $it") }
            }
            getSystemService(DownloadManager::class.java).enqueue(request)
        }
    }
}
