package com.rrgmc.pianomachine

import org.libsdl.app.SDLActivity

/**
 * The activity Android launches, for both apps.
 *
 * Everything PianoMachine does is Rust; this only tells SDL which libraries to load. [SDLActivity]
 * loads them, and calls `SDL_main`, which the app's library exports.
 */
class MainActivity : SDLActivity() {
    /**
     * The native libraries, in dependency order: `SDL3` first, since everything links against it,
     * then `SDL3_ttf`, then the flavor's own app (`pm_pocket_android` or `pm_machine_android`, from
     * [BuildConfig.APP_LIBRARY]). SDL registers its own natives from its `JNI_OnLoad`; the app's
     * keeps the Java VM from its own.
     */
    override fun getLibraries(): Array<String> = arrayOf("SDL3", "SDL3_ttf", BuildConfig.APP_LIBRARY)
}
