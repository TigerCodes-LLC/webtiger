// The adapter suite's System WebView run for HTTPS first in a page's own navigations (077):
// which navigations the core is asked about, and what the adapter does where the core says one
// is to be tried at its secure address first. What is tried, and what is offered when it
// cannot be had, are the core's, and tested there; the test site speaks no TLS, so a secure
// address here is always one that cannot be had.
//
// The WebView asks an app about a navigation only when it is new and asks for a page: the
// first test holds it to that, since it is why the adapter asks nothing more of a navigation
// than its address.
package com.tigercodes.webtiger.webview

import androidx.test.ext.junit.runners.AndroidJUnit4
import com.tigercodes.webtiger.core.v1.NavigationCommand
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
internal class SystemWebViewSecureFirstTest : AdapterTestCase() {
    /** Where the test site's page goes, in the clear: another of the site's names. */
    private val plain get() = "http://https-first.localhost:${site.port}/landed"
    private val secure get() = "https://https-first.localhost:${site.port}/landed"

    /**
     * Waits for a load to have ended since `from` (a count of the web view's reports) with the
     * web view at a page of a title. The web view itself is asked for the title: of a page it
     * steps back to, the WebView says no title again.
     */
    private fun arrive(id: Long, title: String, from: Int) {
        val view = checkNotNull(webView(id))
        await(id, "$title to come") { reports -> finished(reports.drop(from)) && onMain { view.title } == title }
    }

    /** A web view at the page that goes to the clear four ways. */
    private fun atThePage(id: Long = 1) {
        val from = reports(id).size
        load(id, site.url("/goes-in-the-clear"))
        arrive(id, "Goes in the clear", from)
    }

    /** The addresses the core was asked about since `mark`, for a web view. */
    private fun asked(mark: Int, id: Long = 1): List<String> = core.navigationsAsked.drop(mark).filter { it.webViewId == id }.map { it.url }

    /** What the adapter said of a web view since `mark`, without what a page says of itself as it loads. */
    private fun said(mark: Int, id: Long = 1): List<String> =
        names(reports(id).drop(mark)).filter { it != "title" && it != "history" && it != "address" && !it.startsWith("doing") }

    @Test
    fun eachNewNavigationThatAsksForAPageIsAskedAboutAndNoOtherIs() {
        create(1)
        // A link, a script that sends the page on, and a form that asks for a page, each
        // touched: asked about, at where it goes.
        for ((element, address) in listOf("link" to plain, "script" to plain, "ask" to "$plain?q=a")) {
            atThePage()
            val mark = core.navigationsAsked.size
            val from = reports(1).size
            tap(1, element)
            arrive(1, "Landed", from)
            assertEquals(element, listOf(address), asked(mark))
        }
        // A form that sends what is in it: the WebView asks nothing, and it goes.
        atThePage()
        var mark = core.navigationsAsked.size
        var from = reports(1).size
        val sent = site.headers("/landed").size
        tap(1, "send")
        arrive(1, "Landed", from)
        assertEquals("a form that sends", emptyList<String>(), asked(mark))
        assertEquals(sent + 1, site.headers("/landed").size)

        // A step back, the page again, and a step forward: the WebView asks nothing. (From a
        // page a link led to: stepped forward to, what a form sent would be sent again, and
        // the WebView will not.)
        atThePage()
        from = reports(1).size
        tap(1, "link")
        arrive(1, "Landed", from)
        mark = core.navigationsAsked.size
        from = reports(1).size
        command(1, NavigationCommand.NAVIGATION_COMMAND_BACK)
        arrive(1, "Goes in the clear", from)
        from = reports(1).size
        command(1, NavigationCommand.NAVIGATION_COMMAND_RELOAD)
        arrive(1, "Goes in the clear", from)
        from = reports(1).size
        command(1, NavigationCommand.NAVIGATION_COMMAND_FORWARD)
        arrive(1, "Landed", from)
        assertEquals("back, again, forward", emptyList<String>(), asked(mark))

        // An address a server sends a load on to: asked about there. The shell's own load
        // before it is not asked about.
        mark = core.navigationsAsked.size
        from = reports(1).size
        load(1, site.url("/to-the-clear?port=${site.port}"))
        arrive(1, "Landed", from)
        assertEquals("sent on by a server", listOf(plain), asked(mark))
    }

