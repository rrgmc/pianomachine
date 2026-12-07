package com.rrgmc.pianomachine

import android.content.Context
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioManager
import android.os.Handler
import android.os.Looper
import android.util.Log

/**
 * Who is heard, when more than one app wants to be: the Java half of `pm-machine-core`'s
 * `audiofocus`, copied from KaraokeMachine's `AudioFocus.java`.
 *
 * Rust asks through [MainActivity.requestAudioFocus] and [MainActivity.abandonAudioFocus], from
 * the app's own thread, and hears of changes through [onAudioFocusChange], which arrives on the
 * main thread and only stores the change for the app's next frame: this is the thread an ANR is
 * measured on.
 *
 * **Ducking is Android's**: `setWillPauseWhenDucked(false)` has the system lower the song for a
 * notification's chime rather than ask the app to pause; a player plays through a chime.
 */
class AudioFocus(context: Context) {
    private val manager = context.getSystemService(Context.AUDIO_SERVICE) as AudioManager?

    private val request: AudioFocusRequest =
        AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
            .setAudioAttributes(
                AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_MEDIA)
                    .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                    .build(),
            )
            .setWillPauseWhenDucked(false)
            // The main looper named outright, so the thread the listener runs on is a decision.
            .setOnAudioFocusChangeListener({ change -> onAudioFocusChange(change) }, Handler(Looper.getMainLooper()))
            .build()

    /** Whether the request is outstanding. Rust calls in from its thread, the listener on the main one. */
    private var held = false

    /** Asks for the sound and says whether it was given; a second ask while held answers from memory. */
    @Synchronized
    fun request(): Boolean {
        if (held) {
            return true
        }
        if (manager == null) {
            Log.w(TAG, "no audio service, so the sound cannot be asked for")
            return false
        }
        val answer = manager.requestAudioFocus(request)
        held = answer == AudioManager.AUDIOFOCUS_REQUEST_GRANTED
        if (!held) {
            Log.i(TAG, "audio focus was refused: $answer")
        }
        return held
    }

    /** Gives the sound back, if it was taken. */
    @Synchronized
    fun abandon() {
        if (held && manager != null) {
            manager.abandonAudioFocusRequest(request)
        }
        held = false
    }

    /**
     * What Android calls when the sound changes hands: the app's library's
     * `Java_com_rrgmc_pianomachine_AudioFocus_onAudioFocusChange`, which stores it and returns.
     */
    private external fun onAudioFocusChange(change: Int)

    private companion object {
        const val TAG = "PianoMachine"
    }
}
