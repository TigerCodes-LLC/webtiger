// A list of rules a person added to Guard, fetched for the core (081 §3.2). The core does no
// networking: it asks its shell for an address, and is told what came of it. The adapter
// fetches, and decides nothing: which lists there are, when each is asked for and what its
// text is taken for are the core's.
//
// The fetch is made as nobody. No cookie is sent and none is kept (it is not the WebView's
// fetch, and has none of a login set's), there is no login to offer, nothing is cached, and no
// address is said to have referred it. A server that sends it on is followed by hand, and
// only to an address it might have been asked for: a secure one, or this device's. What comes
// back is handed on as it comes, in parts no longer than a message of the contract carries,
// and the fetch takes no more than the core said it would.
package com.tigercodes.webtiger.webview

import java.io.IOException
import java.net.HttpURLConnection
import java.net.URI
import java.net.URISyntaxException
import java.net.URL

/** Whether a list is fetched when the core asks for one, and from where. */
enum class ListFetching {
    /** Nothing is fetched. */
    NEVER,

    /** Only from this device: `localhost`, a loopback address. For a suite, whose site is in its own process. */
    THIS_DEVICE,

    /** From this device, and from anywhere over `https`. */
    WEB,
}

/** What came of a fetch, as it comes: parts of the body and then its end; or one of the other two. */
internal sealed interface Came {
    /** Some of the body. (Compared by what it holds, for a test.) */
    class Part(val bytes: ByteArray) : Came {
        override fun equals(other: Any?): Boolean = other is Part && bytes.contentEquals(other.bytes)

        override fun hashCode(): Int = bytes.contentHashCode()
    }

    /** The body is whole: with what the answer said of itself, for asking next time only for what has changed. */
    data class End(val etag: String, val lastModified: String) : Came

    /** What is there is what the core has. */
    data object NotChanged : Came

    /** The code it failed by. */
    data class Failed(val code: String) : Came
}

internal object ListFetch {
    /** The longest part of a body that is handed on at once: well within what a message of the contract carries. */
    const val PART_BYTES = 512 * 1024

    /** How many times a server may send the fetch on. */
    const val MOST_HOPS = 5

    /** What the fetch says it is. */
    const val AGENT = "WebTiger"

    /** How long a server is waited for to answer, and then to say anything more. */
    private const val CONNECT_MS = 20_000
    private const val READ_MS = 60_000

    /**
     * Whether an address may be asked: one of this device always, any other only over `https`
     * and only by an engine that may reach the web. Never one that names somebody: a fetch
     * has no login.
     */
    fun allows(url: String, reach: ListFetching): Boolean {
        val address =
            try {
                URI(url)
            } catch (_: URISyntaxException) {
                return false
            }
        val scheme = address.scheme?.lowercase() ?: return false
        val host = address.host?.lowercase()?.removeSurrounding("[", "]")?.takeIf { it.isNotEmpty() } ?: return false
        if (address.userInfo != null) return false
        val own = host == "localhost" || host.endsWith(".localhost") || host == "::1" || isLoopback(host)
        return when (reach) {
            ListFetching.NEVER -> false
            ListFetching.THIS_DEVICE -> own && (scheme == "http" || scheme == "https")
            ListFetching.WEB -> scheme == "https" || (own && scheme == "http")
        }
    }

    /** Whether a host is written as an address that never leaves this device: 127 and three more numbers. */
    private fun isLoopback(host: String): Boolean {
        val parts = host.split('.')
        return parts.size == 4 && parts[0] == "127" && parts.all { part -> part.toIntOrNull()?.let { it in 0..255 } == true }
    }

    /**
     * Fetches, on the thread it is called on, and says what came of it, in order: the parts
     * of the body and then its end; or that what is there has not changed; or the code it
     * failed by. Whatever happens it says one of the three, once, last.
     */
    fun run(
        url: String,
        etag: String,
        lastModified: String,
        mostBytes: Long,
        reach: ListFetching,
        partBytes: Int = PART_BYTES,
        says: (Came) -> Unit,
    ) {
        var at = url
        repeat(MOST_HOPS + 1) {
            if (!allows(at, reach)) return says(Came.Failed("fetch.not_secure"))
            val connection =
                try {
                    URL(at).openConnection() as? HttpURLConnection
                } catch (_: IOException) {
                    null
                } ?: return says(Came.Failed("fetch.unreachable"))
            try {
                // Followed by hand: a server sends the fetch on only to where it may ask.
                connection.instanceFollowRedirects = false
                connection.useCaches = false
                connection.connectTimeout = CONNECT_MS
                connection.readTimeout = READ_MS
                connection.setRequestProperty("Accept", "text/plain, */*;q=0.5")
                // It says whose fetch it is, and nothing of the device: what the system would
                // say by itself names the device's model and its system's build (081 D10).
                connection.setRequestProperty("User-Agent", AGENT)
                // Only what has changed since the answer the core names is asked for.
                if (etag.isNotEmpty()) connection.setRequestProperty("If-None-Match", etag)
                if (lastModified.isNotEmpty()) connection.setRequestProperty("If-Modified-Since", lastModified)
                val status = connection.responseCode
                when {
                    status == HttpURLConnection.HTTP_NOT_MODIFIED -> return says(Came.NotChanged)
                    status in 300..399 -> {
                        at = connection.getHeaderField("Location")?.let { resolved(at, it) } ?: return says(Came.Failed("fetch.status"))
                    }
                    status in 200..299 -> return says(body(connection, mostBytes, partBytes, says))
                    else -> return says(Came.Failed("fetch.status"))
                }
            } catch (_: IOException) {
                return says(Came.Failed("fetch.unreachable"))
            } catch (_: RuntimeException) {
                return says(Came.Failed("fetch.unreachable"))
            } finally {
                connection.disconnect()
            }
        }
        // Sent on more often than anybody is followed.
        says(Came.Failed("fetch.status"))
    }

    /** Reads an answer's body, saying each part as it is full; and gives what is to be said last. */
    private fun body(connection: HttpURLConnection, mostBytes: Long, partBytes: Int, says: (Came) -> Unit): Came {
        var taken = 0L
        var part = ByteArray(0)
        val read = ByteArray(minOf(partBytes, 64 * 1024).coerceAtLeast(1))
        connection.inputStream.use { stream ->
            while (true) {
                // No more than fills the part in hand.
                val count = stream.read(read, 0, minOf(read.size, partBytes - part.size))
                if (count < 0) break
                taken += count
                if (taken > mostBytes) return Came.Failed("fetch.too_long")
                part += read.copyOf(count)
                if (part.size >= partBytes) {
                    says(Came.Part(part))
                    part = ByteArray(0)
                }
            }
        }
        if (part.isNotEmpty()) says(Came.Part(part))
        return Came.End(connection.getHeaderField("ETag").orEmpty(), connection.getHeaderField("Last-Modified").orEmpty())
    }
}
