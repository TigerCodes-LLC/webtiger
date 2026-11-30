// A list of rules fetched for the core (081 §3.2), over real connections to a server in this
// process: what the fetch says of itself, which is nothing of anybody; what comes of it, in
// parts; what has not changed, and what fails; that no more is taken than was asked for; and
// that a server is followed only where the fetch may ask. And which addresses may be asked
// at all.
package com.tigercodes.webtiger.webview

import java.net.InetAddress
import java.net.ServerSocket
import java.util.concurrent.CopyOnWriteArrayList
import kotlin.concurrent.thread
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

private const val LIST = "! Title: The suite's list\n/kinds/picture\n##.box\n"

/** A site in this process, at 127.0.0.1: what each path answers, and what each request said of itself. */
private class ListSite {
    private val server = ServerSocket(0, 50, InetAddress.getByName("127.0.0.1"))
    val port: Int = server.localPort

    /** Each request, in order: its path, and its headers by their names in small letters. */
    val asked = CopyOnWriteArrayList<Pair<String, Map<String, String>>>()

    init {
        thread(isDaemon = true) {
            while (!server.isClosed) {
                val socket =
                    try {
                        server.accept()
                    } catch (_: java.io.IOException) {
                        break
                    }
                socket.use { connection ->
                    val reader = connection.getInputStream().bufferedReader()
                    val lines = generateSequence { reader.readLine() }.takeWhile { it.isNotEmpty() }.toList()
                    val path = lines.firstOrNull()?.split(' ')?.getOrNull(1).orEmpty()
                    val headers = lines.drop(1).associate { line -> line.substringBefore(':').trim().lowercase() to line.substringAfter(':').trim() }
                    asked.add(path to headers)
                    connection.getOutputStream().apply {
                        if (path == "/lists/dribbled") dribbled(this) else write(answer(path).toByteArray())
                        flush()
                    }
                }
            }
        }
    }

    private fun ok(body: String, more: String = ""): String =
        "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: ${body.toByteArray().size}\r\n${more}Connection: close\r\n\r\n$body"

    private fun sendsOn(to: String): String = "HTTP/1.1 302 Found\r\nLocation: $to\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"

    private fun answer(path: String): String =
        when (path) {
            "/lists/suite" -> ok(LIST, "ETag: \"suite-1\"\r\nLast-Modified: Sun, 29 Nov 2026 10:00:00 GMT\r\nSet-Cookie: list=seen; Path=/; Max-Age=3600\r\n")
            "/lists/unchanged" -> "HTTP/1.1 304 Not Modified\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            "/lists/moved" -> sendsOn("/lists/suite")
            "/lists/moved-twice" -> sendsOn("http://localhost:$port/lists/moved")
            "/lists/moved-away" -> sendsOn("http://lists.example.org/suite.txt")
            "/lists/round" -> sendsOn("/lists/round")
            "/lists/nowhere" -> "HTTP/1.1 302 Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            "/lists/empty" -> ok("")
            else -> "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        }

    /** The list, sent a few bytes at a time, with a moment between: as a slow server sends. */
    private fun dribbled(to: java.io.OutputStream) {
        val bytes = LIST.toByteArray()
        to.write("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: ${bytes.size}\r\nConnection: close\r\n\r\n".toByteArray())
        to.flush()
        for (piece in bytes.toList().chunked(10)) {
            to.write(piece.toByteArray())
            to.flush()
            Thread.sleep(15)
        }
    }

    fun url(path: String): String = "http://127.0.0.1:$port$path"

    fun close() = server.close()
}

class ListFetchTest {
    private val site = ListSite()

    @After
    fun close() = site.close()

