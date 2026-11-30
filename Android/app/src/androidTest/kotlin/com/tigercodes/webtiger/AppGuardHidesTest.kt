// What a rule hides (080) in the app, on a device, in fake mode: the real core and the real
// WebView. With no rules the page's box is drawn; a rule that names it, written on the page of
// rules and saved, is counted as in force, and hides the box from the page's next load, from
// its first script on; and Guard turned off for the site shows the box again in the one load
// the switch brings. What a rule that hides is, is the core's suite's, and what the adapter's
// script does with what it is told its own. This is the app as it is put together, from the
// keys to the page.
package com.tigercodes.webtiger

import android.content.Context
import android.content.Intent
import android.view.View
import android.view.ViewGroup
import android.webkit.WebView
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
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
internal class AppGuardHidesTest {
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

    /** Waits until the page with a box in it has been asked for more than `before` times and says `says` of itself. */
    private fun awaitThePage(before: Int, says: String) {
        try {
            compose.waitUntil(15_000) { asked("/boxed") > before && pageTitle() == says }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("the page never said <$says>; the window shows <${pageTitle()}>")
        }
    }

    /** Sends the tab in front to the page with a box in it, and waits for what it says of itself. */
    private fun loadThePage(says: String) {
        val before = asked("/boxed")
        compose.onNodeWithTag("address-field").performClick()
        compose.onNodeWithTag("address-field").performTextReplacement(site.url("/boxed"))
        compose.onNodeWithTag("address-field").performImeAction()
        awaitThePage(before, says)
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

    /** The app's core, which every test of the process shares. */
    private fun theCore(): CoreClient {
        var running: CoreClient? = null
        scenario.onActivity { activity -> running = (activity.application as WebTigerApp).session(LaunchOptions(fake = true)).getOrNull()?.core }
        return checkNotNull(running) { "the app has no core" }
    }

    @Test
    fun aRuleThatHidesIsInForceFromTheNextLoadAndGuardOffForTheSiteShowsThePageAsItWasWritten() {
        try {
            compose.waitUntil(15_000) { pageTitle() == "Home" }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("the start never showed; the window shows <${pageTitle()}>")
        }
        try {
            // No rules: the page's box is drawn, as its first script found it and once it had loaded.
            loadThePage(DRAWN)

            // The page of rules, from Guard's panel: a rule that names the box, on every site.
            awaitTag("guard-on")
            press("guard-on")
            awaitTag("guard-more")
            press("guard-more")
            awaitTag("guard-rules")
            press("guard-rules")
            awaitTag("rules-text")
            compose.onNodeWithTag("rules-text").performTextReplacement("##.box\n")
            press("rules-save")

            // Saved: a line that hides is a rule in force, and none is a line Guard cannot use.
            awaitWords("rules-in-force", "Rules in force: 1")
            assertEquals("a line that hides is a rule Guard can use", false, exists("rules-unused"))
            press("rules-done")
            awaitGone("rules-page")
            awaitTag("guard-done")
            press("guard-done")
            awaitGone("guard-page")
            // The page that is open is not reached into: nothing was loaded again, and it
            // says what it said.
            assertEquals(DRAWN, pageTitle())

            // Loaded again: the box is never drawn, and what the rule does not name is.
            loadThePage(HIDDEN)

            // Guard off for the site, by one press in the panel: the one load the switch
            // brings is the page as it was written.
            var before = asked("/boxed")
            press("guard-on")
            awaitTag("guard-site")
            press("guard-site")
            awaitThePage(before, DRAWN)
            assertEquals("one load", before + 1, asked("/boxed"))
            press("guard-done")
            awaitGone("guard-page")

            // And on again, by the way back: hidden, from the one load that brings.
            before = asked("/boxed")
            awaitTag("guard-off")
            press("guard-off")
            awaitTag("guard-site-follow")
            press("guard-site-follow")
            awaitThePage(before, HIDDEN)
            assertEquals("one load", before + 1, asked("/boxed"))
            press("guard-done")
            awaitGone("guard-page")
        } finally {
            // The app's core is every test's: left with no rules, and the site's switch
            // saying nothing, whatever became of the test.
            runBlocking { theCore().request(Request(set_guard_rules = SetGuardRules(text = ""))) }
            runCatching {
                if (!exists("guard-page") && exists("guard-off")) press("guard-off")
                if (exists("guard-site-follow")) press("guard-site-follow")
            }
        }
    }

    private companion object {
        /** What the page with a box in it says where nothing is hidden, and where its box is. */
        const val DRAWN = "box block then block, kept block"
        const val HIDDEN = "box none then none, kept block"
    }
}
