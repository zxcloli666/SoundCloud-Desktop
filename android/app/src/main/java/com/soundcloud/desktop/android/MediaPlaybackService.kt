package com.soundcloud.desktop.android

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ServiceInfo
import android.graphics.drawable.Icon
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioManager
import android.media.MediaMetadata
import android.media.session.MediaSession
import android.media.session.PlaybackState
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import android.util.Log

class MediaPlaybackService : Service() {
    private companion object {
        const val TAG = "SCD-Media"
        const val CHANNEL_ID = "scd_playback"
        const val NOTIF_ID = 0x5CD1
        const val WAKE_TIMEOUT_MS = 4 * 60 * 60 * 1000L

        const val ACTION_TOGGLE = "com.soundcloud.desktop.android.action.TOGGLE"
        const val ACTION_PLAY = "com.soundcloud.desktop.android.action.PLAY"
        const val ACTION_PAUSE = "com.soundcloud.desktop.android.action.PAUSE"
        const val ACTION_NEXT = "com.soundcloud.desktop.android.action.NEXT"
        const val ACTION_PREV = "com.soundcloud.desktop.android.action.PREV"
        const val ACTION_DISMISS = "com.soundcloud.desktop.android.action.DISMISS"

        const val REQ_CONTENT = 10
        const val REQ_PREV = 11
        const val REQ_TOGGLE = 12
        const val REQ_NEXT = 13
        const val REQ_DISMISS = 14
    }

    private lateinit var session: MediaSession
    private lateinit var notificationManager: NotificationManager
    private lateinit var audioManager: AudioManager
    private lateinit var powerManager: PowerManager

    private var wakeLock: PowerManager.WakeLock? = null
    private var focusRequest: AudioFocusRequest? = null
    private var focusHeld = false
    private var keepFocusWhilePaused = false
    private var resumeOnFocusGain = false
    private var foregroundRunning = false
    private var noisyRegistered = false

    private val noisyReceiver = object : BroadcastReceiver() {
        override fun onReceive(context: Context?, intent: Intent?) {
            if (MediaPlayback.playing) {
                Log.i(TAG, "audio becoming noisy: pausing")
                HostBridge.mediaEvent("pause")
            }
        }
    }