    /** Fetches a path of the site, and gives what came of it, in order. */
    private fun fetched(
        path: String,
        etag: String = "",
        lastModified: String = "",
        most: Long = 16L * 1024 * 1024,
        partBytes: Int = ListFetch.PART_BYTES,
        reach: ListFetching = ListFetching.THIS_DEVICE,
        url: String = site.url(path),
    ): List<Came> {
        val came = ArrayList<Came>()
        ListFetch.run(url, etag, lastModified, most, reach, partBytes) { came.add(it) }
        return came
    }

    /** The body that parts make, put together. */
    private fun body(came: List<Came>): String = String(came.filterIsInstance<Came.Part>().fold(ByteArray(0)) { all, part -> all + part.bytes })

    private val end = Came.End("\"suite-1\"", "Sun, 29 Nov 2026 10:00:00 GMT")

    @Test
    fun aListArrivesInPartsAndEndsWithWhatTheAnswerSaidOfItself() {
        // Whole, in one part: it is shorter than a part may be.
        assertEquals(listOf(Came.Part(LIST.toByteArray()), end), fetched("/lists/suite"))
        // In parts of sixteen bytes: each just so long but the last, in order, and then its end.
        val came = fetched("/lists/suite", partBytes = 16)
        assertEquals(LIST, body(came))
        val parts = came.filterIsInstance<Came.Part>()
        assertEquals((LIST.toByteArray().size + 15) / 16, parts.size)
        assertTrue(parts.dropLast(1).all { it.bytes.size == 16 })
        assertTrue(parts.last().bytes.size in 1..16)
        assertEquals(end, came.last())
        assertEquals(parts.size + 1, came.size)
        // A list of nothing is its end, and no part.
        assertEquals(listOf(Came.End("", "")), fetched("/lists/empty"))
        // From a server that sends ten bytes at a time: the parts are as long as parts are,
        // and no longer, however the bytes came.
        val slow = fetched("/lists/dribbled", partBytes = 16)
        assertEquals(LIST, body(slow))
        val slowParts = slow.filterIsInstance<Came.Part>()
        assertTrue(slowParts.dropLast(1).all { it.bytes.size == 16 })
        assertTrue(slowParts.last().bytes.size in 1..16)
        assertTrue(slow.last() is Came.End)
    }

    @Test
    fun theFetchIsMadeAsNobodyAndAsksOnlyForWhatHasChanged() {
        fetched("/lists/suite")
        var said = site.asked.last().second
        // It says nothing of who asks, or where from; and with nothing known of an answer
        // before, it asks for the list whatever it is.
        for (header in listOf("cookie", "authorization", "referer", "origin", "if-none-match", "if-modified-since")) {
            assertFalse("the fetch sent $header", said.containsKey(header))
        }
        // It says whose fetch it is, and nothing of the device it is made on.
        assertEquals("WebTiger", said["user-agent"])
        // The answer set a cookie: the next fetch does not send it. And it asks only for what
        // has changed since the answer the core names.
        fetched("/lists/suite", etag = "\"suite-1\"", lastModified = "Sun, 29 Nov 2026 10:00:00 GMT")
        said = site.asked.last().second
        assertFalse("a cookie the answer set was kept, and sent", said.containsKey("cookie"))
        assertEquals("\"suite-1\"", said["if-none-match"])
        assertEquals("Sun, 29 Nov 2026 10:00:00 GMT", said["if-modified-since"])
        assertEquals(2, site.asked.size)
    }

    @Test
    fun whatHasNotChangedAndWhatFailsIsSaidOnceAndLast() {
        assertEquals(listOf(Came.NotChanged), fetched("/lists/unchanged", etag = "\"suite-1\""))
        // A page that is not there; and nobody listening, at a port of this device nothing has.
        assertEquals(listOf(Came.Failed("fetch.status")), fetched("/lists/no-such-list"))
        val free = ServerSocket(0).use { it.localPort }
        assertEquals(listOf(Came.Failed("fetch.unreachable")), fetched("", url = "http://127.0.0.1:$free/list.txt"))
        // More than the core said it would take: nothing of it is an end. Just as much is.
        val bytes = LIST.toByteArray().size.toLong()
        val long = fetched("/lists/suite", most = bytes - 1)
        assertEquals(Came.Failed("fetch.too_long"), long.last())
        assertTrue(long.none { it is Came.End })
        assertEquals(listOf(Came.Part(LIST.toByteArray()), end), fetched("/lists/suite", most = bytes))
        // In parts, what came before it was too long was said, and then that it was.
        val inParts = fetched("/lists/suite", most = 40, partBytes = 16)
        assertEquals(2, inParts.filterIsInstance<Came.Part>().size)
        assertEquals(Came.Failed("fetch.too_long"), inParts.last())
    }

