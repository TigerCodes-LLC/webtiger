// A pressed link, cleaned (074) in the app, on a device, in fake mode: the real core and the
// real WebView. A link of a page that leads to another site, with a tail that follows the
// click, is pressed: the page arrives at the address without it, as the visit the click is,
// and Back goes to the page that had the link. A link within the site arrives as written.
// What the WebView and the adapter do at a click is the adapter's suite's
// (SystemWebViewPressedLinkTest). This is the app as it is put together.
package com.tigercodes.webtiger

import android.content.Context
import android.content.Intent
import android.view.View
import android.view.ViewGroup
import android.webkit.WebView
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performImeAction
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
internal class AppPressedLinkTest {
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

    /** Waits for the page the window shows to have a title that begins so; the title. */
    private fun awaitPageBeginning(what: String, beginning: String): String {
        try {
            compose.waitUntil(15_000) { pageTitle().startsWith(beginning) }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("the page that $what never showed; the window shows <${pageTitle()}>, which does not begin <$beginning>")
        }
        return pageTitle()
    }

    /** What each request for `/reached` said of where it came from, from the first that this test made. */
    private fun cameFrom(after: Int): List<String?> = site.headers("/reached").drop(after).map { it["sec-fetch-site"] }

    @Test
    fun aPressedLinkToAnotherSiteArrivesWithoutItsTailAndOneWithinTheSiteAsWritten() {
        awaitPage("is the start", "Home")
        val before = site.headers("/reached").size
        val other = "http://localhost:${site.port}"
        // The site, by its other name, keeps a cookie of each kind, with a name of this test's
        // own. (A device keeps what pages keep between tests.)
        go("$other/keep-kinds?v=rosa", "says it has kept its cookies", "Kept kinds")

        // A page of another site has a link to it, with a tail that follows the click.
        // Pressed, the link arrives without the tail, as the visit the click is: with the
        // cookies a visit from another site may carry, and saying it came from another site.
        go(site.url("/tailed-links"), "has the links", "Links with tails")
        PageTouch.tap(checkNotNull(shownWebView()), "away")
        awaitPage("the link leads to, without its tail", "tail=none id=7 strict=none lax=rosa plain=rosa")
        assertEquals(listOf<String?>("cross-site"), cameFrom(before))
        assertEquals("the site was never asked for the address with its tail", before + 1, site.headers("/reached").size)

        // Back goes to the page that had the link.
        compose.onNodeWithTag("back").performClick()
        awaitPageBeginning("had the link", "Links with tails")

        // A link within the site is the site's own business: it arrives as the page wrote it.
        PageTouch.tap(checkNotNull(shownWebView()), "near")
        awaitPageBeginning("the link within the site leads to, as written", "tail=news id=7 ")
        assertEquals(listOf<String?>("cross-site", "same-origin"), cameFrom(before))
    }
}
