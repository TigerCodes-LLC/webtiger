// The adapter suite's System WebView run, for a pressed link, cleaned (074). A link somebody
// presses, which takes the page to another site with a tail that follows the click, arrives
// without it: the adapter's script hears the click, the core says where the link is to lead
// instead, and the WebView follows the link as the link it is.
//
// The first test says what the WebView does by itself where an app is asked about a
// navigation, so that a WebView that changed would be noticed: it is why the link is put
// right at the click, and not there. The rest hold the adapter to it, with a core whose
// answers the test scripts. The test site answers by two names, 127.0.0.1 and localhost: two
// sites, to an engine.
package com.tigercodes.webtiger.webview

import android.webkit.WebResourceRequest
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.test.ext.junit.runners.AndroidJUnit4
import com.tigercodes.webtiger.core.LinkAsked
import com.tigercodes.webtiger.core.v1.NavigationCommand
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import java.util.concurrent.CopyOnWriteArrayList

@RunWith(AndroidJUnit4::class)
internal class SystemWebViewPressedLinkTest : AdapterTestCase() {
    /** The site by its other name: another site, to an engine. */
    private val other get() = "http://localhost:${site.port}"

    /** Where the page's links to another site lead, as the page wrote them; and without what follows a click. */
    private val tailed get() = "$other/reached?utm_source=news&id=7"
    private val clean get() = "$other/reached?id=7"

    private fun arrivals(): Int = site.requests.count { it == "/reached" }

    /** What the last request for `/reached` said of itself. */
    private fun arrival(): Map<String, String> = site.headers("/reached").lastOrNull().orEmpty()

    /** A login set whose other site has kept a cookie of each kind. */
    private fun aSiteThatKnowsAda(): String {
        val set = newLoginSet()
        create(1, set)
        load(1, "$other/keep-kinds?v=ada")
        await(1, "the site to keep its cookies") { finished(it) && hasTitle("Kept kinds")(it) }
        return set
    }

    /** A web view at the page of links with tails (or another page), loaded as the person's own. */
    private fun show(id: Long, set: String, path: String = "/tailed-links", title: String = "Links with tails") {
        create(id, set)
        load(id, site.url(path))
        await(id, "the page to load") { finished(it) && hasTitle(title)(it) }
    }

    /** Waits for a web view to be at a page of `/reached`, and for the page's title, which says what it was asked for with. */
    private fun reached(id: Long, before: Int): String {
        await(id, "the link's page") { arrivals() > before && lastTitle(id).startsWith("tail=") }
        return lastTitle(id)
    }

