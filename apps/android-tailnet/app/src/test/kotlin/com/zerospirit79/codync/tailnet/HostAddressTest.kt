package com.zerospirit79.codync.tailnet

import com.zerospirit79.codync.tailnet.core.HostAddress
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class HostAddressTest {
    @Test
    fun `a bare tailnet address keeps the default port`() {
        val target = HostAddress.parse("100.77.151.34", "").getOrThrow()
        assertEquals("100.77.151.34", target.host)
        assertEquals(19223, target.port)
    }

    @Test
    fun `a scheme, a port and a path are accepted`() {
        val target = HostAddress.parse("http://100.77.151.34:19223/api", "").getOrThrow()
        assertEquals("100.77.151.34", target.host)
        assertEquals(19223, target.port)
    }

    @Test
    fun `the port field wins when the address has none`() {
        val target = HostAddress.parse("codync-host", "19224").getOrThrow()
        assertEquals("codync-host", target.host)
        assertEquals(19224, target.port)
    }

    @Test
    fun `https is refused with an explanation`() {
        val error = HostAddress.parse("https://codync.example.ts.net", "").exceptionOrNull()
        assertTrue(error?.message?.contains("HTTPS") == true)
    }

    @Test
    fun `an empty address is refused`() {
        assertTrue(HostAddress.parse("  ", "").isFailure)
    }
}
