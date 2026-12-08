// The default browser (109) in the app, on a device, in fake mode: the real core and the real
// WebView, with fake mode's stand-in for the system's browser role. Launched with the stand-in
// saying that WebTiger is not the default, the window offers "Make WebTiger the Default Browser"
// in the command bar; chosen, it has the stand-in asked by the system's settings (D4), which
// answers yes with nothing of the system's shown, and the command is offered no more. The first
// run's question is not seen here: the suite's core is shared, and at no first run (109 §7). It
// is tested on the JVM, and the system's own question and settings by hand.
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
import androidx.compose.ui.test.performTextReplacement
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.ViewModelProvider
import androidx.test.core.app.ActivityScenario
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.tigercodes.webtiger.core.v1.DefaultBrowserState
import com.tigercodes.webtiger.ui.BrowserSession
import com.tigercodes.webtiger.ui.DefaultBrowserWay
import com.tigercodes.webtiger.ui.LaunchOptions
import com.tigercodes.webtiger.ui.StandInBrowser
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
internal class AppDefaultBrowserTest {
    @get:Rule val compose = createEmptyComposeRule()

    private lateinit var scenario: ActivityScenario<MainActivity>
    private val context: Context get() = ApplicationProvider.getApplicationContext()
    private val site get() = AppWindowTest.site

    @Before
    fun launch() {
        open()
    }

    private fun open() {
        InstrumentationRegistry.getInstrumentation().setInTouchMode(true)
        val intent =
            Intent(context, MainActivity::class.java)
                .putExtra(MainActivity.EXTRA_FAKE, true)
                // The process's one start address: the app's core starts once, and every window
                // of every test after this one opens on it.
                .putExtra(MainActivity.EXTRA_FAKE_START, site.url("/"))
                // The stand-in says that WebTiger is not the default, and may ask: this window's
                // launch's word, which the next window's launch says again for itself.
                .putExtra(MainActivity.EXTRA_FAKE_DEFAULT_BROWSER, "no")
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

    private fun awaitPage(title: String) {
        try {
            compose.waitUntil(15_000) { pageTitle() == title }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("the page <$title> never showed; the window shows <${pageTitle()}>")
        }
    }

    /** What each row of the list says: its name, and at its end what it is. */
    private fun rows(): List<String> =
        compose.onAllNodesWithTag("suggestion").fetchSemanticsNodes().map { node ->
            node.config.getOrNull(SemanticsProperties.Text).orEmpty().joinToString(", ") { it.text }
        }

    /** Types in the address field, and presses the row of the list that says this. */
    private fun choose(row: String, afterTyping: String) {
        compose.onNodeWithTag("address-field").performClick()
        compose.onNodeWithTag("address-field").performTextReplacement(afterTyping)
        try {
            compose.waitUntil(15_000) { row in rows() }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("\"$afterTyping\" never offered <$row>; the list is ${rows()}")
        }
        compose.onAllNodesWithTag("suggestion")[rows().indexOf(row)].performClick()
        compose.waitUntil(15_000) { rows().isEmpty() }
    }

    /** The app's session: fake mode's, which the suite's every window shares. */
    private fun session(): BrowserSession {
        var running: BrowserSession? = null
        scenario.onActivity { activity -> running = (activity.application as WebTigerApp).session(LaunchOptions(fake = true)).getOrNull() }
        return checkNotNull(running) { "the app's core did not start" }
    }

    /** Whether the window's model has the command among those it sends with a question of the list. */
    private fun commandOffered(): Boolean {
        val running = session()
        var offered = false
        scenario.onActivity { activity -> offered = ViewModelProvider(activity)[WindowHolder::class.java].model(running).offersDefaultBrowser }
        return offered
    }

    private fun awaitOffered(offered: Boolean, what: String) {
        try {
            compose.waitUntil(15_000) { commandOffered() == offered }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError(what)
        }
    }

    @Test
    fun whereWebTigerIsNotTheDefaultTheCommandAsksBySettingsAndIsOfferedNoMoreOnceTheSystemSaysYes() {
        awaitPage("Home")
        // The window said what the stand-in says as it came in front; the core offers the command.
        awaitOffered(true, "the core never offered the command where the system says WebTiger is not the default")
        val standIn = session().systemBrowser as StandInBrowser
        // The stand-in is the process's: what this test has it asked is what follows.
        val before = standIn.asked.size

        choose("Make WebTiger the Default Browser, Command", afterTyping = "default")
        // Nothing of the system's, and no other app: the window is in front still, on its page.
        InstrumentationRegistry.getInstrumentation().waitForIdleSync()
        assertEquals(Lifecycle.State.RESUMED, scenario.state)
        assertEquals("Home", pageTitle())
        assertEquals("the system's settings of default apps (D4)", listOf(DefaultBrowserWay.SETTINGS), standIn.asked.drop(before))

        // The stand-in said yes, and the core, told so, offers the command no more.
        assertEquals(DefaultBrowserState.DEFAULT_BROWSER_STATE_IS_DEFAULT, standIn.says)
        awaitOffered(false, "the core went on offering the command after the system said WebTiger is the default")

        // A window launched after, saying the same, says it for itself: the command is offered again.
        scenario.close()
        open()
        awaitPage("Home")
        awaitOffered(true, "a later window's launch did not say again that WebTiger is not the default")
    }
}
