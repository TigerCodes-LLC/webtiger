// What is playing among a window's tabs (110) in the app, on a device, in fake mode: the real
// core and the real WebView. A page of the suite's own plays a sound (silence, as a sound file)
// when its button is touched, and says in its title whether it plays. Pause Playback, a command
// of the command bar, pauses it; Resume Playback plays it again; a pause in the page itself
// leaves neither offered. The row at the sidebar's foot needs a window wide enough for a
// sidebar: where the device's is, it is tried too (its button, and its name going to the tab
// from another); on a phone, the commands only. Going to a tab of another Space is not tried
// here: a device test may not make a Space (the window's model is tested going there on the JVM).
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
import org.junit.After
import org.junit.Assert.assertFalse
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
internal class AppPlayingTest {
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

    /** The page the window shows, to be touched. */
    private fun page(): WebView {
        var found: WebView? = null
        scenario.onActivity { activity -> found = webViewIn(activity.window.decorView) }
        return found ?: throw AssertionError("the window shows no page")
    }

    /** Touches a button of the page the window shows. */
    private fun press(button: String) {
        PageTouch.awaitShown(page())
        PageTouch.tap(page(), button)
    }

    /** Sends the tab in front to a page of the test site, and waits for it by its title. */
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
    private fun offered(row: String, afterTyping: String) {
        compose.onNodeWithTag("address-field").performClick()
        compose.onNodeWithTag("address-field").performTextReplacement(afterTyping)
        try {
            compose.waitUntil(15_000) { row in rows() }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("\"$afterTyping\" never offered <$row>; the list is ${rows()}")
        }
    }

    /** Types in the address field, and presses the row of the list that says this. */
    private fun choose(row: String, afterTyping: String) {
        offered(row, afterTyping)
        compose.onAllNodesWithTag("suggestion")[rows().indexOf(row)].performClick()
        compose.waitUntil(15_000) { rows().isEmpty() }
    }

    /** Types words that both commands have, and waits for the list to offer the one, and not the other. */
    private fun onlyOffered(row: String, not: String) {
        offered(row, afterTyping = "playback")
        assertFalse("<$not> is offered with <$row>: ${rows()}", not in rows())
    }

    /** Whether the window has room for a sidebar: its switch of layouts is there. */
    private fun hasRoomForSidebar(): Boolean = compose.onAllNodesWithTag("layout").fetchSemanticsNodes().isNotEmpty()

    private fun awaitTag(tag: String, present: Boolean = true) {
        compose.waitUntil(15_000) { compose.onAllNodesWithTag(tag).fetchSemanticsNodes().isNotEmpty() == present }
    }

    @Test
    fun whatPlaysIsPausedAndPlayedAgainFromTheWindow() {
        awaitPage("Home")
        go("/playing", "Ready")
        press("play")
        awaitPage("Playing")

        // The commands, on every device: offered to pause, and not to play again; paused from
        // the window, the page says so; offered to play again, and not to pause; and played
        // again. Each command chosen puts the list away.
        onlyOffered("Pause Playback, Command", not = "Resume Playback, Command")
        choose("Pause Playback, Command", afterTyping = "pause playback")
        awaitPage("Paused")
        onlyOffered("Resume Playback, Command", not = "Pause Playback, Command")
        choose("Resume Playback, Command", afterTyping = "resume playback")
        awaitPage("Playing")

        if (hasRoomForSidebar()) {
            // The row at the sidebar's foot, in a window wide enough for one: its button pauses
            // and plays; from another tab, its name brings the tab in front again. The strip is
            // put back after it, as new windows have the layout last chosen.
            compose.onNodeWithTag("layout").performClick()
            awaitTag("playing")
            compose.onNodeWithTag("playing-button").performClick()
            awaitPage("Paused")
            compose.onNodeWithTag("playing-button").performClick()
            awaitPage("Playing")
            compose.onNodeWithTag("new-tab").performScrollTo().performClick()
            awaitTag("empty-tab")
            go("/landed", "Landed")
            compose.onNodeWithTag("playing-go").performClick()
            awaitPage("Playing")
            compose.onNodeWithTag("layout").performClick()
            awaitTag("playing", present = false)
        }

        // Paused in the page itself: nothing is playing, and neither command is offered.
        press("stop")
        awaitPage("Paused")
        offered("New Tab, Command", afterTyping = "new t")
        compose.onNodeWithTag("address-field").performTextReplacement("playback")
        compose.waitUntil(15_000) { "New Tab, Command" !in rows() }
        assertFalse("nothing plays, and nothing is offered of it: ${rows()}", rows().any { "Playback" in it })
    }
}
