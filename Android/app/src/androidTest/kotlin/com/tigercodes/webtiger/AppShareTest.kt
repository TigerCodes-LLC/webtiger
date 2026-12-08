// Sharing a page (106) in the app, on a device, in fake mode: the real core and the real WebView.
// Share… is a command of the command bar for a page. In fake mode nothing of the system's is shown
// and nothing else is started: what would have been shared goes to the session's own clipboard,
// and it is the page's address without what follows a click. A new tab, which has no page, has
// nothing to share.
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
import androidx.compose.ui.test.performTextReplacement
import androidx.lifecycle.Lifecycle
import androidx.test.core.app.ActivityScenario
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.tigercodes.webtiger.ui.LaunchOptions
import com.tigercodes.webtiger.ui.MemoryClipboard
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
internal class AppShareTest {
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

    private fun awaitPage(title: String) {
        try {
            compose.waitUntil(15_000) { pageTitle() == title }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("the page <$title> never showed; the window shows <${pageTitle()}>")
        }
    }

    /** Sends the tab in front to an address of the test site, and waits for its page by its title. */
    private fun go(path: String, title: String) {
        compose.onNodeWithTag("address-field").performClick()
        compose.onNodeWithTag("address-field").performTextReplacement(site.url(path))
        compose.onNodeWithTag("address-field").performImeAction()
        awaitPage(title)
    }

    /** What each row of the list says: its name, and at its end what it is. */
    private fun rows(): List<String> =
        compose.onAllNodesWithTag("suggestion").fetchSemanticsNodes().map { node ->
            node.config.getOrNull(SemanticsProperties.Text).orEmpty().joinToString(", ") { it.text }
        }

    /** Types in the address field, and waits for the list to have a row that says this. */
    private fun offered(row: (String) -> Boolean, what: String, afterTyping: String) {
        compose.onNodeWithTag("address-field").performClick()
        compose.onNodeWithTag("address-field").performTextReplacement(afterTyping)
        try {
            compose.waitUntil(15_000) { rows().any(row) }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("\"$afterTyping\" never offered $what; the list is ${rows()}")
        }
    }

    /** Types in the address field, and presses the row of the list that says this. */
    private fun choose(row: String, afterTyping: String) {
        offered({ it == row }, "<$row>", afterTyping)
        compose.onAllNodesWithTag("suggestion")[rows().indexOf(row)].performClick()
        compose.waitUntil(15_000) { rows().isEmpty() }
    }

    /** What the session's own clipboard holds: fake mode's, which nobody else sees. */
    private fun copied(): String? {
        var held: String? = null
        scenario.onActivity { activity ->
            val session = (activity.application as WebTigerApp).session(LaunchOptions(fake = true)).getOrNull()
            held = (session?.clipboard as? MemoryClipboard)?.copied
        }
        return held
    }

    @Test
    fun shareIsACommandForAPageAndInFakeModeGoesToTheSessionsOwnClipboard() {
        awaitPage("Home")
        go("/to-share?utm_source=news&id=7&fbclid=AbC123", "A page to share")

        choose("Share…, Command", afterTyping = "share")
        // Nothing of the system's, and no other app: the window is in front still, on its page.
        InstrumentationRegistry.getInstrumentation().waitForIdleSync()
        assertEquals(Lifecycle.State.RESUMED, scenario.state)
        assertEquals("A page to share", pageTitle())
        assertEquals("the page's address, without what follows a click", site.url("/to-share?id=7"), copied())

        // A new tab has no page: Share… is not offered there. The list is the one for what was
        // typed once it offers the page visited before, whose title has the same word in it.
        choose("New Tab, Command", afterTyping = "new t")
        offered({ it.startsWith("A page to share") }, "the page visited before", afterTyping = "share")
        assertFalse("an empty tab has nothing to share: ${rows()}", "Share…, Command" in rows())
    }
}
