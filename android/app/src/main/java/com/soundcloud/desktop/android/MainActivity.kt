package com.soundcloud.desktop.android

import android.app.Activity
import android.graphics.Color
import android.os.Bundle
import android.util.Log
import android.view.Gravity
import android.webkit.ConsoleMessage
import android.webkit.WebChromeClient
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.FrameLayout
import android.widget.TextView
import org.json.JSONObject
import java.io.File

class MainActivity : Activity() {
    private companion object {
        const val TAG = "SCD-PoC"
    }

    private var webView: WebView? = null
    private var hostStarted = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = FrameLayout(this)
        setContentView(root)

        val dataDir = File(filesDir, "scd").absolutePath
        val cacheDir = File(cacheDir, "scd").absolutePath
        val logDir = File(dataDir, "logs").absolutePath

        Thread {
            val payload = try {
                HostBridge.start(dataDir, cacheDir, logDir)
                    ?: """{"ok":false,"error":"host bridge returned no reply"}"""
            } catch (error: Throwable) {
                JSONObject()
                    .put("ok", false)
                    .put("error", error.message ?: error.toString())
                    .toString()
            }
            runOnUiThread { showResult(root, payload) }
        }.apply { name = "scd-host-start" }.start()
    }

    private fun showResult(root: FrameLayout, payload: String) {
        val json = try {
            JSONObject(payload)
        } catch (_: Exception) {
            JSONObject().put("ok", false).put("error", "invalid bridge reply: $payload")
        }
        if (!json.optBoolean("ok", false)) {
            val error = json.optString("error", "host failed to start")
            Log.e(TAG, "host start failed: $error")
            showError(root, error)
            return
        }
        hostStarted = true
        val web = WebView(this)
        web.settings.javaScriptEnabled = true
        web.settings.domStorageEnabled = true
        web.settings.mediaPlaybackRequiresUserGesture = false
        val url = json.optString("url")
        Log.i(TAG, "host ready: ${url.substringBefore('#')}")
        web.webViewClient = object : WebViewClient() {
            override fun onPageStarted(view: WebView, url: String, favicon: android.graphics.Bitmap?) {
                view.evaluateJavascript(
                    "window.__scdErrors=[];window.addEventListener('error',function(e){window.__scdErrors.push('error:'+(e.message||e.error))});window.addEventListener('unhandledrejection',function(e){window.__scdErrors.push('rejection:'+e.reason)});",
                    null,
                )
            }

            override fun onPageFinished(view: WebView, loadedUrl: String) {
                Log.i(TAG, "page finished: ${loadedUrl.substringBefore('#')}")
                view.postDelayed(
                    {
                        view.evaluateJavascript(
                            "(function(){return JSON.stringify({title:document.title,text:(document.body&&document.body.innerText||'').slice(0,240),html:(document.body&&document.body.innerHTML||'').slice(0,240),errors:window.__scdErrors||[],resources:performance.getEntriesByType('resource').map(function(e){return e.name+' '+(e.responseStatus||'')}).slice(-12)});})()",
                        ) { value -> Log.i(TAG, "dom: $value") }
                    },
                    3000,
                )
            }

            override fun onReceivedError(
                view: WebView,
                request: android.webkit.WebResourceRequest,
                error: android.webkit.WebResourceError,
            ) {
                Log.e(TAG, "web error: ${error.errorCode} ${error.description}")
            }
        }
        web.webChromeClient = object : WebChromeClient() {
            override fun onConsoleMessage(message: ConsoleMessage): Boolean {
                Log.i(
                    TAG,
                    "console ${message.messageLevel()}: ${message.message()} @ ${message.sourceId()}:${message.lineNumber()}",
                )
                return true
            }
        }
        web.setBackgroundColor(Color.parseColor("#08080a"))
        webView = web
        root.addView(web, FrameLayout.LayoutParams(-1, -1))
        web.loadUrl(url)
    }

    private fun showError(root: FrameLayout, message: String) {
        val view = TextView(this).apply {
            text = "SoundCloud Desktop Android PoC\n\n$message"
            textSize = 16f
            gravity = Gravity.CENTER
            setPadding(48, 48, 48, 48)
        }
        root.addView(view, FrameLayout.LayoutParams(-1, -1))
    }

    @Suppress("DEPRECATION", "OVERRIDE_DEPRECATION")
    override fun onBackPressed() {
        val web = webView
        if (web != null && web.canGoBack()) {
            web.goBack()
        } else {
            super.onBackPressed()
        }
    }

    override fun onDestroy() {
        if (isFinishing && hostStarted) {
            HostBridge.stop()
        }
        super.onDestroy()
    }
}
