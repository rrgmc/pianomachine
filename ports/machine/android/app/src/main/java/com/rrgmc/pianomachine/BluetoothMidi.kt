package com.rrgmc.pianomachine

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.app.AlertDialog
import android.bluetooth.BluetoothAdapter
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothManager
import android.bluetooth.le.ScanCallback
import android.bluetooth.le.ScanFilter
import android.bluetooth.le.ScanResult
import android.bluetooth.le.ScanSettings
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.media.midi.MidiDevice
import android.media.midi.MidiDeviceInfo
import android.media.midi.MidiManager
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.ParcelUuid
import android.provider.Settings
import android.util.Log
import android.util.TypedValue
import android.view.View
import android.view.ViewGroup
import android.widget.ArrayAdapter
import android.widget.LinearLayout
import android.widget.ListView
import android.widget.TextView
import java.util.UUID

/**
 * Bluetooth MIDI keyboards: finding one, connecting it, and keeping it connected, which is what
 * the Sound panel's Bluetooth MIDI row shows on Android ([MainActivity.pairBluetooth]), as iOS's
 * shell shows `CABTMIDICentralViewController`.
 *
 * **midir does not scan**, and Android lists a Bluetooth MIDI device among the MIDI devices only
 * while something holds it open. So this scans for the BLE MIDI service, opens the device chosen
 * with [MidiManager.openBluetoothDevice], and **keeps the [MidiDevice] open** for as long as the
 * app runs or until a tap closes it; while it is open, `MidiManager.getDevices` lists it to every
 * client, midir among them, and it shows under MIDI out and in like a USB one.
 *
 * **A dialog in the activity's own window, not a second activity**: a second activity would pause
 * the activity, and the app pauses its song with it. A dialog only takes the window's focus, which
 * SDL reports and does not pause on from Android 7 (`SDLActivity.mHasMultiWindow`). It is the
 * platform's `AlertDialog` rather than Compose, which would need the lifecycle owners SDL's plain
 * `Activity` does not have, and the shell's first library dependencies, for one list.
 *
 * Everything here runs on the main thread, except [canPair], which Rust calls from its own.
 */
class BluetoothMidi(private val activity: Activity) {
    private val main = Handler(Looper.getMainLooper())
    private val midi: MidiManager? = activity.getSystemService(MidiManager::class.java)
    private val adapter: BluetoothAdapter? = activity.getSystemService(BluetoothManager::class.java)?.adapter
    private val list = PairingList()

    /** The devices this opened, by address: each stays connected, and listed to midir, while here. */
    private val open = mutableMapOf<String, MidiDevice>()

    private var dialog: AlertDialog? = null
    private var status: TextView? = null
    private var rows: ArrayAdapter<PairingList.Row>? = null
    private var scan: ScanCallback? = null

    /** What the last scan failed with, shown until the next starts; 0 for nothing. */
    private var scanError = 0

    /** A device that goes (switched off, out of range) is closed here too, and listed as found. */
    private val removed = object : MidiManager.DeviceCallback() {
        override fun onDeviceRemoved(info: MidiDeviceInfo) {
            if (info.type != MidiDeviceInfo.TYPE_BLUETOOTH) return
            val address = bluetoothDevice(info)?.address ?: return
            open.remove(address)?.close() ?: return
            list.disconnected(address)
            refresh()
        }
    }

