package com.rrgmc.pianomachine

/**
 * The Bluetooth MIDI devices the pairing dialog lists, and what a tap on each does: the part of
 * [BluetoothMidi] with no Android in it, so a unit test reads it.
 *
 * A device is listed once it is found advertising the MIDI service, and **stays listed while it is
 * connected**, since a BLE MIDI device stops advertising once something connects to it. Connected
 * devices come first, then the rest by name.
 */
class PairingList {
    /** Where a listed device stands. */
    enum class State {
        /** Advertising, not connected: a tap connects. */
        FOUND,

        /** Asked to connect, no answer yet: a tap does nothing. */
        CONNECTING,

        /** Open, so it shows under MIDI out and in: a tap disconnects. */
        CONNECTED,

        /** The last try failed: a tap tries again. */
        FAILED,
    }

    /** What a tap on a row asks [BluetoothMidi] to do. */
    enum class Tap { CONNECT, DISCONNECT, NOTHING }

    /** A row: the device's address, which identifies it, the name to show, and its state. */
    data class Row(val address: String, val name: String, val state: State)

    private val rows = linkedMapOf<String, Row>()

    /**
     * A device seen advertising. A name it did not give is its address. Seeing it again keeps its
     * state and takes a name it now gives.
     */
    fun found(address: String, name: String?) {
        val shown = name?.takeIf { it.isNotBlank() }
        val known = rows[address]
        rows[address] = when {
            known == null -> Row(address, shown ?: address, State.FOUND)
            shown != null -> known.copy(name = shown)
            else -> known
        }
    }

    /** A connection asked for. */
    fun connecting(address: String) = set(address, State.CONNECTING)

    /** A connection open. */
    fun connected(address: String) = set(address, State.CONNECTED)

    /** A connection that could not be opened. */
    fun failed(address: String) = set(address, State.FAILED)

    /** A connection closed, by a tap or by the device: listed again as found. */
    fun disconnected(address: String) = set(address, State.FOUND)

    /** What a tap on the row of `address` does. */
    fun tap(address: String): Tap = when (rows[address]?.state) {
        State.FOUND, State.FAILED -> Tap.CONNECT
        State.CONNECTED -> Tap.DISCONNECT
        State.CONNECTING, null -> Tap.NOTHING
    }

    /** Whether any device is connected. */
    fun anyConnected(): Boolean = rows.values.any { it.state == State.CONNECTED }

    /** The rows as listed: connected first, then by name ignoring case, then by address. */
    fun rows(): List<Row> = rows.values.sortedWith(
        compareBy<Row> { it.state != State.CONNECTED }
            .thenBy(String.CASE_INSENSITIVE_ORDER) { it.name }
            .thenBy { it.address },
    )

    /** Changes the state of a listed device; a device never listed is listed under its address. */
    private fun set(address: String, state: State) {
        rows[address] = (rows[address] ?: Row(address, address, state)).copy(state = state)
    }
}
