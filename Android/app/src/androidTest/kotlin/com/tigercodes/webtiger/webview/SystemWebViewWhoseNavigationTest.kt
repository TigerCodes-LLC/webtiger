// The adapter suite's System WebView run, for whose a navigation is (072). A site can keep a
// cookie for visits begun at itself (`SameSite=Strict`): it must not go with a visit another
// site's page sends. The WebView sees to it for a link that is touched. An address the shell
// hands to the WebView is, to the WebView, the person's own, and goes with that cookie; so a
// link the browser loads for a page (one opened in a tab of its own) is sent as a page sends
// it, where the core says so.
//
// The first tests say what the WebView does by itself, so that a WebView that changed would
// be noticed: they are what the design stands on. The rest hold the adapter to it. The same
// behaviours as the WebKit run (WebKitWhoseNavigationTests). The test site answers by two
// names, 127.0.0.1 and localhost: two sites, to an engine.
package com.tigercodes.webtiger.webview

import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
internal class SystemWebViewWhoseNavigationTest : AdapterTestCase() {
    /** The address of a path of the site by its other name: another site, to an engine. */
    private fun other(path: String) = "http://localhost:${site.port}$path"

    /** What the last request for `/arrived` said of itself. */
    private fun arrival(): Map<String, String> = site.headers("/arrived").lastOrNull().orEmpty()

    private fun arrivals(): Int = site.requests.count { it == "/arrived" }

    /** A login set whose site (by its other name) has kept a cookie of each kind. */
    private fun aSiteThatKnowsAda(): String {
        val set = newLoginSet()
        create(1, set)
        load(1, other("/keep-kinds?v=ada"))
        await(1, "the site to keep its cookies") { finished(it) && hasTitle("Kept kinds")(it) }
        return set
    }

    /** A web view at a page, loaded as the person's own. */
    private fun show(id: Long, set: String, url: String) {
        create(id, set)
        load(id, url)
        await(id, "the page to load") { finished(it) }
    }

    /** Runs a script in a web view's page and does not wait for what it gives: for one that sends the page away. */
    private fun send(id: Long, script: String) {
        val view = checkNotNull(webView(id)) { "no web view $id" }
        onMain { view.evaluateJavascript(script, null) }
    }

    /** Whether the adapter last said a web view can go back. */
    private fun saidCanGoBack(id: Long): Boolean? = reports(id).lastOrNull { it.history_changed != null }?.history_changed?.can_go_back

    /**
     * Why 072 is: an address handed to the WebView is asked for as the person's own, with the
     * cookie its site keeps for visits begun at itself, and says it came from nowhere.
     */
    @Test
    fun anAddressHandedToTheWebViewGoesWithTheCookieASiteKeepsForItself() {
        val set = aSiteThatKnowsAda()
        show(2, set, other("/arrived"))
        assertEquals(AS_ITSELF, lastTitle(2))
        assertEquals("none", arrival()["sec-fetch-site"])
        assertNull(arrival()["referer"])
    }

    /**
     * A link of another site's page goes without that cookie, and says where it came from; a
     * link within the site goes with it.
     */
    @Test
    fun aLinkToAnotherSiteGoesWithoutThatCookieAndOneWithinTheSiteWithIt() {
        val set = aSiteThatKnowsAda()

        show(2, set, site.url("/sends-elsewhere"))
        send(2, "document.getElementById('go').click()")
        await(2, "the link's page") { finished(it, times = 2) }
        assertEquals(AS_SENT, lastTitle(2))
        assertEquals("cross-site", arrival()["sec-fetch-site"])
        assertEquals("the page's site, and no more of its address", site.url("/"), arrival()["referer"])

        show(3, set, other("/sends-elsewhere"))
        send(3, "document.getElementById('stay').click()")
        await(3, "the link's page") { finished(it, times = 2) }
        assertEquals(AS_ITSELF, lastTitle(3))
        assertEquals("same-origin", arrival()["sec-fetch-site"])
        assertEquals(2, arrivals())
    }

