// HTTPS first (075) in the app, on a device, in fake mode: the real core and the real WebView.
// The test site is this device, and speaks plain HTTP: by fake mode's own name for this
// device, its address in the clear is tried at its secure address first, as an address at a
// name of the public web is. What the WebView says of a site that answers a secure hello in
// plain words is the adapter's suite's (SystemWebViewCertificateTest). This is the app as it
// is put together.
package com.tigercodes.webtiger

import android.content.Context
import android.content.Intent
import android.view.View
import android.view.ViewGroup
import android.webkit.WebView
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.junit4.accessibility.enableAccessibilityChecks
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performImeAction
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.tryPerformAccessibilityChecks
import androidx.test.core.app.ActivityScenario
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
internal class AppSecureFirstTest {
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

    /** The title of the page the window shows: of the WebView that is on the screen. */
    private fun pageTitle(): String {
        var title = ""
        scenario.onActivity { activity -> title = webViewIn(activity.window.decorView)?.title.orEmpty() }
        return title
    }

    private fun awaitPage(title: String) {
        try {
            compose.waitUntil(15_000) { pageTitle() == title }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            // A test site's page on the loopback address, not anyone's browsing.
            throw AssertionError("the page <$title> never showed; the window shows <${pageTitle()}>")
        }
    }

    private fun type(address: String) {
        compose.onNodeWithTag("address-field").performClick()
        compose.onNodeWithTag("address-field").performTextReplacement(address)
        compose.onNodeWithTag("address-field").performImeAction()
    }

    private fun awaitTag(tag: String) {
        try {
            compose.waitUntil(15_000) { compose.onAllNodesWithTag(tag).fetchSemanticsNodes().isNotEmpty() }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            // The names of the window's own controls, never what is in them.
            throw AssertionError("<$tag> never showed; the window has ${tags()}")
        }
    }

    /** The test tags of everything the window shows. */
    private fun tags(): List<String> {
        val found = mutableListOf<String>()

        fun walk(node: androidx.compose.ui.semantics.SemanticsNode) {
            node.config.getOrNull(SemanticsProperties.TestTag)?.let(found::add)
            node.children.forEach(::walk)
        }
        compose.onAllNodes(androidx.compose.ui.test.isRoot(), useUnmergedTree = true).fetchSemanticsNodes().forEach(::walk)
        return found
    }

    private fun count(tag: String): Int = compose.onAllNodesWithTag(tag, useUnmergedTree = true).fetchSemanticsNodes().size

    /**
     * An address typed in the clear is tried securely first: the site, which has no secure
     * address, is not asked for its page. The page says so, names the site over the one button
     * that goes on, and has no way past a certificate; Android's accessibility checks pass over
     * it. Trying again asks securely again, and the offer is there again. Gone on, the page
     * arrives in the clear, asked for once, and is marked as not secure; and another address
     * of the same host is then loaded as it is written, at once.
     *
     * And a link in a page, to an address in the clear, is tried securely first too (077):
     * the page the link is in goes nowhere in the clear, the tab offers as it does for an
     * address that was typed, and once gone on, the page that had the link is behind the
     * site's.
     *
     * The choice is this process's fake core's, for a name of this device that no other test
     * uses: it is good for one run of this test in a process. So the link is pressed here,
     * before the person goes on, and not in a test of its own.
     */
    @Test
    fun aSiteWithNoSecureAddressIsOfferedInTheClearAndGoneOnToByOnePress() {
        compose.enableAccessibilityChecks()
        awaitPage("Home")
        val name = "https-first.localhost"
        val plain = "http://$name:${site.port}"
        val landed = site.headers("/landed").size
        val before = site.secureHellos

        type("$plain/landed")

        // Tried securely, and not in the clear: the page says the site has no secure
        // connection, and offers to try again or to go on without one.
        awaitTag("failed-page")
        compose.onNodeWithTag("failed-words").assertTextEquals("This site doesn’t offer a secure connection.")
        awaitTag("in-the-clear-go-on")
        compose.onNodeWithTag("in-the-clear-go-on").performScrollTo()
        compose.onNodeWithTag("in-the-clear-go-on").assertTextEquals("Go On to $name (Not Secure)")
        compose
            .onNodeWithTag("in-the-clear-words")
            .assertTextEquals("If you go on, what you send to $name and what it shows you can be read or changed by others on the network.")
        compose.onAllNodesWithTag("certificate-advanced").assertCountEquals(0)
        assertEquals("nothing vouches for an address that could not be had", 0, count("security-secure"))
        val first = site.secureHellos
        assertTrue("the site was asked securely", first > before)
        assertEquals("and not for its page in the clear", landed, site.headers("/landed").size)
        compose.onRoot().tryPerformAccessibilityChecks()

        // Tried again: securely again, and the offer is there again.
        compose.onNodeWithTag("retry").performScrollTo()
        compose.onNodeWithTag("retry").performClick()
        compose.waitUntil(15_000) { site.secureHellos > first }
        awaitTag("in-the-clear-go-on")
        assertEquals("trying again went nowhere in the clear", landed, site.headers("/landed").size)

        // A page with a link to the same address in the clear (077): touched, the link is
        // tried securely, and not in the clear; the tab offers again.
        type(site.url("/goes-in-the-clear"))
        awaitPage("Goes in the clear")
        compose.onAllNodesWithTag("in-the-clear-go-on").assertCountEquals(0)
        val second = site.secureHellos
        PageTouch.tap(checkNotNull(shownWebView()), "link")
        compose.waitUntil(15_000) { site.secureHellos > second }
        awaitTag("failed-page")
        compose.onNodeWithTag("failed-words").assertTextEquals("This site doesn’t offer a secure connection.")
        awaitTag("in-the-clear-go-on")
        compose.onNodeWithTag("in-the-clear-go-on").performScrollTo()
        compose.onNodeWithTag("in-the-clear-go-on").assertTextEquals("Go On to $name (Not Secure)")
        assertEquals("the link went nowhere in the clear", landed, site.headers("/landed").size)

        compose.onNodeWithTag("in-the-clear-go-on").performClick()

        // Gone on: the site's page, asked for once in the clear, and marked as what it is.
        awaitPage("Landed")
        assertEquals(landed + 1, site.headers("/landed").size)
        awaitTag("security-insecure")
        assertEquals(0, count("security-secure"))
        compose.onAllNodesWithTag("failed-page").assertCountEquals(0)

        // The page that had the link is behind it.
        compose.onNodeWithTag("back").performClick()
        awaitPage("Goes in the clear")

        // The host was chosen: another of its addresses is loaded as written, at once.
        val hellos = site.secureHellos
        type("$plain/push")
        awaitPage("Push")
        assertEquals("not asked securely again", hellos, site.secureHellos)
        compose.onAllNodesWithTag("in-the-clear-go-on").assertCountEquals(0)
    }
}
