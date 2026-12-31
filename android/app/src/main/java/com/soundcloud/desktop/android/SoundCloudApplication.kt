package com.soundcloud.desktop.android

import android.app.Application
import java.lang.ref.WeakReference

class SoundCloudApplication : Application() {
    lateinit var hostController: HostController
        private set

    @Volatile
    private var activity: WeakReference<MainActivity>? = null

    @Volatile
    private var resumedActivity: WeakReference<MainActivity>? = null

    override fun onCreate() {
        super.onCreate()
        HostBridge.attach(this)
        hostController = HostController(this)
        hostController.ensureStarted()
    }

    fun attachActivity(activity: MainActivity) {
        this.activity = WeakReference(activity)
    }

    fun markResumed(activity: MainActivity) {
        this.activity = WeakReference(activity)
        this.resumedActivity = WeakReference(activity)
    }

    fun markPaused(activity: MainActivity) {
        if (this.resumedActivity?.get() === activity) {
            this.resumedActivity = null
        }
    }

    fun detachActivity(activity: MainActivity) {
        if (this.activity?.get() === activity) {
            this.activity = null
        }
        markPaused(activity)
    }

    fun currentActivity(): MainActivity? = activity?.get()

    fun currentResumedActivity(): MainActivity? {
        val activity = resumedActivity?.get() ?: return null
        if (activity.isFinishing || activity.isDestroyed) return null
        return activity
    }
}
