package com.soundcloud.desktop.android

import android.content.ComponentName
import android.content.Context
import android.content.pm.PackageManager
import android.util.Log

/**
 * Launcher icon switching via one enabled activity-alias per preset. The
 * aliases and their adaptive icons live in AndroidManifest.xml and res/.
 */
object AppIcons {
    private const val TAG = "SCD-Android"
    private const val DEFAULT = "ember"

    private val ALIASES = mapOf(
        "ember" to "IconEmber",
        "mono" to "IconMono",
        "glass" to "IconGlass",
        "dusk" to "IconDusk",
        "wave" to "IconWave",
        "porcelain" to "IconPorcelain",
        "sakura" to "IconSakura",
        "vinyl" to "IconVinyl",
        "aurora" to "IconAurora",
        "neon" to "IconNeon",
        "moon" to "IconMoon",
        "holo" to "IconHolo",
        "paper" to "IconPaper",
        "pixel" to "IconPixel",
        "jelly" to "IconJelly",
        "gold" to "IconGold",
        "phones" to "IconPhones",
        "cat" to "IconCat",
        "synthwave" to "IconSynthwave",
        "cassette" to "IconCassette",
        "classic" to "IconClassic",
        "frost" to "IconFrost",
        "polar_night" to "IconPolarNight",
    )

    fun apply(context: Context, preset: String): Boolean {
        val target = if (preset in ALIASES) preset else DEFAULT
        val packageManager = context.packageManager
        return try {
            val targetComponent = component(context, target)
            if (!isEnabled(packageManager, targetComponent, target == DEFAULT)) {
                packageManager.setComponentEnabledSetting(
                    targetComponent,
                    PackageManager.COMPONENT_ENABLED_STATE_ENABLED,
                    PackageManager.DONT_KILL_APP,
                )
            }
            for (id in ALIASES.keys) {
                if (id == target) continue
                val component = component(context, id)
                if (isEnabled(packageManager, component, id == DEFAULT)) {
                    packageManager.setComponentEnabledSetting(
                        component,
                        PackageManager.COMPONENT_ENABLED_STATE_DISABLED,
                        PackageManager.DONT_KILL_APP,
                    )
                }
            }
            true
        } catch (error: Throwable) {
            Log.w(TAG, "cannot apply launcher icon $target: ${error.message}")
            false
        }
    }

    private fun component(context: Context, id: String): ComponentName {
        val suffix = ALIASES[id] ?: ALIASES.getValue(DEFAULT)
        return ComponentName(context.packageName, "${context.packageName}.$suffix")
    }

    private fun isEnabled(
        packageManager: PackageManager,
        component: ComponentName,
        defaultEnabled: Boolean,
    ): Boolean {
        return when (packageManager.getComponentEnabledSetting(component)) {
            PackageManager.COMPONENT_ENABLED_STATE_ENABLED -> true
            PackageManager.COMPONENT_ENABLED_STATE_DISABLED -> false
            else -> defaultEnabled
        }
    }
}
