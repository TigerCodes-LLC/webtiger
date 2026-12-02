// Whose navigation it is (072) in the app, on a device, in fake mode: the real core and the
// real WebView. A link of another site's page, opened in a tab of its own from its menu,
// arrives at its site without the cookie that site keeps for visits begun at itself, as it
// does when it is touched; the same address typed, and a link within the site opened the same
// way, arrive with it. What the WebView does, and what the adapter does with a load the core
// says is a page's, is the adapter's suite's (SystemWebViewWhoseNavigationTest). This is the
// app as it is put together.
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
internal class AppWhoseNavigationTest {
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

    /** Opens a link of the page in front in a new tab, from the link's menu, and brings that tab forward. */
    private fun openInANewTab(link: String) {
        val before = tabs()
        PageTouch.longPress(checkNotNull(shownWebView()), link)
        compose.waitUntil(15_000) { compose.onAllNodesWithTag("link-menu").fetchSemanticsNodes().size == 1 }
        compose.onNodeWithTag("link-open").performClick()
        compose.waitUntil(15_000) { tabs() == before + 1 }
        // The tab opens after the one that has the link, which is the last: the new one is last
        // now. It is scrolled to before it is pressed: the strip does not scroll to a tab that
        // opens behind, and on a phone it may be out of sight.
        compose.onAllNodesWithTag("tab")[before].performScrollTo().performClick()
    }

    /** What each request for `/arrived` said of where it came from, from the first that this test made. */
    private fun cameFrom(after: Int): List<String?> = site.headers("/arrived").drop(after).map { it["sec-fetch-site"] }

    @Test
    fun aLinkOpenedInANewTabArrivesWithoutTheCookieItsSiteKeepsForItself() {
        awaitPage("is the start", "Home")
        val before = site.headers("/arrived").size
        val other = "http://localhost:${site.port}"
        // The site, by its other name, keeps a cookie of each kind, with a name of this test's
        // own. (A device keeps what pages keep between tests.)
        go("$other/keep-kinds?v=hedy", "says it has kept its cookies", "Kept kinds")

        // A page of another site has a link to it. Opened in a tab of its own, the link
        // arrives as a visit another site sent: without the cookie the site keeps for visits
        // begun at itself, with the others, and saying it came from another site.
        go(site.url("/sends-elsewhere"), "has the link", "Sends elsewhere")
        openInANewTab("go")
        awaitPage("the link leads to, as another site's visit", "strict=none lax=hedy plain=hedy")
        assertEquals(listOf<String?>("cross-site"), cameFrom(before))

        // The same address typed is the person's own, and goes with the cookie: it was there.
        go("$other/sends-elsewhere", "has the link, at the site itself", "Sends elsewhere")
        go("$other/arrived", "is the site's, typed", "strict=hedy lax=hedy plain=hedy")
        assertEquals(listOf<String?>("cross-site", "none"), cameFrom(before))

        // And a link within the site, opened in a tab of its own, arrives as the site's own.
        go("$other/sends-elsewhere", "has the link, at the site itself", "Sends elsewhere")
        openInANewTab("stay")
        awaitPage("the link leads to, within the site", "strict=hedy lax=hedy plain=hedy")
        assertEquals(listOf<String?>("cross-site", "none", "none"), cameFrom(before))
    }
}
