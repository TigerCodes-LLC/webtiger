// A list a person adds to Guard (081) in the app, on a device, in fake mode: the real core,
// the real WebView, and the device's own connections. A list added on the page of lists, by
// its address, is fetched from the suite's site by the app's engine, arrives in the core,
// says on the page what it is, and is what a page is held against: the picture it names is
// not asked for; what it hides on this site by name is hidden; and what it hides on every
// site is hidden too, found by what the page has in it (082), so that every line of the list
// is a rule in force. Turned off it is in force no more, and taken away it is gone.
//
// What a list is, is the core's suite's; how the engine fetches, the adapter's; what the page
// does with what a core says, the page's own test's. This is the app as it is put together.
package com.tigercodes.webtiger

import android.content.Context
import android.content.Intent
import android.view.View
import android.view.ViewGroup
import android.webkit.WebView
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsOff
import androidx.compose.ui.test.assertIsOn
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

    /** From a page: the mark, "More", "Filter Lists…". The panel on the way says how many requests Guard refused for the page (083). */
    private fun openTheListsFromThePanel(refused: Int? = null) {
        awaitTag("guard-on")
        press("guard-on")
        awaitTag("guard-more")
        if (refused != null) awaitWords("guard-refused", "Refused on this page: $refused")
        press("guard-more")
        awaitTag("guard-lists")
        press("guard-lists")
        awaitTag("lists-address")
    }

    /** Done on the page of lists, which comes back to the panel; and Done there. */
    private fun putBothAway() {
        press("lists-done")
        awaitGone("lists-page")
        awaitTag("guard-done")
        press("guard-done")
        awaitGone("guard-page")
    }

    @Test
    fun aListAddedOnThePageIsFetchedAndIsWhatAPageIsHeldAgainstUntilItIsTurnedOffOrTakenAway() {
        compose.enableAccessibilityChecks()
        try {
            compose.waitUntil(15_000) { pageTitle() == "Home" }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("the start never showed; the window shows <${pageTitle()}>")
        }
        try {
            // With no list, the page of kinds asks for its picture, and the page that comes
            // to have things is as it was written.
            var pictures = asked("/kinds/picture")
            load("/grows") { it == GROWN }
            loadThePageOfKinds()
            assertEquals("with no list, the picture is asked for", pictures + 1, asked("/kinds/picture"))

            // The page of lists, from Guard's panel, which says Guard refused nothing here:
            // none, nothing to add, nothing to update.
            openTheListsFromThePanel(refused = 0)
            awaitTag("lists-none")
            compose.onNodeWithTag("lists-add").assertIsNotEnabled()
            compose.onNodeWithTag("lists-update").assertIsNotEnabled()
            compose.onRoot().tryPerformAccessibilityChecks()

            // The suite's list, by its address: the app's engine fetches it from the site,
            // over the device's own connections, and the page says what the core says of it.
            val fetched = asked("/lists/suite")
            compose.onNodeWithTag("lists-address").performTextReplacement(site.url("/lists/suite"))
            press("lists-add")
            awaitWords("list-name", "The suite's list")
            // Every line of it is a rule in force: the rule for requests, the rule for this
            // site, and the rule for every site, which is found by what a page has (082).
            awaitWords("list-in-force", "Rules in force: 3")
            assertEquals(false, exists("list-unused"))
            compose.onNodeWithTag("list-address").assertTextEquals(site.url("/lists/suite"))
            compose.onNodeWithTag("lists-address").assertTextEquals("")
            compose.onNodeWithTag("list-on").assertIsOn()
            assertTrue(exists("list-fetched"))
            assertEquals(false, exists("list-error") || exists("lists-none") || exists("lists-refusal"))
            assertEquals("fetched once", fetched + 1, asked("/lists/suite"))
            assertEquals("as nobody", null, site.headers("/lists/suite").last()["cookie"])
            compose.onRoot().tryPerformAccessibilityChecks()

            // The same address again: the core says it is there already, in words.
            compose.onNodeWithTag("lists-address").performTextReplacement(site.url("/lists/suite"))
            press("lists-add")
            awaitWords("lists-refusal", "That list is already here.")
            compose.onNodeWithTag("lists-address").assertTextEquals(site.url("/lists/suite"))
            assertEquals(1, lists().size)
            putBothAway()

            // The page of kinds loaded again: the picture the list names is not asked for.
            pictures = asked("/kinds/picture")
            loadThePageOfKinds()
            assertEquals("held against the list", pictures, asked("/kinds/picture"))
            // And the page that comes to have things: the box the list hides on every site
            // is hidden, found by its class; what the list hides on this site by name is
            // hidden; and what the list does not name is drawn.
            load("/grows") { it == "box none, late block, inner inline, kept none" }

            // The page of kinds again, held against the list: the panel says the one thing
            // Guard refused for it, the picture (what it hides is no request). Turned off:
            // nothing of the list is said to be in force, and nothing of it is.
            loadThePageOfKinds()
            openTheListsFromThePanel(refused = 1)
            awaitTag("list-on")
            press("list-on")
            awaitGone("list-in-force")
            compose.onNodeWithTag("list-on").assertIsOff()
            compose.onNodeWithTag("lists-update").assertIsNotEnabled()
            putBothAway()
            pictures = asked("/kinds/picture")
            loadThePageOfKinds()
            assertEquals("off, the picture is asked for", pictures + 1, asked("/kinds/picture"))

            // The page was loaded with the list off: nothing was refused for it. On again,
            // and taken away: gone from the page, and from the next load.
            openTheListsFromThePanel(refused = 0)
            awaitTag("list-on")
            press("list-on")
            awaitWords("list-in-force", "Rules in force: 3")
            press("list-remove")
            awaitTag("lists-none")
            assertEquals(false, exists("list-name"))
            putBothAway()
            pictures = asked("/kinds/picture")
            loadThePageOfKinds()
            assertEquals("taken away, the picture is asked for again", pictures + 1, asked("/kinds/picture"))
            load("/grows") { it == GROWN }
            assertTrue(lists().isEmpty())
        } finally {
            // The app's core is every test's: left with no list, whatever became of the test.
            for (list in runCatching { lists() }.getOrDefault(emptyList())) {
                runCatching { runBlocking { theCore().request(Request(remove_guard_list = RemoveGuardList(id = list.id))) } }
            }
        }
    }

    private companion object {
        /** What the page that comes to have things says where nothing is hidden. */
        const val GROWN = "box block, late block, inner inline, kept block"
    }
}
