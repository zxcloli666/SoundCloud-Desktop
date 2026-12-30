package com.soundcloud.desktop.android

import android.Manifest
import android.app.Activity
import android.content.Intent
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.graphics.Color
import android.graphics.Insets
import android.os.Build
import android.os.Bundle
import android.util.Log
import android.view.Gravity
import android.view.View
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.view.WindowManager
import android.webkit.ConsoleMessage
import android.webkit.CookieManager
import android.webkit.WebChromeClient
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.Button
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView

class MainActivity : Activity() {
    private companion object {
        const val TAG = "SCD-Android"
        const val STATE_FULLSCREEN = "scd.fullscreen"
        const val STATE_PENDING_NOTIFICATION = "scd.notification.pending"
        const val MEDIA_PERMISSION_REQUEST = 0x5CD4
        const val NOTIFICATION_PERMISSION_REQUEST = 0x5CD5
        const val BACK_BRIDGE_SCRIPT =
            "(function(){try{return !!(window.__scdBack&&window.__scdBack());}catch(e){return false;}})()"
    }

    private val backgroundColor = Color.parseColor("#08080a")

    private var root: FrameLayout? = null
    private var webView: WebView? = null
    private var errorView: View? = null
    private var fullscreen = false
    private var backPending = false
    private var mediaPermissionRequested = false
    private var notificationPermissionRequested = false
    private var pageLoaded = false
    private var pendingNotificationId: String? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        fullscreen = savedInstanceState?.getBoolean(STATE_FULLSCREEN, false) ?: false
        pendingNotificationId = savedInstanceState?.getString(STATE_PENDING_NOTIFICATION)
        Log.i(TAG, "activity create fullscreen=$fullscreen")
        configureWindow()
        val container = FrameLayout(this).apply {
            setBackgroundColor(backgroundColor)
        }
        root = container
        setContentView(container)
        if (Build.VERSION.SDK_INT >= 30) {
            container.setOnApplyWindowInsetsListener { view, insets ->
                applyInsets(view, insets)
                WindowInsets.CONSUMED
            }
        }
        val application = application as SoundCloudApplication
        application.attachActivity(this)
        if (Build.VERSION.SDK_INT >= 33) {
            onBackInvokedDispatcher.registerOnBackInvokedCallback(
                android.window.OnBackInvokedDispatcher.PRIORITY_DEFAULT,
            ) { handleBack() }
        }
        dispatchIntent(intent)
        dispatchNotification(intent)
        application.hostController.ensureUrl { result ->
            runOnUiThread {
                if (isFinishing || isDestroyed) return@runOnUiThread
                result.onSuccess { url -> attachWebView(url) }
                    .onFailure { error ->
                        showError(error.message ?: "host failed to start")
                    }
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        dispatchIntent(intent)
        dispatchNotification(intent)
    }

    private fun dispatchIntent(intent: Intent?) {
        val data = intent?.dataString ?: return
        if (data.startsWith("sc://", ignoreCase = true)) {
            (application as SoundCloudApplication).hostController.openLink(data)
        }
    }

    private fun dispatchNotification(intent: Intent?) {
        val id = intent?.getStringExtra(ChatNotifications.EXTRA_ID)?.trim().orEmpty()
        if (id.isEmpty()) return
        if (webView != null && pageLoaded) {
            intent?.removeExtra(ChatNotifications.EXTRA_ID)
            (application as SoundCloudApplication).hostController.openNotification(id)
        } else {
            pendingNotificationId = id
        }
    }

    private fun deliverPendingNotification() {
        val id = pendingNotificationId ?: return
        if (!pageLoaded || webView == null) return
        pendingNotificationId = null
        intent?.removeExtra(ChatNotifications.EXTRA_ID)
        (application as SoundCloudApplication).hostController.openNotification(id)
    }

    override fun onResume() {
        super.onResume()
        Log.i(TAG, "activity resume")
        val application = application as SoundCloudApplication
        application.attachActivity(this)
        application.hostController.setActive(true, true)
        webView?.onResume()
        applyFullscreen()
        if (!ensureMediaPermission()) ensureNotificationPermission()
    }

    private fun ensureMediaPermission(): Boolean {
        if (Build.VERSION.SDK_INT < 23) return false
        val permission =
            if (Build.VERSION.SDK_INT >= 33) Manifest.permission.READ_MEDIA_AUDIO
            else Manifest.permission.READ_EXTERNAL_STORAGE
        if (checkSelfPermission(permission) == PackageManager.PERMISSION_GRANTED) return false
        val prefs = getSharedPreferences("scd_permissions", MODE_PRIVATE)
        if (mediaPermissionRequested || prefs.getBoolean("media_audio_asked", false)) return false
        mediaPermissionRequested = true
        prefs.edit().putBoolean("media_audio_asked", true).apply()
        requestPermissions(arrayOf(permission), MEDIA_PERMISSION_REQUEST)
        return true
    }

    private fun ensureNotificationPermission() {
        if (Build.VERSION.SDK_INT < 33) return
        if (ChatNotifications.notificationsAllowed(this)) return
        val prefs = getSharedPreferences("scd_permissions", MODE_PRIVATE)
        if (notificationPermissionRequested || prefs.getBoolean("notifications_asked", false)) return
        notificationPermissionRequested = true
        prefs.edit().putBoolean("notifications_asked", true).apply()
        requestPermissions(
            arrayOf(Manifest.permission.POST_NOTIFICATIONS),
            NOTIFICATION_PERMISSION_REQUEST,
        )
    }

    override fun onPause() {
        Log.i(TAG, "activity pause")
        CookieManager.getInstance().flush()
        (application as SoundCloudApplication).hostController.setActive(true, false)
        super.onPause()
    }

    override fun onStop() {
        Log.i(TAG, "activity stop")
        (application as SoundCloudApplication).hostController.setActive(false, false)
        webView?.onPause()
        CookieManager.getInstance().flush()
        super.onStop()
    }

    override fun onSaveInstanceState(outState: Bundle) {
        outState.putBoolean(STATE_FULLSCREEN, fullscreen)
        pendingNotificationId?.let { outState.putString(STATE_PENDING_NOTIFICATION, it) }
        super.onSaveInstanceState(outState)
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        applyFullscreen()
        webView?.requestLayout()
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus && fullscreen) applyFullscreen()
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        HostBridge.handleActivityResult(requestCode, resultCode, data)
    }

