package com.soundcloud.desktop.android

import android.os.Environment
import android.os.Handler
import android.os.Looper
import android.util.Log
import org.json.JSONObject
import java.io.File
import java.util.concurrent.Executors

class HostController(private val app: SoundCloudApplication) {
    private val lock = Any()
    private val mainHandler = Handler(Looper.getMainLooper())
    private val worker = Executors.newSingleThreadExecutor { runnable ->
        Thread(runnable, "scd-host-worker").apply { isDaemon = true }
    }
    private var generation = 0
    private var starting = false
    private var ready = false
    private var callbacks = ArrayList<(Result<String>) -> Unit>()
    private var lastVisible = false
    private var lastFocused = false
    private var pendingLink: String? = null
    private val pendingNotifications = ArrayList<String>()

    fun ensureStarted() {
        var startGeneration: Int? = null
        synchronized(lock) {
            Log.i(TAG, "ensureStarted ready=$ready starting=$starting")
            if (ready || starting) return
            starting = true
            startGeneration = ++generation
        }
        val generation = startGeneration ?: return
        worker.execute { startTask(generation) }
    }

    fun ensureUrl(callback: (Result<String>) -> Unit) {
        var startGeneration: Int? = null
        var requestNow = false
        synchronized(lock) {
            Log.i(TAG, "ensureUrl ready=$ready starting=$starting pending=${callbacks.size}")
            if (ready) {
                requestNow = true
            } else {
                callbacks.add(callback)
                if (!starting) {
                    starting = true
                    startGeneration = ++generation
                }
            }
        }
        when {
            startGeneration != null -> {
                val generation = startGeneration
                worker.execute { startTask(generation) }
            }
            requestNow -> worker.execute { deliverNewUrl(callback) }
        }
    }

    fun restart(callback: (Result<String>) -> Unit) {
        stop()
        ensureUrl(callback)
    }

    fun setActive(visible: Boolean, focused: Boolean) {
        val send: Boolean
        synchronized(lock) {
            lastVisible = visible
            lastFocused = focused
            send = ready
        }
        if (send) {
            Log.d(TAG, "active visible=$visible focused=$focused")
            HostBridge.setActive(visible, focused)
        }
    }

    fun openLink(url: String) {
        val send: Boolean
        synchronized(lock) {
            if (ready) {
                send = true
            } else {
                pendingLink = url
                send = false
            }
        }
        if (send) {
            Log.i(TAG, "dispatching app link")
            HostBridge.openUrl(url)
        }
    }

    fun openNotification(id: String) {
        val send: Boolean
        synchronized(lock) {
            if (ready) {
                send = true
            } else {
                pendingNotifications.add(id)
                send = false
            }
        }
        if (send) {
            Log.i(TAG, "dispatching notification click")
            worker.execute { HostBridge.notificationClick(id) }
        }
    }

    fun stop() {
        synchronized(lock) {
            generation++
            starting = false
            ready = false
            pendingLink = null
            pendingNotifications.clear()
            callbacks.clear()
        }
        worker.execute { HostBridge.stop() }
    }

    private fun startTask(token: Int) {
        val result = runCatching { startHost() }
        var pending = ArrayList<(Result<String>) -> Unit>()
        var stale = false
        var visible = false
        var focused = false
        var link: String? = null
        var notifications: List<String> = emptyList()
        synchronized(lock) {
            stale = token != generation
            if (!stale) {
                starting = false
                pending = callbacks
                callbacks = ArrayList()
                if (result.isSuccess) {
                    ready = true
                    visible = lastVisible
                    focused = lastFocused
                    link = pendingLink
                    pendingLink = null
                    notifications = ArrayList(pendingNotifications)
                    pendingNotifications.clear()
                } else {
                    ready = false
                }
            }
        }
        if (stale) {
            HostBridge.stop()
            return
        }
        if (result.isFailure) {
            val error = result.exceptionOrNull()?.message ?: "host failed to start"
            Log.e(TAG, "host start failed: $error")
            for (callback in pending) {
                mainHandler.post { callback(Result.failure(Exception(error))) }
            }
            return
        }
        Log.i(TAG, "host ready")
        HostBridge.setActive(visible, focused)
        if (link != null) HostBridge.openUrl(link)
        for (id in notifications) {
            worker.execute { HostBridge.notificationClick(id) }
        }
        for (callback in pending) {
            worker.execute { deliverNewUrl(callback) }
        }
    }

    private fun startHost(): String {
        val raw = HostBridge.start(
            hostDataDir().absolutePath,
            hostCacheDir().absolutePath,
            hostLogDir().absolutePath,
            hostExportDir().absolutePath,
            appVersion(),
        ) ?: error("host bridge returned no reply")
        val json = JSONObject(raw)
        if (!json.optBoolean("ok", false)) {
            error(json.optString("error", "host failed to start"))
        }
        return json.optString("url")
    }

    private fun deliverNewUrl(callback: (Result<String>) -> Unit) {
        val result = runCatching {
            val isReady = synchronized(lock) { ready }
            if (!isReady) error("host is not running")
            val raw = HostBridge.issueUrl() ?: error("host bridge returned no reply")
            val json = JSONObject(raw)
            if (!json.optBoolean("ok", false)) {
                error(json.optString("error", "host url request failed"))
            }
            val url = json.optString("url")
            if (url.isEmpty()) error("host returned an empty url")
            Log.i(TAG, "host url issued: ${url.substringBefore('#')}")
            url
        }
        mainHandler.post { callback(result) }
    }

    private fun hostDataDir(): File = File(app.filesDir, "scd").apply { mkdirs() }

    private fun hostCacheDir(): File {
        val base = app.getExternalFilesDir(null) ?: app.filesDir
        val target = File(base, "scd-cache").apply { mkdirs() }
        migrateLegacyCache(File(app.cacheDir, "scd"), target)
        return target
    }

    private fun migrateLegacyCache(legacy: File, target: File) {
        if (!legacy.isDirectory || legacy.canonicalPath == target.canonicalPath) return
        for (name in listOf("audio", "audio_liked", "audio_incoming", "video", "assets")) {
            val source = File(legacy, name)
            if (!source.isDirectory) continue
            val dest = File(target, name)
            if (dest.exists() && dest.list()?.isNotEmpty() == true) continue
            try {
                source.copyRecursively(dest, overwrite = true)
                source.deleteRecursively()
                Log.i(TAG, "migrated legacy cache '$name' to ${dest.absolutePath}")
            } catch (error: Throwable) {
                Log.w(TAG, "legacy cache migration failed for $name: ${error.message}")
            }
        }
    }

    private fun hostLogDir(): File = File(hostDataDir(), "logs").apply { mkdirs() }

    private fun hostExportDir(): File {
        val base = app.getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS)
            ?: File(app.filesDir, "downloads")
        return File(base, "scd").apply { mkdirs() }
    }

    private fun appVersion(): String = try {
        app.packageManager.getPackageInfo(app.packageName, 0).versionName ?: "10.2.1"
    } catch (_: Throwable) {
        "10.2.1"
    }

    private companion object {
        const val TAG = "SCD-Android"
    }
}
