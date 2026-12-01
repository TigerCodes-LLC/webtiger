// The suite's own site, on a device: closed while a slow page waits to be sent, it ends
// quietly. A test that begins a slow load and leaves it for another ends with that load still
// under way; the wait was then interrupted by the site's closing, the interruption was thrown
// on by a thread nobody watches, and the whole run of the suite ended with the process.
package com.tigercodes.webtiger

import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import java.net.Socket

@RunWith(AndroidJUnit4::class)
internal class TestSiteTest {
    @Test
    fun aSiteClosedWhileASlowPageWaitsEndsQuietly() {
        val site = TestSite()
        Socket("127.0.0.1", site.port).use { asking ->
            asking.soTimeout = 10_000
            asking.getOutputStream().apply {
                write("GET /slow HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n".toByteArray(Charsets.ISO_8859_1))
                flush()
            }
            // The site has the request, and is waiting out the page's three seconds.
            val asked = System.nanoTime()
            while ("/slow" !in site.requests && System.nanoTime() - asked < 5_000_000_000) Thread.sleep(10)
            assertTrue("the site was asked for the slow page", "/slow" in site.requests)
            site.close()
            // Nothing is sent: the connection ends. And this test, and the ones after it,
            // are still running to say so.
            assertEquals("the connection is closed with nothing sent", -1, asking.getInputStream().read())
            assertTrue("well before the page's delay was up", System.nanoTime() - asked < 2_500_000_000)
        }
    }
}
