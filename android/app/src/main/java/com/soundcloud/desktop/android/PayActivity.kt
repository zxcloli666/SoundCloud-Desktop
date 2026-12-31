package com.soundcloud.desktop.android

import android.app.Activity
import android.content.Intent
import android.graphics.Color
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.util.Log
import android.view.View
import android.view.ViewGroup
import android.webkit.ConsoleMessage
import android.webkit.CookieManager
import android.webkit.RenderProcessGoneDetail
import android.webkit.WebChromeClient
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.FrameLayout
import java.lang.ref.WeakReference

/**
 * Host-side payment WebView (Boosty/card 3DS pages). Navigation is checked
 * against the sc-pay page judge through JNI, and page starts are reported back
 * so the host can finish the payment flow when a final result page is reached.
 */
class PayActivity : Activity() {
    private companion object {
        const val TAG = "SCD-Pay"
        const val EXTRA_ID = "scd.pay.id"
        const val EXTRA_URL = "scd.pay.url"
        const val BACKGROUND = "#08080A"
    }

    private var payId = -1L
    private var webView: WebView? = null
    private var reportedClosed = false

    fun payIdentifier(): Long = payId

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        payId = intent?.getLongExtra(EXTRA_ID, -1L) ?: -1L
        val startUrl = intent?.getStringExtra(EXTRA_URL).orEmpty()
        if (payId <= 0 || startUrl.isEmpty() || PayWindowHost.isCanceled(payId)) {
            finish()
            return
        }
        PayWindowHost.attach(this)
        val background = Color.parseColor(BACKGROUND)
        val root = FrameLayout(this).apply { setBackgroundColor(background) }
        setContentView(root)

        val web = WebView(this)
        web.settings.apply {
            javaScriptEnabled = true
            domStorageEnabled = true
            mediaPlaybackRequiresUserGesture = false
            allowFileAccess = false
            allowContentAccess = false
            builtInZoomControls = false
            displayZoomControls = false
            setSupportZoom(false)
            setSupportMultipleWindows(false)
            useWideViewPort = true
            loadWithOverviewMode = true
            textZoom = 100
            mixedContentMode = WebSettings.MIXED_CONTENT_NEVER_ALLOW
        }
        web.overScrollMode = View.OVER_SCROLL_NEVER
        CookieManager.getInstance().apply {
            setAcceptCookie(true)
            setAcceptThirdPartyCookies(web, true)
        }
        web.setBackgroundColor(background)
        web.webViewClient = object : WebViewClient() {
            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                if (!request.isForMainFrame) return false
                val uri = request.url ?: return true
                val allowed = try {
                    HostBridge.payAllows(payId, uri.toString())
                } catch (error: Throwable) {
                    Log.w(TAG, "pay judge failed: ${error.message}")
                    false
                }
                if (!allowed) {
                    Log.w(TAG, "navigation blocked: ${uri.scheme}://${uri.host}")
                }
                return !allowed
            }

            override fun onPageStarted(view: WebView, url: String, favicon: android.graphics.Bitmap?) {
                if (payId > 0) HostBridge.payPageLoaded(payId, url)
            }

            override fun onReceivedError(
                view: WebView,
                request: WebResourceRequest,
                error: WebResourceError,
            ) {
                if (!request.isForMainFrame) return
                Log.e(TAG, "page error: ${error.errorCode} ${error.description}")
                fail()
            }

            override fun onRenderProcessGone(
                view: WebView,
                detail: RenderProcessGoneDetail,
            ): Boolean {
                Log.e(TAG, "renderer gone: didCrash=${detail.didCrash()}")
                fail()
                return true
            }
        }
        web.webChromeClient = object : WebChromeClient() {
            override fun onConsoleMessage(message: ConsoleMessage): Boolean {
                val detail = "${message.messageLevel()}: ${message.message()} @ ${message.sourceId()}:${message.lineNumber()}"
                if (message.messageLevel() == ConsoleMessage.MessageLevel.ERROR) {
                    Log.e(TAG, "console $detail")
                } else {
                    Log.i(TAG, "console $detail")
                }
                return true
            }
        }
        webView = web
        root.addView(web, FrameLayout.LayoutParams(-1, -1))
        Log.i(TAG, "loading pay page id=$payId host=${safeHost(startUrl)}")
        web.loadUrl(startUrl)
    }

    private fun safeHost(raw: String): String {
        return try {
            android.net.Uri.parse(raw).host ?: "unknown"
        } catch (_: Throwable) {
            "unknown"
        }
    }

    private fun fail() {
        if (payId > 0 && !reportedClosed) {
            reportedClosed = true
            HostBridge.payFailed(payId)
        }
        finish()
    }

    override fun onPause() {
        CookieManager.getInstance().flush()
        webView?.onPause()
        super.onPause()
    }

    override fun onResume() {
        super.onResume()
        webView?.onResume()
    }

    override fun onDestroy() {
        Log.i(TAG, "pay activity destroyed finishing=$isFinishing changing=$isChangingConfigurations")
        val id = payId
        PayWindowHost.detach(this)
        webView?.let { web ->
            web.stopLoading()
            web.webViewClient = WebViewClient()
            web.webChromeClient = WebChromeClient()
            (web.parent as? ViewGroup)?.removeView(web)
            web.destroy()
        }
        webView = null
        if (isFinishing && !isChangingConfigurations && id > 0 && !reportedClosed) {
            reportedClosed = true
            HostBridge.payClosed(id)
        }
        super.onDestroy()
    }
}

object PayWindowHost {
    private const val TAG = "SCD-Pay"
    private val mainHandler = Handler(Looper.getMainLooper())
    private val lock = Any()

    @Volatile
    private var current: WeakReference<PayActivity>? = null
    private var currentId = 0L
    private var canceledId = 0L

    fun open(application: SoundCloudApplication?, id: Long, url: String) {
        synchronized(lock) {
            currentId = id
            canceledId = 0L
        }
        mainHandler.post {
            if (isCanceled(id)) {
                Log.i(TAG, "pay open canceled id=$id")
                HostBridge.payClosed(id)
                return@post
            }
            val app = application
            if (app == null) {
                HostBridge.payFailed(id)
                return@post
            }
            try {
                val existing = current?.get()
                if (existing != null && existing.payIdentifier() != id && !existing.isFinishing) {
                    existing.finish()
                }
                val intent = Intent(app, PayActivity::class.java).apply {
                    putExtra("scd.pay.id", id)
                    putExtra("scd.pay.url", url)
                }
                val host = app.currentActivity()
                if (host != null && !host.isFinishing) {
                    host.startActivity(intent)
                } else {
                    intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                    app.startActivity(intent)
                }
            } catch (error: Throwable) {
                Log.w(TAG, "cannot open pay window: ${error.message}")
                HostBridge.payFailed(id)
            }
        }
    }

    fun close(id: Long) {
        synchronized(lock) {
            if (currentId == id) canceledId = id
        }
        mainHandler.post {
            val activity = current?.get()
            if (activity != null && activity.payIdentifier() == id) {
                activity.finish()
            }
        }
    }

    fun isCanceled(id: Long): Boolean = synchronized(lock) {
        canceledId == id || (currentId != 0L && currentId != id)
    }

    fun attach(activity: PayActivity) {
        current = WeakReference(activity)
    }

    fun detach(activity: PayActivity) {
        if (current?.get() === activity) {
            current = null
        }
    }
}
