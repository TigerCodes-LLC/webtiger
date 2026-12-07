// Preview (100) in the app, on a device, in fake mode: the real core and the real WebView. A
// link pressed in a Site's page that leads to another site opens over the Site, and says the
// page's title and its address; the Site stays where it was, the row's one tab. On a phone it
// is a sheet over the window: its button closes it, and so do a swipe down by its header and the
// system's Back; its other button keeps it as a tab in front, with its page, which is not loaded
// again. (A window wide enough for a sidebar has a panel, which is pressed behind in the place of
// the swipe: a phone's emulator made a tablet's width runs the same test.) What its page says is
// asked in the window's bar, which on a phone is in the sheet, and answered for that page (D9). What the adapter does is the adapter's suite's (SystemWebViewPreviewTest), and when a
// Preview closes by itself is the core's; this is the app as it is put together. The test site
// answers by two names, 127.0.0.1 and localhost: two sites, to the core. A Site a test keeps is
// let go again: the app's tests share one core, and the next window would have it.
package com.tigercodes.webtiger

import android.content.Context
import android.content.Intent
import android.view.View
import android.view.ViewGroup
import android.view.accessibility.AccessibilityNodeInfo
import android.webkit.WebView
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.junit4.accessibility.disableAccessibilityChecks
import androidx.compose.ui.test.junit4.accessibility.enableAccessibilityChecks
import androidx.compose.ui.test.click
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performImeAction
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeDown
import androidx.compose.ui.test.tryPerformAccessibilityChecks
import androidx.test.core.app.ActivityScenario
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
internal class AppPreviewTest {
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

    private fun webViewsIn(view: View): List<WebView> =
        when (view) {
            is WebView -> listOf(view)
            is ViewGroup -> (0 until view.childCount).flatMap { webViewsIn(view.getChildAt(it)) }
            else -> emptyList()
        }

    /** The WebViews in the window, on screen: the Site's, and a Preview's over it. */
    private fun webViews(): List<WebView> {
        var found = emptyList<WebView>()
        scenario.onActivity { activity -> found = webViewsIn(activity.window.decorView) }
        return found
    }

    /** The titles of the pages the window has on screen. */
    private fun pageTitles(): List<String> {
        var titles = emptyList<String>()
        scenario.onActivity { activity -> titles = webViewsIn(activity.window.decorView).map { it.title.orEmpty() } }
        return titles
    }

    /** The WebView on screen whose page's title begins so: looked for on the main thread, a WebView's own. */
    private fun webViewTitled(title: String): WebView {
        var found: WebView? = null
        scenario.onActivity { activity ->
            found = webViewsIn(activity.window.decorView).firstOrNull { it.title.orEmpty().startsWith(title) }
        }
        return checkNotNull(found) { "no page <$title> on screen; the window shows ${pageTitles()}" }
    }

    private fun awaitPage(title: String) {
        try {
            compose.waitUntil(15_000) { pageTitles().any { it.startsWith(title) } }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("no page <$title> showed; the window shows ${pageTitles()}")
        }
    }

    /** Sends the tab in front to a page of the test site, and waits for it by its title. */
    private fun go(path: String, title: String) {
        compose.onNodeWithTag("address-field").performClick()
        compose.onNodeWithTag("address-field").performTextReplacement(site.url(path))
        compose.onNodeWithTag("address-field").performImeAction()
        awaitPage(title)
    }

    /** What each tab of the strip says of itself beside its name, and its name. */
    private fun tabs(): List<String> =
        compose.onAllNodesWithTag("tab").fetchSemanticsNodes().map { node ->
            val name = node.config.getOrNull(SemanticsProperties.Text).orEmpty().joinToString(" ") { it.text }
            val said = node.config.getOrNull(SemanticsProperties.StateDescription).orEmpty()
            if (said.isEmpty()) name else "$name ($said)"
        }

    private fun awaitTabs(vararg expected: String) {
        try {
            compose.waitUntil(15_000) { tabs() == expected.toList() }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("the strip never was ${expected.toList()}; it is ${tabs()}")
        }
    }

    /** Keeps the first tab as a Site, or lets it go: the one command of its own menu. */
    private fun keepOrLetGoTheFirst() {
        compose.onAllNodesWithTag("tab")[0].performScrollTo().performTouchInput { longClick() }
        compose.waitUntil(15_000) { compose.onAllNodesWithTag("keep-or-let-go").fetchSemanticsNodes().isNotEmpty() }
        compose.onNodeWithTag("keep-or-let-go").performClick()
    }

