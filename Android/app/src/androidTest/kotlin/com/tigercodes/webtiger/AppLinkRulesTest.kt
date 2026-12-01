// The page of link rules (087) in the app, on a device, in fake mode: the real core and the
// real WebView. The command, found by its words, opens the page; a rule is added for the
// Space the window shows, and the page says it as a sentence; the same rule again is refused
// in words; and the rule is taken away.
//
// No Space is made here, and so no link is seen to move the window to another: the suite's
// tests share one core, in which a Space once made is there for every test after (085 §8).
// That a rule sends an address to its Space is the real core's through the window's model on
// the JVM (ThroughTheCoreTest), and was done by hand on a device (087 §8). Whatever becomes of
// this test, the core is left with no rule.
package com.tigercodes.webtiger

import android.content.Context
import android.content.Intent
import android.view.View
import android.view.ViewGroup
import android.webkit.WebView
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.junit4.accessibility.enableAccessibilityChecks
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.tryPerformAccessibilityChecks
import androidx.test.core.app.ActivityScenario
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.tigercodes.webtiger.core.CoreClient
import com.tigercodes.webtiger.core.v1.LinkRule
import com.tigercodes.webtiger.core.v1.QueryLinkRules
import com.tigercodes.webtiger.core.v1.RemoveLinkRule
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.ui.LaunchOptions
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
internal class AppLinkRulesTest {
    @get:Rule val compose = createEmptyComposeRule()

    private lateinit var scenario: ActivityScenario<MainActivity>
    private val context: Context get() = ApplicationProvider.getApplicationContext()
    private val site get() = AppWindowTest.site

    /** What the rule looks for: text no other test's addresses have. */
    private val pattern = "brought-by-a-rule.example.net"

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

    /** The app's core, which every test of the process shares. */
    private fun theCore(): CoreClient {
        var running: CoreClient? = null
        scenario.onActivity { activity -> running = (activity.application as WebTigerApp).session(LaunchOptions(fake = true)).getOrNull()?.core }
        return checkNotNull(running) { "the app has no core" }
    }

    private fun rules(): List<LinkRule> = runBlocking { theCore().request(Request(query_link_rules = QueryLinkRules())) }.link_rules?.rules.orEmpty()

    private fun exists(tag: String): Boolean = compose.onAllNodesWithTag(tag).fetchSemanticsNodes().isNotEmpty()

    private fun await(what: String, done: () -> Boolean) {
        try {
            compose.waitUntil(15_000) { done() }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("never happened: $what")
        }
    }

    /** What every text with a tag says, in order. */
    private fun texts(tag: String): List<String> =
        compose.onAllNodesWithTag(tag).fetchSemanticsNodes().map { node ->
            node.config.getOrNull(SemanticsProperties.Text).orEmpty().joinToString("") { it.text }
        }

    private fun press(tag: String) {
        compose.onNodeWithTag(tag).performScrollTo().performClick()
        compose.waitForIdle()
    }

    /** What each row of the address field's list says: its name, and at its end what it is. */
    private fun rows(): List<String> =
        compose.onAllNodesWithTag("suggestion").fetchSemanticsNodes().map { node ->
            node.config.getOrNull(SemanticsProperties.Text).orEmpty().joinToString(", ") { it.text }
        }

    /** The name of the Space the window shows, as its chip says it to a screen reader. */
    private fun shownSpace(): String =
        compose
            .onNodeWithTag("space-chip")
            .fetchSemanticsNode()
            .config
            .getOrNull(SemanticsProperties.ContentDescription)
            .orEmpty()
            .joinToString()
            .removePrefix("Space: ")

    @Test
    fun aRuleIsAddedSaidAsASentenceRefusedASecondTimeAndTakenAway() {
        compose.enableAccessibilityChecks()
        try {
            await("the page <Home>; the window shows <${pageTitle()}>") { pageTitle() == "Home" }
            val space = shownSpace()

            // The page, by its command, found by its words.
            compose.onNodeWithTag("address-field").performClick()
            compose.onNodeWithTag("address-field").performTextReplacement("link rules")
            val row = "Link Rules, Command"
            await("\"link rules\" offers <$row>; the list is ${rows()}") { row in rows() }
            compose.onAllNodesWithTag("suggestion")[rows().indexOf(row)].performClick()
            await("the page of link rules") { exists("links-done") }
            await("the core's answer: no rules") { exists("links-none") }
            compose.onRoot().tryPerformAccessibilityChecks()

            // A rule for the Space the window shows, which is the one chosen: nothing to add
            // until something is typed.
            compose.onNodeWithTag("links-add").assertIsNotEnabled()
            compose.onNodeWithTag("links-how-contains").assertIsSelected()
            compose.onNodeWithTag("links-pattern").performTextReplacement(pattern)
            compose.onNodeWithTag("links-add").assertIsEnabled()
            press("links-add")
            await("the rule, said") { exists("link-rule") }
            assertEquals(listOf("Addresses that contain “$pattern” open in $space"), texts("link-rule"))
            assertFalse(exists("links-none"))
            assertEquals(listOf(pattern), rules().map { it.pattern })
            compose.onRoot().tryPerformAccessibilityChecks()

            // The same rule again: refused in words, and what was typed stays.
            compose.onNodeWithTag("links-pattern").performTextReplacement(pattern)
            press("links-add")
            await("the refusal") { exists("links-refusal") }
            assertEquals(listOf("There is such a rule already."), texts("links-refusal"))
            assertEquals(1, rules().size)
            compose.onRoot().tryPerformAccessibilityChecks()

            // Taken away: there are none, and the core has none.
            press("link-remove")
            await("no rules") { exists("links-none") }
            assertEquals(emptyList<LinkRule>(), rules())
            press("links-done")
            await("the page put away") { !exists("links-page") }
        } finally {
            // The app's core is every test's: left with no rule, whatever became of the test.
            for (rule in runCatching { rules() }.getOrDefault(emptyList())) {
                runCatching { runBlocking { theCore().request(Request(remove_link_rule = RemoveLinkRule(id = rule.id))) } }
            }
        }
    }
}
