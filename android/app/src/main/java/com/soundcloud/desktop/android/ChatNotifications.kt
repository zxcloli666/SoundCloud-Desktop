package com.soundcloud.desktop.android

import android.Manifest
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.util.Log
import org.json.JSONObject

/**
 * Android notification bridge for host alerts (chat messages, device alerts and
 * other [scd_notify] events). Notifications are posted by the native
 * [ChatNotifications] channel and clicking one brings the Activity back with
 * the original alert id, which the host resolves through its notify click
 * handlers.
 */
object ChatNotifications {
    private const val TAG = "SCD-Notify"
    private const val CHANNEL_ID = "scd_messages"
    private const val CHANNEL_SILENT_ID = "scd_messages_silent"
    const val EXTRA_ID = "scd.notification.id"

    private val mainHandler = Handler(Looper.getMainLooper())

    @Volatile
    private var app: SoundCloudApplication? = null

    fun attach(application: SoundCloudApplication) {
        app = application
        createChannel(application)
    }

    fun notificationsAllowed(context: Context): Boolean {
        if (Build.VERSION.SDK_INT < 33) return true
        return context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) ==
            PackageManager.PERMISSION_GRANTED
    }

    fun createChannel(context: Context) {
        val manager = context.getSystemService(NotificationManager::class.java)
        val channel = NotificationChannel(
            CHANNEL_ID,
            "Messages",
            NotificationManager.IMPORTANCE_HIGH,
        ).apply {
            description = "Chat messages and account alerts"
        }
        manager.createNotificationChannel(channel)
        val silent = NotificationChannel(
            CHANNEL_SILENT_ID,
            "Silent messages",
            NotificationManager.IMPORTANCE_LOW,
        ).apply {
            description = "Chat messages and account alerts without sound"
            setSound(null, null)
        }
        manager.createNotificationChannel(silent)
    }

    fun onAlert(raw: String) {
        mainHandler.post {
            try {
                val json = JSONObject(raw)
                val id = json.optString("id").trim()
                if (id.isEmpty()) return@post
                val context = app ?: return@post
                if (!notificationsAllowed(context)) return@post
                val title = json.optString("title").trim().ifEmpty { "SoundCloud" }
                val body = json.optString("body")
                val group = json.optString("group").trim()
                val silent = json.optBoolean("silent", false)
                val manager = context.getSystemService(NotificationManager::class.java)
                val channelId = if (silent) CHANNEL_SILENT_ID else CHANNEL_ID
                val builder = Notification.Builder(context, channelId)
                    .setSmallIcon(R.drawable.ic_stat_message)
                    .setContentTitle(title)
                    .setContentText(body)
                    .setStyle(Notification.BigTextStyle().bigText(body))
                    .setContentIntent(contentIntent(context, id))
                    .setAutoCancel(true)
                    .setWhen(System.currentTimeMillis())
                    .setShowWhen(true)
                if (group.isNotEmpty()) builder.setGroup("scd_chat_$group")
                manager.notify(id.hashCode(), builder.build())
            } catch (error: Throwable) {
                Log.w(TAG, "bad notification payload: ${error.message}")
            }
        }
    }

    private fun contentIntent(context: Context, id: String): PendingIntent {
        val intent = Intent(context, MainActivity::class.java).apply {
            action = "com.soundcloud.desktop.android.action.OPEN_NOTIFICATION"
            putExtra(EXTRA_ID, id)
            addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP)
        }
        return PendingIntent.getActivity(
            context,
            id.hashCode(),
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }
}
