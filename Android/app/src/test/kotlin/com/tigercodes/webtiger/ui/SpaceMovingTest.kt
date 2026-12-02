// A tab moved to another Space (090), with a scripted core: the command in a tab's own menu,
// the page it opens and what the page says of each Space, what a press asks of the core, and
// what is said when the core will not.
package com.tigercodes.webtiger.ui

import androidx.activity.ComponentActivity
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTouchInput
import com.tigercodes.webtiger.core.CoreClient
import com.tigercodes.webtiger.core.CoreError
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.Ack
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.core.v1.Response
import com.tigercodes.webtiger.core.v1.SpaceSummary
import com.tigercodes.webtiger.core.v1.SpacesPage
import com.tigercodes.webtiger.core.v1.TabSummary
import com.tigercodes.webtiger.design.WebTigerTheme
import com.tigercodes.webtiger.webview.FakePages
import com.tigercodes.webtiger.webview.SystemWebViewEngine
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.cancel
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** A core whose answers to a move wait, while it is told to hold them, until the test lets each go. */
private class HeldMoves(private val core: ScriptedCore) : CoreClient by core {
    var holds = false
    val held = ArrayList<CompletableDeferred<Unit>>()

    override suspend fun request(request: Request): Response {
        val answer = runCatching { core.request(request) }
        if (holds && request.move_tab_to_space != null) CompletableDeferred<Unit>().also { held.add(it) }.await()
        return answer.getOrThrow()
    }
}

@RunWith(RobolectricTestRunner::class)
class SpaceMovingTest {
    @get:Rule val compose = createAndroidComposeRule<ComponentActivity>()

    private val scope = CoroutineScope(Dispatchers.Unconfined)

    /** What the scripted core lists: the Space the window shows, one with logins of its own, and one that shares the first's. */
    private var listed =
        listOf(
            SpaceSummary(space_id = 1, name = "", logins = 1),
            SpaceSummary(space_id = 2, name = "Work", logins = 2, colour = "blue"),
            SpaceSummary(space_id = 3, name = "Project", logins = 1),
        )

    /** The code the scripted core refuses a move with; null, and it does it. */
    private var refusal: String? = null

    /** Nothing reaches it. */
    private var fails = false
    private val scripted = ScriptedCore(::script)
    private val core = HeldMoves(scripted)

    private fun script(request: Request): Response =
        when {
            request.query_spaces != null -> Response(spaces_page = SpacesPage(spaces = listed))
            request.move_tab_to_space != null -> {
                if (fails) throw CoreError.NotSent(1)
                refusal?.let { throw CoreError.Refused(it, "tab_id") }
                Response(ack = Ack())
            }
            else -> windowScript(request)
        }

    @After
    fun end() {
        scope.cancel()
    }

    /**
     * A window that the core says shows the Space 1, with a tab that has a page and one that is
     * empty; a private one, where `private` says so. Its model.
     */
    private fun aWindow(private: Boolean = false): BrowserModel {
        val session = BrowserSession(core, SystemWebViewEngine(FakePages()), scope)
        val model = BrowserModel(session, asPrivate = private)
        compose.setContent { WebTigerTheme { BrowserWindow(session, model) } }
        compose.waitForIdle()
        val tabs = listOf(TabSummary(tab_id = 2, title = "Mail", host = "mail.example.com"), TabSummary(tab_id = 5))
        scripted.emit(snapshot().copy(space_id = 1, tabs = tabs, private_window = private), subscription = 3)
        compose.waitForIdle()
        return model
    }

    private fun exists(tag: String): Boolean = compose.onAllNodesWithTag(tag).fetchSemanticsNodes().isNotEmpty()

    /** The moves the core was asked for, in order: each "tab to space". */
    private fun moves(): List<String> = scripted.requests.mapNotNull { it.move_tab_to_space }.map { "${it.tab_id} to ${it.space_id}" }

