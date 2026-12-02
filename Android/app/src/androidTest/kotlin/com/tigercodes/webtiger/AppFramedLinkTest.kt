// The frame a link is in (073) in the app, on a device, in fake mode: the real core and the
// real WebView. A site's own page holds another site's frame, and a link in that frame leads
// back to the site. Opened in a tab of its own from its menu, it arrives without the cookie
// the site keeps for visits begun at itself, as it does when it is touched; the page's own
// link to the very same address, opened the same way, arrives with it. What the WebView and
// the adapter say of a pressed link is the adapter's suite's (SystemWebViewFramedLinkTest).
// This is the app as it is put together.
package com.tigercodes.webtiger

import android.content.Context
import android.content.Intent
import android.view.View
import android.view.ViewGroup
import android.webkit.WebView
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performImeAction
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextReplacement
import androidx.test.core.app.ActivityScenario
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
internal class AppFramedLinkTest {
    @get:Rule val compose = createEmptyComposeRule()

    private lateinit var scenario: ActivityScenario<MainActivity>
    private val context: Context get() = ApplicationProvider.getApplicationContext()
    private val site get() = AppWindowTest.site

    @Before
    fun launch() {
        InstrumentationRegistry.getInstrumentation().setInTouchMode(true)
        val intent =
            Intent(context, MainActivity::class.java)
                .putExtra(MainActivity.EXTRA_FAKE, true)
                // The process's one start address: the app's core starts once, and every window
                // of every test after this one opens on it.
                .putExtra(MainActivity.EXTRA_FAKE_START, site.url("/"))
        scenario = ActivityScenario.launch(intent)
    }

    @After
    fun close() {
        scenario.close()
    }

    private fun webViewIn(view: View): WebView? {
        if (view is WebView) return view
        if (view is ViewGroup) {
            for (index in 0 until view.childCount) webViewIn(view.getChildAt(index))?.let { return it }
        }
        return null
    }

    /** The WebView the window shows, found in the window itself: it is on screen, not only made. */
    private fun shownWebView(): WebView? {
        var found: WebView? = null
        scenario.onActivity { activity -> found = webViewIn(activity.window.decorView) }
        return found
    }

    /** The title of the page the window shows; empty when it shows none. */
    private fun pageTitle(): String {
        var title = ""
        scenario.onActivity { activity -> title = webViewIn(activity.window.decorView)?.title.orEmpty() }
        return title
    }

    private fun awaitPage(what: String, title: String) {
        try {
            compose.waitUntil(15_000) { pageTitle() == title }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("the page that $what never showed; the window shows <${pageTitle()}> and not <$title>")
        }
    }

    /** Sends the tab in front to an address, and waits for its page by the title it comes to. */
    private fun go(address: String, what: String, title: String) {
        compose.onNodeWithTag("address-field").performClick()
        compose.onNodeWithTag("address-field").performTextReplacement(address)
        compose.onNodeWithTag("address-field").performImeAction()
        awaitPage(what, title)
    }

    private fun tabs(): Int = compose.onAllNodesWithTag("tab").fetchSemanticsNodes().size

    /** Opens what is pressed in the page in front in a new tab, from the link's menu, and brings that tab forward. */
    private fun openInANewTab(element: String) {
        val before = tabs()
        PageTouch.longPress(checkNotNull(shownWebView()), element)
        compose.waitUntil(15_000) { compose.onAllNodesWithTag("link-menu").fetchSemanticsNodes().size == 1 }
        compose.onNodeWithTag("link-open").performClick()
        compose.waitUntil(15_000) { tabs() == before + 1 }
        // The tab opens after the one that has the link, which is the last: the new one is last
        // now. It is scrolled to before it is pressed: the strip does not scroll to a tab that
        // opens behind, and on a phone all but a sliver of this one is out of sight (measured:
        // 13 px of it in sight, and 24; with an earlier tab a little wider, none, and the press
        // lands on nothing).
        compose.onAllNodesWithTag("tab")[before].performScrollTo().performClick()
    }

    /** What each request for `/arrived` said of where it came from, from the first that this test made. */
    private fun cameFrom(after: Int): List<String?> = site.headers("/arrived").drop(after).map { it["sec-fetch-site"] }

    @Test
    fun aLinkInAnotherSitesFrameOpenedInANewTabArrivesWithoutTheCookieItsSiteKeepsForItself() {
        awaitPage("is the start", "Home")
        val before = site.headers("/arrived").size
        // The site keeps a cookie of each kind, with a name of this test's own. (A device
        // keeps what pages keep between tests.)
        go(site.url("/keep-kinds?v=mary"), "says it has kept its cookies", "Kept kinds")

        // The site's own page holds another site's frame, whose link leads back to the site.
        // Opened in a tab of its own, the frame's link arrives as a visit another site sent:
        // without the cookie the site keeps for visits begun at itself, and saying so.
        go(site.url("/holds-a-link"), "holds the frame", "Holds a link, ready")
        openInANewTab("frame")
        awaitPage("the frame's link leads to, as another site's visit", "strict=none lax=mary plain=mary")
        assertEquals(listOf<String?>("cross-site"), cameFrom(before))

        // The page's own link leads to the very same address. Opened the same way, it
        // arrives as the site's own.
        go(site.url("/holds-a-link"), "holds the frame", "Holds a link, ready")
        openInANewTab("own")
        awaitPage("the page's own link leads to, within the site", "strict=mary lax=mary plain=mary")
        assertEquals(listOf<String?>("cross-site", "none"), cameFrom(before))
    }
}
