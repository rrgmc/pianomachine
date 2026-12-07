package com.rrgmc.pianomachine

import com.rrgmc.pianomachine.PairingList.State
import com.rrgmc.pianomachine.PairingList.Tap
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class PairingListTest {
    @Test
    fun aFoundDeviceIsListedUnderItsNameOrItsAddress() {
        val list = PairingList()
        list.found("AA", "Keys")
        list.found("BB", null)
        list.found("CC", "  ")
        assertEquals(listOf("BB", "CC", "Keys"), list.rows().map { it.name })
        assertTrue(list.rows().all { it.state == State.FOUND })
    }

    @Test
    fun seeingADeviceAgainKeepsItsStateAndTakesANewName() {
        val list = PairingList()
        list.found("AA", null)
        list.connecting("AA")
        list.found("AA", "Keys")
        list.found("AA", null)
        assertEquals(listOf(PairingList.Row("AA", "Keys", State.CONNECTING)), list.rows())
    }

    @Test
    fun aTapConnectsDisconnectsOrWaits() {
        val list = PairingList()
        list.found("AA", "Keys")
        assertEquals(Tap.CONNECT, list.tap("AA"))
        list.connecting("AA")
        assertEquals(Tap.NOTHING, list.tap("AA"))
        list.failed("AA")
        assertEquals(Tap.CONNECT, list.tap("AA"))
        list.connected("AA")
        assertEquals(Tap.DISCONNECT, list.tap("AA"))
        list.disconnected("AA")
        assertEquals(Tap.CONNECT, list.tap("AA"))
        assertEquals(Tap.NOTHING, list.tap("ZZ"))
    }

    @Test
    fun connectedDevicesComeFirstThenByName() {
        val list = PairingList()
        list.found("AA", "zither")
        list.found("BB", "Banjo")
        list.found("CC", "accordion")
        list.connected("AA")
        assertEquals(listOf("zither", "accordion", "Banjo"), list.rows().map { it.name })
        assertTrue(list.anyConnected())
        list.disconnected("AA")
        assertFalse(list.anyConnected())
    }

    @Test
    fun aDeviceConnectedBeforeItWasSeenIsListed() {
        val list = PairingList()
        list.connected("AA")
        assertEquals(listOf(PairingList.Row("AA", "AA", State.CONNECTED)), list.rows())
    }
}
