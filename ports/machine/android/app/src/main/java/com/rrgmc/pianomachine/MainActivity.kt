package com.rrgmc.pianomachine

import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.net.wifi.WifiManager
import android.os.Build
import android.os.Bundle
import android.provider.OpenableColumns
import android.util.Log
import org.libsdl.app.SDLActivity
import java.io.File
import java.io.FileOutputStream
import java.io.IOException

/**
 * The activity Android launches, for both apps.
 *
 * Everything PianoMachine does is Rust; this tells SDL which libraries to load, turns a document
 * somebody opened into a file the app can read, connects Bluetooth MIDI keyboards
 * ([BluetoothMidi]), asks a television for its game mode ([askForGameMode]), and offers Rust the
 * few things only the activity can do. [SDLActivity] loads the libraries and calls `SDL_main`, which the app's library exports.
 * Rust calls the public `Boolean` methods below by name, on the activity, from its own thread
 * (`androidctx::call_activity`): keep their names and signatures.
 *
 * Opening documents is KaraokeMachine's `MainActivity.java`, in Kotlin, with two differences: a
 * MIDI or KAR file is staged as well as a package, since the app plays one; and the staged path
 * reaches Rust through [nativeOpen], not SDL's drop event, which is lost when sent before SDL has
 * started, as a small file opened from a file manager is.
 */
class MainActivity : SDLActivity() {
    /** Audio focus, made once the libraries are loaded, which its listener calls into. */
    private var focus: AudioFocus? = null

    /** Bluetooth MIDI keyboards, found and kept connected; made with the activity. */
    private var bluetooth: BluetoothMidi? = null

    /**
     * Held while the app is on screen, so mDNS hears the network: the remote's list finds the
     * other apps, and an app listening on the home network answers a remote looking for it
     * (pm-api's `discover`). Android drops multicast while no lock is held, and says nothing.
     * Held here rather than around each look from Rust, which keeps the native side free of
     * calls into Java; KaraokeMachine's remote does the same.
     */
    private var multicast: WifiManager.MulticastLock? = null

    /**
     * Takes the launch intent away from SDL before handing over, and opens its document here.
     *
     * `SDLActivity.onCreate` reads `getIntent().getData().getPath()` and sends it as a drop. That
     * is right for a `file:` URI and wrong for the `content:` URI every file manager sends, whose
     * path is a provider id such as `/document/primary:Download/songs.pmpkg` that names nothing on
     * disk. A bare `MAIN` stops that and keeps SDL's vendored Java unedited.
     */
    override fun onCreate(savedInstanceState: Bundle?) {
        val opened = intent
        intent = Intent(Intent.ACTION_MAIN)
        super.onCreate(savedInstanceState)
        focus = AudioFocus(this)
        bluetooth = BluetoothMidi(this)
        askForGameMode()
        // After `super.onCreate`, which loads the library `nativeOpen` lives in.
        open(opened)
    }

