package com.soundcloud.desktop.android

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.provider.OpenableColumns
import android.util.Log
import org.json.JSONArray
import java.io.File
import java.util.concurrent.ConcurrentHashMap

object HostBridge {
    private const val TAG = "SCD-Android"
    private val mainHandler = Handler(Looper.getMainLooper())
    private val pickerLock = Any()
    private val pendingPicks = ConcurrentHashMap<Int, Int>()
    private var nextRequestCode = 0x5000

    @Volatile
    private var app: SoundCloudApplication? = null

    init {
        System.loadLibrary("scd_shell_android")
    }

    fun attach(application: SoundCloudApplication) {
        app = application
        MediaPlayback.attach(application)
        DownloadNotifications.attach(application)
        setAndroidContext(application)
    }

    @JvmStatic
    external fun setAndroidContext(context: Context)

    @JvmStatic
    external fun mediaEvent(event: String)

    @JvmStatic
    fun onMediaMetadata(payload: String) {
        MediaPlayback.onMetadata(payload)
    }

    @JvmStatic
    fun onMediaPlayback(payload: String) {
        MediaPlayback.onPlayback(payload)
    }

    @JvmStatic
    fun onMediaClear() {
        MediaPlayback.onClear()
    }

    @JvmStatic
    fun onDownloadStatus(payload: String) {
        DownloadNotifications.onStatus(payload)
    }

    @JvmStatic
    external fun start(
        dataDir: String,
        cacheDir: String,
        logDir: String,
        exportDir: String,
        version: String,
    ): String?

    @JvmStatic
    external fun stop()

    @JvmStatic
    external fun issueUrl(): String?

    @JvmStatic
    external fun openUrl(url: String): Boolean

    @JvmStatic
    external fun setActive(visible: Boolean, focused: Boolean)

    @JvmStatic
    external fun onPickResult(requestId: Int, pathsJson: String, error: String)

    @JvmStatic
    fun nativeLog(level: String, message: String) {
        when (level) {
            "error" -> Log.e(TAG, message)
            "warn" -> Log.w(TAG, message)
            "debug" -> Log.d(TAG, message)
            else -> Log.i(TAG, message)
        }
    }

    @JvmStatic
    fun onWindowAction(action: String, fullscreen: Boolean) {
        mainHandler.post {
            val activity = app?.currentActivity() ?: return@post
            activity.handleWindowAction(action, fullscreen)
        }
    }

    @JvmStatic
    fun openExternalUrl(url: String) {
        mainHandler.post {
            val context = app ?: return@post
            try {
                val intent = Intent(Intent.ACTION_VIEW, Uri.parse(url)).apply {
                    addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                }
                context.startActivity(intent)
            } catch (error: Throwable) {
                Log.w(TAG, "cannot open external url: ${error.message}")
            }
        }
    }

    @JvmStatic
    fun requestPick(requestId: Int, mode: String, title: String, extensions: String): Boolean {
        val context = app ?: return false
        if (mode != "file" && mode != "files") return false
        val code = try {
            allocateRequestCode()
        } catch (error: Throwable) {
            Log.w(TAG, "cannot allocate picker request code: ${error.message}")
            return false
        }
        pendingPicks[code] = requestId
        mainHandler.post {
            val activity = context.currentActivity()
            if (activity == null) {
                pendingPicks.remove(code)
                onPickResult(requestId, "[]", "file picker is unavailable while the app is in background")
                return@post
            }
            try {
                activity.startActivityForResult(buildPickIntent(mode, title, extensions), code)
            } catch (error: Throwable) {
                pendingPicks.remove(code)
                onPickResult(requestId, "[]", error.message ?: "file picker failed")
            }
        }
        return true
    }

