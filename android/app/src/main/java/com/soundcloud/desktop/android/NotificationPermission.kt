package com.soundcloud.desktop.android

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import android.util.Log
import java.util.concurrent.CopyOnWriteArrayList

object NotificationPermission {
    const val REQUEST_CODE = 0x5CD5
    private const val TAG = "SCD-Permission"
    private const val PREFS = "scd_permissions"
    private const val KEY_ASKED = "notifications_asked"

    private val lock = Any()
    private val listeners = CopyOnWriteArrayList<(Boolean) -> Unit>()
    private var requestInFlight = false

    fun allowed(context: Context): Boolean {
        if (Build.VERSION.SDK_INT < 33) return true
        return context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) ==
            PackageManager.PERMISSION_GRANTED
    }

    fun wasAsked(context: Context): Boolean {
        return context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            .getBoolean(KEY_ASKED, false)
    }

    fun hasRequestInFlight(): Boolean = synchronized(lock) { requestInFlight }

    fun addListener(listener: (Boolean) -> Unit) {
        if (!listeners.contains(listener)) listeners.add(listener)
    }

    fun removeListener(listener: (Boolean) -> Unit) {
        listeners.remove(listener)
    }

    fun request(application: SoundCloudApplication, retry: Boolean = false): Boolean {
        if (allowed(application)) return false
        val activity = application.currentResumedActivity() ?: return false
        if (activity.isFinishing || activity.isDestroyed) return false
        val prefs = application.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        synchronized(lock) {
            if (requestInFlight) return false
            if (!retry && prefs.getBoolean(KEY_ASKED, false)) return false
            requestInFlight = true
            prefs.edit().putBoolean(KEY_ASKED, true).apply()
        }
        return try {
            activity.requestPermissions(
                arrayOf(Manifest.permission.POST_NOTIFICATIONS),
                REQUEST_CODE,
            )
            true
        } catch (error: Throwable) {
            Log.w(TAG, "cannot request notification permission: ${error.message}")
            synchronized(lock) {
                requestInFlight = false
                if (!retry) prefs.edit().putBoolean(KEY_ASKED, false).apply()
            }
            false
        }
    }

    fun onRequestPermissionsResult(
        application: SoundCloudApplication,
        granted: Boolean,
        decided: Boolean = true,
    ) {
        synchronized(lock) {
            requestInFlight = false
            if (!decided) {
                application.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
                    .edit()
                    .putBoolean(KEY_ASKED, false)
                    .apply()
            }
        }
        if (!decided) return
        Log.i(TAG, "notification permission granted=$granted")
        for (listener in listeners) {
            try {
                listener(granted)
            } catch (error: Throwable) {
                Log.w(TAG, "notification permission listener failed: ${error.message}")
            }
        }
    }
}
