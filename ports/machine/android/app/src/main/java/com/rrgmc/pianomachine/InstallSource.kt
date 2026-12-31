package com.rrgmc.pianomachine

import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import android.util.Log

/**
 * Who installed this copy of the app, so a copy from Google Play leaves its updates to Play: Play's
 * rules allow no other way for an app it installed. A copy from GitHub, a file manager or adb keeps
 * its own look for a newer release (`pm-machine-core`'s `updates`).
 */
object InstallSource {
    private const val TAG = "PianoMachine"

    /** Google Play's own package. */
    private const val PLAY = "com.android.vending"

    /** Whether `installer`, a package name as Android gives it, is Google Play. */
    fun isPlay(installer: String?): Boolean = installer == PLAY

    /** Whether Google Play installed or last updated the app; `false` when Android does not say. */
    fun fromPlay(context: Context): Boolean {
        val installer = try {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                context.packageManager.getInstallSourceInfo(context.packageName).installingPackageName
            } else {
                @Suppress("DEPRECATION")
                context.packageManager.getInstallerPackageName(context.packageName)
            }
        } catch (error: PackageManager.NameNotFoundException) {
            Log.w(TAG, "Android does not know who installed the app", error)
            null
        }
        return isPlay(installer)
    }
}