    override fun onRequestPermissionsResult(
        requestCode: Int,
        permissions: Array<out String>,
        grantResults: IntArray,
    ) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (requestCode == DownloadNotifications.PERMISSION_REQUEST) {
            val granted =
                grantResults.isNotEmpty() && grantResults[0] == PackageManager.PERMISSION_GRANTED
            DownloadNotifications.onPermissionResult(granted)
        } else if (requestCode == MEDIA_PERMISSION_REQUEST) {
            val granted =
                grantResults.isNotEmpty() && grantResults[0] == PackageManager.PERMISSION_GRANTED
            Log.i(TAG, "media audio permission granted=$granted")
            window.decorView.post { ensureNotificationPermission() }
        } else if (requestCode == NOTIFICATION_PERMISSION_REQUEST) {
            val granted =
                grantResults.isNotEmpty() && grantResults[0] == PackageManager.PERMISSION_GRANTED
            Log.i(TAG, "notification permission granted=$granted")
        }
    }

    @Suppress("DEPRECATION", "OVERRIDE_DEPRECATION")
    override fun onBackPressed() {
        handleBack()
    }

    private fun handleBack() {
        val web = webView
        if (web == null) {
            finish()
            return
        }
        if (backPending) return
        backPending = true
        web.evaluateJavascript(BACK_BRIDGE_SCRIPT) { result ->
            backPending = false
            if (result == "true" || isFinishing || isDestroyed) return@evaluateJavascript
            if (webView === web && web.canGoBack()) web.goBack() else finish()
        }
    }

    fun handleWindowAction(action: String, fullscreen: Boolean) {
        Log.i(TAG, "window action: $action fullscreen=$fullscreen")
        when (action) {
            "minimize" -> moveTaskToBack(true)
            "close" -> finish()
            "fullscreen" -> {
                this.fullscreen = fullscreen
                applyFullscreen()
            }
        }
    }

    @Suppress("DEPRECATION")
    private fun configureWindow() {
        if (Build.VERSION.SDK_INT >= 30) {
            window.setDecorFitsSystemWindows(false)
            window.attributes = window.attributes.apply {
                layoutInDisplayCutoutMode =
                    WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
            }
            window.statusBarColor = Color.TRANSPARENT
            window.navigationBarColor = Color.TRANSPARENT
        } else {
            window.statusBarColor = backgroundColor
            window.navigationBarColor = backgroundColor
        }
        if (Build.VERSION.SDK_INT >= 29) {
            window.isNavigationBarContrastEnforced = false
        }
    }

    private fun applyInsets(view: View, insets: WindowInsets) {
        if (Build.VERSION.SDK_INT < 30) return
        val bars = if (fullscreen) Insets.NONE else insets.getInsets(WindowInsets.Type.systemBars())
        val cutout =
            if (fullscreen) Insets.NONE else insets.getInsets(WindowInsets.Type.displayCutout())
        val ime = insets.getInsets(WindowInsets.Type.ime())
        val left = maxOf(bars.left, cutout.left)
        val top = maxOf(bars.top, cutout.top)
        val right = maxOf(bars.right, cutout.right)
        val bottom = maxOf(bars.bottom, ime.bottom, cutout.bottom)
        if (
            view.paddingLeft == left &&
            view.paddingTop == top &&
            view.paddingRight == right &&
            view.paddingBottom == bottom
        ) {
            return
        }
        Log.i(TAG, "insets padding: $left,$top,$right,$bottom")
        view.setPadding(left, top, right, bottom)
    }

    private fun applyFullscreen() {
        if (Build.VERSION.SDK_INT >= 30) {
            val controller = window.insetsController ?: return
            if (fullscreen) {
                controller.hide(WindowInsets.Type.statusBars() or WindowInsets.Type.navigationBars())
                controller.systemBarsBehavior =
                    WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
            } else {
                controller.show(WindowInsets.Type.statusBars() or WindowInsets.Type.navigationBars())
            }
        } else {
            @Suppress("DEPRECATION")
            window.decorView.systemUiVisibility = if (fullscreen) {
                View.SYSTEM_UI_FLAG_FULLSCREEN or
                    View.SYSTEM_UI_FLAG_HIDE_NAVIGATION or
                    View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY or
                    View.SYSTEM_UI_FLAG_LAYOUT_STABLE or
                    View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN or
                    View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
            } else {
                View.SYSTEM_UI_FLAG_VISIBLE
            }
        }
        root?.requestApplyInsets()
    }

    private fun attachWebView(url: String) {
        if (webView != null || isFinishing || isDestroyed) return
        root?.removeAllViews()
        errorView = null
        pageLoaded = false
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
            useWideViewPort = true
            loadWithOverviewMode = true
            textZoom = 100
            mixedContentMode = WebSettings.MIXED_CONTENT_NEVER_ALLOW
        }
        web.overScrollMode = View.OVER_SCROLL_NEVER
        CookieManager.getInstance().apply {
            setAcceptCookie(true)
            setAcceptThirdPartyCookies(web, false)
        }
        web.setBackgroundColor(Color.parseColor("#08080a"))
        web.webViewClient = object : WebViewClient() {
            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                val uri = request.url ?: return false
                val host = uri.host
                if (host == "127.0.0.1" || host == "localhost") return false
                return when (uri.scheme?.lowercase()) {
                    "sc" -> {
                        (application as SoundCloudApplication).hostController.openLink(uri.toString())
                        true
                    }
                    "http", "https", "mailto", "tel" -> {
                        HostBridge.openExternalUrl(uri.toString())
                        true
                    }
                    "about", "data", "blob" -> false
                    else -> true
                }
            }

            override fun onPageStarted(view: WebView, url: String, favicon: android.graphics.Bitmap?) {
                view.evaluateJavascript(
                    "window.__scdErrors=[];window.addEventListener('error',function(e){window.__scdErrors.push('error:'+(e.message||e.error))});window.addEventListener('unhandledrejection',function(e){window.__scdErrors.push('rejection:'+e.reason)});",
                    null,
                )
            }

            override fun onPageFinished(view: WebView, loadedUrl: String) {
                Log.i(TAG, "page finished: ${loadedUrl.substringBefore('#')}")
                pageLoaded = true
                if (pendingNotificationId != null) {
                    view.postDelayed(
                        {
                            if (webView === view) deliverPendingNotification()
                        },
                        1200,
                    )
                }
                dumpDomIfDebuggable(view)
            }

            override fun onReceivedError(
                view: WebView,
                request: WebResourceRequest,
                error: WebResourceError,
            ) {
                if (request.isForMainFrame) {
                    Log.e(TAG, "web error: ${error.errorCode} ${error.description}")
                    destroyWebView()
                    showError("Failed to load the interface: ${error.description}")
                }
            }

            override fun onRenderProcessGone(view: WebView, detail: android.webkit.RenderProcessGoneDetail): Boolean {
                Log.e(TAG, "web renderer gone: didCrash=${detail.didCrash()}")
                destroyWebView()
                showError("The interface renderer stopped. Tap Retry.")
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
        root?.addView(web, FrameLayout.LayoutParams(-1, -1))
        Log.i(TAG, "loading host url: ${url.substringBefore('#')}")
        web.loadUrl(url)
        if (fullscreen) applyFullscreen()
    }

    private fun dumpDomIfDebuggable(view: WebView) {
        val debuggable = (applicationInfo.flags and android.content.pm.ApplicationInfo.FLAG_DEBUGGABLE) != 0
        if (!debuggable) return
        view.postDelayed(
            {
                if (webView !== view) return@postDelayed
                view.evaluateJavascript(
                    "(function(){return JSON.stringify({title:document.title,text:(document.body&&document.body.innerText||'').slice(0,240),errors:window.__scdErrors||[],resources:performance.getEntriesByType('resource').map(function(e){return e.name+' '+(e.responseStatus||'')}).slice(-12)});})()",
                ) { value -> Log.i(TAG, "dom: $value") }
            },
            3000,
        )
    }

    private fun destroyWebView() {
        val web = webView ?: return
        webView = null
        pageLoaded = false
        web.stopLoading()
        web.webViewClient = WebViewClient()
        web.webChromeClient = WebChromeClient()
        (web.parent as? FrameLayout)?.removeView(web)
        web.destroy()
    }

    private fun showError(message: String) {
        destroyWebView()
        val container = root ?: return
        container.removeAllViews()
        val context = this
        val layout = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER
            setPadding(48, 48, 48, 48)
        }
        val messageView = TextView(context).apply {
            this.text = "SoundCloud Desktop\n\n$message"
            textSize = 16f
            gravity = Gravity.CENTER
        }
        val retry = Button(context).apply {
            this.text = "Retry"
            setOnClickListener { retryFromError() }
        }
        layout.addView(messageView)
        layout.addView(retry)
        errorView = layout
        container.addView(layout, FrameLayout.LayoutParams(-1, -1))
        Log.e(TAG, "error screen: $message")
    }

    private fun retryFromError() {
        Log.i(TAG, "retry requested")
        root?.removeAllViews()
        errorView = null
        val controller = (application as SoundCloudApplication).hostController
        controller.ensureUrl { result ->
            runOnUiThread {
                if (isFinishing || isDestroyed) return@runOnUiThread
                result.onSuccess { url -> attachWebView(url) }
                    .onFailure { error ->
                        showError(error.message ?: "host failed to start")
                    }
            }
        }
    }

    override fun onDestroy() {
        Log.i(TAG, "activity destroy finishing=$isFinishing changing=$isChangingConfigurations")
        val application = application as SoundCloudApplication
        application.detachActivity(this)
        destroyWebView()
        if (isFinishing && !isChangingConfigurations) {
            CookieManager.getInstance().flush()
            application.hostController.stop()
        }
        super.onDestroy()
    }
}
