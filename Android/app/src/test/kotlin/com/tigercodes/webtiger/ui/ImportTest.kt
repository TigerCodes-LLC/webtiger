// The import page (085 §3.4), drawn in the window against a scripted core: the command opens
// it; the file a suite gave in the picker's place is handed to the core; what the core says it
// holds is said in words before anything is made; "Import" has the Spaces made and says how
// many; a file that is refused is said in words; and the page, put away, tells the core it is
// done with the file. A window of a test has no picker, and a private window no page.
package com.tigercodes.webtiger.ui

import android.net.Uri
import androidx.activity.ComponentActivity
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.test.core.app.ApplicationProvider
import com.tigercodes.webtiger.MainActivity
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.AddressSuggestion
import com.tigercodes.webtiger.core.v1.AddressView
import com.tigercodes.webtiger.core.v1.Error
import com.tigercodes.webtiger.core.v1.ImportApplied
import com.tigercodes.webtiger.core.v1.ImportNote
import com.tigercodes.webtiger.core.v1.ImportRead
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.core.v1.Response
import com.tigercodes.webtiger.core.v1.TabSummary
import com.tigercodes.webtiger.core.v1.TabView
import com.tigercodes.webtiger.core.v1.WindowSnapshot
import com.tigercodes.webtiger.design.WebTigerTheme
import com.tigercodes.webtiger.webview.FakePages
import com.tigercodes.webtiger.webview.SystemWebViewEngine
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.cancel
import org.junit.After
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import java.io.File

@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h900dp-notnight-xhdpi")
class ImportTest {
    @get:Rule val compose = createAndroidComposeRule<ComponentActivity>()

    @get:Rule val folder = TemporaryFolder()

    /** The code the core refuses a file with; null, and it says what the file holds. */
    private var refusesBy: String? = null

    /** The code the core refuses to make the Spaces with; null, and it makes them. */
    private var refusesToMakeBy: String? = null

    /** What the core says a file holds. */
    private var says =
        ImportRead(
            source = "arc",
            space_names = listOf("Work", "", "Play"),
            groups = 31,
            sites = 212,
            favourites = 9,
            tabs = 40,
            archived = 120,
            link_rules = 2,
            left_out =
                listOf(
                    ImportNote(code = "import.addresses_refused", count = 3),
                    ImportNote(code = "file.arc.boosts", count = 4),
                    ImportNote(code = "import.link_rules", count = 6),
                    ImportNote(code = "file.arc.other", count = 1),
                ),
        )

    private fun script(request: Request): Response {
        val part = request.read_import
        return when {
            part != null && part.last -> refusesBy?.let { Response(error = Error(code = it)) } ?: Response(import_read = says)
            request.apply_import != null ->
                refusesToMakeBy?.let { Response(error = Error(code = it)) } ?: Response(import_applied = ImportApplied(space_ids = listOf(7L, 8L, 9L)))
            else -> windowScript(request)
        }
    }

    private val core = ScriptedCore(::script)
    private val scope = CoroutineScope(Dispatchers.Unconfined)
    private val session = BrowserSession(core, SystemWebViewEngine(FakePages()), scope)
    private val model = BrowserModel(session)

    /** The file a suite gives in the picker's place. */
    private val file = "{\"format\":\"webtiger.portable\"}".toByteArray()

    @After
    fun end() {
        scope.cancel()
    }

    /** The window as the core says it is: one tab, with a page; private or not. */
    private fun said(private: Boolean = false): WindowSnapshot =
        WindowSnapshot(
            window_id = 1,
            tab = TabView(tab_id = 2, web_view_id = 4, address = AddressView(url = "https://example.com/", display = "example.com")),
            tabs = listOf(TabSummary(tab_id = 2, host = "example.com")),
            private_window = private,
        )

    /** Draws the window, with the file a suite gave or with none, and says what the core says of it. */
    private fun show(source: ImportSource? = ImportSource.Given(file), window: WindowSnapshot = said()) {
        compose.setContent {
            WebTigerTheme { if (source == null) BrowserWindow(session, model) else BrowserWindow(session, model, importSource = source) }
        }
        compose.waitForIdle()
        compose.runOnIdle { core.emit(window, subscription = 3) }
        compose.waitForIdle()
    }

    /** Opens the page as the command bar does: by the row for the command that was offered. */
    private fun open() {
        compose.runOnIdle {
            model.commandsToAsk()
            assertTrue(model.chooseOfTheCommandBar(AddressSuggestion(command = "import.open", title = "Import…")))
        }
        compose.waitForIdle()
    }

    /** What the core was asked, in order, of what this page asks: each part of a file by its length. */
    private fun asked(): List<String> =
        core.requests.mapNotNull { request ->
            val part = request.read_import
            when {
                part != null -> "${part.part.size}${if (part.last) "!" else ""}"
                request.apply_import != null -> "apply"
                request.forget_import != null -> "forget"
                else -> null
            }
        }

    private fun exists(tag: String): Boolean = compose.onAllNodesWithTag(tag).fetchSemanticsNodes().isNotEmpty()

