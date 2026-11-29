// Guard's mark and its panel (078) in the app, on a device, in fake mode: the real core and
// the real WebView. The mark says Guard is on for the page; one press in the panel turns it off
// for the site, the tab loads its page again, and a frame of another site in it has what that
// site kept; the mark says off; and the way back keeps the frame apart again. What each switch
// means is the core's suite's, and what the adapter does frame by frame its own
// (SystemWebViewThirdPartyStorageTest). This is the app as it is put together, from the press
// to the page.
package com.tigercodes.webtiger

import android.content.Context
import android.content.Intent
import android.view.View
import android.view.ViewGroup
import android.webkit.WebView
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertContentDescriptionEquals
import androidx.compose.ui.test.assertIsSelected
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
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
internal class AppGuardPanelTest {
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

    /** The title of the page the window shows; empty when it shows none. */
    private fun pageTitle(): String {
        var title = ""
        scenario.onActivity { activity -> title = webViewIn(activity.window.decorView)?.title.orEmpty() }
        return title
    }

    private fun awaitPage(what: String, shown: (String) -> Boolean) {
        try {
            compose.waitUntil(15_000) { shown(pageTitle()) }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("the page that $what never showed; the window shows <${pageTitle()}>")
        }
    }

    /** Sends the tab in front to an address, and waits for its page by the title it comes to. */
    private fun go(address: String, what: String, shown: (String) -> Boolean) {
        compose.onNodeWithTag("address-field").performClick()
        compose.onNodeWithTag("address-field").performTextReplacement(address)
        compose.onNodeWithTag("address-field").performImeAction()
        awaitPage(what, shown)
    }

    private fun exists(tag: String): Boolean = compose.onAllNodesWithTag(tag).fetchSemanticsNodes().isNotEmpty()

    private fun awaitTag(tag: String) {
        try {
            compose.waitUntil(15_000) { exists(tag) }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("<$tag> never showed")
        }
    }

    /** Waits for the panel's sentence to say `words`. */
    private fun awaitSentence(words: String) {
        fun said(): String =
            compose
                .onAllNodesWithTag("guard-says")
                .fetchSemanticsNodes()
                .firstOrNull()
                ?.config
                ?.getOrNull(SemanticsProperties.Text)
                ?.joinToString("") { it.text }
                .orEmpty()
        try {
            compose.waitUntil(15_000) { said() == words }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("the panel says <${said()}>, not <$words>")
        }
    }

    /** Presses what has `tag`: the mark where it stands in the row, and a thing of the panel's once it is scrolled to. */
    private fun press(tag: String) {
        val inTheRow = tag == "guard-on" || tag == "guard-off"
        if (!inTheRow) compose.onNodeWithTag(tag).performScrollTo()
        compose.onNodeWithTag(tag).performClick()
        compose.waitForIdle()
    }

    /**
     * The mark, the one press and the way back, by the page that comes of each: a site kept in
     * another site's page has none of what it kept while Guard is on for the page, and all of
     * it once Guard is turned off for the page's site. Neither press sends the tab anywhere:
     * the core loads its page again. Android's accessibility checks pass over the window with
     * its mark and over the panel, with every switch shown.
     */
    @Test
    fun onePressTurnsGuardOffForTheSiteAndThePageLoadsAgainAsItWasWritten() {
        compose.enableAccessibilityChecks()
        awaitPage("is the start") { it == "Home" }
        val other = "http://localhost:${site.port}"
        // The site, by its other name, keeps a name of this test's own in every store it has.
        // (A device keeps what pages keep between tests: what it had before is not counted on.)
        go("$other/stores?v=grace", "says what the site's stores had") { it.startsWith("local ") }
        // In a page of another site: none of it, in any store. Guard is on, and the mark says so.
        go(site.url("/holds-another-site?frame=stores"), "says the frame has nothing") { it == "frame: $APART" }
        awaitTag("guard-on")
        compose.onNodeWithTag("guard-on").assertContentDescriptionEquals("Guard is on for this site")
        compose.onRoot().tryPerformAccessibilityChecks()

        try {
            press("guard-on")
            // The panel says so of the site by its name: this device's, which nobody
            // registered, is its host.
            awaitSentence("Guard is on for 127.0.0.1.")
            compose.onNodeWithTag("guard-site").assertTextEquals("Turn Off for This Site")
            assertEquals("the site says nothing yet: no way back to offer", false, exists("guard-site-follow"))
            compose.onRoot().tryPerformAccessibilityChecks()

            press("guard-site")

            // Off for the site: the tab's page is loaded again, by the core, and the frame has
            // what the WebView gives a third party, which is all the site has as itself. The
            // panel, still open, says what is in force and why, and offers the way back.
            awaitPage("says the frame has what the site kept") { it == "frame: local grace, session grace, database grace, cache grace, $THE_REST" }
            awaitSentence("Guard is off for 127.0.0.1 because you turned it off for this site.")
            compose.onNodeWithTag("guard-site").assertTextEquals("Turn On for This Site")
            compose.onNodeWithTag("guard-site-follow").assertTextEquals("Use This Space’s Setting")

            // Every switch, a step further in: the Space's says nothing, everywhere's is on.
            press("guard-more")
            awaitTag("guard-everywhere-on")
            compose.onNodeWithTag("guard-space-follow").assertIsSelected()
            compose.onNodeWithTag("guard-everywhere-on").assertIsSelected()
            compose.onRoot().tryPerformAccessibilityChecks()

            // Put away: the mark says off.
            press("guard-done")
            awaitTag("guard-off")
            compose.onNodeWithTag("guard-off").assertContentDescriptionEquals("Guard is off for this site")
            compose.onRoot().tryPerformAccessibilityChecks()

            // The way back: the site says nothing again, Guard is on for it as everywhere, the
            // page is loaded once more, and the frame is kept apart again.
            press("guard-off")
            awaitTag("guard-site-follow")
            press("guard-site-follow")
            awaitPage("says the frame has nothing again") { it == "frame: $APART" }
            awaitSentence("Guard is on for 127.0.0.1.")
            assertEquals("nothing is said for the site any more", false, exists("guard-site-follow"))
            press("guard-done")
            awaitTag("guard-on")
        } finally {
            // The app's core is every test's: the site's switch is left saying nothing,
            // whatever became of the test.
            runCatching {
                if (!exists("guard-page") && exists("guard-off")) press("guard-off")
                if (exists("guard-site-follow")) press("guard-site-follow")
            }
        }
    }

    private companion object {
        /** What `/stores` says, after the stores a name is kept in, of a site as itself. */
        const val THE_REST = "files given, worker offered, shared absent"

        /** What `/stores` says in a frame that is kept apart. */
        const val APART = "local none, session none, database refused, cache refused, files refused, worker absent, shared absent"
    }
}
