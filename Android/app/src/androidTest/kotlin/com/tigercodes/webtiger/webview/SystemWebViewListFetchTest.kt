// The adapter suite's System WebView run, for a list of rules fetched for the core (081 §3.2):
// the engine begins the fetch the core asks for, over the device's own connections, and sends
// the core what came of it, in order. Here the core's part is played by the test, which sees
// what it was sent. The fetch is made as nobody: it sends no cookie, though the site set one
// in a page of the same device a moment before; it follows a server only where it may ask;
// and an engine that is not let fetch, or an address it may not ask, begins nothing.
//
// Every fetch here is of the test's own site, in the test's own process.
package com.tigercodes.webtiger.webview

import androidx.test.ext.junit.runners.AndroidJUnit4
import com.tigercodes.webtiger.TestSitePages
import com.tigercodes.webtiger.TestSitePiece
import com.tigercodes.webtiger.core.v1.Fetch
import com.tigercodes.webtiger.core.v1.Fetched
import com.tigercodes.webtiger.core.v1.FetchedEnd
import com.tigercodes.webtiger.core.v1.HostRequest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
internal class SystemWebViewListFetchTest : AdapterTestCase() {
    /** The list of the suite's own, as the site serves it. */
    private val suitesList: String =
        TestSitePages.all
            .first { it.path == "/lists/suite" }
            .body
            .joinToString("") { piece -> (piece as? TestSitePiece.Text)?.text.orEmpty() }

    private fun asking(path: String, id: Long = 7, etag: String = "", url: String = site.url(path)) =
        HostRequest(fetch = Fetch(fetch_id = id, url = url, etag = etag, most_bytes = 16L * 1024 * 1024))

    /** What the core was sent of a fetch, once it has ended: its last is no part. */
    private fun sent(id: Long = 7): List<Fetched> {
        fun all() = core.requests.mapNotNull { it.fetched }.filter { it.fetch_id == id }
        repeat(1500) {
            if (all().lastOrNull()?.let { it.part == null } == true) return all()
            Thread.sleep(20)
        }
        return all()
    }

    private fun code(of: HostRequest): String = answer(of).error?.code ?: "begun"

    @Test
    fun theEngineFetchesAListAsNobodyAndSendsTheCoreWhatCameOfItInOrder() {
        onMain { engine.listFetching = ListFetching.THIS_DEVICE }
        // A page of the same device is shown first, in a web view, where the site sets a
        // cookie: the fetch is not the WebView's, and has none of it.
        create(1, newLoginSet())
        load(1, site.url("/set?v=ada"))
        await(1, "the page that sets a cookie") { finished(it) }

        assertEquals("begun", code(asking("/lists/suite")))
        val came = sent()
        // The parts make the list, and its end is last, with what the answer said of itself.
        val body = came.mapNotNull { it.part }.fold(ByteArray(0)) { all, part -> all + part.toByteArray() }
        assertEquals(suitesList, String(body))
        assertEquals(FetchedEnd(etag = "\"suite-1\"", last_modified = "Sun, 29 Nov 2026 10:00:00 GMT"), came.last().end)
        assertEquals(2, came.size)
        // What the fetch said of itself: nothing of who asks, or where from.
        val said = site.headers("/lists/suite").last()
        for (header in listOf("cookie", "authorization", "referer", "origin", "if-none-match", "if-modified-since")) {
            assertNull("the fetch sent $header", said[header])
        }
        // It says whose fetch it is, and nothing of the device it is made on.
        assertEquals("WebTiger", said["user-agent"])

        // Asked again with what the answer said of itself: the site is told, and the cookie
        // the answer set is not sent.
        assertEquals("begun", code(asking("/lists/suite", id = 8, etag = "\"suite-1\"")))
        assertNotNull(sent(8).last().end)
        val again = site.headers("/lists/suite").last()
        assertEquals("\"suite-1\"", again["if-none-match"])
        assertNull("a cookie the answer set was kept, and sent", again["cookie"])
    }

    @Test
    fun whatHasNotChangedAndWhatFailsIsSentOnceAndAServerIsFollowedOnlyWhereTheFetchMayAsk() {
        onMain { engine.listFetching = ListFetching.THIS_DEVICE }
        // Not changed.
        assertEquals("begun", code(asking("/lists/unchanged", id = 1, etag = "\"suite-1\"")))
        assertEquals(listOf(Fetched(fetch_id = 1, not_changed = true)), sent(1))
        // A page that is not there.
        assertEquals("begun", code(asking("/lists/no-such-list", id = 2)))
        assertEquals(listOf(Fetched(fetch_id = 2, failed = "fetch.status")), sent(2))
        // A list that has moved within the site is followed to.
        assertEquals("begun", code(asking("/lists/moved", id = 3)))
        val moved = sent(3)
        assertEquals(suitesList, String(moved.mapNotNull { it.part }.fold(ByteArray(0)) { all, part -> all + part.toByteArray() }))
        assertNotNull(moved.last().end)
        // One that has moved to an address in the clear, elsewhere, is not: the fetch ends
        // there, and says why. That address is asked nothing: it is not this device's.
        assertEquals("begun", code(asking("/lists/moved-away", id = 4)))
        assertEquals(listOf(Fetched(fetch_id = 4, failed = "fetch.not_secure")), sent(4))
        // What is no text is handed on as it is: what it is taken for is the core's to say.
        assertEquals("begun", code(asking("/lists/not-text", id = 5)))
        val bytes = sent(5)
        assertEquals(6, bytes.mapNotNull { it.part }.sumOf { it.size })
        assertNotNull(bytes.last().end)
    }

    @Test
    fun anEngineNotLetFetchBeginsNoneAndAnAddressItMayNotAskIsNotAsked() {
        val before = site.requests.size
        // An engine nobody made otherwise fetches nothing.
        assertEquals(ListFetching.NEVER, onMain { engine.listFetching })
        assertEquals("fetch.unavailable", code(asking("/lists/suite")))
        // Let ask this device, it asks no other, in the clear or not; nor an address that
        // names somebody; nor what is no address.
        onMain { engine.listFetching = ListFetching.THIS_DEVICE }
        for (url in listOf("https://lists.example.org/list.txt", "http://lists.example.org/list.txt", "http://ada:secret@127.0.0.1:${site.port}/lists/suite", "not an address", "")) {
            assertEquals(url, "fetch.not_allowed", code(asking("/lists/suite", url = url)))
        }
        // And one let ask the web asks nothing in the clear but this device.
        onMain { engine.listFetching = ListFetching.WEB }
        assertEquals("fetch.not_allowed", code(asking("/lists/suite", url = "http://lists.example.org/list.txt")))
        Thread.sleep(300)
        assertEquals("nothing was asked of anybody", before, site.requests.size)
        assertTrue("and the core was sent nothing", core.requests.none { it.fetched != null })
    }
}
