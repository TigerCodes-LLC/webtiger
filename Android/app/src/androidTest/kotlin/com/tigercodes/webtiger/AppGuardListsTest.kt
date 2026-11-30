// A list a person adds to Guard (081) in the app, on a device, in fake mode: the real core,
// the real WebView, and the device's own connections. A list added through the core is
// fetched from the suite's site by the app's engine, arrives in the core, says what it is,
// and is what a page is held against: the picture it names is not asked for, and what it
// hides on this site by name is hidden; what it hides on every site is not, here (081 D6).
// Taken away, it is in force no more.
//
// There is no page of lists yet: the test asks the app's core, as the page will. What a list
// is, is the core's suite's; how the engine fetches, the adapter's.
package com.tigercodes.webtiger

import android.content.Context
import android.content.Intent
import android.view.View
import android.view.ViewGroup
import android.webkit.WebView
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performImeAction
import androidx.compose.ui.test.performTextReplacement
import androidx.test.core.app.ActivityScenario
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.tigercodes.webtiger.core.CoreClient
import com.tigercodes.webtiger.core.v1.AddGuardList
import com.tigercodes.webtiger.core.v1.GuardList
import com.tigercodes.webtiger.core.v1.QueryGuardLists
import com.tigercodes.webtiger.core.v1.RemoveGuardList
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.ui.LaunchOptions
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
internal class AppGuardListsTest {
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

    /** Sends the tab in front to an address, and waits until its page says `says`, having asked the site for `path` once more. */
    private fun load(path: String, says: (String) -> Boolean) {
        val before = asked(path)
        compose.onNodeWithTag("address-field").performClick()
        compose.onNodeWithTag("address-field").performTextReplacement(site.url(path))
        compose.onNodeWithTag("address-field").performImeAction()
        try {
            compose.waitUntil(15_000) { asked(path) > before && says(pageTitle()) }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("the page at $path never loaded; the window shows <${pageTitle()}>")
        }
    }

    /** Loads the page of kinds, and waits until its script has fetched its data: the last thing it asks for; and a moment more. */
    private fun loadThePageOfKinds() {
        val before = asked("/kinds/data")
        load("/kinds") { it == "Kinds" }
        try {
            compose.waitUntil(15_000) { asked("/kinds/data") > before }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("the page of kinds never fetched its data")
        }
        Thread.sleep(500)
    }

    /** The app's core, which every test of the process shares. */
    private fun theCore(): CoreClient {
        var running: CoreClient? = null
        scenario.onActivity { activity -> running = (activity.application as WebTigerApp).session(LaunchOptions(fake = true)).getOrNull()?.core }
        return checkNotNull(running) { "the app has no core" }
    }

    private fun lists(): List<GuardList> = runBlocking { theCore().request(Request(query_guard_lists = QueryGuardLists())) }.guard_lists?.lists.orEmpty()

    @Test
    fun aListThatIsAddedIsFetchedAndIsWhatAPageIsHeldAgainstUntilItIsTakenAway() {
        try {
            compose.waitUntil(15_000) { pageTitle() == "Home" }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("the start never showed; the window shows <${pageTitle()}>")
        }
        var added = 0L
        try {
            // With no list, the page of kinds asks for its picture, and the page with a box
            // in it is as it was written.
            var pictures = asked("/kinds/picture")
            loadThePageOfKinds()
            assertEquals("with no list, the picture is asked for", pictures + 1, asked("/kinds/picture"))
            load("/boxed") { it == "box block then block, kept block" }

            // A list is added, as the page of lists will: the app's engine fetches it from
            // the site, over the device's own connections, and the core has it.
            val fetched = asked("/lists/suite")
            added = checkNotNull(runBlocking { theCore().request(Request(add_guard_list = AddGuardList(address = site.url("/lists/suite")))) }.guard_list_added).id
            try {
                compose.waitUntil(15_000) { lists().any { it.id == added && !it.fetching } }
            } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
                throw AssertionError("the list never arrived: ${lists()}")
            }
            val list = lists().first { it.id == added }
            assertEquals("", list.error)
            assertEquals("The suite's list", list.name)
            assertTrue(list.on && list.fetched_at > 0)
            // Where each page is asked what is hidden in it, the list's rule for every site
            // is a line Guard cannot use: the rule for requests and the rule for this site
            // are in force.
            assertEquals(2 to 1, list.in_force to list.unused)
            assertEquals("fetched once", fetched + 1, asked("/lists/suite"))
            assertEquals("as nobody", null, site.headers("/lists/suite").last()["cookie"])

            // The page of kinds loaded again: the picture the list names is not asked for.
            pictures = asked("/kinds/picture")
            loadThePageOfKinds()
            assertEquals("held against the list", pictures, asked("/kinds/picture"))
            // And the page with a box: what the list hides on this site by name is hidden;
            // what it hides on every site is not, on this engine.
            load("/boxed") { it == "box block then block, kept none" }

            // Taken away: gone, with its rules.
            runBlocking { theCore().request(Request(remove_guard_list = RemoveGuardList(id = added))) }
            added = 0
            pictures = asked("/kinds/picture")
            loadThePageOfKinds()
            assertEquals("taken away, the picture is asked for again", pictures + 1, asked("/kinds/picture"))
            load("/boxed") { it == "box block then block, kept block" }
            assertTrue(lists().isEmpty())
        } finally {
            // The app's core is every test's: left with no list, whatever became of the test.
            if (added != 0L) runCatching { runBlocking { theCore().request(Request(remove_guard_list = RemoveGuardList(id = added))) } }
        }
    }
}