    init {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            midi?.registerDeviceCallback(MidiManager.TRANSPORT_MIDI_BYTE_STREAM, activity.mainExecutor, removed)
        } else {
            @Suppress("DEPRECATION")
            midi?.registerDeviceCallback(removed, main)
        }
    }

    /**
     * Shows the dialog, after asking for what it needs: the permission to scan and connect, then
     * Bluetooth turned on. Each ask that leaves the activity comes back through [onPermissions] or
     * [onEnabled], which call this again.
     */
    fun show() {
        if (dialog?.isShowing == true) return
        val missing = permissions().filter { activity.checkSelfPermission(it) != PackageManager.PERMISSION_GRANTED }
        when {
            missing.isNotEmpty() -> activity.requestPermissions(missing.toTypedArray(), REQUEST_PERMISSIONS)
            adapter?.isEnabled != true -> showOff()
            else -> showList()
        }
    }

    /** The answer to [show]'s permission request. */
    fun onPermissions(granted: Boolean) {
        if (granted) show() else showDenied()
    }

    /** The answer to [showOff]'s request to turn Bluetooth on. */
    fun onEnabled(on: Boolean) {
        if (on) show()
    }

    /** The activity left the screen: the scan stops, as Android would soon throttle it anyway. */
    fun pause() = stopScan()

    /** The activity is back: the scan starts again if the dialog is still up. */
    fun resume() {
        if (dialog?.isShowing == true) startScan()
    }

    /** The activity is going: every device this opened is closed, and the callback dropped. */
    fun close() {
        dialog?.dismiss()
        stopScan()
        open.values.forEach(MidiDevice::close)
        open.clear()
        midi?.unregisterDeviceCallback(removed)
    }

    /** The permission was refused: says why it is needed, and offers the app's settings. */
    private fun showDenied() {
        val message = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            R.string.bluetooth_midi_permission
        } else {
            R.string.bluetooth_midi_permission_location
        }
        builder()
            .setMessage(message)
            .setPositiveButton(R.string.bluetooth_midi_settings) { _, _ ->
                val settings = Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS)
                    .setData(Uri.fromParts("package", activity.packageName, null))
                activity.startActivity(settings)
            }
            .setNegativeButton(R.string.bluetooth_midi_close, null)
            .show()
    }

    /** Bluetooth is off: offers the system's request to turn it on. */
    @SuppressLint("MissingPermission") // show() asked for BLUETOOTH_CONNECT before coming here.
    private fun showOff() {
        builder()
            .setMessage(R.string.bluetooth_midi_off)
            .setPositiveButton(R.string.bluetooth_midi_turn_on) { _, _ ->
                @Suppress("DEPRECATION")
                activity.startActivityForResult(Intent(BluetoothAdapter.ACTION_REQUEST_ENABLE), REQUEST_ENABLE)
            }
            .setNegativeButton(R.string.bluetooth_midi_close, null)
            .show()
    }

    /** The list of keyboards found, with a line above it saying what to do; scanning while shown. */
    private fun showList() {
        val pad = dp(20)
        val line = TextView(activity).apply {
            setPadding(pad, dp(8), pad, dp(8))
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 15f)
        }
        val adapter = object : ArrayAdapter<PairingList.Row>(
            activity,
            android.R.layout.simple_list_item_2,
            android.R.id.text1,
        ) {
            override fun getView(position: Int, convertView: View?, parent: ViewGroup): View {
                val view = super.getView(position, convertView, parent)
                val row = getItem(position) ?: return view
                view.findViewById<TextView>(android.R.id.text1).text = row.name
                view.findViewById<TextView>(android.R.id.text2).setText(stateText(row.state))
                return view
            }
        }
        val devices = ListView(activity).apply {
            this.adapter = adapter
            setOnItemClickListener { _, _, position, _ -> adapter.getItem(position)?.let { tap(it.address) } }
        }
        val content = LinearLayout(activity).apply {
            orientation = LinearLayout.VERTICAL
            addView(line)
            addView(devices, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(240)))
        }
        status = line
        rows = adapter
        dialog = builder()
            .setTitle(R.string.bluetooth_midi_title)
            .setView(content)
            .setPositiveButton(R.string.bluetooth_midi_done, null)
            .setOnDismissListener {
                stopScan()
                dialog = null
                status = null
                rows = null
            }
            .show()
        startScan()
        refresh()
    }

    /** Connects a found device, or disconnects a connected one. */
    @SuppressLint("MissingPermission") // show() asked for BLUETOOTH_CONNECT before the list.
    private fun tap(address: String) {
        when (list.tap(address)) {
            PairingList.Tap.CONNECT -> {
                val device = adapter?.getRemoteDevice(address) ?: return
                val manager = midi ?: return
                list.connecting(address)
                manager.openBluetoothDevice(device, { opened ->
                    if (opened == null) {
                        Log.w(TAG, "the Bluetooth MIDI device $address did not open")
                        list.failed(address)
                    } else {
                        Log.i(TAG, "the Bluetooth MIDI device $address is open")
                        open.put(address, opened)?.close()
                        list.connected(address)
                    }
                    refresh()
                }, main)
            }
            PairingList.Tap.DISCONNECT -> {
                open.remove(address)?.close()
                list.disconnected(address)
                Log.i(TAG, "the Bluetooth MIDI device $address is closed")
            }
            PairingList.Tap.NOTHING -> return
        }
        refresh()
    }

    /** Scans for the BLE MIDI service; every device found is listed. */
    @SuppressLint("MissingPermission") // show() asked for BLUETOOTH_SCAN before the list.
    private fun startScan() {
        if (scan != null) return
        val scanner = adapter?.bluetoothLeScanner ?: return
        val callback = object : ScanCallback() {
            override fun onScanResult(callbackType: Int, result: ScanResult) {
                main.post { found(result) }
            }

            override fun onBatchScanResults(results: MutableList<ScanResult>) {
                main.post { results.forEach(::found) }
            }

            override fun onScanFailed(errorCode: Int) {
                Log.w(TAG, "the Bluetooth MIDI scan failed: $errorCode")
                main.post {
                    scan = null
                    scanError = errorCode
                    refresh()
                }
            }
        }
        val filter = ScanFilter.Builder().setServiceUuid(ParcelUuid(MIDI_SERVICE)).build()
        val settings = ScanSettings.Builder().setScanMode(ScanSettings.SCAN_MODE_LOW_LATENCY).build()
        scanError = 0
        scan = callback
        scanner.startScan(listOf(filter), settings, callback)
    }

    /** Stops the scan, if one runs. */
    @SuppressLint("MissingPermission") // a scan was started only with BLUETOOTH_SCAN granted.
    private fun stopScan() {
        val callback = scan ?: return
        scan = null
        // With Bluetooth turned off meanwhile there is no scanner, and no scan left to stop.
        adapter?.bluetoothLeScanner?.stopScan(callback)
    }

    /** A device the scan saw: its advertised name, else the one Android knows it by. */
    @SuppressLint("MissingPermission") // BLUETOOTH_CONNECT, asked for before the scan.
    private fun found(result: ScanResult) {
        val name = result.scanRecord?.deviceName ?: result.device.name
        list.found(result.device.address, name)
        refresh()
    }

    /** Redraws the list and the line above it, if the dialog is up. */
    private fun refresh() {
        val adapter = rows ?: return
        adapter.clear()
        adapter.addAll(list.rows())
        val line = when {
            // Android allows 32 scanners for all apps together, and an app that never gives its
            // back fills them: no app can scan then, until Bluetooth is turned off and on again.
            scanError == ScanCallback.SCAN_FAILED_APPLICATION_REGISTRATION_FAILED ->
                activity.getString(R.string.bluetooth_midi_scan_full)
            scanError != 0 -> activity.getString(R.string.bluetooth_midi_scan_failed, scanError)
            list.rows().isNotEmpty() -> activity.getString(R.string.bluetooth_midi_hint)
            Build.VERSION.SDK_INT < Build.VERSION_CODES.S ->
                activity.getString(R.string.bluetooth_midi_looking) + " " +
                    activity.getString(R.string.bluetooth_midi_location)
            else -> activity.getString(R.string.bluetooth_midi_looking)
        }
        status?.text = line
    }

    private fun stateText(state: PairingList.State): Int = when (state) {
        PairingList.State.FOUND -> R.string.bluetooth_midi_found
        PairingList.State.CONNECTING -> R.string.bluetooth_midi_connecting
        PairingList.State.CONNECTED -> R.string.bluetooth_midi_connected
        PairingList.State.FAILED -> R.string.bluetooth_midi_failed
    }

    /** A dialog in the system's dark style, as the app is dark. */
    private fun builder() = AlertDialog.Builder(activity, android.R.style.Theme_DeviceDefault_Dialog_Alert)

    private fun dp(value: Int): Int = (value * activity.resources.displayMetrics.density).toInt()

    companion object {
        private const val TAG = "PianoMachine"

        /** The BLE MIDI service, from the MIDI Association's Bluetooth LE MIDI specification. */
        private val MIDI_SERVICE: UUID = UUID.fromString("03B80E5A-EDE8-4B33-A751-6CE34EC4C700")

        /** The permission request's code, beside the file browser's; SDL's own count from 0. */
        const val REQUEST_PERMISSIONS = 0x504E

        /** The request to turn Bluetooth on. */
        const val REQUEST_ENABLE = 0x504F

        /**
         * Whether this device can connect a Bluetooth MIDI keyboard at all: Bluetooth LE and
         * Android's MIDI. Rust asks once at the start, from its own thread, to decide whether the
         * Sound panel shows the row.
         */
        fun canPair(context: Context): Boolean {
            val features = context.packageManager
            return features.hasSystemFeature(PackageManager.FEATURE_BLUETOOTH_LE) &&
                features.hasSystemFeature(PackageManager.FEATURE_MIDI) &&
                context.getSystemService(BluetoothManager::class.java)?.adapter != null
        }

        /** What scanning and connecting need: Nearby devices from Android 12, Location before. */
        private fun permissions(): List<String> = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            listOf(Manifest.permission.BLUETOOTH_SCAN, Manifest.permission.BLUETOOTH_CONNECT)
        } else {
            listOf(Manifest.permission.ACCESS_FINE_LOCATION)
        }

        /** The Bluetooth device a MIDI device is, from its properties. */
        private fun bluetoothDevice(info: MidiDeviceInfo): BluetoothDevice? {
            val properties = info.properties
            return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                properties.getParcelable(MidiDeviceInfo.PROPERTY_BLUETOOTH_DEVICE, BluetoothDevice::class.java)
            } else {
                @Suppress("DEPRECATION")
                properties.getParcelable(MidiDeviceInfo.PROPERTY_BLUETOOTH_DEVICE)
            }
        }
    }
}
