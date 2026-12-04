// The Spaces in another order (091), with a scripted core: what the page that edits a Space
// says of its place, which way it can be moved, what a press asks of the core, and what is
// said when the core will not.
package com.tigercodes.webtiger.ui

import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import com.tigercodes.webtiger.core.CoreError
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.Ack
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.core.v1.Response
import com.tigercodes.webtiger.core.v1.RowStep
import com.tigercodes.webtiger.core.v1.SpaceSummary
import com.tigercodes.webtiger.core.v1.SpacesPage
import com.tigercodes.webtiger.design.WebTigerTheme
import com.tigercodes.webtiger.webview.FakePages
import com.tigercodes.webtiger.webview.SystemWebViewEngine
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

@RunWith(RobolectricTestRunner::class)
class SpaceOrderingTest {
    @get:Rule val compose = createComposeRule()

    private val scope = CoroutineScope(Dispatchers.Unconfined)

    /** What the scripted core lists, in its order: it moves a Space in it when it is asked to, as a core does. */
    private var listed =
        listOf(
            SpaceSummary(space_id = 1, name = "", logins = 1),
            SpaceSummary(space_id = 2, name = "Work", logins = 2),
            SpaceSummary(space_id = 3, name = "Project", logins = 2),
        )

    /** The code the scripted core refuses a move with; null, and it makes it. */
    private var refusal: String? = null

    /** Nothing reaches it. */
    private var fails = false
    private val core = ScriptedCore(::script)

    private fun script(request: Request): Response {
        val move = request.move_space
        return when {
            request.query_spaces != null -> Response(spaces_page = SpacesPage(spaces = listed))
            move != null -> {
                if (fails) throw CoreError.NotSent(1)
                refusal?.let { throw CoreError.Refused(it, "space_id") }
                val at = listed.indexOfFirst { it.space_id == move.space_id }
                val beside = if (move.by_ == RowStep.ROW_STEP_BACK) at - 1 else at + 1
                if (at >= 0 && beside in listed.indices) {
                    val moved = listed.toMutableList()
                    moved[at] = listed[beside]
                    moved[beside] = listed[at]
                    listed = moved
                }
                Response(ack = Ack())
            }
            else -> windowScript(request)
        }
    }

    @After
    fun end() {
        scope.cancel()
    }

    /** A window that the core says shows the Space `shown`; a private one, where `private` says so. Its model. */
    private fun aWindow(shown: Long, private: Boolean = false): BrowserModel {
        val session = BrowserSession(core, SystemWebViewEngine(FakePages()), scope)
        val model = BrowserModel(session, asPrivate = private)
        compose.setContent { WebTigerTheme { BrowserWindow(session, model) } }
        compose.waitForIdle()
        core.emit(snapshot().copy(space_id = shown, space_name = listed.firstOrNull { it.space_id == shown }?.name.orEmpty(), private_window = private), subscription = 3)
        compose.waitForIdle()
        return model
    }

    /** Opens the list of Spaces and the page that edits the one the window shows. */
    private fun edit() {
        compose.onNodeWithTag("space-chip").performClick()
        compose.waitForIdle()
        compose.onNodeWithTag("spaces-rename").performClick()
        compose.waitForIdle()
    }

    private fun exists(tag: String): Boolean = compose.onAllNodesWithTag(tag).fetchSemanticsNodes().isNotEmpty()

    /** What the core was asked of the order and of the list, in order: each move as "space back" or "space forward", each asking for the list as "list". */
    private fun asked(): List<String> =
        core.requests.mapNotNull { request ->
            val move = request.move_space
            when {
                move != null -> "${move.space_id} ${if (move.by_ == RowStep.ROW_STEP_BACK) "back" else if (move.by_ == RowStep.ROW_STEP_FORWARD) "forward" else "nowhere"}"
                request.query_spaces != null -> "list"
                else -> null
            }
        }

    private fun press(tag: String) {
        compose.onNodeWithTag(tag).performScrollTo().performClick()
        compose.waitForIdle()
    }