    @Test
    fun aFetchFollowsAServerOnlyWhereItMayAsk() {
        // A list that has moved within the site is followed to; and one that moved to this
        // device by its other name, and from there again.
        assertEquals(listOf(Came.Part(LIST.toByteArray()), end), fetched("/lists/moved"))
        assertEquals(listOf("/lists/moved", "/lists/suite"), site.asked.map { it.first })
        assertEquals(listOf(Came.Part(LIST.toByteArray()), end), fetched("/lists/moved-twice"))
        // One that has moved to an address in the clear, elsewhere, is not: the fetch ends
        // there, and says why. That address is asked nothing: it is not this device's.
        assertEquals(listOf(Came.Failed("fetch.not_secure")), fetched("/lists/moved-away"))
        // Sent on to nowhere, and round and round: neither is a list.
        assertEquals(listOf(Came.Failed("fetch.status")), fetched("/lists/nowhere"))
        val before = site.asked.size
        assertEquals(listOf(Came.Failed("fetch.status")), fetched("/lists/round"))
        assertEquals("followed five times, and no more", ListFetch.MOST_HOPS + 1, site.asked.size - before)
        // An address that may not be asked is not asked at all.
        val asked = site.asked.size
        assertEquals(listOf(Came.Failed("fetch.not_secure")), fetched("/lists/suite", reach = ListFetching.NEVER))
        assertEquals(asked, site.asked.size)
    }

    @Test
    fun onlyASecureAddressOrThisDevicesMayBeAsked() {
        val own = listOf("http://127.0.0.1:8080/a.txt", "http://localhost/a.txt", "https://localhost:8443/a.txt", "http://[::1]:8080/a.txt", "http://127.5.6.7/a.txt", "http://lists.localhost/a.txt")
        val secure = listOf("https://lists.example.org/a.txt", "HTTPS://LISTS.EXAMPLE.ORG/a.txt")
        val clear =
            listOf(
                "http://lists.example.org/a.txt", "http://127.0.0.1.example.org/a.txt", "http://128.0.0.1/a.txt", "http://127.0.0.256/a.txt",
                "http://localhost.example.org/a.txt", "http://notlocalhost/a.txt", "http://not-localhost.example.org/a.txt",
            )
        val none =
            listOf(
                "", "not an address", "ftp://127.0.0.1/a.txt", "file:///etc/hosts", "javascript:alert(1)", "about:blank",
                "https://ada:secret@lists.example.org/a.txt", "http://ada@127.0.0.1/a.txt", "https:///a.txt",
            )
        for (url in own) {
            assertTrue(url, ListFetch.allows(url, ListFetching.THIS_DEVICE))
            assertTrue(url, ListFetch.allows(url, ListFetching.WEB))
        }
        for (url in secure) {
            assertFalse(url, ListFetch.allows(url, ListFetching.THIS_DEVICE))
            assertTrue(url, ListFetch.allows(url, ListFetching.WEB))
        }
        for (url in clear + none) {
            assertFalse(url, ListFetch.allows(url, ListFetching.THIS_DEVICE))
            assertFalse(url, ListFetch.allows(url, ListFetching.WEB))
        }
        for (url in own + secure + clear + none) assertFalse(url, ListFetch.allows(url, ListFetching.NEVER))
    }
}
