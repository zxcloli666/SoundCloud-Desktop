package com.soundcloud.desktop.android

import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.util.Base64
import android.util.Log
import org.json.JSONObject
import java.io.File
import java.lang.ref.WeakReference
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest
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

    private val mainHandler = Handler(Looper.getMainLooper())
    private val coverWorker = Executors.newSingleThreadExecutor { runnable ->
        Thread(runnable, "scd-media-cover").apply { isDaemon = true }
    }

    @Volatile
    private var app: SoundCloudApplication? = null

    @Volatile
    private var serviceRef: WeakReference<MediaPlaybackService>? = null

    var meta: MediaMeta? = null
        private set

    var playing: Boolean = false
        private set

    var positionMs: Long = 0L
        private set

    private var coverUrl: String? = null
    private var cover: Bitmap? = null

    private fun currentService(): MediaPlaybackService? = serviceRef?.get()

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
            currentService()?.shutdown()
        }
    }

    fun serviceCreated(created: MediaPlaybackService) {
        serviceRef = WeakReference(created)
    }

    fun serviceDestroyed(destroyed: MediaPlaybackService) {
        if (serviceRef?.get() === destroyed) {
            serviceRef = null
        }
    }

    private fun publish() {
        val context = app ?: return
        if (meta == null) {
            currentService()?.shutdown()
            return
        }
        val running = currentService()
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
            NotificationPermission.request(context)
        }
    }

    private fun loadCover(url: String?) {
        if (url == null) return
        val context = app
        coverWorker.execute {
            val bitmap = try {
                when {
                    url.startsWith("file://") -> BitmapFactory.decodeFile(Uri.parse(url).path)
                    url.startsWith("https://") && context != null -> loadRemoteCover(context, url)
                    url.startsWith("http://") -> downloadCover(url)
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
                    currentService()?.refresh()
                }
            }
        }
    }

    private fun loadRemoteCover(context: SoundCloudApplication, url: String): Bitmap? {
        for (candidate in coverCandidates(url)) {
            val cached = hostCachedCover(context, candidate)
            if (cached != null) return cached
        }
        for (candidate in coverCandidates(url)) {
            for (upstream in COVER_UPSTREAMS) {
                val fetched = downloadCover(proxyCoverUrl(upstream, candidate))
                if (fetched != null) return fetched
            }
        }
        return null
    }

    private fun coverCandidates(url: String): List<String> {
        val candidates = ArrayList<String>(3)
        candidates.add(url)
        if (url.contains("-t500x500.")) {
            candidates.add(url.replace("-t500x500.", "-t300x300."))
            candidates.add(url.replace("-t500x500.", "-t200x200."))
        }
        return candidates
    }

    private fun hostCachedCover(context: SoundCloudApplication, url: String): Bitmap? {
        val key = sha256Hex(url)
        val file = File(File(context.filesDir, "scd/images"), key.substring(0, 2)).resolve(key)
        if (!file.isFile) return null
        return BitmapFactory.decodeFile(file.absolutePath)
    }

    private fun proxyCoverUrl(upstream: String, target: String): String {
        val encoded = Base64.encodeToString(target.toByteArray(Charsets.UTF_8), Base64.NO_WRAP)
        return "${upstream.trimEnd('/')}/x-target/$encoded"
    }

    private fun sha256Hex(value: String): String {
        val bytes = MessageDigest.getInstance("SHA-256").digest(value.toByteArray(Charsets.UTF_8))
        val out = StringBuilder(bytes.size * 2)
        for (byte in bytes) out.append(String.format("%02x", byte.toInt() and 0xff))
        return out.toString()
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

    private val COVER_UPSTREAMS = listOf("https://images.scnative.dev", "https://images.scnative.space")
}
