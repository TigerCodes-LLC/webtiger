// A page full screen in the app (112), on a device, in fake mode: the real core and the real
// WebView. A finger on the test site's button puts its box full screen: the window shows the
// WebView's view of it over everything, the system's bars hidden, with a notice of the site and
// of how to leave, which goes by itself while the page stays full screen; the system's Back
// leaves, and the window is as it was, with the same tab in front. A new tab, from a keyboard's
// keys, takes the page out of sight: the core has it leave, and the window shows the new tab.
package com.tigercodes.webtiger

import android.content.Context
import android.content.Intent
import android.os.SystemClock
import android.view.KeyEvent
import android.view.View
import android.view.ViewGroup
import android.webkit.WebView
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performImeAction
import androidx.compose.ui.test.performTextReplacement
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.test.core.app.ActivityScenario
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
internal class AppFullScreenTest {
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

    /** Sends the tab in front to a page of the test site, and waits for it by its title. */
    private fun go(path: String, title: String) {
        compose.onNodeWithTag("address-field").performClick()
        compose.onNodeWithTag("address-field").performTextReplacement(site.url(path))
        compose.onNodeWithTag("address-field").performImeAction()
        awaitPage(title)
    }

    private fun count(tag: String): Int = compose.onAllNodesWithTag(tag).fetchSemanticsNodes().size

    private fun awaitCount(tag: String, count: Int, within: Long = 15_000) {
        try {
            compose.waitUntil(within) { count(tag) == count }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("there were never $count of <$tag>; there are ${count(tag)}, and the page says <${pageTitle()}>")
        }
    }

    /** Whether the system's bars are on the screen. */
    private fun barsShown(): Boolean {
        var shown = true
        scenario.onActivity { activity ->
            shown = ViewCompat.getRootWindowInsets(activity.window.decorView)?.isVisible(WindowInsetsCompat.Type.statusBars()) ?: true
        }
        return shown
    }

    private fun awaitBars(shown: Boolean) {
        try {
            compose.waitUntil(5_000) { barsShown() == shown }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("the system's bars were never ${if (shown) "shown" else "hidden"}")
        }
    }

    /** A finger on the page's button: its box full screen, over the window. */
    private fun fullScreen() {
        go("/full-screen", "Full screen")
        PageTouch.awaitShown(page())
        PageTouch.tap(page(), "full")
        awaitCount("full-screen", 1)
        awaitPage("Event fullscreenchange box")
    }

    /** A key of a keyboard goes down and comes up, with others held, as the system sends it to the app. */
    private fun press(code: Int, held: Int = 0) {
        val instrumentation = InstrumentationRegistry.getInstrumentation()
        val now = SystemClock.uptimeMillis()
        instrumentation.sendKeySync(KeyEvent(now, now, KeyEvent.ACTION_DOWN, code, 0, held))
        instrumentation.sendKeySync(KeyEvent(now, now, KeyEvent.ACTION_UP, code, 0, held))
        instrumentation.waitForIdleSync()
    }

    @Test
    fun aPageFullScreenIsOverTheWindowWithANoticeAndTheSystemsBackLeaves() {
        assertTrue("the system's bars, before", barsShown())
        fullScreen()
        // The notice: the site, and how to leave. And the system's bars are out of the way.
        compose.onNodeWithTag("full-screen-notice").assertTextEquals("127.0.0.1 is full screen", "Go back to leave")
        awaitBars(shown = false)
        // The notice goes by itself, and the page stays full screen.
        awaitCount("full-screen-notice", 0, within = 10_000)
        assertEquals(1, count("full-screen"))

        // The system's Back leaves; the window is as it was, its bars too.
        scenario.onActivity { activity -> activity.onBackPressedDispatcher.onBackPressed() }
        awaitCount("full-screen", 0)
        awaitPage("Event fullscreenchange none")
        awaitBars(shown = true)
    }

    @Test
    fun aNewTabTakesThePageOutOfSightAndTheCoreHasItLeave() {
        fullScreen()
        // A new tab, from a keyboard's keys, while the page is full screen.
        press(KeyEvent.KEYCODE_T, CTRL)
        awaitCount("empty-tab", 1)
        awaitCount("full-screen", 0)
        awaitBars(shown = true)
        assertFalse("no notice over the new tab", count("full-screen-notice") > 0)
        // The page left: as its tab shows once it is in front again.
        press(KeyEvent.KEYCODE_W, CTRL)
        awaitCount("empty-tab", 0)
        awaitPage("Event fullscreenchange none")
    }

    private companion object {
        const val CTRL = KeyEvent.META_CTRL_ON or KeyEvent.META_CTRL_LEFT_ON
    }
}