    fun handleActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        val requestId = pendingPicks.remove(requestCode) ?: return
        val context = app ?: return
        val uris = ArrayList<Uri>()
        if (resultCode == Activity.RESULT_OK && data != null) {
            val clip = data.clipData
            if (clip != null) {
                for (index in 0 until clip.itemCount) {
                    clip.getItemAt(index).uri?.let { uris.add(it) }
                }
            } else {
                data.data?.let { uris.add(it) }
            }
        }
        if (uris.isEmpty()) {
            onPickResult(requestId, "[]", "")
            return
        }
        Thread({
            try {
                val paths = JSONArray()
                for ((index, uri) in uris.withIndex()) {
                    paths.put(copyPickedFile(context, requestId, uri, index))
                }
                onPickResult(requestId, paths.toString(), "")
            } catch (error: Throwable) {
                onPickResult(requestId, "[]", error.message ?: error.toString())
            }
        }, "scd-picker-copy").start()
    }

    private fun allocateRequestCode(): Int = synchronized(pickerLock) {
        repeat(0x3000) {
            val code = nextRequestCode
            nextRequestCode = if (nextRequestCode >= 0x7FFF) 0x5000 else nextRequestCode + 1
            if (!pendingPicks.containsKey(code)) return code
        }
        error("no file picker request code available")
    }

    @Suppress("UNUSED_PARAMETER")
    private fun buildPickIntent(mode: String, title: String, extensions: String): Intent {
        return Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            if (mode == "files") putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true)
            val types = mimeTypes(extensions)
            if (types.size == 1) {
                type = types[0]
            } else {
                type = "*/*"
                if (types.isNotEmpty()) putExtra(Intent.EXTRA_MIME_TYPES, types)
            }
        }
    }

    private fun mimeTypes(extensions: String): Array<String> {
        val values = extensions.split(',').map { it.trim().lowercase() }.filter { it.isNotEmpty() }
        if (values.isEmpty()) return emptyArray()
        val audio = setOf("mp3", "flac", "wav", "m4a", "aac", "ogg", "opus", "wma", "aiff")
        val images = setOf("png", "jpg", "jpeg", "webp", "gif", "bmp")
        val mapped = LinkedHashSet<String>()
        for (value in values) {
            val mime = when (value) {
                in audio -> "audio/*"
                in images -> "image/*"
                "txt", "lrc" -> "text/plain"
                "json" -> "application/json"
                else -> return emptyArray()
            }
            mapped.add(mime)
        }
        return mapped.toTypedArray()
    }

    private fun copyPickedFile(context: Context, requestId: Int, uri: Uri, index: Int): String {
        val directory = File(File(context.cacheDir, "scd/picked"), requestId.toString())
        if (!directory.exists() && !directory.mkdirs()) {
            throw IllegalStateException("cannot create picker cache directory")
        }
        val displayName = displayName(context, uri) ?: "picked-$index"
        val target = uniqueFile(directory, sanitizeFileName(displayName))
        val input = context.contentResolver.openInputStream(uri)
            ?: throw IllegalStateException("cannot open picked file")
        input.use { source ->
            target.outputStream().use { output -> source.copyTo(output) }
        }
        return target.absolutePath
    }

    private fun displayName(context: Context, uri: Uri): String? {
        return try {
            context.contentResolver
                .query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
                ?.use { cursor ->
                    if (!cursor.moveToFirst()) return@use null
                    val column = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                    if (column >= 0) cursor.getString(column) else null
                }
        } catch (_: Throwable) {
            null
        }
    }

    private fun sanitizeFileName(raw: String): String {
        val cleaned = buildString {
            for (ch in raw) {
                append(if (ch.isLetterOrDigit() || ch in "._- ()[]") ch else '_')
            }
        }.trim().trim('.').take(120)
        return cleaned.ifEmpty { "picked-file" }
    }

    private fun uniqueFile(directory: File, name: String): File {
        var candidate = File(directory, name)
        if (!candidate.exists()) return candidate
        val dot = name.lastIndexOf('.')
        val stem = if (dot > 0) name.substring(0, dot) else name
        val extension = if (dot > 0) name.substring(dot) else ""
        var index = 1
        while (candidate.exists()) {
            candidate = File(directory, "$stem ($index)$extension")
            index++
        }
        return candidate
    }
}
