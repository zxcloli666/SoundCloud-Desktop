package com.soundcloud.desktop.android

import android.app.Application
import java.lang.ref.WeakReference

class SoundCloudApplication : Application() {
    lateinit var hostController: HostController
        private set

    @Volatile
    private var activity: WeakReference<MainActivity>? = null

    override fun onCreate() {
        super.onCreate()
        HostBridge.attach(this)
        hostController = HostController(this)
        hostController.ensureStarted()
    }

    fun attachActivity(activity: MainActivity) {
        this.activity = WeakReference(activity)
    }

    fun detachActivity(activity: MainActivity) {
        if (this.activity?.get() === activity) {
            this.activity = null
        }
    }

    fun currentActivity(): MainActivity? = activity?.get()
}
