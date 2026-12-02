package com.zerospirit79.codync.tailnet

import com.zerospirit79.codync.tailnet.core.Connection
import com.zerospirit79.codync.tailnet.core.EventReducer
import com.zerospirit79.codync.tailnet.core.UiState
import com.zerospirit79.codync.tailnet.core.wireJson
import kotlinx.serialization.json.jsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class EventReducerTest {
    private fun event(json: String) = wireJson.parseToJsonElement(json).jsonObject

    @Test
    fun `a bot event fills the roster`() {
        val state = EventReducer.apply(UiState(), event("""{"type":"bot","rev":43,"bot":{"id":"b1","name":"Miki","status":"working","lastMessage":"Привет","unread":2,"position":0,"rev":43}}"""))
        assertEquals(1, state.bots.size)
        assertEquals("Miki", state.bots[0].name)
        assertEquals("working", state.bots[0].status)
        assertEquals(2, state.bots[0].unread)
        assertEquals(43, state.rev)
    }

    @Test
    fun `messages merge by id and sort by sequence`() {
        var state = UiState()
        state = EventReducer.apply(state, event("""{"type":"entry","rev":10,"entry":{"id":"a","seq":2,"botId":"b1","kind":"agent","data":{"text":"второй","final":true},"createdAt":20}}"""))
        state = EventReducer.apply(state, event("""{"type":"entry","rev":9,"entry":{"id":"b","seq":1,"botId":"b1","kind":"user","data":{"text":"первый"},"createdAt":10}}"""))
        state = EventReducer.apply(state, event("""{"type":"entry","rev":11,"entry":{"id":"a","seq":2,"botId":"b1","kind":"agent","data":{"text":"второй, дополнен","final":true},"createdAt":20}}"""))
        val messages = state.messages["b1"].orEmpty()
        assertEquals(listOf("первый", "второй, дополнен"), messages.map { it.text })
        assertEquals(11, state.rev)
    }

    @Test
    fun `a streaming agent answer is not final`() {
        val state = EventReducer.apply(UiState(), event("""{"type":"entry","rev":5,"entry":{"id":"a","seq":1,"botId":"b1","kind":"agent","data":{"text":"пишет","final":false},"createdAt":10}}"""))
        assertTrue(!state.messages["b1"]!!.single().final)
    }

    @Test
    fun `resync clears the local copy`() {
        var state = UiState(bots = listOf(EventReducer.bot(event("""{"id":"b1","name":"Miki"}"""))), rev = 99)
        state = EventReducer.apply(state, event("""{"type":"resync"}"""))
        assertTrue(state.bots.isEmpty())
        assertTrue(state.messages.isEmpty())
        assertEquals(0, state.rev)
        assertEquals(Connection.Disconnected, state.connection)
    }
}