    private fun press(tag: String) {
        compose.onNodeWithTag(tag).performScrollTo().performClick()
        compose.waitForIdle()
    }

    /** What every text with a tag says, in order. */
    private fun texts(tag: String): List<String> =
        compose.onAllNodesWithTag(tag).fetchSemanticsNodes().map { node ->
            node.config.getOrNull(SemanticsProperties.Text).orEmpty().joinToString("") { it.text }
        }

    @Test
    fun theCommandOpensThePageAndAFileIsShownBeforeAnythingIsMade() {
        show()
        assertFalse(exists("import-page"))
        open()
        assertTrue(exists("import-page"))
        assertTrue(exists("import-choose"))
        assertFalse("nothing is refused before anything is chosen", exists("import-refusal"))
        assertEquals("nothing is asked until a file is chosen", emptyList<String>(), asked())

        // The file, in the picker's place: handed to the core, and what the core says of it
        // is said in words, with nothing made.
        press("import-choose")
        assertEquals(listOf("${file.size}!"), asked())
        assertArrayEquals(file, core.requests.firstNotNullOf { it.read_import }.part.toByteArray())
        compose.onNodeWithTag("import-source").assertTextEquals("From Arc")
        assertEquals(listOf("Work", "A Space with no name", "Play"), texts("import-space"))
        compose.onNodeWithTag("import-count-spaces").assertTextEquals("Spaces: 3")
        compose.onNodeWithTag("import-count-groups").assertTextEquals("Groups: 31")
        compose.onNodeWithTag("import-count-sites").assertTextEquals("Sites: 212")
        compose.onNodeWithTag("import-count-favourites").assertTextEquals("Favourites: 9")
        compose.onNodeWithTag("import-count-tabs").assertTextEquals("Tabs: 40")
        compose.onNodeWithTag("import-count-archived").assertTextEquals("Archived tabs: 120")
        compose.onNodeWithTag("import-count-link-rules").assertTextEquals("Link rules: 2")
        assertEquals(
            listOf(
                "Sites and tabs whose address is not a web address: 3",
                "Link rules that could not be kept: 6",
                "Left out when the file was written: 5",
            ),
            texts("import-left-out"),
        )
        assertFalse(exists("import-choose"))
        assertFalse(exists("import-none"))

        // "Import": the core is asked to make them, and the page says how many were made.
        press("import-apply")
        assertEquals(listOf("${file.size}!", "apply"), asked())
        compose.onNodeWithTag("import-added").assertTextEquals("Spaces added: 3")
        assertFalse(exists("import-apply"))
        assertFalse(exists("import-cancel"))

        // "Done" puts the page away; the core, which has forgotten the file, is told nothing.
        press("import-done")
        assertFalse(exists("import-page"))
        assertFalse(model.asksForImport)
        assertEquals(listOf("${file.size}!", "apply"), asked())
    }

    @Test
    fun aFileThatIsRefusedIsSaidInWordsAndAnotherCanBeChosen() {
        refusesBy = "portable.malformed"
        show()
        open()
        press("import-choose")
        compose.onNodeWithTag("import-refusal").assertTextEquals("This is neither a file that “webtiger import” wrote nor a file of bookmarks.")
        assertTrue("another can be chosen", exists("import-choose"))
        assertFalse(exists("import-apply"))
        // The next is one the core takes: why the last was not is said no more.
        refusesBy = null
        press("import-choose")
        assertFalse(exists("import-refusal"))
        assertTrue(exists("import-apply"))
        // "Cancel" puts the page away, and the core is told it is done with the file.
        press("import-cancel")
        assertFalse(exists("import-page"))
        assertEquals(listOf("${file.size}!", "${file.size}!", "forget"), asked())
        // Opened again, the page is a new one: nothing of the last file is on it.
        open()
        assertTrue(exists("import-choose"))
        assertFalse(exists("import-source"))
    }

    @Test
    fun eachRefusalIsSaidInItsOwnWordsAndNeverAsItsCode() {
        val words =
            mapOf(
                "portable.newer" to "This file was written by a newer WebTiger. Update WebTiger to import it.",
                "portable.wrong_format" to "This is not a file that “webtiger import” wrote.",
                "import.too_large" to "The file is too large to import.",
                "something.else" to "The file could not be read.",
            )
        show()
        open()
        for ((code, said) in words) {
            refusesBy = code
            press("import-choose")
            compose.onNodeWithTag("import-refusal").assertTextEquals(said)
        }
        val resources = ApplicationProvider.getApplicationContext<android.content.Context>().resources
        assertEquals("There is no room for more Spaces.", resources.getString(importRefusalWords("import.no_room")))
        assertEquals("The Spaces could not be added.", resources.getString(importRefusalWords("import.not_made")))
    }