    /**
     * A document opened while the app runs: the activity is `singleInstance`, so it arrives here
     * rather than at a new [onCreate], and SDL overrides nothing here.
     */
    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        open(intent)
    }

    /**
     * The native libraries, in dependency order: `SDL3` first, since everything links against it,
     * then `SDL3_ttf`, then the app's (`pm_machine_android`). SDL registers its own natives from its
     * `JNI_OnLoad`; the app's keeps the Java VM from its own.
     */
    override fun getLibraries(): Array<String> = arrayOf("SDL3", "SDL3_ttf", "pm_machine_android")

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

    /**
     * Whether Google Play installed this copy, which then does not look for updates itself
     * ([InstallSource]). Called from Rust once, at the start, from its own thread.
     */
    fun installedFromPlay(): Boolean = InstallSource.fromPlay(this)

    /**
     * Whether this device can connect a Bluetooth MIDI keyboard, so the Sound panel shows its
     * Bluetooth MIDI row. Called from Rust once, at the start, from its own thread.
     */
    fun canPairBluetooth(): Boolean = BluetoothMidi.canPair(this)

    /**
     * Shows the Bluetooth MIDI dialog, which finds keyboards and connects them ([BluetoothMidi]):
     * the Sound panel's Bluetooth MIDI row. Called from Rust; the dialog is the main thread's.
     */
    fun pairBluetooth(): Boolean {
        runOnUiThread { bluetooth?.show() }
        return true
    }

    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<String>, grantResults: IntArray) {
        if (requestCode != BluetoothMidi.REQUEST_PERMISSIONS) {
            super.onRequestPermissionsResult(requestCode, permissions, grantResults)
            return
        }
        val granted = grantResults.isNotEmpty() && grantResults.all { it == PackageManager.PERMISSION_GRANTED }
        bluetooth?.onPermissions(granted)
    }

    override fun onPause() {
        bluetooth?.pause()
        super.onPause()
    }

    /**
     * On screen: take the multicast lock. `onStart`/`onStop` rather than `onResume`/`onPause`, so a
     * dialog over the app does not stop it being found.
     */
    override fun onStart() {
        super.onStart()
        takeMulticast()
    }

    override fun onStop() {
        dropMulticast()
        super.onStop()
    }

    override fun onResume() {
        super.onResume()
        bluetooth?.resume()
    }

    override fun onDestroy() {
        bluetooth?.close()
        bluetooth = null
        dropMulticast()
        super.onDestroy()
    }

    /** Takes the multicast lock, once; a device without Wi-Fi has none to take, and needs none. */
    private fun takeMulticast() {
        if (multicast?.isHeld == true) {
            return
        }
        try {
            // The application's context, so the lock never outlives an activity that held it.
            val wifi = applicationContext.getSystemService(WIFI_SERVICE) as? WifiManager ?: return
            multicast = wifi.createMulticastLock("pianomachine-mdns").apply {
                setReferenceCounted(false)
                acquire()
            }
        } catch (e: RuntimeException) {
            Log.w(TAG, "no multicast lock: the apps on the network are not found", e)
        }
    }

    /** Lets the multicast lock go, if held. */
    private fun dropMulticast() {
        multicast?.let { if (it.isHeld) it.release() }
        multicast = null
    }

    /**
     * Shows the system's file browser to choose packages (or songs): Install in the song list.
     * Called from Rust.
     *
     * Every type, because Android has no MIME type for `.pmpkg`; [stage] refuses other names. The
     * browser is an activity of its own, so the app leaves the screen and pauses its song while it
     * is open, as for every trip away.
     */
    fun choosePackage(): Boolean {
        runOnUiThread {
            val pick = Intent(Intent.ACTION_OPEN_DOCUMENT)
                .addCategory(Intent.CATEGORY_OPENABLE)
                .setType("*/*")
                .putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true)
            try {
                @Suppress("DEPRECATION")
                startActivityForResult(pick, PICK_PACKAGE)
            } catch (error: RuntimeException) {
                Log.e(TAG, "no file browser answers on this device", error)
            }
        }
        return true
    }

    /**
     * The documents chosen in the file browser, staged as an opened one is. Several arrive as clip
     * data, and one as either. SDL's own file dialog answers here too, under codes from zero.
     */
    @Deprecated("SDLActivity overrides it; the Activity Result API needs a ComponentActivity")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        if (requestCode == BluetoothMidi.REQUEST_ENABLE) {
            bluetooth?.onEnabled(resultCode == RESULT_OK)
            return
        }
        if (requestCode != PICK_PACKAGE) {
            @Suppress("DEPRECATION")
            super.onActivityResult(requestCode, resultCode, data)
            return
        }
        if (resultCode != RESULT_OK || data == null) return
        val uris = buildList {
            val clip = data.clipData
            if (clip != null) {
                for (i in 0 until clip.itemCount) clip.getItemAt(i).uri?.let(::add)
            } else {
                data.data?.let(::add)
            }
        }
        if (uris.isNotEmpty()) stageInBackground(uris)
    }

    /**
     * Asks the screen for its game mode: the least picture processing it can do, which on a
     * television over HDMI is ALLM, often 50 to 100 ms less delay before the picture shows. A
     * window's preference, from Android 11; a display without one ignores it, so it is asked
     * everywhere, not only on a television. What Android says of the display is logged, since
     * whether the television took it is only seen on the television.
     */
    private fun askForGameMode() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) {
            Log.i(TAG, "game mode: not asked, Android ${Build.VERSION.SDK_INT} is older than 11")
            return
        }
        window.setPreferMinimalPostProcessing(true)
        val supported = display?.isMinimalPostProcessingSupported
        Log.i(TAG, "game mode: asked; the display says it has one: ${supported ?: "unknown"}")
    }

    /**
     * Stages the document an intent names, if it names one. A `pianomachine:` link (a QR code's,
     * read by the camera) names no document: its text goes over as it is, and the app reads it as
     * the link it is (`SongList::take_link`).
     */
    private fun open(intent: Intent?) {
        if (intent?.action != Intent.ACTION_VIEW) return
        val uri = intent.data ?: return
        if (uri.scheme.equals(LINK_SCHEME, ignoreCase = true)) {
            nativeOpen(uri.toString())
            return
        }
        stageInBackground(listOf(uri))
    }

    /** Copies on a thread of its own: a package is seconds to minutes, and this one draws. */
    private fun stageInBackground(uris: List<Uri>) {
        Thread({ stage(uris) }, "pm-stage").start()
    }

    /**
     * Copies opened documents where the app can read them, then hands each over ([nativeOpen]),
     * which the app opens as a dropped file: a package is added, a song played.
     *
     * The folder is swept once for the whole choice, before it: a sweep before each file would
     * delete the copy before it, which the app may not have reached yet.
     */
    private fun stage(uris: List<Uri>) {
        val dir = getExternalFilesDir(STAGING_DIR)
        if (dir == null) {
            Log.e(TAG, "no external files folder; a document cannot be staged")
            return
        }
        sweep(dir)
        uris.forEach { stageOne(dir, it) }
    }

    /** Copies one document into the swept staging folder and hands it over. */
    private fun stageOne(dir: File, uri: Uri) {
        val name = displayName(uri)
        var staged = File(dir, name)
        // Two chosen files can share a name in two folders; the second takes a numbered name.
        var n = 2
        while (staged.exists()) {
            staged = File(dir, "$n-$name")
            n++
        }
        // Refused on its name, before a byte is read: the filter that offers the app every
        // unknown binary makes this the ordinary case. The path handed over does not exist and
        // needs not; the app refuses it by name too, and says so.
        if (OPENED_EXTENSIONS.none { name.lowercase().endsWith(it) }) {
            nativeOpen(staged.absolutePath)
            return
        }
        val part = File(dir, staged.name + PART_SUFFIX)
        try {
            val input = contentResolver.openInputStream(uri)
            if (input == null) {
                Log.e(TAG, "the provider gave nothing to read for $uri")
                return
            }
            input.use { from -> FileOutputStream(part).use { to -> from.copyTo(to, 64 * 1024) } }
        } catch (error: IOException) {
            Log.e(TAG, "a document could not be read out of $uri", error)
            part.delete()
            return
        } catch (error: SecurityException) {
            Log.e(TAG, "a document could not be read out of $uri", error)
            part.delete()
            return
        } catch (error: IllegalArgumentException) {
            Log.e(TAG, "a document could not be read out of $uri", error)
            part.delete()
            return
        }
        if (!part.renameTo(staged)) {
            Log.e(TAG, "a staged document could not be named $staged")
            part.delete()
            return
        }
        nativeOpen(staged.absolutePath)
    }

    /**
     * Empties the staging folder. The side that makes a copy removes it: the app never deletes a
     * file handed to it. Before each stage rather than after, so what an install that did not
     * finish left goes at the next one; a song played from here is read whole when it opens.
     */
    private fun sweep(dir: File) {
        dir.listFiles()?.forEach { leftover ->
            if (leftover.isFile && !leftover.delete()) {
                Log.w(TAG, "a staged file could not be removed: $leftover")
            }
        }
    }

    /**
     * What the document is called, as its provider says, else the URI's last segment. The name
     * decides whether it is opened at all, and the app shows it. Separators are taken out, so a
     * provider's name cannot put the copy somewhere this did not choose.
     */
    private fun displayName(uri: Uri): String {
        val said = try {
            contentResolver.query(uri, null, null, null, null)?.use { cursor ->
                val column = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                if (cursor.moveToFirst() && column >= 0 && !cursor.isNull(column)) {
                    cursor.getString(column)
                } else {
                    null
                }
            }
        } catch (error: RuntimeException) {
            Log.w(TAG, "the provider would not say what $uri is called", error)
            null
        }
        val name = said ?: uri.lastPathSegment
        if (name.isNullOrEmpty()) return "document"
        return name.replace('/', '_').replace('\\', '_')
    }

    /**
     * Hands a staged file to the app, which opens it as a dropped one on its next frame
     * (`pm-machine-core`'s `androidctx::handed`): any thread, and before SDL has started.
     */
    private external fun nativeOpen(path: String)

    private companion object {
        const val TAG = "PianoMachine"

        /**
         * Where an opened document is copied, in the app's external files folder: a sibling of
         * `packages`, so a half-written copy is never in a folder the catalog reads, on the same
         * volume, so the app's own copy into `packages` does not cross one, and not the cache,
         * which the system may reclaim during a long copy.
         */
        const val STAGING_DIR = "incoming"

        /** The name a copy carries until it is whole, as the app's own copies do. */
        const val PART_SUFFIX = ".part"

        /** The names the app opens: a package, or a MIDI or KAR file. Matched ignoring case. */
        val OPENED_EXTENSIONS = listOf(".pmpkg", ".mid", ".midi", ".kar")

        /** The scheme of a QR code's link, which the manifest claims (`pm-machine-core`'s `share`). */
        const val LINK_SCHEME = "pianomachine"

        /** The file browser's request code, far above the ones SDL's own dialog numbers from 0. */
        const val PICK_PACKAGE = 0x504D
    }
}
