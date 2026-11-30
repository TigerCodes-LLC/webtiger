// The page of your rules (079) in the app, on a device, in fake mode: the real core and the real
// WebView. With no rules a page's picture is asked for; a rule a person writes and saves holds
// it back from the next load, and the page says how many of their lines are rules in force; and
// a rule that lets it by is in force as soon. What a rule is, and how the core counts, are the
// core's suite's, and what the adapter asks the core about each request its own. This is the app
// as it is put together, from the keys to the page.
package com.tigercodes.webtiger

import android.content.Context
import android.content.Intent
import android.view.View
import android.view.ViewGroup
import android.webkit.WebView
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertIsNotEnabled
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
import com.tigercodes.webtiger.core.CoreClient
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.core.v1.SetGuardRules
import com.tigercodes.webtiger.ui.LaunchOptions
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
internal class AppGuardRulesTest {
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

    /** How often the site was asked for a path. */
    private fun asked(path: String): Int = site.requests.count { it == path }

    /**
     * Sends the tab in front to the page of kinds, and waits until its script has fetched its
     * data once more: the last thing the page asks for, so that by then its picture, which
     * stands before the script, would have been asked for; and a moment more.
     */
    private fun loadThePageOfKinds() {
        val before = asked("/kinds/data")
        compose.onNodeWithTag("address-field").performClick()
        compose.onNodeWithTag("address-field").performTextReplacement(site.url("/kinds"))
        compose.onNodeWithTag("address-field").performImeAction()
        try {
            compose.waitUntil(15_000) { asked("/kinds/data") > before && pageTitle() == "Kinds" }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("the page of kinds never loaded; the window shows <${pageTitle()}>")
        }
        Thread.sleep(500)
    }

    private fun exists(tag: String): Boolean = compose.onAllNodesWithTag(tag).fetchSemanticsNodes().isNotEmpty()

    private fun awaitTag(tag: String) {
        try {
            compose.waitUntil(15_000) { exists(tag) }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("<$tag> never showed")
        }
    }

    private fun awaitGone(tag: String) {
        try {
            compose.waitUntil(15_000) { !exists(tag) }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("<$tag> never went")
        }
    }

    /** Waits for what has `tag` to say `words`. */
    private fun awaitWords(tag: String, words: String) {
        fun said(): String =
            compose
                .onAllNodesWithTag(tag)
                .fetchSemanticsNodes()
                .firstOrNull()
                ?.config
                ?.getOrNull(SemanticsProperties.Text)
                ?.joinToString("") { it.text }
                .orEmpty()
        try {
            compose.waitUntil(15_000) { said() == words }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("<$tag> says <${said()}>, not <$words>")
        }
    }

    /** Presses what has `tag`: the mark where it stands in the row, and a thing of a page's once it is scrolled to. */
    private fun press(tag: String) {
        val inTheRow = tag == "guard-on" || tag == "guard-off"
        if (!inTheRow) compose.onNodeWithTag(tag).performScrollTo()
        compose.onNodeWithTag(tag).performClick()
        compose.waitForIdle()
    }

    /** From a page: the mark, "More", "Your Rules…". */
    private fun openTheRulesFromThePanel() {
        awaitTag("guard-on")
        press("guard-on")
        awaitTag("guard-more")
        press("guard-more")
        awaitTag("guard-rules")
        press("guard-rules")
        awaitTag("rules-text")
    }

    /** Done on the page of rules, which comes back to the panel; and Done there. */
    private fun putBothAway() {
        press("rules-done")
        awaitGone("rules-page")
        awaitTag("guard-done")
        press("guard-done")
        awaitGone("guard-page")
    }

    /** The app's core, which every test of the process shares. */
    private fun theCore(): CoreClient {
        var running: CoreClient? = null
        scenario.onActivity { activity -> running = (activity.application as WebTigerApp).session(LaunchOptions(fake = true)).getOrNull()?.core }
        return checkNotNull(running) { "the app has no core" }
    }

    @Test
    fun aRuleWrittenAndSavedIsInForceFromTheNextLoadAndOneThatLetsItByAsSoon() {
        compose.enableAccessibilityChecks()
        try {
            compose.waitUntil(15_000) { pageTitle() == "Home" }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("the start never showed; the window shows <${pageTitle()}>")
        }
        try {
            // No rules: the page of kinds asks for its picture with the rest.
            var pictures = asked("/kinds/picture")
            loadThePageOfKinds()
            assertEquals("with no rules, the picture is asked for", pictures + 1, asked("/kinds/picture"))

            // The page of rules, from Guard's panel: empty, nothing to save, nothing said of any.
            openTheRulesFromThePanel()
            compose.onNodeWithTag("rules-text").assertTextEquals("")
            compose.onNodeWithTag("rules-save").assertIsNotEnabled()
            compose.onNodeWithTag("rules-done").assertTextEquals("Done")
            assertEquals(false, exists("rules-in-force"))
            compose.onRoot().tryPerformAccessibilityChecks()

            // A comment, a rule that names the page's picture, and a line that would put a
            // script in a page, which Guard cannot use. (A line that hides part of a page was
            // the example here until Guard took those, 080.)
            val typed = "! mine\n/kinds/picture\nshop.example.org##+js(nowebrtc)\n"
            compose.onNodeWithTag("rules-text").performTextReplacement(typed)
            compose.onNodeWithTag("rules-done").assertTextEquals("Cancel")
            press("rules-save")

            // Saved: the core says how many lines are in force and how many it cannot use.
            awaitWords("rules-in-force", "Rules in force: 1")
            awaitWords("rules-unused", "Lines that are not rules Guard can use: 1")
            compose.onNodeWithTag("rules-save").assertIsNotEnabled()
            compose.onNodeWithTag("rules-done").assertTextEquals("Done")
            compose.onRoot().tryPerformAccessibilityChecks()
            putBothAway()

            // The page loaded again: the picture the rule names is not asked for.
            pictures = asked("/kinds/picture")
            loadThePageOfKinds()
            assertEquals("the rule holds from the next load", pictures, asked("/kinds/picture"))

            // The rules are there as they were saved; a rule that lets the picture by is added.
            openTheRulesFromThePanel()
            compose.onNodeWithTag("rules-text").assertTextEquals(typed)
            awaitWords("rules-in-force", "Rules in force: 1")
            compose.onNodeWithTag("rules-text").performTextReplacement(typed + "@@/kinds/picture\n")
            press("rules-save")
            awaitWords("rules-in-force", "Rules in force: 2")
            putBothAway()

            loadThePageOfKinds()
            assertEquals("let by again, from the next load", pictures + 1, asked("/kinds/picture"))
        } finally {
            // The app's core is every test's: left with no rules, whatever became of the test.
            runBlocking { theCore().request(Request(set_guard_rules = SetGuardRules(text = ""))) }
        }
    }
}
