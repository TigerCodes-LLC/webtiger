// An imported file (085) in the app, on a device, in fake mode: the real core and the real
// WebView. The file is one the launch gives in the place of the system's picker, which is the
// system's own screen and no test's to put up. The command, found by its words, opens the
// page; the file is handed to the real core, which says what it holds, and the page says it in
// words before anything is made; a file that is none is refused in words; and with no file
// given there is none to choose, and no picker.
//
// Nothing is made into Spaces here. The suite's tests share one core, whose store is the
// process's: a Space once made is there for every test after, and nothing takes one away. The
// making is the real core's through the page's model on the JVM (ThroughTheCoreTest), and the
// page's own test's (ImportTest); on a device it was done by hand (085 §8).
package com.tigercodes.webtiger

import android.content.Context
import android.content.Intent
import android.view.View
import android.view.ViewGroup
import android.webkit.WebView
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.junit4.accessibility.enableAccessibilityChecks
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.tryPerformAccessibilityChecks
import androidx.lifecycle.Lifecycle
import androidx.test.core.app.ActivityScenario
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.tigercodes.webtiger.core.CoreClient
import com.tigercodes.webtiger.core.v1.QuerySpaces
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.ui.LaunchOptions
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
internal class AppImportTest {
    @get:Rule val compose = createEmptyComposeRule()

    private lateinit var scenario: ActivityScenario<MainActivity>
    private val context: Context get() = ApplicationProvider.getApplicationContext()
    private val site get() = AppWindowTest.site

    /** The pages of the site the file names: none of them is asked for by reading it. */
    private val named = listOf("/landed", "/find", "/links", "/sized")

    /**
     * A portable file as an importer writes one (002 §6): a Space with a Favourite, a Group of
     * one Site, a Site whose address is a script, and a tab; a Space with nothing in it; a
     * link rule; and a tab that was put away from the first Space (086). Its addresses are the
     * test site's, and its Spaces' names no other test's.
     */
    private val file: String
        get() {
            fun page(path: String) = "\"address\":\"${site.url(path)}\""
            return """
                {"format":"webtiger.portable","version":1,"source":{"app":"arc"},
                 "login_sets":[{"key":"a","name":"Personal"}],
                 "spaces":[
                  {"name":"Brought One","colour":"#0A84FF","login_set":"a",
                   "favourites":[{"kind":"site","title":"Landing",${page("/landed")}}],
                   "sites":[{"kind":"group","name":"Clients","children":[{"kind":"site","title":"Finding",${page("/find")}}]},
                            {"kind":"site","title":"Script","address":"javascript:alert(1)"}],
                   "tabs":[{"title":"Linking",${page("/links")}}]},
                  {"name":"Brought Two","login_set":"a"}],
                 "link_rules":[{"match":"contains","pattern":"meet","target":"quick_window"},
                               {"match":"equals","pattern":"example.com/board","target":"space","space":0}],
                 "archive":[{"title":"Old page",${page("/sized")},"archived_at":1722643200000,"space":0}]}
                """.trimIndent()
        }

