package com.rrgmc.pianomachine

import android.os.Bundle
import org.libsdl.app.SDLActivity

/**
 * The activity Android launches, for both apps.
 *
 * Everything PianoMachine does is Rust; this tells SDL which libraries to load, and offers Rust the
 * few things only the activity can do. [SDLActivity] loads the libraries and calls `SDL_main`,
 * which the app's library exports. Rust calls the public `Boolean` methods below by name, on the
 * activity, from its own thread (`androidctx::call_activity`): keep their names and signatures.
 */
class MainActivity : SDLActivity() {
    /** Audio focus, made once the libraries are loaded, which its listener calls into. */
    private var focus: AudioFocus? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        focus = AudioFocus(this)
    }

    /**
     * The native libraries, in dependency order: `SDL3` first, since everything links against it,
     * then `SDL3_ttf`, then the flavor's own app (`pm_pocket_android` or `pm_machine_android`, from
     * [BuildConfig.APP_LIBRARY]). SDL registers its own natives from its `JNI_OnLoad`; the app's
     * keeps the Java VM from its own.
     */
    override fun getLibraries(): Array<String> = arrayOf("SDL3", "SDL3_ttf", BuildConfig.APP_LIBRARY)

    /** Asks for the sound while a song plays, and says whether it was given. Called from Rust. */
    fun requestAudioFocus(): Boolean = focus?.request() ?: true

    /** Gives the sound back once the song is paused. Called from Rust. */
    fun abandonAudioFocus(): Boolean {
        focus?.abandon()
        return true
    }

    /**
     * Moves the app behind the others, alive, as home does: what BACK does with nothing left to
     * close, since the app never ends itself. Called from Rust; the move is the main thread's.
     */
    fun sendToBack(): Boolean {
        runOnUiThread { moveTaskToBack(true) }
        return true
    }
}
