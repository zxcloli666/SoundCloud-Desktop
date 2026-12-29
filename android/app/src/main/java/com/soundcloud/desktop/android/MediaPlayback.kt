package com.soundcloud.desktop.android

import android.Manifest
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.util.Log
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL
import java.util.concurrent.Executors

data class MediaMeta(
    val title: String,
    val artist: String,
    val album: String?,
    val coverUrl: String?,
    val durationMs: Long,
)

/**
 * Mirrors the host playback state pushed by the Rust media-keys driver and drives
 * [MediaPlaybackService] (foreground service, MediaSession and notification).
 */
object MediaPlayback {
    private const val TAG = "SCD-Media"
    private const val NOTIF_PERMISSION_REQUEST = 0x5CD2

    private val mainHandler = Handler(Looper.getMainLooper())
    private val coverWorker = Executors.newSingleThreadExecutor { runnable ->
        Thread(runnable, "scd-media-cover").apply { isDaemon = true }
    }

    @Volatile
    private var app: SoundCloudApplication? = null

    @Volatile
    var service: MediaPlaybackService? = null
        private set

    var meta: MediaMeta? = null
        private set

    var playing: Boolean = false
        private set

    var positionMs: Long = 0L
        private set

    private var coverUrl: String? = null
    private var cover: Bitmap? = null
    private var permissionAsked = false

    fun attach(application: SoundCloudApplication) {
        app = application
    }

    fun coverBitmap(): Bitmap? = cover

    fun onMetadata(raw: String) {
        mainHandler.post {
            try {
                val json = JSONObject(raw)
                val next = MediaMeta(
                    title = json.optString("title"),
                    artist = json.optString("artist"),
                    album = json.optString("album").takeIf { !json.isNull("album") && it.isNotBlank() },
                    coverUrl = json.optString("cover").takeIf { !json.isNull("cover") && it.isNotBlank() },
                    durationMs = json.optLong("durationMs", 0L),
                )
                meta = next
                if (next.coverUrl != coverUrl) {
                    coverUrl = next.coverUrl
                    cover = null
                    loadCover(next.coverUrl)
                }
                publish()
            } catch (error: Throwable) {
                Log.w(TAG, "bad media metadata: ${error.message}")
            }
        }
    }

    fun onPlayback(raw: String) {
        mainHandler.post {
            try {
                val json = JSONObject(raw)
                playing = json.optString("state") == "playing"
                positionMs = json.optLong("positionMs", 0L)
                publish()
            } catch (error: Throwable) {
                Log.w(TAG, "bad media playback: ${error.message}")
            }
        }
    }

    fun onClear() {
        mainHandler.post {
            meta = null
            playing = false
            positionMs = 0L
            coverUrl = null
            cover = null
            service?.shutdown()
        }
    }

    fun serviceCreated(created: MediaPlaybackService) {
        service = created
    }

    fun serviceDestroyed(destroyed: MediaPlaybackService) {
        if (service === destroyed) {
            service = null
        }
    }

    private fun publish() {
        val context = app ?: return
        if (meta == null) {
            service?.shutdown()
            return
        }
        val running = service
        if (running == null) {
            try {
                context.startForegroundService(Intent(context, MediaPlaybackService::class.java))
            } catch (error: Throwable) {
                Log.e(TAG, "cannot start playback service: ${error.message}")
            }
        } else {
            running.refresh()
        }
        if (playing) {
            requestNotificationPermission(context)
        }
    }

    private fun requestNotificationPermission(context: SoundCloudApplication) {
        if (Build.VERSION.SDK_INT < 33 || permissionAsked) return
        if (context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) ==
            PackageManager.PERMISSION_GRANTED
        ) {
            return
        }
        val activity = context.currentActivity() ?: return
        permissionAsked = true
        activity.requestPermissions(
            arrayOf(Manifest.permission.POST_NOTIFICATIONS),
            NOTIF_PERMISSION_REQUEST,
        )
    }

    private fun loadCover(url: String?) {
        if (url == null) return
        coverWorker.execute {
            val bitmap = try {
                when {
                    url.startsWith("file://") -> BitmapFactory.decodeFile(Uri.parse(url).path)
                    url.startsWith("http://") || url.startsWith("https://") -> downloadCover(url)
                    else -> null
                }
            } catch (error: Throwable) {
                Log.w(TAG, "cover load failed: ${error.message}")
                null
            }
            if (bitmap == null) return@execute
            mainHandler.post {
                if (coverUrl == url) {
                    cover = bitmap
                    service?.refresh()
                }
            }
        }
    }

    private fun downloadCover(url: String): Bitmap? {
        val connection = (URL(url).openConnection() as HttpURLConnection).apply {
            connectTimeout = 8_000
            readTimeout = 8_000
            instanceFollowRedirects = true
        }
        try {
            if (connection.responseCode !in 200..299) return null
            return connection.inputStream.use { BitmapFactory.decodeStream(it) }
        } finally {
            connection.disconnect()
        }
    }
}