    /** What a line of the Preview's header says. */
    private fun said(tag: String): String =
        compose.onAllNodesWithTag(tag).fetchSemanticsNodes().firstOrNull()?.config?.getOrNull(SemanticsProperties.Text).orEmpty().joinToString("") { it.text }

    private fun awaitPreview(shown: Boolean) {
        try {
            compose.waitUntil(15_000) { compose.onAllNodesWithTag("preview").fetchSemanticsNodes().isNotEmpty() == shown }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError(if (shown) "no Preview opened; the window shows ${pageTitles()}" else "the Preview did not close")
        }
    }

    private fun awaitSaid(tag: String, words: String) {
        try {
            compose.waitUntil(15_000) { said(tag).startsWith(words) }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("<$tag> never said <$words>; it says <${said(tag)}>")
        }
    }

    /** Presses the link of the Site's page that leads to another site, and waits for the Preview to show its page. */
    private fun pressAway(siteTitle: String) {
        PageTouch.tap(webViewTitled(siteTitle), "away")
        awaitPreview(shown = true)
        // The link's page, loaded clean (068): its tail gone, the site's own part kept.
        awaitSaid("preview-title", "tail=none id=7")
    }

    private fun reached(): Int = site.requests.count { it == "/reached" }

    /** The row's first tab, a Site, let go again, from its own menu: a Preview closed first, if one is over the window. */
    private fun letTheSiteGo() {
        if (compose.onAllNodesWithTag("preview-close").fetchSemanticsNodes().isNotEmpty()) {
            compose.onNodeWithTag("preview-close").performClick()
            awaitPreview(shown = false)
        }
        keepOrLetGoTheFirst()
        compose.waitUntil(15_000) { tabs().firstOrNull()?.contains("(Site") == false }
    }

    @Test
    fun aSitesLinkToAnotherSiteOpensOverItClosesByItsButtonASwipeOrBackAndIsKeptAsATab() {
        go("/tailed-links", "Links with tails")
        keepOrLetGoTheFirst()
        awaitTabs("Links with tails (Site)")
        try {
            // Pressed, the link to another site opens over the Site: its page, by its title and
            // its address. The Site is where it was, and the row has one tab.
            pressAway("Links with tails")
            assertTrue("its address is the other site's: <${said("preview-address")}>", said("preview-address").contains("localhost"))
            assertTrue("the Site's page is where it was, under the Preview: ${pageTitles()}", pageTitles().any { it.startsWith("Links with tails") })
            // The row's one tab, the Site, where the Preview is a panel. Under a sheet the strip
            // is nothing to a screen reader, nor to this test: it is counted once the sheet goes.
            if (compose.onAllNodesWithTag("preview-behind").fetchSemanticsNodes().isNotEmpty()) {
                assertTrue("the row's one tab, the Site: ${tabs()}", tabs().single().endsWith("(Site)"))
            }
            compose.enableAccessibilityChecks()
            try {
                compose.onRoot().tryPerformAccessibilityChecks()
            } finally {
                compose.disableAccessibilityChecks()
            }

            // Its button closes it, and the Site is as it was, the row's one tab.
            compose.onNodeWithTag("preview-close").performClick()
            awaitPreview(shown = false)
            assertEquals("one page on screen, the Site's", 1, webViews().size)
            assertTrue(pageTitles().single().startsWith("Links with tails"))
            assertEquals(1, tabs().size)

            // Opened again, and closed as it is drawn: a sheet swiped down by its header, a panel
            // by a press on the Site behind it, at its edge.
            pressAway("Links with tails")
            if (compose.onAllNodesWithTag("preview-behind").fetchSemanticsNodes().isNotEmpty()) {
                compose.onNodeWithTag("preview-behind").performTouchInput { click(Offset(centerX, top + 8 * density)) }
            } else {
                compose.onNodeWithTag("preview-title").performTouchInput { swipeDown(startY = centerY, endY = centerY + 400 * density) }
            }
            awaitPreview(shown = false)
            assertTrue(pageTitles().single().startsWith("Links with tails"))

            // Opened again, and closed by the system's Back: its page has nowhere to go back to.
            pressAway("Links with tails")
            scenario.onActivity { activity -> activity.onBackPressedDispatcher.onBackPressed() }
            awaitPreview(shown = false)
            assertTrue(pageTitles().single().startsWith("Links with tails"))
            assertEquals(1, tabs().size)

            // Opened again, and kept by its button: a tab in front, after the Site, with the
            // page the Preview had, which is not loaded again.
            pressAway("Links with tails")
            val loaded = reached()
            compose.onNodeWithTag("preview-keep").performClick()
            awaitPreview(shown = false)
            compose.waitUntil(15_000) { tabs().size == 2 }
            assertTrue("the kept page is the one on screen: ${pageTitles()}", pageTitles().single().startsWith("tail=none id=7"))
            assertEquals("the page was not loaded again", loaded, reached())
        } finally {
            // The Site let go: the next test's window is not to have it.
            letTheSiteGo()
        }
    }

