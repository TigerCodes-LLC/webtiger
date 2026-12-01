// What cannot be undone of a Space, with a scripted core: deleting it (088 §3.7) and clearing
// its data (089 §3.6). What the page that edits a Space offers, what each question says goes,
// and what saying yes asks of the core.
package com.tigercodes.webtiger.ui

import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.Ack
import com.tigercodes.webtiger.core.v1.Error
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.core.v1.Response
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
class SpaceDeletingTest {
    @get:Rule val compose = createComposeRule()

    private val scope = CoroutineScope(Dispatchers.Unconfined)

    /** What the scripted core lists: the app's own Space, and two that share logins. */
    private var listed =
        listOf(
            SpaceSummary(space_id = 1, name = "", logins = 1),
            SpaceSummary(space_id = 2, name = "Work", logins = 2),
            SpaceSummary(space_id = 3, name = "Project", logins = 2),
        )

    /** Why the scripted core will not delete a Space, when it will not. */
    private var refusal: String? = null
    private val core = ScriptedCore(::script)

    private fun script(request: Request): Response =
        when {
            request.query_spaces != null -> Response(spaces_page = SpacesPage(spaces = listed))
            request.delete_space != null || request.forget_space_data != null -> refusal?.let { Response(error = Error(code = it)) } ?: Response(ack = Ack())
            else -> windowScript(request)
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

    /** The Spaces the core was asked to delete, in order. */
    private fun deleted(): List<Long> = core.requests.mapNotNull { it.delete_space?.space_id }

    /** The Spaces whose data the core was asked to clear, in order. */
    private fun cleared(): List<Long> = core.requests.mapNotNull { it.forget_space_data?.space_id }

    /** Presses a press of the page that edits a Space, and then a choice of its question. */
    private fun ask(press: String, choice: String) {
        compose.onNodeWithTag(press).performScrollTo().performClick()
        compose.waitForIdle()
        compose.onNodeWithTag("$press-$choice").performClick()
        compose.waitForIdle()
    }

    @Test
    fun aSpaceIsDeletedFromThePageThatEditsItAfterAQuestionThatSaysWhatGoes() {
        aWindow(shown = 2)
        edit()

        // Asked, and answered no: nothing is asked of the core, and the page is as it was.
        compose.onNodeWithTag("space-delete").performScrollTo().performClick()
        compose.waitForIdle()
        compose.onNodeWithText("Delete “Work”?").assertExists()
        // Work's logins are Project's too: they stay, and the question says so.
        compose.onNodeWithText("Its tabs, Sites, Groups and Archive will be deleted. Its history and logins are another Space’s too, and stay. This can’t be undone.").assertExists()
        compose.onNodeWithTag("space-delete-cancel").performClick()
        compose.waitForIdle()
        assertFalse("the question is put away", exists("space-delete-confirm"))
        assertEquals(emptyList<Long>(), deleted())
        assertTrue("the page stays", exists("space-delete"))

        // Asked again, and answered yes: the Space the window shows, and the list goes.
        compose.onNodeWithTag("space-delete").performScrollTo().performClick()
        compose.waitForIdle()
        compose.onNodeWithTag("space-delete-confirm").performClick()
        compose.waitForIdle()
        assertEquals(listOf(2L), deleted())
        assertFalse("the list goes", exists("spaces"))
    }

    @Test
    fun aSpaceWithLoginsOfItsOwnIsToldThatTheyGoWithIt() {
        aWindow(shown = 1)
        edit()
        compose.onNodeWithTag("space-delete").performScrollTo().performClick()
        compose.waitForIdle()
        // The Space nobody named is asked about by the shell's word for it.
        compose.onNodeWithText("Delete “Home”?").assertExists()
        compose.onNodeWithText("Its tabs, Sites, Groups and Archive will be deleted, with its history and everything you are signed in to in it. This can’t be undone.").assertExists()
    }

    @Test
    fun theOnlySpaceIsNotOfferedToBeDeleted() {
        listed = listed.take(1)
        aWindow(shown = 1)
        edit()
        assertTrue("the page that edits it", exists("space-save"))
        assertFalse(exists("space-delete"))
    }

    @Test
    fun aSpaceTheCoreWillNotDeleteSaysWhyInWordsAndThePageStays() {
        refusal = "space.only"
        val model = aWindow(shown = 2)
        edit()
        compose.onNodeWithTag("space-delete").performScrollTo().performClick()
        compose.waitForIdle()
        compose.onNodeWithTag("space-delete-confirm").performClick()
        compose.waitForIdle()

        assertEquals(listOf(2L), deleted())
        assertTrue("the page stays", exists("spaces"))
        assertFalse("the question was answered, and is put away", exists("space-delete-confirm"))
        compose.onNodeWithTag("space-refusal").assertTextEquals("The only Space can’t be deleted.")

        // A code that is not one the core says of a deleting: said as a deleting that failed,
        // and not as a Space that could not be changed.
        refusal = "store.query"
        compose.onNodeWithTag("space-delete").performScrollTo().performClick()
        compose.waitForIdle()
        compose.onNodeWithTag("space-delete-confirm").performClick()
        compose.waitForIdle()
        compose.onNodeWithTag("space-refusal").assertTextEquals("The Space couldn’t be deleted.")

        // Tried again and done, nothing is said of before, and the list goes.
        refusal = null
        compose.onNodeWithTag("space-delete").performScrollTo().performClick()
        compose.waitForIdle()
        compose.onNodeWithTag("space-delete-confirm").performClick()
        compose.waitForIdle()
        assertFalse(exists("spaces"))
        assertEquals(listOf(2L, 2L, 2L), deleted())
        assertNull("nothing is said of before", model.spaceRefusal)
    }

    @Test
    fun nothingIsAskedOfAPrivateWindowNorBeforeTheCoreHasSaidWhichSpace() {
        // A private window's row is no Space (037).
        val hidden = aWindow(shown = 9, private = true)
        hidden.deleteSpace()
        compose.waitForIdle()
        assertEquals(emptyList<Long>(), deleted())
        assertNull(hidden.spaceRefusal)
    }

    @Test
    fun thePageOffersItForASpaceThatIsNotTheOnlyOneAndSaysWhetherItsLoginsStay() {
        assertNull("the only Space is not to be deleted", spaceDeletingOffer(1, listed.take(1)))
        assertNull("nor one before the core has listed any", spaceDeletingOffer(1, emptyList()))
        // Logins of its own: they go. Logins another Space has: they stay.
        assertEquals(false, spaceDeletingOffer(1, listed))
        assertEquals(true, spaceDeletingOffer(2, listed))
        assertEquals(true, spaceDeletingOffer(3, listed))
        assertNull("a Space the list has not", spaceDeletingOffer(4, listed))
        // Two are enough: either may go.
        assertEquals(false, spaceDeletingOffer(1, listed.take(2)))
        assertEquals("the Space that shared its logins is not among them", false, spaceDeletingOffer(2, listed.take(2)))
    }

    // Clearing a Space's data (089)

    @Test
    fun aSpacesDataIsClearedFromThePageThatEditsItAfterAQuestionThatSaysWhatGoes() {
        aWindow(shown = 2)
        edit()

        // Asked, and answered no: nothing is asked of the core, and the page is as it was.
        compose.onNodeWithTag("space-clear").performScrollTo().performClick()
        compose.waitForIdle()
        compose.onNodeWithText("Clear data in “Work”?").assertExists()
        // Work's logins are Project's too: Project is cleared with it, and the question says so.
        compose
            .onNodeWithText(
                "Everything sites kept on this device in this Space, and in the Spaces that share its logins, will be deleted, " +
                    "and you’ll be signed out of them. Tabs, Sites and history stay. This can’t be undone.",
            ).assertExists()
        compose.onNodeWithTag("space-clear-cancel").performClick()
        compose.waitForIdle()
        assertFalse("the question is put away", exists("space-clear-confirm"))
        assertEquals(emptyList<Long>(), cleared())
        assertTrue("the page stays", exists("space-clear"))

        // Asked again, and answered yes: the Space the window shows, and the list goes. The
        // Space is not deleted.
        ask("space-clear", "confirm")
        assertEquals(listOf(2L), cleared())
        assertEquals(emptyList<Long>(), deleted())
        assertFalse("the list goes", exists("spaces"))
    }

    @Test
    fun theOnlySpaceIsOfferedToBeClearedAndIsToldItIsClearedAlone() {
        listed = listed.take(1)
        aWindow(shown = 1)
        edit()
        assertFalse("the only Space is not to be deleted", exists("space-delete"))
        compose.onNodeWithTag("space-clear").performScrollTo().performClick()
        compose.waitForIdle()
        // The Space nobody named is asked about by the shell's word for it.
        compose.onNodeWithText("Clear data in “Home”?").assertExists()
        compose
            .onNodeWithText(
                "Everything sites in this Space kept on this device will be deleted, and you’ll be signed out of them. " +
                    "Its tabs, Sites and history stay. This can’t be undone.",
            ).assertExists()
    }

    @Test
    fun dataThatCouldNotBeClearedIsSaidNotToBeInWordsAndThePageStays() {
        refusal = "space.data_kept"
        val model = aWindow(shown = 2)
        edit()
        ask("space-clear", "confirm")

        assertEquals(listOf(2L), cleared())
        assertTrue("the page stays", exists("spaces"))
        assertFalse("the question was answered, and is put away", exists("space-clear-confirm"))
        compose.onNodeWithTag("space-refusal").assertTextEquals("The data couldn’t be cleared.")

        // Any other answer that is not a yes is data that was not cleared: but for a Space
        // that is not there, which is said as that.
        refusal = "store.query"
        ask("space-clear", "confirm")
        compose.onNodeWithTag("space-refusal").assertTextEquals("The data couldn’t be cleared.")
        refusal = "space.unknown"
        ask("space-clear", "confirm")
        compose.onNodeWithTag("space-refusal").assertTextEquals("That Space isn’t there any more.")

        // Tried again and done, nothing is said of before, and the list goes.
        refusal = null
        ask("space-clear", "confirm")
        assertFalse(exists("spaces"))
        assertEquals(listOf(2L, 2L, 2L, 2L), cleared())
        assertNull("nothing is said of before", model.spaceRefusal)
    }

    @Test
    fun noDataIsAskedToBeClearedOfAPrivateWindow() {
        val hidden = aWindow(shown = 9, private = true)
        hidden.clearSpaceData()
        compose.waitForIdle()
        assertEquals(emptyList<Long>(), cleared())
        assertNull(hidden.spaceRefusal)
    }

    @Test
    fun thePageOffersToClearTheOnlySpaceTooAndSaysWhetherOthersAreClearedWithIt() {
        assertEquals("the only Space has data like any other", false, spaceClearingOffer(1, listed.take(1)))
        assertNull("not before the core has listed it", spaceClearingOffer(1, emptyList()))
        // Logins of its own: it is cleared alone. Logins others have: they are cleared with it.
        assertEquals(false, spaceClearingOffer(1, listed))
        assertEquals(true, spaceClearingOffer(2, listed))
        assertEquals(true, spaceClearingOffer(3, listed))
        assertNull("a Space the list has not", spaceClearingOffer(4, listed))
    }
}