    /** Starts the window in fake mode, with a file in the picker's place or with none. */
    private fun launch(file: String?) {
        InstrumentationRegistry.getInstrumentation().setInTouchMode(true)
        val intent =
            Intent(context, MainActivity::class.java)
                .putExtra(MainActivity.EXTRA_FAKE, true)
                // The process's one start address: the app's core starts once, and every window
                // of every test after this one opens on it.
                .putExtra(MainActivity.EXTRA_FAKE_START, site.url("/"))
        // The file is this window's alone: the core, which every test shares, is told nothing of it.
        if (file != null) intent.putExtra(MainActivity.EXTRA_FAKE_IMPORT, file)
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

    /** The app's core, which every test of the process shares. */
    private fun theCore(): CoreClient {
        var running: CoreClient? = null
        scenario.onActivity { activity -> running = (activity.application as WebTigerApp).session(LaunchOptions(fake = true)).getOrNull()?.core }
        return checkNotNull(running) { "the app has no core" }
    }

    /** How many Spaces the core has. */
    private fun spaces(): Int = runBlocking { theCore().request(Request(query_spaces = QuerySpaces())) }.spaces_page?.spaces?.size ?: -1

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

    /** Opens the import page by its command, found by its words. */
    private fun openImport() {
        compose.onNodeWithTag("address-field").performClick()
        compose.onNodeWithTag("address-field").performTextReplacement("import")
        val row = "Import…, Command"
        try {
            compose.waitUntil(15_000) { row in rows() }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("\"import\" never offered <$row>; the list is ${rows()}")
        }
        compose.onAllNodesWithTag("suggestion")[rows().indexOf(row)].performClick()
        awaitTag("import-choose")
    }

    /** How often the site was asked for any page the file names. */
    private fun askedForTheFilesPages(): Int = site.requests.count { it in named }

    @Test
    fun aFileIsReadByTheRealCoreAndShownInWordsWithNothingMade() {
        compose.enableAccessibilityChecks()
        launch(file)
        awaitPage("Home")
        val spaces = spaces()
        val asked = askedForTheFilesPages()

        // The page, by its command; and the file, in the picker's place. What it holds is
        // said before anything is made: where it came from, its Spaces, the counts, and what
        // would be left out, in words.
        openImport()
        compose.onRoot().tryPerformAccessibilityChecks()
        press("import-choose")
        awaitTag("import-source")
        assertEquals(listOf("From Arc"), texts("import-source"))
        assertEquals(listOf("Brought One", "Brought Two"), texts("import-space"))
        assertEquals(listOf("Spaces: 2"), texts("import-count-spaces"))
        assertEquals(listOf("Groups: 1"), texts("import-count-groups"))
        assertEquals(listOf("Sites: 1"), texts("import-count-sites"))
        assertEquals(listOf("Favourites: 1"), texts("import-count-favourites"))
        assertEquals(listOf("Tabs: 1"), texts("import-count-tabs"))
        assertEquals(listOf("Archived tabs: 1"), texts("import-count-archived"))
        assertEquals(listOf("Link rules: 1"), texts("import-count-link-rules"))
        assertEquals(
            listOf("Sites and tabs whose address is not a web address: 1", "Link rules that could not be kept: 1"),
            texts("import-left-out"),
        )
        assertTrue("its Spaces can be added", exists("import-apply"))
        compose.onRoot().tryPerformAccessibilityChecks()

        // "Cancel": the page is put away, the core is told it is done with the file, and
        // nothing was made or loaded.
        press("import-cancel")
        awaitGone("import-page")
        assertEquals("no Space was made", spaces, spaces())
        assertEquals("reading the file asked the site for nothing of it", asked, askedForTheFilesPages())
        assertEquals("the window is where it was", "Home", pageTitle())
    }

    @Test
    fun aFileThatIsNoneIsRefusedInWordsAndWithNoFileThereIsNoneToChoose() {
        launch("a list of links, and no file that an importer wrote")
        awaitPage("Home")
        val spaces = spaces()
        openImport()
        press("import-choose")
        awaitTag("import-refusal")
        assertEquals(listOf("This is neither a file that “webtiger import” wrote nor a file of bookmarks."), texts("import-refusal"))
        assertTrue("another can be chosen", exists("import-choose"))
        assertFalse(exists("import-apply"))
        press("import-cancel")
        awaitGone("import-page")
        assertEquals(spaces, spaces())
        scenario.close()

        // With no file given, fake mode has none to choose and says so: the system's picker
        // is not put on the screen, and the window is still the one in front.
        launch(null)
        awaitPage("Home")
        openImport()
        press("import-choose")
        awaitTag("import-refusal")
        assertEquals(listOf("The file could not be read."), texts("import-refusal"))
        assertEquals("nothing of the system's is over the window", Lifecycle.State.RESUMED, scenario.state)
        press("import-cancel")
        awaitGone("import-page")
    }
}