    @Test
    fun aNavigationToBeTriedSecurelyIsRefusedTheCoreIsToldFirstAndNothingIsAskedForInTheClear() {
        core.setSecureFirst(true, plain)
        create(1)
        atThePage()
        var mark = reports(1).size
        val before = site.headers("/landed").size
        tap(1, "link")
        await(1, "the core to be told") { reports -> reports.drop(mark).any { it.navigation_failed != null } }
        Thread.sleep(500)

        // The core is told, and then that a navigation was refused, in the words the adapter
        // has for any refusal: by then the core has asked for the secure address in its
        // place, and takes those words for what they are. A person touched the link.
        assertEquals(listOf("secure first", "failed(net.cancelled)"), said(mark))
        val told = reports(1).drop(mark).mapNotNull { it.secure_first_requested }
        assertEquals(listOf(plain), told.map { it.url })
        assertEquals(listOf(true), told.map { it.user_gesture })
        assertEquals(listOf(plain), reports(1).drop(mark).mapNotNull { it.navigation_failed?.url })
        assertEquals("nothing in the clear", before, site.headers("/landed").size)
        assertEquals("Goes in the clear", lastTitle(1))

        // The core then loads the secure address, as a page's load: asked for securely, and
        // (here) not to be had. The WebView commits its own page about that, at the secure
        // address, with the page the link was in behind it.
        mark = reports(1).size
        val hellos = site.secureHellos
        load(1, secure, asAPage = true)
        await(1, "the secure load to fail") { reports -> reports.drop(mark).any { it.navigation_failed != null } }
        Thread.sleep(1000)
        assertEquals(listOf("started", "failed(net.tls)", "committed"), said(mark).filter { it != "finished" })
        assertTrue("asked securely", site.secureHellos > hellos)
        assertEquals("nothing in the clear", before, site.headers("/landed").size)
        val view = checkNotNull(webView(1))
        assertTrue("the page the link was in is behind it", onMain { view.canGoBack() })
    }

    @Test
    fun anAddressAServerSendsALoadOnToIsRefusedThereAndTheCoreIsToldBeforeTheLoadIsSaidToHaveEnded() {
        core.setSecureFirst(true, plain)
        create(1)
        load(1, site.url("/"))
        await(1, "the page") { finished(it) }
        val mark = reports(1).size
        val before = site.headers("/landed").size
        load(1, site.url("/to-the-clear?port=${site.port}"))
        await(1, "the load that was under way to end") { reports -> reports.drop(mark).any { it.navigation_failed != null } }
        Thread.sleep(500)

        assertEquals(listOf("started", "secure first", "failed(net.cancelled)"), said(mark))
        val told = reports(1).drop(mark).mapNotNull { it.secure_first_requested }
        assertEquals(listOf(plain), told.map { it.url })
        // A server's doing, and nobody's press.
        assertEquals(listOf(false), told.map { it.user_gesture })
        assertEquals(listOf(plain), reports(1).drop(mark).mapNotNull { it.navigation_failed?.url })
        assertEquals("nothing in the clear", before, site.headers("/landed").size)
    }

    @Test
    fun aFormThatSendsWhatIsInItGoesAsWrittenWhateverTheCoreWouldSay() {
        core.setSecureFirst(true, plain)
        create(1)
        atThePage()
        val from = reports(1).size
        val mark = core.navigationsAsked.size
        val before = site.headers("/landed").size
        tap(1, "send")
        arrive(1, "Landed", from)
        assertEquals(emptyList<String>(), asked(mark))
        assertEquals(before + 1, site.headers("/landed").size)
    }
}