    /**
     * Every text and description a screen reader can reach in the window: its accessibility
     * tree walked from the root, child by child, as a screen reader walks it.
     */
    private fun reachable(): List<String> {
        val found = ArrayList<String>()
        fun walk(node: AccessibilityNodeInfo?, depth: Int) {
            if (node == null || depth > 80) return
            node.text?.let { found.add(it.toString()) }
            node.contentDescription?.let { found.add(it.toString()) }
            for (child in 0 until node.childCount) walk(node.getChild(child), depth + 1)
        }
        walk(InstrumentationRegistry.getInstrumentation().uiAutomation.rootInActiveWindow, 0)
        return found
    }

    /** Whether a screen reader can reach the words of the Site's page's link, waiting a little for the page to say what it has. */
    private fun theSitesLinkIsReachable(within: Long): Boolean {
        val until = System.currentTimeMillis() + within
        while (System.currentTimeMillis() < until) {
            if (reachable().any { it.contains("a link to another site, with a tail") }) return true
            Thread.sleep(250)
        }
        return false
    }

    @Test
    fun theSitesPageUnderASheetIsNothingToAScreenReader() {
        go("/tailed-links", "Links with tails")
        keepOrLetGoTheFirst()
        awaitTabs("Links with tails (Site)")
        try {
            // The Site's page says its link to a screen reader, as any page does.
            assertTrue("the Site's link is reachable before a Preview", theSitesLinkIsReachable(within = 15_000))
            pressAway("Links with tails")
            // A panel leaves the Site in sight, dimmed (D8): this is a sheet's, over the window.
            assumeTrue("a phone's window, with a sheet", compose.onAllNodesWithTag("preview-behind").fetchSemanticsNodes().isEmpty())
            assertFalse("the Site's page under the sheet is not reachable", theSitesLinkIsReachable(within = 3_000))
            compose.onNodeWithTag("preview-close").performClick()
            awaitPreview(shown = false)
            assertTrue("and it is again once the sheet has gone", theSitesLinkIsReachable(within = 15_000))
        } finally {
            letTheSiteGo()
        }
    }

    @Test
    fun whatAPreviewsPageSaysIsAskedOverItAndAnsweredForIt() {
        go("/a-link-that-says", "A link to a page that says something")
        keepOrLetGoTheFirst()
        awaitTabs("A link to a page that says something (Site)")
        try {
            // The link's page says something as it loads: it is asked over the Preview (on a
            // phone, in the sheet, under its header).
            PageTouch.tap(webViewTitled("A link to a page that says something"), "says")
            awaitPreview(shown = true)
            compose.waitUntil(15_000) { compose.onAllNodesWithTag("prompt-ok").fetchSemanticsNodes().isNotEmpty() }
            assertEquals("Your basket is empty.", said("prompt-words"))
            // Not at once: a prompt is not answered in the moment it appears.
            Thread.sleep(700)
            compose.onNodeWithTag("prompt-ok").performClick()
            awaitSaid("preview-title", "alert returned")
            compose.waitUntil(15_000) { compose.onAllNodesWithTag("prompt-ok").fetchSemanticsNodes().isEmpty() }
            assertEquals("nothing more is asked: the Site behind said nothing", 0, compose.onAllNodesWithTag("prompt").fetchSemanticsNodes().size)
            compose.onNodeWithTag("preview-close").performClick()
            awaitPreview(shown = false)
        } finally {
            letTheSiteGo()
        }
    }
}
