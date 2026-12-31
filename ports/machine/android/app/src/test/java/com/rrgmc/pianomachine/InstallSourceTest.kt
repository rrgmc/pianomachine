package com.rrgmc.pianomachine

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Only Google Play's own installs leave the updates to it. */
class InstallSourceTest {
    @Test
    fun googlePlayIsTheStore() {
        assertTrue(InstallSource.isPlay("com.android.vending"))
    }

    @Test
    fun anApkFromElsewhereIsNotFromPlay() {
        assertFalse(InstallSource.isPlay(null))
        assertFalse(InstallSource.isPlay(""))
        assertFalse(InstallSource.isPlay("com.google.android.packageinstaller"))
        assertFalse(InstallSource.isPlay("com.android.shell"))
        assertFalse(InstallSource.isPlay("com.android.vending.other"))
    }
}