    /** How often the core was asked for the Spaces. */
    private fun listings(): Int = scripted.requests.count { it.query_spaces != null }

    /** Opens the menu of the tab that is `place`th in the strip. */
    private fun menuOf(place: Int) {
        compose.onAllNodesWithTag("tab")[place].performScrollTo().performTouchInput { longClick() }
        compose.waitForIdle()
    }

    /** Opens the page for the tab that is `place`th in the strip, from its menu. */
    private fun askToMove(place: Int) {
        menuOf(place)
        compose.onNodeWithTag("move-to-space").assertTextEquals("Move to Space…").performClick()
        compose.waitForIdle()
    }

    /** What a row of the page says, to a screen reader and to the eye: its texts, in order. */
    private fun said(tag: String): List<String> =
        compose.onNodeWithTag(tag).fetchSemanticsNode().config.getOrNull(SemanticsProperties.Text).orEmpty().map { it.text }

    @Test
    fun aTabsMenuOpensThePageThatListsTheOtherSpacesAndSaysWhichHaveOtherLogins() {
        aWindow()
        assertFalse(exists("space-move"))
        assertEquals(0, listings())

        askToMove(0)

        assertTrue("the page is open", exists("space-move"))
        assertEquals("the Spaces are asked for as it opens", 1, listings())
        compose.onNodeWithText("Move to Space").assertExists()
        // Every Space but the tab's own, in the core's order; and under the one whose logins
        // are others, what that means for the tab.
        assertFalse("the Space the tab is in is not one to move it to", exists("space-move-1"))
        assertEquals(listOf("Work", "Other logins: its page loads again there."), said("space-move-2"))
        assertEquals(listOf("Project"), said("space-move-3"))
        assertFalse(exists("space-move-none"))
        assertFalse(exists("space-move-refusal"))
        assertEquals("opening the page moves nothing", emptyList<String>(), moves())
    }

    @Test
    fun aSpacePressedIsWhereTheTabGoesAndThePageCloses() {
        aWindow()
        askToMove(0)

        compose.onNodeWithTag("space-move-3").performClick()
        compose.waitForIdle()

        assertEquals("the tab whose menu it was, to the Space pressed", listOf("2 to 3"), moves())
        assertFalse("the page closes", exists("space-move"))
    }

    @Test
    fun anEmptyTabHasTheCommandTooAndIsTheOneMoved() {
        aWindow()

        // It has nothing to keep and nowhere to go along its row: its menu is this command.
        askToMove(1)
        compose.onNodeWithTag("space-move-2").performClick()
        compose.waitForIdle()

        assertEquals(listOf("5 to 2"), moves())
    }

    @Test
    fun aMoveTheCoreWillNotDoSaysWhyAndThePageStays() {
        aWindow()
        askToMove(0)
        // The core's own code where the page has words for it; and that the tab could not be
        // moved for any other (one that has words of its own somewhere else among them: they
        // are not this page's to say), and for a core that nothing reaches.
        for ((code, words) in listOf(
            "space.unknown" to "That Space isn’t there any more.",
            "tab.unknown" to "That tab isn’t there any more.",
            "tab.private" to "The tab couldn’t be moved.",
            "space.only" to "The tab couldn’t be moved.",
            null to "The tab couldn’t be moved.",
        )) {
            refusal = code
            fails = code == null
            compose.onNodeWithTag("space-move-2").performClick()
            compose.waitForIdle()
            assertTrue("the page stays ($code)", exists("space-move"))
            compose.onNodeWithTag("space-move-refusal").assertTextEquals(words)
        }
        assertEquals(List(5) { "2 to 2" }, moves())

        // Tried again and done, the page closes; and one opened after says nothing of before.
        refusal = null
        fails = false
        compose.onNodeWithTag("space-move-2").performClick()
        compose.waitForIdle()
        assertFalse(exists("space-move"))
        askToMove(0)
        assertFalse(exists("space-move-refusal"))
    }

