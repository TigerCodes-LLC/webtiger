// The adapter suite's System WebView run, for the frame a link is in (073). A link opened in
// a tab of its own is held, by the core, against the document that has it; the WebView names
// a pressed link's address and not its frame, so the adapter learns the frame from a script
// of its own, and whose document that is from the WebView.
//
// The first test says what the WebView does by itself with a link in a frame that is touched,
// so that a WebView that changed would be noticed: it is what the design stands on. The rest
// hold the adapter to it. The test site answers by two names, 127.0.0.1 and localhost: two
// sites, to an engine.
package com.tigercodes.webtiger.webview

import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import java.util.concurrent.CopyOnWriteArrayList

@RunWith(AndroidJUnit4::class)
internal class SystemWebViewFramedLinkTest : AdapterTestCase() {
    /** The long presses that the engine told of, in order: the web view, and what was pressed. */
    private val pressed = CopyOnWriteArrayList<Pair<Long, Pressed>>()

    /** The site by its other name: another site, to an engine. */
    private val other get() = "http://localhost:${site.port}"

    /** The site, as an engine says whose a document is. */
    private val own get() = site.url("/").trimEnd('/')

    private fun arrivals(): Int = site.requests.count { it == "/arrived" }

    /** What the last request for `/arrived` said of itself. */
    private fun arrival(): Map<String, String> = site.headers("/arrived").lastOrNull().orEmpty()

    /** A web view at a page that holds a frame, once the frame has said its link is ready. */
    private fun holding(id: Long, set: String, url: String) {
        create(id, set)
        load(id, url)
        await(id, "the page and its frame to load") { finished(it) && hasTitle("Holds a link, ready")(it) }
    }

    /** Touches the link that fills a web view's frame, and waits for the page it leads to. Its title. */
    private fun followFramed(id: Long): String {
        val before = arrivals()
        tap(id, "frame")
        // The page says in its title what it came with. A page that has only just committed
        // has none yet.
        await(id, "the frame's link to be followed") { arrivals() > before && finished(it, times = 2) && lastTitle(id).startsWith("strict=") }
        return lastTitle(id)
    }

    private fun awaitPressed(count: Int) {
        await(1, "a long press to be told of; told: $pressed") { pressed.size >= count }
    }

    /**
     * Why 073 is, and why it is no finer: a link in another site's frame, touched, takes the
     * page to the page's own site without the cookie that site keeps for visits begun at
     * itself. And the WebView goes by the frame's document alone: the site's own frame, in
     * another site's page, sends its link with that cookie. (WebKit asks about the page too,
     * and sends that one without: WebKitFramedLinkTests.)
     */
    @Test
    fun aLinkInAFrameIsSentAsTheFramesDocumentsAndNotAsThePages() {
        val set = newLoginSet()
        create(1, set)
        load(1, site.url("/keep-kinds?v=ada"))
        await(1, "the site to keep its cookies") { finished(it) && hasTitle("Kept kinds")(it) }

        // Another site's frame in the site's own page: its link leads to the page's site.
        holding(2, set, site.url("/holds-a-link"))
        assertEquals(AS_SENT, followFramed(2))
        assertEquals("cross-site", arrival()["sec-fetch-site"])
        assertEquals("the frame's site, and no more of its address", "$other/", arrival()["referer"])

        // The site's own frame in another site's page.
        holding(3, set, "$other/holds-a-link?at=127.0.0.1")
        assertEquals(AS_ITSELF, followFramed(3))
        assertEquals("same-origin", arrival()["sec-fetch-site"])

        // And all of one site.
        holding(4, set, site.url("/holds-a-link?at=127.0.0.1"))
        assertEquals(AS_ITSELF, followFramed(4))
        assertEquals("same-origin", arrival()["sec-fetch-site"])
    }

    /**
     * A long press is told with whose document has the link: the page's own, or a frame's,
     * by the origin the WebView gives for it. And what is then asked for in a tab says so to
     * the core.
     */
    @Test
    fun aLongPressIsToldWithWhoseDocumentHasTheLink() {
        onMain { engine.onPressed = { webView, what -> pressed.add(webView to what) } }
        holding(1, newLoginSet(), site.url("/holds-a-link"))

        longPress(1, "own")
        awaitPressed(1)
        assertEquals(1L to Pressed(link = site.url("/arrived"), document = InDocument(own, framed = false)), pressed[0])

        // The frame is another site's; its link leads to the very address the page's own does.
        longPress(1, "frame")
        awaitPressed(2)
        assertEquals(1L to Pressed(link = site.url("/arrived"), document = InDocument(other, framed = true)), pressed[1])

        // Each, chosen from the menu, is reported with what the engine said of it.
        for ((webView, what) in pressed.toList()) {
            onMain { engine.openLink(webView, what.link, background = true, document = what.document) }
        }
        val asked = reports(1).mapNotNull { it.link_open_requested }
        assertEquals(listOf(site.url("/arrived"), site.url("/arrived")), asked.map { it.url })
        assertEquals(listOf(own, other), asked.map { it.from })
        assertEquals(listOf(false, true), asked.map { it.framed })
        // The presses were the menu's: the page is where it was.
        assertEquals(listOf(site.url("/holds-a-link")), addresses(1))
    }

    /**
     * A frame whose page keeps the adapter's script from learning what was touched has
     * nothing said of its link: it is nobody's. What the page said a moment before of its own
     * link, to the very same address, does not stand in for the frame's silence.
     */
    @Test
    fun aFrameThatKeepsTheScriptFromSpeakingHasNothingSaidOfItsLink() {
        onMain { engine.onPressed = { webView, what -> pressed.add(webView to what) } }
        holding(1, newLoginSet(), site.url("/holds-a-link?quiet=1"))

        longPress(1, "own")
        awaitPressed(1)
        assertEquals(1L to Pressed(link = site.url("/arrived"), document = InDocument(own, framed = false)), pressed[0])

        longPress(1, "frame")
        awaitPressed(2)
        assertEquals("the same address, and nobody's", 1L to Pressed(link = site.url("/arrived")), pressed[1])
    }

    /** The ear is the adapter's script's alone: a page's own scripts find nothing by its name. */
    @Test
    fun aPageCannotSpeakInTheAdaptersName() {
        holding(1, newLoginSet(), site.url("/holds-a-link"))

        assertEquals("\"undefined\"", run(1, "return typeof window.${PressedIn.NAME}"))
        assertEquals("\"undefined\"", run(1, "return typeof ${PressedIn.NAME}"))
    }

    private companion object {
        /** What `/arrived` says of a visit that came with every cookie `/keep-kinds?v=ada` set. */
        const val AS_ITSELF = "strict=ada lax=ada plain=ada"

        /** What it says of a visit another site sent: without the cookie the site keeps for visits begun at itself. */
        const val AS_SENT = "strict=none lax=ada plain=ada"
    }
}