    @Test
    fun thePageSaysTheSpacesPlaceAndAPressMovesItAndThePageSaysWhereItNowIs() {
        aWindow(shown = 2)
        edit()
        compose.onNodeWithTag("space-order-place").assertTextEquals("Place in the list: 2 of 3")
        compose.onNodeWithTag("space-order-up").assertTextEquals("Move Up").assertIsEnabled()
        compose.onNodeWithTag("space-order-down").assertTextEquals("Move Down").assertIsEnabled()
        assertEquals(listOf("list"), asked())

        // Up: the Space the window shows, towards the start; the list is asked for again, and
        // the page, which stays, says the first, which has nowhere up to go.
        press("space-order-up")
        assertEquals(listOf("list", "2 back", "list"), asked())
        assertTrue("the page stays", exists("space-save"))
        compose.onNodeWithTag("space-order-place").assertTextEquals("Place in the list: 1 of 3")
        compose.onNodeWithTag("space-order-up").assertIsNotEnabled()
        compose.onNodeWithTag("space-order-down").assertIsEnabled()

        // Down, twice: the last, which has nowhere down to go.
        press("space-order-down")
        press("space-order-down")
        assertEquals(listOf("list", "2 back", "list", "2 forward", "list", "2 forward", "list"), asked())
        compose.onNodeWithTag("space-order-place").assertTextEquals("Place in the list: 3 of 3")
        compose.onNodeWithTag("space-order-up").assertIsEnabled()
        compose.onNodeWithTag("space-order-down").assertIsNotEnabled()
        assertFalse(exists("space-refusal"))
    }

    @Test
    fun theOnlySpaceHasNoPlaceToSay() {
        listed = listed.take(1)
        aWindow(shown = 1)
        edit()
        assertTrue("the page that edits it", exists("space-save"))
        assertFalse(exists("space-order-place"))
        assertFalse(exists("space-order-up"))
        assertFalse(exists("space-order-down"))
    }

    @Test
    fun aMoveTheCoreWillNotMakeSaysWhyAndTheListIsNotAskedForAgain() {
        aWindow(shown = 2)
        edit()
        // That the Space is not there, where the core says so; for any other code (one that
        // has words of its own somewhere else among them), and for a core that nothing
        // reaches, that the Space could not be changed.
        for ((code, words) in listOf(
            "space.unknown" to "That Space isn’t there any more.",
            "move.nowhere" to "The Space couldn’t be changed.",
            "space.only" to "The Space couldn’t be changed.",
            null to "The Space couldn’t be changed.",
        )) {
            refusal = code
            fails = code == null
            press("space-order-up")
            compose.onNodeWithTag("space-refusal").assertTextEquals(words)
            compose.onNodeWithTag("space-order-place").assertTextEquals("Place in the list: 2 of 3")
        }
        assertEquals(listOf("list") + List(4) { "2 back" }, asked())

        // Tried again and done, the page says nothing of before.
        refusal = null
        fails = false
        press("space-order-up")
        assertFalse(exists("space-refusal"))
        compose.onNodeWithTag("space-order-place").assertTextEquals("Place in the list: 1 of 3")
    }

    @Test
    fun aPrivateWindowsRowHasNoPlaceInTheListAndNothingIsAskedBeforeTheCoreSaysWhichSpace() {
        val private = aWindow(shown = 2, private = true)
        compose.runOnIdle { private.moveSpace(RowStep.ROW_STEP_BACK) }
        assertEquals(emptyList<String>(), asked())
        assertNull(private.spaceRefusal)
    }

    @Test
    fun nothingIsAskedBeforeTheCoreHasSaidWhichSpaceTheWindowShows() {
        val early = aWindow(shown = 0)
        compose.runOnIdle { early.moveSpace(RowStep.ROW_STEP_FORWARD) }
        assertEquals(emptyList<String>(), asked())
    }

    @Test
    fun whereASpaceIsAndWhichWayItCanGo() {
        assertEquals(SpacePlace(1, 3), spacePlace(1, listed))
        assertEquals(SpacePlace(2, 3), spacePlace(2, listed))
        assertEquals(SpacePlace(3, 3), spacePlace(3, listed))
        assertEquals(listOf(false, true, true), (1..3).map { SpacePlace(it, 3).canGoUp })
        assertEquals(listOf(true, true, false), (1..3).map { SpacePlace(it, 3).canGoDown })
        // A Space the list has not has no place; nor has the only Space there is.
        assertNull(spacePlace(9, listed))
        assertNull(spacePlace(1, listed.take(1)))
        assertNull(spacePlace(1, emptyList()))
    }
}