    @Test
    fun cancelAndTheSystemsBackPutThePageAwayWithNothingMoved() {
        aWindow()
        askToMove(0)
        compose.onNodeWithTag("space-move-cancel").assertTextEquals("Cancel").performClick()
        compose.waitForIdle()
        assertFalse(exists("space-move"))

        askToMove(0)
        assertEquals("asked for anew each time the page opens", 2, listings())
        compose.runOnIdle { compose.activity.onBackPressedDispatcher.onBackPressed() }
        compose.waitForIdle()
        assertFalse(exists("space-move"))
        assertEquals(emptyList<String>(), moves())
    }

    @Test
    fun theOnlySpaceHasNowhereToSendATab() {
        listed = listed.take(1)
        aWindow()

        askToMove(0)

        compose.onNodeWithTag("space-move-none").assertTextEquals("There is no other Space yet.")
        assertFalse(exists("space-move-2"))
    }

    @Test
    fun aPrivateWindowsTabHasNoSuchCommandAndNothingLeavesItForASpace() {
        val model = aWindow(private = true)
        assertFalse(model.canMoveToSpace)

        menuOf(0)
        assertFalse("the menu has no such command", exists("move-to-space"))

        // Nor does the model open the page, or ask the core, were it asked all the same.
        compose.runOnIdle { model.askToMoveToSpace(2) }
        assertNull(model.spaceMoveAsked)
        assertEquals(0, listings())
        compose.runOnIdle {
            model.spaceMoveAsked = SpaceMoveAsk(2)
            model.moveTabToSpace(3)
        }
        assertEquals(emptyList<String>(), moves())
    }

    @Test
    fun anAnswerThatComesLateIsNotSaidOnAPageOpenedForAnotherTabNorClosesIt() {
        val model = aWindow()
        for (late in listOf("space.unknown", null)) {
            // A move is asked, and before it is answered the page is put away and opened for
            // another tab.
            refusal = late
            core.holds = true
            compose.runOnIdle {
                model.askToMoveToSpace(2)
                model.moveTabToSpace(3)
                model.closeSpaceMove()
                model.askToMoveToSpace(5)
            }
            assertEquals(1, core.held.size)

            compose.runOnIdle { core.held.removeAt(0).complete(Unit) }
            compose.waitForIdle()

            assertEquals("the other tab's page is as it was ($late)", SpaceMoveAsk(5), model.spaceMoveAsked)
            compose.runOnIdle { model.closeSpaceMove() }
        }
    }

    @Test
    fun theChoicesAreTheOtherSpacesEachWithWhetherItsLoginsAreOthers() {
        val choices = spaceMoveChoices(1, listed)
        assertEquals(listOf(2L, 3L), choices.map { it.space.space_id })
        assertEquals(listOf(true, false), choices.map { it.hasOtherLogins })
        // From a Space with logins of its own, every other has other logins.
        assertEquals(listOf(1L to true, 3L to true), spaceMoveChoices(2, listed).map { it.space.space_id to it.hasOtherLogins })
        // The only Space has nowhere to send a tab.
        assertEquals(emptyList<SpaceMoveChoice>(), spaceMoveChoices(1, listed.take(1)))
        // A Space the core did not list: nothing is known of its logins, and every Space is
        // said to have others.
        assertEquals(listOf(true, true, true), spaceMoveChoices(9, listed).map { it.hasOtherLogins })
    }

    @Test
    fun aRefusalIsSaidByACodeThePageHasWordsFor() {
        assertEquals("tab.unknown", spaceMoveRefusal("tab.unknown"))
        assertEquals("space.unknown", spaceMoveRefusal("space.unknown"))
        assertEquals("space.move_failed", spaceMoveRefusal("space.only"))
        assertEquals("space.move_failed", spaceMoveRefusal("tab.private"))
    }
}
