package com.soundcloud.desktop.android

import android.Manifest
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.util.Log
import org.json.JSONObject

object DownloadNotifications {
    private const val TAG = "SCD-Downloads"
    private const val CHANNEL_ID = "scd_downloads"
    const val PROGRESS_NOTIF_ID = 0x5CD2
    private const val DONE_NOTIF_ID = 0x5CD3
    private const val REQ_CONTENT = 20
    const val PERMISSION_REQUEST = 0x5CD3

    private val mainHandler = Handler(Looper.getMainLooper())
    @Volatile private var app: SoundCloudApplication? = null
    private var permissionAsked = false
    @Volatile private var activeCount = 0
    @Volatile private var activePercent = 0
    @Volatile private var activeIndeterminate = false
    @Volatile private var pendingDoneCount = 0
    @Volatile internal var serviceRunning = false

    fun attach(application: SoundCloudApplication) {
        app = application
        createChannel(application)
    }

    fun onPermissionResult(granted: Boolean) {
        mainHandler.post {
            val context = app ?: return@post
            if (!granted) {
                pendingDoneCount = 0
                return@post
            }
            if (activeCount > 0) {
                showProgress(context, activeCount, activePercent, activeIndeterminate)
            } else if (pendingDoneCount > 0) {
                val count = pendingDoneCount
                pendingDoneCount = 0
                showDone(context, count)
            }
        }
    }

    fun onStatus(raw: String) {
        mainHandler.post {
            try {
                val json = JSONObject(raw)
                val context = app ?: return@post
                when (json.optString("kind")) {
                    "progress" -> {
                        val count = json.optInt("count", 0)
                        val percent = json.optInt("percent", 0).coerceIn(0, 100)
                        val indeterminate = json.optBoolean("indeterminate", false)
                        if (count <= 0) return@post
                        activeCount = count
                        activePercent = percent
                        activeIndeterminate = indeterminate
                        requestPermission(context)
                        showProgress(context, count, percent, indeterminate)
                    }
                    "done" -> {
                        val count = json.optInt("count", 0)
                        activeCount = 0
                        activePercent = 0
                        activeIndeterminate = false
                        serviceRunning = false
                        context.stopService(Intent(context, DownloadService::class.java))
                        val manager = context.getSystemService(NotificationManager::class.java)
                        manager.cancel(PROGRESS_NOTIF_ID)
                        if (count > 0) {
                            pendingDoneCount += count
                            if (notificationsAllowed(context)) {
                                val done = pendingDoneCount
                                pendingDoneCount = 0
                                showDone(context, done)
                            } else {
                                requestPermission(context)
                            }
                        }
                    }
                }
            } catch (error: Throwable) {
                Log.w(TAG, "bad download status: ${error.message}")
            }
        }
    }