    /**
     * A load the core says is a page's, in a web view that has just been made: it goes without
     * the cookie the site keeps for itself, says it came from another site, and carries no
     * word of where from. Nothing is left behind it in the web view's history, and it is
     * reported as any load is.
     */
    @Test
    fun aLoadThatIsAPagesGoesWithoutTheCookieASiteKeepsForItself() {
        val set = aSiteThatKnowsAda()
        // The person's own load of the same page, to hold the other against.
        show(2, set, other("/arrived"))
        assertEquals(AS_ITSELF, lastTitle(2))

        create(3, set, privacySignal = true)
        assertNotNull(load(3, other("/arrived"), asAPage = true).ack)
        await(3, "the page to load") { finished(it) && hasTitle(AS_SENT)(it) }
        assertEquals(AS_SENT, lastTitle(3))
        assertEquals("cross-site", arrival()["sec-fetch-site"])
        assertEquals("navigate", arrival()["sec-fetch-mode"])
        assertNull("the empty document has no address to send", arrival()["referer"])
        // What it costs (069): the signal's header goes with the loads the shell hands to the
        // WebView, and so not with this one. The page's scripts read it all the same.
        assertNull(arrival()["sec-gpc"])
        assertEquals("\"true\"", run(3, "return String(navigator.globalPrivacyControl)"))

        // No empty page behind it, to the WebView, to the page, or in what the adapter said.
        val view = checkNotNull(webView(3))
        assertEquals(false, onMain { view.canGoBack() })
        assertEquals("1", run(3, "return history.length"))
        assertEquals(false, saidCanGoBack(3))
        // And the adapter said of it what it says of any load.
        assertEquals(names(reports(2)).sorted(), names(reports(3)).sorted())
        assertEquals("asked for once each", 2, arrivals())
    }

    /**
     * In a web view that has a page, a page's load is that page's: to another site it goes
     * without the cookie, as from that page's site, and the page is behind it; within the
     * page's own site it goes with it, as the site's own links do.
     */
    @Test
    fun inAWebViewThatHasAPageALoadThatIsAPagesIsThatPages() {
        val set = aSiteThatKnowsAda()

        show(2, set, site.url("/landed"))
        assertNotNull(load(2, other("/arrived"), asAPage = true).ack)
        await(2, "the page to load") { finished(it, times = 2) && hasTitle(AS_SENT)(it) }
        assertEquals(AS_SENT, lastTitle(2))
        assertEquals("cross-site", arrival()["sec-fetch-site"])
        assertEquals(site.url("/"), arrival()["referer"])
        assertEquals("the page it came from is behind it", "2", run(2, "return history.length"))
        // The WebView as it is: a page that a script sent on, with nobody having touched it, is
        // not one it goes back to (its rule against pages that trap the Back button). It
        // matters to whatever sends a page on for a person (068, its last step), and not to a
        // tab that has just been made, which has nothing behind it.
        val sent = checkNotNull(webView(2))
        assertEquals(false, onMain { sent.canGoBack() })

        show(3, set, other("/landed"))
        load(3, other("/arrived"), asAPage = true)
        await(3, "the page to load") { finished(it, times = 2) && hasTitle(AS_ITSELF)(it) }
        assertEquals(AS_ITSELF, lastTitle(3))
        assertEquals("same-origin", arrival()["sec-fetch-site"])
    }

    /**
     * A page's load that cannot be begun as one is not begun the other way: the shell answers
     * with an error, and nothing is loaded. And an address is never the script's own text.
     */
    @Test
    fun aPagesLoadThatCannotBeBegunIsNotBegunTheOtherWay() {
        val set = aSiteThatKnowsAda()
        create(2, set)
        val asked = site.requests.size

        // An address a script would run, or that is none of the web's: never assigned.
        for (address in listOf("javascript:document.title='ran'", "data:text/html,<title>ran</title>", "file:///etc/hosts", "about:blank", "")) {
            assertEquals(address, "webview.bad_address", load(2, address, asAPage = true).error?.code)
        }
        // One the engine will not take: the script fails.
        assertEquals("net.failed", load(2, "http://127.0.0.1:99999/arrived", asAPage = true).error?.code)
        // And a web view there is none of.
        assertEquals("webview.unknown", load(77, other("/arrived"), asAPage = true).error?.code)

        Thread.sleep(300)
        // (But for its icon, which the WebView asks for when it likes, for the page the site kept its cookies with.)
        assertEquals("the site was asked for nothing", emptyList<String>(), site.requests.drop(asked).filter { it != "/favicon.ico" })
        assertEquals("and the web view went nowhere", emptyList<String>(), names(reports(2)))
        assertEquals("no script was run in it", "\"\"", run(2, "return document.title"))

        // An address that would end the script's string, were it written into the script as
        // it is: it is the address all the same, and what follows in it is never run.
        val sly = other("/arrived") + "?x=\";document.title='ran';//&y='+document.write('ran')+'\\"
        assertNotNull(load(2, sly, asAPage = true).ack)
        await(2, "the page to load") { finished(it) && hasTitle(AS_SENT)(it) }
        assertEquals(AS_SENT, lastTitle(2))
        assertEquals(1, arrivals())
    }

    private companion object {
        /** What `/arrived` says of a visit that came with every cookie `/keep-kinds?v=ada` set. */
        const val AS_ITSELF = "strict=ada lax=ada plain=ada"

        /**
         * What it says of a visit another site sent: without the cookie the site keeps for
         * visits begun at itself, and with the others.
         */
        const val AS_SENT = "strict=none lax=ada plain=ada"
    }
}
