package com.soundcloud.desktop.android

object HostBridge {
    init {
        System.loadLibrary("scd_shell_android")
    }

    @JvmStatic
    external fun start(dataDir: String, cacheDir: String, logDir: String): String?

    @JvmStatic
    external fun stop()
}
