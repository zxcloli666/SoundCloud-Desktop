package com.soundcloud.desktop.android

import android.content.ContentUris
import android.content.ContentValues
import android.content.Context
import android.media.MediaScannerConnection
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import android.util.Log
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.util.concurrent.Executors

/**
 * Mirrors pinned/offline tracks from the app cache into the public Music collection
 * (MediaStore on Android 10+, app-specific external Music on older releases). The cache
 * remains the playback source; MediaStore entries are kept in sync on add/update/delete.
 */
object OfflineMediaStore {
    private const val TAG = "SCD-MediaStore"
    private const val PREFS = "scd_offline_media"
    private const val ALBUM = "SoundCloud Desktop"
    private const val MUSIC_FOLDER = "SoundCloud Desktop"

    private val worker = Executors.newSingleThreadExecutor { runnable ->
        Thread(runnable, "scd-mediastore").apply { isDaemon = true }
    }

    @Volatile
    private var app: SoundCloudApplication? = null

    fun attach(application: SoundCloudApplication) {
        app = application
    }

    fun sync(raw: String) {
        val context = app ?: return
        worker.execute {
            try {
                syncNow(context, raw)
            } catch (error: Throwable) {
                Log.w(TAG, "offline media sync failed: ${error.message}")
            }
        }
    }

    private fun syncNow(context: Context, raw: String) {
        val payload = JSONObject(raw)
        val tracks = payload.optJSONArray("tracks") ?: JSONArray()
        val present = LinkedHashMap<String, JSONObject>()
        for (index in 0 until tracks.length()) {
            val item = tracks.optJSONObject(index) ?: continue
            val urn = item.optString("urn")
            if (urn.isNotEmpty()) present[urn] = item
        }

        val prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        val known = HashMap<String, String>()
        for ((key, value) in prefs.all) {
            if (value is String) known[key] = value
        }

        val editor = prefs.edit()
        for ((urn, record) in known) {
            if (!present.containsKey(urn)) {
                deleteRecord(context, record)
                editor.remove(urn)
            }
        }
        editor.commit()

        for ((urn, item) in present) {
            val file = File(item.optString("path"))
            if (!file.isFile) {
                val stale = known[urn]
                if (stale != null) {
                    deleteRecord(context, stale)
                    prefs.edit().remove(urn).commit()
                }
                continue
            }
            val size = file.length()
            val modified = file.lastModified()
            val previous = parseRecord(known[urn])
            if (previous != null && previous.size == size && previous.modified == modified) {
                continue
            }
            val uri = upsert(context, item, file, previous?.uri)
            if (uri != null) {
                prefs.edit().putString(urn, "$uri\n$size\n$modified").commit()
            }
        }
    }

    private data class Record(val uri: String, val size: Long, val modified: Long)

    private fun parseRecord(raw: String?): Record? {
        if (raw.isNullOrEmpty()) return null
        val parts = raw.split('\n')
        if (parts.size < 3) return null
        val size = parts[1].toLongOrNull() ?: return null
        val modified = parts[2].toLongOrNull() ?: return null
        return Record(parts[0], size, modified)
    }

    private fun deleteRecord(context: Context, raw: String) {
        val record = parseRecord(raw) ?: return
        val target = record.uri
        try {
            if (target.startsWith("content://")) {
                context.contentResolver.delete(Uri.parse(target), null, null)
            } else if (target.startsWith("file:")) {
                File(target.removePrefix("file:")).delete()
            }
        } catch (error: Throwable) {
            Log.w(TAG, "cannot delete media entry: ${error.message}")
        }
    }

