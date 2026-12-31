package com.soundcloud.desktop.android

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.provider.DocumentsContract
import android.provider.OpenableColumns
import android.util.Log
import org.json.JSONArray
import java.io.File
import java.security.MessageDigest
import java.util.concurrent.ConcurrentHashMap

object HostBridge {
    private const val TAG = "SCD-Android"
    private val mainHandler = Handler(Looper.getMainLooper())
    private data class PendingPick(val requestId: Int, val mode: String)

    private val pickerLock = Any()
    private val pendingPicks = ConcurrentHashMap<Int, PendingPick>()
    private var nextRequestCode = 0x5000

    @Volatile
    private var app: SoundCloudApplication? = null

    init {
        System.loadLibrary("scd_shell_android")
    }

    fun attach(application: SoundCloudApplication) {
        app = application
        AndroidKeyStoreVault.attach(application)
        OfflineMediaStore.attach(application)
        MediaPlayback.attach(application)
        DownloadNotifications.attach(application)
        ChatNotifications.attach(application)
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
    fun onChatNotification(payload: String) {
        ChatNotifications.onAlert(payload)
    }

    @JvmStatic
    external fun notificationClick(id: String)

    @JvmStatic
    fun applyAppIcon(preset: String): Boolean {
        val context = app ?: return false
        return AppIcons.apply(context, preset)
    }

    @JvmStatic
    fun onPayOpen(id: Long, url: String) {
        PayWindowHost.open(app, id, url)
    }

    @JvmStatic
    fun onPayClose(id: Long) {
        PayWindowHost.close(id)
    }

    @JvmStatic
    external fun payAllows(id: Long, url: String): Boolean

    @JvmStatic
    external fun payPageLoaded(id: Long, url: String)

    @JvmStatic
    external fun payClosed(id: Long)

    @JvmStatic
    external fun payFailed(id: Long)

    @JvmStatic
    fun onDownloadStatus(payload: String) {
        DownloadNotifications.onStatus(payload)
    }

    @JvmStatic
    fun onOfflineMediaSync(payload: String) {
        OfflineMediaStore.sync(payload)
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
        val isFolder = mode == "folder" || mode == "folders"
        if (mode != "file" && mode != "files" && !isFolder) return false
        val code = try {
            allocateRequestCode()
        } catch (error: Throwable) {
            Log.w(TAG, "cannot allocate picker request code: ${error.message}")
            return false
        }
        pendingPicks[code] = PendingPick(requestId, mode)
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
        val pending = pendingPicks.remove(requestCode) ?: return
        val requestId = pending.requestId
        val context = app ?: return
        val uris = ArrayList<Uri>()
        val flags = data?.flags ?: 0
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
        for (uri in uris) takePersistablePermission(context, uri, flags)
        Thread({
            try {
                val paths = JSONArray()
                if (pending.mode == "folder" || pending.mode == "folders") {
                    paths.put(materializeTree(context, requestId, uris.first()))
                } else {
                    for ((index, uri) in uris.withIndex()) {
                        paths.put(copyPickedFile(context, requestId, uri, index))
                    }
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

    private fun persistFlags(): Int =
        Intent.FLAG_GRANT_READ_URI_PERMISSION or
            Intent.FLAG_GRANT_WRITE_URI_PERMISSION or
            Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION

    @Suppress("UNUSED_PARAMETER")
    private fun buildPickIntent(mode: String, title: String, extensions: String): Intent {
        if (mode == "folder" || mode == "folders") {
            return Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).apply {
                addFlags(persistFlags())
            }
        }
        return Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            addFlags(persistFlags())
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

    private fun takePersistablePermission(context: Context, uri: Uri, resultFlags: Int) {
        val take = resultFlags and
            (Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
        if (take == 0) return
        try {
            context.contentResolver.takePersistableUriPermission(uri, take)
            val prefs = context.getSharedPreferences("scd_saf", Context.MODE_PRIVATE)
            val granted = prefs.getStringSet("uris", emptySet()).orEmpty().toMutableSet()
            granted.add(uri.toString())
            prefs.edit().putStringSet("uris", granted).apply()
        } catch (error: Throwable) {
            Log.w(TAG, "cannot persist URI permission: ${error.message}")
        }
    }

    private fun materializeTree(context: Context, requestId: Int, treeUri: Uri): String {
        val rootDocId = try {
            DocumentsContract.getTreeDocumentId(treeUri)
        } catch (error: Throwable) {
            throw IllegalStateException("invalid folder URI: ${error.message}")
        }
        val label = sanitizeFileName(rootDocId.substringAfterLast(':').ifEmpty { "folder" })
        val digest = MessageDigest.getInstance("SHA-256")
            .digest(treeUri.toString().toByteArray(Charsets.UTF_8))
            .joinToString("") { "%02x".format(it.toInt() and 0xff) }
            .take(16)
        val base = File(context.filesDir, "scd/imported-folders")
        val target = File(base, "$label-$digest")
        if (target.exists()) target.deleteRecursively()
        if (!target.mkdirs() && !target.isDirectory) {
            throw IllegalStateException("cannot create imported folder storage")
        }
        val copied = intArrayOf(0)
        copyTreeChildren(context, treeUri, rootDocId, target, 0, copied)
        Log.i(TAG, "imported SAF folder '$label' (${copied[0]} files) for pick $requestId")
        return target.absolutePath
    }

    private fun copyTreeChildren(
        context: Context,
        treeUri: Uri,
        parentDocId: String,
        dest: File,
        depth: Int,
        copied: IntArray,
    ) {
        if (depth > 20 || copied[0] >= 20_000) return
        val childrenUri = DocumentsContract.buildChildDocumentsUriUsingTree(treeUri, parentDocId)
        val projection = arrayOf(
            DocumentsContract.Document.COLUMN_DOCUMENT_ID,
            DocumentsContract.Document.COLUMN_DISPLAY_NAME,
            DocumentsContract.Document.COLUMN_MIME_TYPE,
        )
        context.contentResolver.query(childrenUri, projection, null, null, null)?.use { cursor ->
            val idIndex = cursor.getColumnIndex(DocumentsContract.Document.COLUMN_DOCUMENT_ID)
            val nameIndex = cursor.getColumnIndex(DocumentsContract.Document.COLUMN_DISPLAY_NAME)
            val mimeIndex = cursor.getColumnIndex(DocumentsContract.Document.COLUMN_MIME_TYPE)
            while (cursor.moveToNext() && copied[0] < 20_000) {
                val docId = if (idIndex >= 0) cursor.getString(idIndex) else null
                val name = if (nameIndex >= 0) cursor.getString(nameIndex) else null
                val mime = if (mimeIndex >= 0) cursor.getString(mimeIndex) else null
                if (docId == null || name == null) continue
                if (name.startsWith(".")) continue
                if (mime == DocumentsContract.Document.MIME_TYPE_DIR) {
                    val child = File(dest, sanitizeFileName(name))
                    if (!child.exists() && !child.mkdirs()) continue
                    copyTreeChildren(context, treeUri, docId, child, depth + 1, copied)
                    continue
                }
                if (!shouldImportFolderFile(name, mime)) continue
                val sourceUri = DocumentsContract.buildDocumentUriUsingTree(treeUri, docId)
                val target = uniqueFile(dest, sanitizeFileName(name))
                try {
                    context.contentResolver.openInputStream(sourceUri)?.use { input ->
                        target.outputStream().use { output -> input.copyTo(output) }
                    } ?: continue
                    copied[0]++
                } catch (error: Throwable) {
                    target.delete()
                    Log.w(TAG, "cannot import $name: ${error.message}")
                }
            }
        }
    }

    private fun shouldImportFolderFile(name: String, mime: String?): Boolean {
        val ext = name.substringAfterLast('.', "").lowercase()
        if (ext in setOf(
                "mp3", "m4a", "mp4", "aac", "flac", "ogg", "oga", "opus", "wav",
                "png", "jpg", "jpeg", "webp", "gif",
                "txt", "csv", "tsv", "m3u", "m3u8",
            )
        ) return true
        return mime?.startsWith("audio/") == true || mime?.startsWith("image/") == true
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
        val directory = File(File(context.filesDir, "scd/imported-files"), requestId.toString())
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
