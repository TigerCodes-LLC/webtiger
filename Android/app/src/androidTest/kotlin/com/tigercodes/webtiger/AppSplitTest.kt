// Split view (084) in the app, on a device, in fake mode: the real core and the real WebView.
//
// A phone's window has no room for two pages: "split" finds no command there, and that is all
// this test has to say on the emulator the suite runs on, which is a phone. In a window wide
// enough for two pages (a tablet's; an emulator told it is one), the same test makes a split
// by its command, loads a page beside the first, makes each the one in use by a tap in it,
// and ends the split with both tabs kept.
package com.tigercodes.webtiger

import android.content.Context
import android.content.Intent
import android.os.SystemClock
import android.view.InputDevice
import android.view.MotionEvent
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
internal class AppSplitTest {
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

    private fun webViewsIn(view: View, found: MutableList<WebView> = mutableListOf()): List<WebView> {
        if (view is WebView) {
            found += view
        } else if (view is ViewGroup) {
            for (index in 0 until view.childCount) webViewsIn(view.getChildAt(index), found)
        }
        return found
    }

    /** The pages the window shows, by their titles, from the left. */
    private fun pages(): List<String> {
        var titles = emptyList<String>()
        scenario.onActivity { activity ->
            titles =
                webViewsIn(activity.window.decorView)
                    .sortedBy { view -> IntArray(2).also(view::getLocationOnScreen)[0] }
                    .map { it.title.orEmpty() }
        }
        return titles
    }

    private fun page(title: String): WebView {
        var found: WebView? = null
        scenario.onActivity { activity -> found = webViewsIn(activity.window.decorView).firstOrNull { it.title == title } }
        return found ?: throw AssertionError("the window shows no page <$title>; it shows ${pages()}")
    }

    private fun awaitPages(vararg expected: String) {
        try {
            compose.waitUntil(15_000) { pages() == expected.toList() }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("the window never showed ${expected.toList()}; it shows ${pages()}")
        }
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

    /** What each row of the list says: its name, and at its end what it is. */
    private fun rows(): List<String> =
        compose.onAllNodesWithTag("suggestion").fetchSemanticsNodes().map { node ->
            node.config.getOrNull(SemanticsProperties.Text).orEmpty().joinToString(", ") { it.text }
        }

    private fun awaitRow(row: String, afterTyping: String) {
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
        awaitRow(row, afterTyping)
        compose.onAllNodesWithTag("suggestion")[rows().indexOf(row)].performClick()
    }

    /**
     * A tap in the middle of a page, given to the place the page is in as the system gives a
     * finger's to a window: the place sees it on its way down to the page.
     */
    private fun tapIn(view: WebView) {
        PageTouch.awaitShown(view)
        InstrumentationRegistry.getInstrumentation().runOnMainSync {
            val place = view.parent as ViewGroup
            val down = SystemClock.uptimeMillis()
            for ((action, after) in listOf(MotionEvent.ACTION_DOWN to 0L, MotionEvent.ACTION_UP to 40L)) {
                val event = MotionEvent.obtain(down, down + after, action, place.width / 2f, place.height / 2f, 0)
                event.source = InputDevice.SOURCE_TOUCHSCREEN
                place.dispatchTouchEvent(event)
                event.recycle()
            }
        }
    }

    /** How many pages the site was asked for. (The WebView asks for a site's icon when it likes: that is none of them.) */
    private fun asked(): Int = site.requests.count { it != "/favicon.ico" }

    /** Where the frame of the page in use begins, from the window's left, in pixels. */
    private fun frameBegins(): Float = compose.onNodeWithTag("page-frame").fetchSemanticsNode().boundsInRoot.left

    @Test
    fun twoPagesSideBySideWhereThereIsRoomAndNoSplitOfferedOnAPhone() {
        awaitPages("Home")
        awaitTabs("Home")
        val window = context.resources.configuration
        val hasRoom = window.screenWidthDp >= 641 && window.screenHeightDp >= 480
        if (!hasRoom) {
            // A phone: the list works (another command's words are found), and "split" finds
            // no command.
            awaitRow("New Tab, Command", afterTyping = "new t")
            compose.onNodeWithTag("address-field").performTextReplacement("split")
            compose.waitUntil(15_000) { "New Tab, Command" !in rows() }
            assertTrue("no split is offered on a phone: ${rows()}", rows().none { "Split" in it })
            return
        }

        // "Split View", found by its words: an empty tab opens beside the page, in use, and
        // both tabs say they are of a split. The page there was is still shown.
        choose("Split View, Command", afterTyping = "split v")
        awaitTabs("Home (In Split View)", "New Tab (In Split View)")
        awaitPages("Home")
        assertEquals("the empty tab's words are beside the page", 1, compose.onAllNodesWithTag("empty-tab").fetchSemanticsNodes().size)
        assertTrue("the frame is round the empty tab, after the page", frameBegins() > 0f)

        // An address typed loads beside the first page: two pages, in the order they were made.
        compose.onNodeWithTag("address-field").performTextReplacement(site.url("/landed"))
        compose.onNodeWithTag("address-field").performImeAction()
        awaitPages("Home", "Landed")
        awaitTabs("Home (In Split View)", "Landed (In Split View)")
        val asked = asked()

        // A tap in the first page makes it the one in use: the frame is its own. A tap in the
        // second gives it back. Nothing is loaded by either.
        tapIn(page("Home"))
        compose.waitUntil(15_000) { frameBegins() == 0f }
        tapIn(page("Landed"))
        compose.waitUntil(15_000) { frameBegins() > 0f }
        assertEquals("a tap in a page loads nothing", asked, asked())

        // "Close Split": the page in use alone, and both tabs, neither of a split.
        choose("Close Split, Command", afterTyping = "close sp")
        awaitPages("Landed")
        awaitTabs("Home", "Landed")
        assertEquals(0, compose.onAllNodesWithTag("page-frame").fetchSemanticsNodes().size)
        assertEquals("ending a split loads nothing", asked, asked())
    }
}