    /**
     * Why the link is put right at the click (074 §3.1). Where an app is asked about a
     * navigation, the WebView says that a person did it, of a link, of a form and of a
     * script's own doing alike; it says nothing of what the navigation was to carry; and it
     * has already asked the page whether it may be left.
     */
    @Test
    fun whatTheWebViewSaysOfANavigationWhereAnAppIsAsked() {
        val set = aSiteThatKnowsAda()
        var id = 10L
        for (element in listOf("away", "quiet", "sent", "submit")) {
            show(id, set)
            val view = checkNotNull(webView(id))
            val seen = CopyOnWriteArrayList<String>()
            onMain {
                view.webViewClient =
                    object : WebViewClient() {
                        override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                            seen.add("gesture=${request.hasGesture()} redirect=${request.isRedirect} top=${request.isForMainFrame} headers=${request.requestHeaders.orEmpty().keys.sorted()}")
                            return true
                        }
                    }
            }
            tap(id, element)
            repeat(300) { if (seen.isEmpty()) Thread.sleep(20) }
            Thread.sleep(300)
            assertEquals(element, listOf("gesture=true redirect=false top=true headers=[]"), seen.toList())
            // Refused there, the navigation had already asked the page whether it may be
            // left: the page says so in its title.
            assertEquals(element, "Links with tails, asked to leave 1", onMain { view.title })
            id += 1
        }
        assertEquals("the site was asked for none of them", 0, arrivals())
    }

    /**
     * A pressed link the core says is to lead elsewhere arrives there, as the click it is:
     * with the cookies a visit from another site may carry, saying it came from the page's
     * site, with the page behind it. The site is never asked for the address with its tail,
     * and nothing is said to have failed.
     */
    @Test
    fun aPressedLinkTheCoreCleansArrivesAtItsCleanAddressAsTheClickItIs() {
        val set = aSiteThatKnowsAda()
        core.setCleaned(clean, tailed)
        show(2, set)

        tap(2, "away")

        assertEquals(CLEAN_AS_SENT, reached(2, 0))
        assertEquals("asked for once, and never with its tail", 1, arrivals())
        assertEquals("cross-site", arrival()["sec-fetch-site"])
        assertEquals("the page's site, and no more of its address", site.url("/"), arrival()["referer"])
        // The core was asked about the link as the page wrote it, in the page it is in.
        assertEquals(listOf(LinkAsked(tailed, site.url("/tailed-links"), 2)), core.linksAsked)
        // The address with its tail was never the page's, nor a navigation that failed; and
        // the page that had the link is behind it, to go back to.
        await(2, "the page to have loaded") { finished(it, times = 2) }
        assertEquals(listOf(site.url("/tailed-links"), clean), addresses(2).distinct())
        assertTrue(names(reports(2)).toString(), names(reports(2)).none { it.startsWith("failed") })
        val view = checkNotNull(webView(2))
        assertEquals(true, onMain { view.canGoBack() })
        command(2, NavigationCommand.NAVIGATION_COMMAND_BACK)
        await(2, "the page that had the link") { lastTitle(2).startsWith("Links with tails") }
    }

    /** The link is followed as the link it is: it says of where it came from what it says, nothing or the page's whole address. */
    @Test
    fun itSaysOfWhereItCameFromWhatTheLinkSays() {
        val set = aSiteThatKnowsAda()
        core.setCleaned(clean, tailed)

        show(2, set)
        tap(2, "quiet")
        assertEquals(CLEAN_AS_SENT, reached(2, 0))
        assertNull("the link said nothing was to be said", arrival()["referer"])

        show(3, set)
        tap(3, "loud")
        assertEquals(CLEAN_AS_SENT, reached(3, 1))
        assertEquals("the link said the whole address was to be", site.url("/tailed-links"), arrival()["referer"])
        assertEquals(2, arrivals())
    }

    /**
     * Only a link that somebody pressed in the page itself, and that takes the page somewhere,
     * is asked about: a link within the site is (it is the core's to say that it is the
     * site's own), and a script's doing, a form, a link that opens a window, a link that says
     * download, a link in a frame and a click a script makes are not. What the core has
     * nothing to say of goes as it is written.
     */
    @Test
    fun onlyAPressedLinkOfThePageIsAskedAbout() {
        val set = aSiteThatKnowsAda()
        val near = site.url("/reached?utm_source=news&id=7")

        show(2, set)
        tap(2, "near")
        assertEquals("as the page wrote it", "tail=news id=7 strict=none lax=none plain=none", reached(2, 0))
        assertEquals(listOf(near), core.linksAsked.map { it.url })

        var id = 3L
        for (element in listOf("sent", "submit")) {
            show(id, set)
            val before = arrivals()
            tap(id, element)
            assertEquals(element, TAILED_AS_SENT, reached(id, before))
            id += 1
        }
        // A click a script makes is nobody's press.
        show(5, set)
        var before = arrivals()
        val view = checkNotNull(webView(5))
        onMain { view.evaluateJavascript("document.getElementById('away').click()", null) }
        assertEquals(TAILED_AS_SENT, reached(5, before))
        // A link that opens a window of its own: a window is asked for, and nothing else.
        show(6, set)
        tap(6, "apart")
        awaitWindow(askedBy = 6)
        // A link that says download, and a link in a frame.
        show(7, set, "/downloads", "Downloads")
        tap(7, "says")
        await(7, "the download to be offered") { reports -> reports.any { it.download_requested != null } }
        show(8, set, "/holds-a-link", "Holds a link, ready")
        before = site.requests.count { it == "/arrived" }
        tap(8, "frame")
        await(8, "the frame's link to be followed") { site.requests.count { it == "/arrived" } > before }
        assertEquals("none of them was asked about", listOf(near), core.linksAsked.map { it.url })
    }

    /**
     * What the core says that is no address of the web is no answer: the link goes as it was
     * written, and nothing of the answer is run.
     */
    @Test
    fun whatIsNoAddressOfTheWebIsNoAnswerAndTheLinkGoesAsItWasWritten() {
        val set = aSiteThatKnowsAda()
        var id = 2L
        for (answer in listOf("javascript:document.title='ran'", "data:text/html,<title>ran</title>", "not an address", "")) {
            core.setCleaned(answer, tailed)
            show(id, set)
            val before = arrivals()
            tap(id, "away")
            assertEquals(answer, TAILED_AS_SENT, reached(id, before))
            assertEquals(answer, before + 1, arrivals())
            id += 1
        }
        assertEquals(4, core.linksAsked.size)
    }

    /**
     * A link that does not take the page away is given its clean address for the click and
     * no longer: what is fetched is the clean address, and the link says again what the page
     * wrote.
     */
    @Test
    fun theLinkSaysAgainWhatThePageWroteOnceItHasBeenFollowed() {
        val set = aSiteThatKnowsAda()
        val written = "$other/notes?utm_source=news&id=7"
        core.setCleaned("$other/notes?id=7", written)
        show(2, set)

        tap(2, "kept")

        await(2, "the file to be offered") { reports -> reports.any { it.download_requested != null } }
        assertEquals("the address without its tail", "$other/notes?id=7", reports(2).mapNotNull { it.download_requested }.single().url)
        assertEquals("the page is where it was", listOf(site.url("/tailed-links")), addresses(2).distinct())
        assertEquals("\"$written\"", run(2, "return document.getElementById('kept').getAttribute('href')"))
        assertEquals(listOf(written), core.linksAsked.map { it.url })
    }

    /** The question is the adapter's script's alone: a page's own scripts find nothing by its name. */
    @Test
    fun aPageCannotAskInTheAdaptersName() {
        show(2, newLoginSet())

        assertEquals("\"undefined\"", run(2, "return typeof window.${CleanLinks.NAME}"))
        assertEquals("\"undefined\"", run(2, "return typeof ${CleanLinks.NAME}"))
    }

    private companion object {
        /** What `/reached` says of a visit another site sent, to the address without its tail. */
        const val CLEAN_AS_SENT = "tail=none id=7 strict=none lax=ada plain=ada"

        /** And of the same visit to the address as the page wrote it. */
        const val TAILED_AS_SENT = "tail=news id=7 strict=none lax=ada plain=ada"
    }
}