    @Test
    fun aMakingThatIsRefusedIsSaidInWordsWhereItCanBeTriedAgain() {
        show()
        open()
        press("import-choose")
        // The store would not: what the file holds is still on the page, with words for
        // what went wrong, and "Import" is there to press again.
        refusesToMakeBy = "store.query"
        press("import-apply")
        compose.onNodeWithTag("import-refusal").assertTextEquals("The Spaces could not be added.")
        assertEquals(listOf("Work", "A Space with no name", "Play"), texts("import-space"))
        assertTrue(exists("import-apply"))
        // No room: the core has dropped the file, and the page is where another is chosen.
        refusesToMakeBy = "import.no_room"
        press("import-apply")
        compose.onNodeWithTag("import-refusal").assertTextEquals("There is no room for more Spaces.")
        assertTrue(exists("import-choose"))
        assertFalse(exists("import-apply"))
        assertFalse(exists("import-space"))
        // Chosen again, and made: nothing is said of what went wrong before.
        refusesToMakeBy = null
        press("import-choose")
        assertFalse(exists("import-refusal"))
        press("import-apply")
        compose.onNodeWithTag("import-added").assertTextEquals("Spaces added: 3")
        assertFalse(exists("import-refusal"))
    }

    @Test
    fun aFileWithNoSpaceInItSaysSoAndHasNothingToImport() {
        says = ImportRead(source = "arc", left_out = listOf(ImportNote(code = "import.spaces_over", count = 2)))
        show()
        open()
        press("import-choose")
        compose.onNodeWithTag("import-none").assertTextEquals("There is no Space in this file.")
        compose.onNodeWithTag("import-source").assertTextEquals("From Arc")
        assertEquals(listOf("Spaces there is no room for: 2"), texts("import-left-out"))
        assertFalse("there is nothing to import", exists("import-apply"))
        assertFalse(exists("import-space"))
        assertFalse(exists("import-count-spaces"))
        assertTrue(exists("import-cancel"))
    }

    @Test
    fun aFileFromAnAppTheShellHasNoWordsForSaysNothingOfWhereItCameFrom() {
        says = says.copy(source = "another", left_out = emptyList())
        show()
        open()
        press("import-choose")
        assertFalse(exists("import-source"))
        assertFalse(exists("import-left-out"))
        assertEquals("nothing left out, and no heading for it", 0, compose.onAllNodesWithText("Left out or changed").fetchSemanticsNodes().size)
        assertEquals(listOf("Work", "A Space with no name", "Play"), texts("import-space"))
    }

    @Test
    fun theSystemsBackPutsThePageAwayAndTheCoreIsToldItIsDoneWithTheFile() {
        show()
        open()
        press("import-choose")
        assertTrue(exists("import-apply"))
        compose.runOnIdle { compose.activity.onBackPressedDispatcher.onBackPressed() }
        compose.waitForIdle()
        assertFalse(exists("import-page"))
        assertTrue("the window is still there: Back put the page away, and nothing else", exists("address-field"))
        assertEquals(listOf("${file.size}!", "forget"), asked())
    }

    @Test
    fun aWindowOfATestHasNoPickerAndNoFileToChoose() {
        // Drawn as every test of the window draws it, with nothing said of where a file
        // comes from: "Choose File…" has no file, says so, and puts nothing on the screen.
        show(source = null)
        open()
        press("import-choose")
        compose.onNodeWithTag("import-refusal").assertTextEquals("The file could not be read.")
        assertEquals(emptyList<String>(), asked())
        // And so it is in fake mode with no file given; with one, that is the file.
        val none = MainActivity.importSource(LaunchOptions(fake = true)) as ImportSource.Given
        assertNull(none.file)
        val given = MainActivity.importSource(LaunchOptions(fake = true, importFile = "a file’s text")) as ImportSource.Given
        assertArrayEquals("a file’s text".toByteArray(Charsets.UTF_8), given.file)
        // Only the app started for real has the picker, whatever a launch says of a file.
        assertEquals(ImportSource.Picker, MainActivity.importSource(LaunchOptions()))
        assertEquals(ImportSource.Picker, MainActivity.importSource(LaunchOptions(importFile = "a file’s text")))
    }

    @Test
    fun aPrivateWindowHasNoImport() {
        show(window = said(private = true))
        assertFalse(model.canImport)
        assertFalse(model.barCommands().any { it.name == "import.open" })
        compose.runOnIdle { model.openImport() }
        compose.waitForIdle()
        assertFalse(model.asksForImport)
        assertFalse(exists("import-page"))
    }

    @Test
    fun aWindowThatIsNotOpenHasNoImport() {
        val unopened = BrowserModel(session)
        assertFalse(unopened.canImport)
        unopened.openImport()
        assertFalse(unopened.asksForImport)
    }

    @Test
    fun aChosenFileIsReadFromWhereTheSystemSaysItIs() {
        val resolver = ApplicationProvider.getApplicationContext<android.content.Context>().contentResolver
        val there = folder.newFile("spaces.json").also { it.writeBytes(ByteArray(8) { index -> index.toByte() }) }
        assertArrayEquals(ByteArray(8) { it.toByte() }, (chosenFile(resolver, Uri.fromFile(there), most = 8) as Chosen.File).bytes)
        assertEquals(Chosen.TooLarge, chosenFile(resolver, Uri.fromFile(there), most = 7))
        // One that is not there cannot be read.
        assertEquals(Chosen.Unreadable, chosenFile(resolver, Uri.fromFile(File(folder.root, "none.json"))))
    }
}