    private fun upsert(
        context: Context,
        item: JSONObject,
        file: File,
        existing: String?,
    ): String? {
        val urn = item.optString("urn")
        val title = clean(item.optString("title")).ifEmpty { urn.substringAfterLast(':') }
        val artist = clean(item.optString("artist"))
        val durationMs = item.optLong("durationMs", 0L)
        val (extension, mime) = sniff(file)
        val baseName = if (artist.isNotEmpty()) "$artist - $title" else title
        val displayName = sanitizeFile(baseName).take(120).ifEmpty { "track" } + extension

        val relativePath = Environment.DIRECTORY_MUSIC + "/" + MUSIC_FOLDER
        if (Build.VERSION.SDK_INT >= 29) {
            val resolver = context.contentResolver
            val collection = MediaStore.Audio.Media.getContentUri(MediaStore.VOLUME_EXTERNAL_PRIMARY)
            val values = ContentValues().apply {
                put(MediaStore.MediaColumns.DISPLAY_NAME, displayName)
                put(MediaStore.MediaColumns.MIME_TYPE, mime)
                put(MediaStore.MediaColumns.RELATIVE_PATH, relativePath)
                put(MediaStore.MediaColumns.IS_PENDING, 1)
                put(MediaStore.Audio.Media.TITLE, title)
                put(MediaStore.Audio.Media.ALBUM, ALBUM)
                if (artist.isNotEmpty()) put(MediaStore.Audio.Media.ARTIST, artist)
                if (durationMs > 0) put(MediaStore.Audio.Media.DURATION, durationMs)
            }
            var uri = existing?.takeIf { it.startsWith("content://") }?.let(Uri::parse)
            if (uri != null) {
                val updated = try {
                    resolver.update(uri, values, null, null)
                } catch (_: Throwable) {
                    0
                }
                if (updated == 0) uri = null
            }
            if (uri == null) {
                uri = findExisting(resolver, collection, displayName, relativePath)
                if (uri != null) resolver.update(uri, values, null, null)
            }
            if (uri == null) uri = resolver.insert(collection, values)
            if (uri == null) {
                Log.w(TAG, "cannot insert $displayName into MediaStore")
                return null
            }
            try {
                val output = resolver.openOutputStream(uri, "wt")
                    ?: error("cannot open MediaStore stream")
                output.use { stream ->
                    file.inputStream().use { input -> input.copyTo(stream) }
                }
                val publish = ContentValues().apply {
                    put(MediaStore.MediaColumns.IS_PENDING, 0)
                }
                resolver.update(uri, publish, null, null)
                return uri.toString()
            } catch (error: Throwable) {
                Log.w(TAG, "cannot copy $displayName into MediaStore: ${error.message}")
                resolver.delete(uri, null, null)
                return null
            }
        }

        val base = context.getExternalFilesDir(Environment.DIRECTORY_MUSIC) ?: context.filesDir
        val dir = File(base, MUSIC_FOLDER).apply { mkdirs() }
        val target = if (existing != null && existing.startsWith("file:")) {
            File(existing.removePrefix("file:"))
        } else {
            uniqueFile(dir, displayName)
        }
        target.parentFile?.mkdirs()
        return try {
            file.inputStream().use { input ->
                target.outputStream().use { output -> input.copyTo(output) }
            }
            MediaScannerConnection.scanFile(context, arrayOf(target.absolutePath), arrayOf(mime), null)
            "file:${target.absolutePath}"
        } catch (error: Throwable) {
            Log.w(TAG, "cannot copy $displayName to Music: ${error.message}")
            null
        }
    }

    private fun findExisting(
        resolver: android.content.ContentResolver,
        collection: Uri,
        displayName: String,
        relativePath: String,
    ): Uri? {
        return try {
            resolver.query(
                collection,
                arrayOf(MediaStore.MediaColumns._ID),
                "${MediaStore.MediaColumns.DISPLAY_NAME}=? AND ${MediaStore.MediaColumns.RELATIVE_PATH}=?",
                arrayOf(displayName, "$relativePath/"),
                null,
            )?.use { cursor ->
                if (!cursor.moveToFirst()) return@use null
                val id = cursor.getLong(0)
                ContentUris.withAppendedId(collection, id)
            }
        } catch (_: Throwable) {
            null
        }
    }

    private fun sniff(file: File): Pair<String, String> {
        val head = ByteArray(16)
        val read = try {
            file.inputStream().use { it.read(head) }
        } catch (_: Throwable) {
            0
        }
        fun startsWith(prefix: String): Boolean {
            val bytes = prefix.toByteArray(Charsets.US_ASCII)
            if (read < bytes.size) return false
            for (index in bytes.indices) {
                if (head[index] != bytes[index]) return false
            }
            return true
        }
        if (read >= 12 && String(head, 4, 4, Charsets.US_ASCII) == "ftyp") {
            return ".m4a" to "audio/mp4"
        }
        if (startsWith("ID3") ||
            (read >= 2 && (head[0].toInt() and 0xFF) == 0xFF && (head[1].toInt() and 0xE0) == 0xE0)
        ) {
            return ".mp3" to "audio/mpeg"
        }
        if (startsWith("fLaC")) return ".flac" to "audio/flac"
        if (startsWith("OggS")) return ".ogg" to "audio/ogg"
        if (startsWith("RIFF")) return ".wav" to "audio/wav"
        return ".m4a" to "audio/mp4"
    }

    private fun clean(value: String): String = value.trim()

    private fun sanitizeFile(value: String): String {
        return buildString {
            for (ch in value) {
                append(if (ch.isLetterOrDigit() || ch in " ._-()[]&,+") ch else '_')
            }
        }.trim().trim('.')
    }

    private fun uniqueFile(dir: File, name: String): File {
        var candidate = File(dir, name)
        if (!candidate.exists()) return candidate
        val dot = name.lastIndexOf('.')
        val stem = if (dot > 0) name.substring(0, dot) else name
        val extension = if (dot > 0) name.substring(dot) else ""
        var index = 1
        while (candidate.exists()) {
            candidate = File(dir, "$stem ($index)$extension")
            index++
        }
        return candidate
    }
}