    private fun notificationsAllowed(context: Context): Boolean {
        if (Build.VERSION.SDK_INT < 33) return true
        return context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) ==
            PackageManager.PERMISSION_GRANTED
    }

    private fun showProgress(
        context: SoundCloudApplication,
        count: Int,
        percent: Int,
        indeterminate: Boolean,
    ) {
        val intent = Intent(context, DownloadService::class.java).apply {
            action = DownloadService.ACTION_PROGRESS
            putExtra(DownloadService.EXTRA_COUNT, count)
            putExtra(DownloadService.EXTRA_PERCENT, percent)
            putExtra(DownloadService.EXTRA_INDETERMINATE, indeterminate)
        }
        val manager = context.getSystemService(NotificationManager::class.java)
        if (serviceRunning) {
            manager.notify(
                PROGRESS_NOTIF_ID,
                progressNotification(context, count, percent, indeterminate),
            )
        } else {
            serviceRunning = true
            try {
                if (Build.VERSION.SDK_INT >= 26) {
                    context.startForegroundService(intent)
                } else {
                    context.startService(intent)
                }
            } catch (error: Throwable) {
                serviceRunning = false
                Log.w(TAG, "cannot start download service: ${error.message}")
            }
        }
    }

    private fun showDone(context: SoundCloudApplication, count: Int) {
        if (!notificationsAllowed(context)) return
        val manager = context.getSystemService(NotificationManager::class.java)
        manager.notify(DONE_NOTIF_ID, doneNotification(context, count))
    }

    private fun requestPermission(context: SoundCloudApplication) {
        if (Build.VERSION.SDK_INT < 33 || permissionAsked) return
        if (notificationsAllowed(context)) return
        val activity = context.currentActivity() ?: return
        permissionAsked = true
        activity.requestPermissions(
            arrayOf(Manifest.permission.POST_NOTIFICATIONS),
            PERMISSION_REQUEST,
        )
    }

    fun createChannel(context: Context) {
        val manager = context.getSystemService(NotificationManager::class.java)
        val channel = NotificationChannel(
            CHANNEL_ID,
            "Downloads",
            NotificationManager.IMPORTANCE_LOW,
        ).apply {
            description = "Offline track downloads"
            setShowBadge(false)
        }
        manager.createNotificationChannel(channel)
    }

    fun progressNotification(
        context: Context,
        count: Int,
        percent: Int,
        indeterminate: Boolean = false,
    ): Notification {
        val title = if (count == 1) "Скачивание трека" else "Скачивание $count треков"
        val builder = Notification.Builder(context, CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_stat_playback)
            .setContentTitle(title)
            .setContentIntent(contentIntent(context, PROGRESS_NOTIF_ID))
            .setOnlyAlertOnce(true)
            .setOngoing(true)
            .setShowWhen(false)
        if (indeterminate) {
            builder.setProgress(0, 0, true)
        } else {
            builder.setContentText("$percent%")
            builder.setProgress(100, percent.coerceIn(0, 100), false)
        }
        return builder.build()
    }

    private fun doneNotification(context: Context, count: Int): Notification {
        return Notification.Builder(context, CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_stat_playback)
            .setContentTitle("Скачано $count треков")
            .setContentText("Треки доступны в разделе «Офлайн»")
            .setContentIntent(contentIntent(context, DONE_NOTIF_ID))
            .setAutoCancel(true)
            .setOnlyAlertOnce(true)
            .setShowWhen(false)
            .build()
    }

    private fun contentIntent(context: Context, request: Int): PendingIntent {
        val intent = Intent(context, MainActivity::class.java).apply {
            addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP)
        }
        return PendingIntent.getActivity(
            context,
            request,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }
}

class DownloadService : Service() {
    companion object {
        const val ACTION_PROGRESS = "com.soundcloud.desktop.android.action.DOWNLOAD_PROGRESS"
        const val EXTRA_COUNT = "count"
        const val EXTRA_PERCENT = "percent"
        const val EXTRA_INDETERMINATE = "indeterminate"
    }

    private lateinit var manager: NotificationManager
    private var started = false

    override fun onCreate() {
        super.onCreate()
        manager = getSystemService(NotificationManager::class.java)
        DownloadNotifications.createChannel(this)
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val count = intent?.getIntExtra(EXTRA_COUNT, 1) ?: 1
        val percent = intent?.getIntExtra(EXTRA_PERCENT, 0) ?: 0
        val indeterminate = intent?.getBooleanExtra(EXTRA_INDETERMINATE, false) ?: false
        val notification =
            DownloadNotifications.progressNotification(this, count, percent, indeterminate)
        if (!started) {
            if (Build.VERSION.SDK_INT >= 29) {
                startForeground(
                    DownloadNotifications.PROGRESS_NOTIF_ID,
                    notification,
                    ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC,
                )
            } else {
                startForeground(DownloadNotifications.PROGRESS_NOTIF_ID, notification)
            }
            started = true
            DownloadNotifications.serviceRunning = true
        } else {
            manager.notify(DownloadNotifications.PROGRESS_NOTIF_ID, notification)
        }
        return START_NOT_STICKY
    }

    override fun onDestroy() {
        if (started) {
            stopForeground(STOP_FOREGROUND_REMOVE)
            started = false
        }
        DownloadNotifications.serviceRunning = false
        super.onDestroy()
    }

    override fun onBind(intent: Intent?): IBinder? = null
}