    override fun onCreate() {
        super.onCreate()
        session = MediaSession(this, "SoundCloud")
        session.setCallback(object : MediaSession.Callback() {
            override fun onPlay() {
                HostBridge.mediaEvent("play")
            }

            override fun onPause() {
                HostBridge.mediaEvent("pause")
            }

            override fun onSkipToNext() {
                HostBridge.mediaEvent("next")
            }

            override fun onSkipToPrevious() {
                HostBridge.mediaEvent("previous")
            }

            override fun onSeekTo(pos: Long) {
                HostBridge.mediaEvent("seek:${pos.coerceAtLeast(0)}")
            }

            override fun onStop() {
                HostBridge.mediaEvent("pause")
                shutdown()
            }
        })
        session.setSessionActivity(contentIntent())
        notificationManager = getSystemService(NotificationManager::class.java)
        audioManager = getSystemService(AudioManager::class.java)
        powerManager = getSystemService(PowerManager::class.java)
        createChannel()
        registerNoisyReceiver()
        MediaPlayback.serviceCreated(this)
        Log.i(TAG, "service created")
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_TOGGLE -> HostBridge.mediaEvent("toggle")
            ACTION_PLAY -> HostBridge.mediaEvent("play")
            ACTION_PAUSE -> HostBridge.mediaEvent("pause")
            ACTION_NEXT -> HostBridge.mediaEvent("next")
            ACTION_PREV -> HostBridge.mediaEvent("previous")
            ACTION_DISMISS -> {
                HostBridge.mediaEvent("pause")
                if (!foregroundRunning) {
                    promoteForeground(emptyNotification())
                }
                shutdown()
                return START_NOT_STICKY
            }
        }
        if (MediaPlayback.meta == null) {
            if (!foregroundRunning) {
                promoteForeground(emptyNotification())
            }
            shutdown()
            return START_NOT_STICKY
        }
        refresh()
        return START_NOT_STICKY
    }

    override fun onTaskRemoved(rootIntent: Intent?) {
        if (!MediaPlayback.playing) {
            Log.i(TAG, "task removed while paused: stopping playback service")
            shutdown()
        }
        super.onTaskRemoved(rootIntent)
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onDestroy() {
        deactivate()
        unregisterNoisyReceiver()
        try {
            session.release()
        } catch (error: Throwable) {
            Log.w(TAG, "session release failed: ${error.message}")
        }
        MediaPlayback.serviceDestroyed(this)
        Log.i(TAG, "service destroyed")
        super.onDestroy()
    }

    fun refresh() {
        val meta = MediaPlayback.meta
        if (meta == null) {
            shutdown()
            return
        }
        val playing = MediaPlayback.playing
        val cover = MediaPlayback.coverBitmap()
        session.setMetadata(buildMetadata(meta, cover))
        session.setPlaybackState(buildPlaybackState(playing))
        session.isActive = true
        val notification = buildNotification(meta, cover, playing)
        if (!foregroundRunning) {
            promoteForeground(notification)
        } else {
            notificationManager.notify(NOTIF_ID, notification)
        }
        syncFocus(playing)
        syncWakeLock(playing)
    }

    fun shutdown() {
        deactivate()
        stopSelf()
    }

    private fun deactivate() {
        abandonFocus()
        releaseWakeLock()
        try {
            session.isActive = false
            session.setPlaybackState(
                PlaybackState.Builder()
                    .setState(PlaybackState.STATE_NONE, 0L, 0f)
                    .build(),
            )
        } catch (error: Throwable) {
            Log.w(TAG, "session update failed: ${error.message}")
        }
        if (foregroundRunning) {
            stopForeground(STOP_FOREGROUND_REMOVE)
            foregroundRunning = false
        }
        notificationManager.cancel(NOTIF_ID)
    }

    private fun buildMetadata(meta: MediaMeta, cover: android.graphics.Bitmap?): MediaMetadata {
        val builder = MediaMetadata.Builder()
            .putString(MediaMetadata.METADATA_KEY_TITLE, meta.title)
            .putString(MediaMetadata.METADATA_KEY_ARTIST, meta.artist)
            .putLong(MediaMetadata.METADATA_KEY_DURATION, meta.durationMs)
        meta.album?.let { builder.putString(MediaMetadata.METADATA_KEY_ALBUM, it) }
        if (cover != null) {
            builder.putBitmap(MediaMetadata.METADATA_KEY_ART, cover)
        }
        return builder.build()
    }

    private fun buildPlaybackState(playing: Boolean): PlaybackState {
        val actions = PlaybackState.ACTION_PLAY or
            PlaybackState.ACTION_PAUSE or
            PlaybackState.ACTION_PLAY_PAUSE or
            PlaybackState.ACTION_SKIP_TO_NEXT or
            PlaybackState.ACTION_SKIP_TO_PREVIOUS or
            PlaybackState.ACTION_SEEK_TO or
            PlaybackState.ACTION_STOP
        return PlaybackState.Builder()
            .setActions(actions)
            .setState(
                if (playing) PlaybackState.STATE_PLAYING else PlaybackState.STATE_PAUSED,
                MediaPlayback.positionMs.coerceAtLeast(0L),
                if (playing) 1f else 0f,
            )
            .build()
    }

    private fun buildNotification(
        meta: MediaMeta,
        cover: android.graphics.Bitmap?,
        playing: Boolean,
    ): Notification {
        val toggleIcon = if (playing) {
            android.R.drawable.ic_media_pause
        } else {
            android.R.drawable.ic_media_play
        }
        val actions = arrayOf(
            Notification.Action.Builder(
                Icon.createWithResource(this, android.R.drawable.ic_media_previous),
                "Previous",
                actionIntent(ACTION_PREV, REQ_PREV),
            ).build(),
            Notification.Action.Builder(
                Icon.createWithResource(this, toggleIcon),
                if (playing) "Pause" else "Play",
                actionIntent(ACTION_TOGGLE, REQ_TOGGLE),
            ).build(),
            Notification.Action.Builder(
                Icon.createWithResource(this, android.R.drawable.ic_media_next),
                "Next",
                actionIntent(ACTION_NEXT, REQ_NEXT),
            ).build(),
        )
        val builder = Notification.Builder(this, CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_stat_playback)
            .setContentTitle(meta.title.ifEmpty { "SoundCloud" })
            .setContentText(meta.artist)
            .setContentIntent(contentIntent())
            .setDeleteIntent(actionIntent(ACTION_DISMISS, REQ_DISMISS))
            .setVisibility(Notification.VISIBILITY_PUBLIC)
            .setCategory(Notification.CATEGORY_TRANSPORT)
            .setOnlyAlertOnce(true)
            .setShowWhen(false)
            .setOngoing(playing)
            .addAction(actions[0])
            .addAction(actions[1])
            .addAction(actions[2])
            .setStyle(
                Notification.MediaStyle()
                    .setMediaSession(session.sessionToken)
                    .setShowActionsInCompactView(0, 1, 2),
            )
        if (cover != null) {
            builder.setLargeIcon(cover)
        }
        return builder.build()
    }

    private fun promoteForeground(notification: Notification) {
        if (Build.VERSION.SDK_INT >= 29) {
            startForeground(
                NOTIF_ID,
                notification,
                ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK,
            )
        } else {
            startForeground(NOTIF_ID, notification)
        }
        foregroundRunning = true
    }

    private fun emptyNotification(): Notification {
        return Notification.Builder(this, CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_stat_playback)
            .setContentTitle("SoundCloud")
            .setOnlyAlertOnce(true)
            .build()
    }

    private fun createChannel() {
        val channel = NotificationChannel(
            CHANNEL_ID,
            "Playback",
            NotificationManager.IMPORTANCE_LOW,
        ).apply {
            description = "Playback controls"
            setShowBadge(false)
            lockscreenVisibility = Notification.VISIBILITY_PUBLIC
        }
        notificationManager.createNotificationChannel(channel)
    }

    private fun contentIntent(): PendingIntent {
        val intent = Intent(this, MainActivity::class.java).apply {
            addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP)
        }
        return PendingIntent.getActivity(
            this,
            REQ_CONTENT,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }

    private fun actionIntent(action: String, request: Int): PendingIntent {
        val intent = Intent(this, MediaPlaybackService::class.java).setAction(action)
        return PendingIntent.getForegroundService(
            this,
            request,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }

    private fun syncWakeLock(playing: Boolean) {
        if (playing) {
            val lock = wakeLock ?: powerManager
                .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "scd:playback")
                .apply { setReferenceCounted(false) }
                .also { wakeLock = it }
            if (!lock.isHeld) {
                lock.acquire(WAKE_TIMEOUT_MS)
                Log.i(TAG, "wake lock acquired")
            }
        } else {
            releaseWakeLock()
        }
    }

    private fun releaseWakeLock() {
        val lock = wakeLock ?: return
        if (lock.isHeld) {
            lock.release()
            Log.i(TAG, "wake lock released")
        }
    }

    private fun syncFocus(playing: Boolean) {
        if (playing) {
            keepFocusWhilePaused = false
            if (!focusHeld) {
                requestFocus()
            }
        } else if (focusHeld && !keepFocusWhilePaused) {
            abandonFocus()
        }
    }

    private fun requestFocus() {
        val attributes = AudioAttributes.Builder()
            .setUsage(AudioAttributes.USAGE_MEDIA)
            .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
            .build()
        val request = AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
            .setAudioAttributes(attributes)
            .setAcceptsDelayedFocusGain(false)
            .setWillPauseWhenDucked(true)
            .setOnAudioFocusChangeListener { change -> onFocusChange(change) }
            .build()
        focusRequest = request
        val result = audioManager.requestAudioFocus(request)
        focusHeld = result == AudioManager.AUDIOFOCUS_REQUEST_GRANTED
        Log.i(TAG, "audio focus request: granted=$focusHeld result=$result")
        if (!focusHeld && MediaPlayback.playing) {
            HostBridge.mediaEvent("pause")
        }
    }

    private fun abandonFocus() {
        focusRequest?.let { audioManager.abandonAudioFocusRequest(it) }
        focusRequest = null
        focusHeld = false
        keepFocusWhilePaused = false
        resumeOnFocusGain = false
    }

    private fun onFocusChange(change: Int) {
        Log.i(TAG, "audio focus change: $change playing=${MediaPlayback.playing}")
        when (change) {
            AudioManager.AUDIOFOCUS_LOSS -> {
                resumeOnFocusGain = false
                if (MediaPlayback.playing) {
                    HostBridge.mediaEvent("pause")
                }
                abandonFocus()
            }
            AudioManager.AUDIOFOCUS_LOSS_TRANSIENT,
            AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK,
            -> {
                if (MediaPlayback.playing) {
                    keepFocusWhilePaused = true
                    resumeOnFocusGain = true
                    HostBridge.mediaEvent("pause")
                }
            }
            AudioManager.AUDIOFOCUS_GAIN -> {
                focusHeld = true
                keepFocusWhilePaused = false
                if (resumeOnFocusGain) {
                    resumeOnFocusGain = false
                    HostBridge.mediaEvent("play")
                }
            }
        }
    }

    private fun registerNoisyReceiver() {
        if (noisyRegistered) return
        val filter = IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY)
        if (Build.VERSION.SDK_INT >= 33) {
            registerReceiver(noisyReceiver, filter, Context.RECEIVER_NOT_EXPORTED)
        } else {
            registerReceiver(noisyReceiver, filter)
        }
        noisyRegistered = true
    }

    private fun unregisterNoisyReceiver() {
        if (!noisyRegistered) return
        noisyRegistered = false
        try {
            unregisterReceiver(noisyReceiver)
        } catch (error: Throwable) {
            Log.w(TAG, "noisy receiver unregister failed: ${error.message}")
        }
    }
}
