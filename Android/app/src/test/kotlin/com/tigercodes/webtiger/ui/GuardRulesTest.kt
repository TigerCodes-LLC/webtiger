// The page of your rules (079), drawn against a scripted core: the rules the core has and what
// it says of them; saving, which sends the whole text and then asks again; a refusal, said in
// words, with what was typed kept; "Cancel", which throws away; and the ways to the page, from
// Guard's panel and from the command bar.
package com.tigercodes.webtiger.ui

import android.text.InputType
import android.view.View
import android.view.inputmethod.EditorInfo
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.Ack
import com.tigercodes.webtiger.core.v1.AddressView
import com.tigercodes.webtiger.core.v1.Error
import com.tigercodes.webtiger.core.v1.GuardLevel
import com.tigercodes.webtiger.core.v1.GuardRules
import com.tigercodes.webtiger.core.v1.GuardView
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.core.v1.Response
import com.tigercodes.webtiger.design.WebTigerTheme
import com.tigercodes.webtiger.webview.FakePages
import com.tigercodes.webtiger.webview.SystemWebViewEngine
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.cancel
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

@RunWith(RobolectricTestRunner::class)
class GuardRulesTest {
    @get:Rule val compose = createComposeRule()

    /** What the scripted core keeps: the rules it was sent, and what a test tells it to say of them. */
    private var kept = ""
    private var counts = 0 to 0

    /** The code the core refuses a text by, when the text holds the word "refuse". */
    private var refusesBy: String? = null

    private fun script(request: Request): Response {
        val set = request.set_guard_rules
        return when {
            request.query_guard_rules != null -> Response(guard_rules = GuardRules(text = kept, in_force = counts.first, unused = counts.second))
            set != null ->
                if (refusesBy != null && "refuse" in set.text) {
                    Response(error = Error(code = refusesBy!!, field_ = "text"))
                } else {
                    kept = set.text
                    Response(ack = Ack())
                }
            else -> windowScript(request)
        }
    }

    private val core = ScriptedCore(::script)
    private val scope = CoroutineScope(Dispatchers.Unconfined)
    private val session = BrowserSession(core, SystemWebViewEngine(FakePages()), scope)
    private val model = BrowserModel(session)

    @After
    fun end() {
        scope.cancel()
    }

    private fun show() {
        compose.setContent { WebTigerTheme { BrowserWindow(session, model) } }
        compose.waitForIdle()
    }

    /** Opens the page as the command bar does: by the model, with no page of the web open. */
    private fun open() {
        compose.runOnIdle { model.openGuardRules() }
        compose.waitForIdle()
    }

    /** What the core was asked, in order, of what this page asks. */
    private fun asked(): List<String> =
        core.requests.mapNotNull { request ->
            when {
                request.query_guard_rules != null -> "query"
                request.set_guard_rules != null -> "set ${request.set_guard_rules!!.text.length}"
                else -> null
            }
        }

    private fun exists(tag: String): Boolean = compose.onAllNodesWithTag(tag).fetchSemanticsNodes().isNotEmpty()

    private fun press(tag: String) {
        compose.onNodeWithTag(tag).performScrollTo().performClick()
        compose.waitForIdle()
    }

    private fun type(text: String) {
        compose.onNodeWithTag("rules-text").performTextReplacement(text)
        compose.waitForIdle()
    }

    @Test
    fun thePageHoldsTheRulesTheCoreHasAndWhatItSaysOfThem() {
        kept = "! mine\n||ads.example.com^\nshop.example.org##+js(nowebrtc)\n"
        counts = 1 to 1
        show()
        assertFalse(exists("rules-page"))

        open()
        // The field holds the rules, and the counts are the core's; nothing is to be saved.
        compose.onNodeWithTag("rules-text").assertTextEquals(kept)
        compose.onNodeWithTag("rules-in-force").assertTextEquals("Rules in force: 1")
        compose.onNodeWithTag("rules-unused").assertTextEquals("Lines that are not rules Guard can use: 1")
        compose.onNodeWithTag("rules-save").assertIsNotEnabled()
        compose.onNodeWithTag("rules-done").assertTextEquals("Done")
        assertFalse(exists("rules-refusal"))
        assertEquals("nothing was sent by a page that only opened", listOf("query"), asked())
    }

    @Test
    fun withNoRulesNothingIsSaidOfAny() {
        show()
        open()
        compose.onNodeWithTag("rules-text").assertTextEquals("")
        assertFalse("no rules: no count of them", exists("rules-in-force") || exists("rules-unused"))
        compose.onNodeWithTag("rules-save").assertIsNotEnabled()

        // Rules with nothing Guard cannot use: the one count, and not the other.
        press("rules-done")
        kept = "||ads.example.com^\n"
        counts = 1 to 0
        open()
        compose.onNodeWithTag("rules-in-force").assertTextEquals("Rules in force: 1")
        assertFalse(exists("rules-unused"))
        // Only blank lines are no rules either.
        press("rules-done")
        kept = "\n  \n"
        counts = 0 to 0
        open()
        assertFalse(exists("rules-in-force"))
    }

    @Test
    fun savingSendsTheWholeTextAndThenAsksWhatTheRulesAre() {
        kept = "||ads.example.com^\n"
        counts = 1 to 0
        show()
        open()

        // Typed: the text differs from what is saved, and can be saved; the counts are still
        // of what is saved, and "Done" would throw the typing away, and says so.
        val typed = "||ads.example.com^\n||tracker.example.net^\nnot a rule ##\n"
        type(typed)
        compose.onNodeWithTag("rules-save").assertIsEnabled()
        compose.onNodeWithTag("rules-done").assertTextEquals("Cancel")
        compose.onNodeWithTag("rules-in-force").assertTextEquals("Rules in force: 1")
        assertEquals(listOf("query"), asked())

        counts = 2 to 1
        press("rules-save")

        // The whole text was sent, once; and then the core was asked what the rules are.
        assertEquals(listOf("query", "set ${typed.length}", "query"), asked())
        assertEquals(typed, kept)
        compose.onNodeWithTag("rules-text").assertTextEquals(typed)
        compose.onNodeWithTag("rules-in-force").assertTextEquals("Rules in force: 2")
        compose.onNodeWithTag("rules-unused").assertTextEquals("Lines that are not rules Guard can use: 1")
        compose.onNodeWithTag("rules-save").assertIsNotEnabled()
        compose.onNodeWithTag("rules-done").assertTextEquals("Done")

        // More typed at the end: the field takes what is typed where the caret is.
        compose.onNodeWithTag("rules-text").performTextInput("! more")
        compose.waitForIdle()
        compose.onNodeWithTag("rules-save").assertIsEnabled()

        // Taken away: an empty text is saved like any other, and nothing is said of none.
        type("")
        counts = 0 to 0
        press("rules-save")
        assertEquals("", kept)
        assertFalse(exists("rules-in-force"))
        press("rules-done")
        assertFalse(exists("rules-page"))
    }

    @Test
    fun aRefusalIsSaidInWordsAndWhatWasTypedStays() {
        kept = "||ads.example.com^\n"
        counts = 1 to 0
        refusesBy = "guard.rules_too_long"
        show()
        open()

        val typed = "||ads.example.com^\n! refuse this\n"
        type(typed)
        press("rules-save")

        // Refused by its code, said in its words: nothing changed, the text is still there to
        // be cut down, and the core was not asked again for rules that did not change.
        compose.onNodeWithTag("rules-refusal").assertTextEquals("These rules are too long to save.")
        compose.onNodeWithTag("rules-text").assertTextEquals(typed)
        assertEquals("||ads.example.com^\n", kept)
        compose.onNodeWithTag("rules-save").assertIsEnabled()
        compose.onNodeWithTag("rules-done").assertTextEquals("Cancel")
        compose.onNodeWithTag("rules-in-force").assertTextEquals("Rules in force: 1")
        assertEquals(listOf("query", "set ${typed.length}"), asked())

        // Cut down and sent again: taken, and the refusal is said no more.
        type("||ads.example.com^\n||b.example.net^\n")
        counts = 2 to 0
        press("rules-save")
        assertFalse(exists("rules-refusal"))
        compose.onNodeWithTag("rules-in-force").assertTextEquals("Rules in force: 2")

        // A refusal the shell has no words for: that it could not be saved, never the code.
        refusesBy = "store.unreadable"
        type("refuse")
        press("rules-save")
        compose.onNodeWithTag("rules-refusal").assertTextEquals("The rules couldn’t be saved.")
    }

    @Test
    fun cancelThrowsAwayWhatWasNotSavedAndSendsNothing() {
        kept = "||ads.example.com^\n"
        counts = 1 to 0
        show()
        open()
        type("||ads.example.com^\n||never.example.net^\n")
        compose.onNodeWithTag("rules-done").assertTextEquals("Cancel")

        press("rules-done")
        assertFalse(exists("rules-page"))
        assertEquals(listOf("query"), asked())
        assertEquals("||ads.example.com^\n", kept)

        // Opened again: the rules as they are saved.
        open()
        compose.onNodeWithTag("rules-text").assertTextEquals("||ads.example.com^\n")
        compose.onNodeWithTag("rules-save").assertIsNotEnabled()
    }

    @Test
    fun thePageIsReachedFromGuardsPanelBehindMoreAndDoneComesBackToThePanel() {
        show()
        // A page of a site, so that there is a mark and a panel.
        compose.runOnIdle {
            core.emit(
                snapshot(url = "https://www.example.com/", display = "www.example.com", webView = 4) {
                    it.copy(
                        address = it.address?.copy(security = AddressView.Security.SECURITY_SECURE),
                        guard = GuardView(on = true, said_by = GuardLevel.GUARD_LEVEL_EVERYWHERE, everywhere_on = true, site_name = "example.com"),
                    )
                },
                subscription = 3,
            )
        }
        compose.waitForIdle()
        compose.onNodeWithTag("guard-on").performClick()
        compose.waitForIdle()
        assertFalse("a step further in", exists("guard-rules"))
        press("guard-more")
        compose.onNodeWithTag("guard-rules").assertTextEquals("Your Rules…")

        press("guard-rules")
        assertTrue(exists("rules-page"))
        assertEquals(listOf("query"), asked())

        // Done: the page goes, and the panel it was opened from is there again.
        press("rules-done")
        assertFalse(exists("rules-page"))
        assertTrue(exists("guard-page"))
    }

    @Test
    fun theCommandBarOffersThePageWithNoPageOpen() {
        show()
        // By its name and its words; and chosen, it opens the page by itself, with no panel.
        val command = compose.runOnIdle { model.barCommands().first { it.name == "guard.rules" } }
        assertEquals(R.string.rules_command, command.words)
        assertFalse(exists("guard-on") || exists("guard-off"))
        compose.runOnIdle { command.action() }
        compose.waitForIdle()
        assertTrue(exists("rules-page"))
        assertFalse(exists("guard-page"))
        press("rules-done")
        assertFalse(exists("rules-page"))
    }

    // The model by itself: what the drawn page cannot be made to show.

    @Test
    fun beforeTheCoreHasAnsweredNothingIsSaidAndNothingCanBeSaved() {
        kept = "||ads.example.com^\n"
        counts = 1 to 0
        val rules = GuardRulesModel(session)
        // Nobody has asked the core yet: the field is empty because nobody has answered.
        assertFalse(rules.loaded)
        assertFalse(rules.saysCounts)
        rules.text = "typed too soon"
        assertFalse(rules.hasChanges)
        assertFalse(rules.canSave)
        rules.save()
        assertEquals("nothing is sent", emptyList<String>(), asked())

        // The core answers: the field holds the rules. What was typed before that was typed
        // over nothing, and is not kept.
        rules.reload()
        assertTrue(rules.loaded)
        assertEquals(kept, rules.text)
        assertEquals(1, rules.inForce)
        assertFalse(rules.hasChanges)
    }

    @Test
    fun nothingIsSentWhileNothingChangedWhoeverAsks() {
        kept = "||ads.example.com^\n"
        val rules = GuardRulesModel(session)
        rules.reload()
        rules.save()
        rules.save()
        assertEquals(listOf("query"), asked())
    }

    @Test
    fun whatTheCoreSaysLaterDoesNotTakeAwayWhatIsBeingTyped() {
        kept = "||ads.example.com^\n"
        counts = 1 to 0
        val rules = GuardRulesModel(session)
        rules.reload()
        rules.text = "||ads.example.com^\n||more.example.net^\n"

        // The core is asked again, and its rules have changed meanwhile (another window's
        // page saved): what is saved is the core's, and what is in the field is still the
        // person's, unsaved.
        kept = "||other.example.org^\n"
        counts = 1 to 2
        rules.reload()
        assertEquals("||other.example.org^\n", rules.saved)
        assertEquals("||ads.example.com^\n||more.example.net^\n", rules.text)
        assertTrue(rules.hasChanges)
        assertEquals(2, rules.unused)

        // Not typed over: the field follows the core.
        rules.text = rules.saved
        kept = "||third.example.org^\n"
        rules.reload()
        assertEquals("||third.example.org^\n", rules.text)
        assertFalse(rules.hasChanges)
    }

    /** The view the window is drawn in: the one the system asks about the field being typed in. */
    private var windowView: View? = null

    @Test
    fun theFieldAsksTheKeyboardToCorrectAndCapitaliseNothing() {
        compose.setContent {
            windowView = LocalView.current
            WebTigerTheme { BrowserWindow(session, model) }
        }
        compose.waitForIdle()
        open()
        compose.onNodeWithTag("rules-text").performClick()
        compose.waitForIdle()

        // What the keyboard is told of the field that has it, as the system asks.
        val told = EditorInfo()
        val connection = compose.runOnIdle { windowView?.onCreateInputConnection(told) }
        assertNotNull("the rules' field is the keyboard's to type in", connection)
        val kind = told.inputType
        assertEquals("text", InputType.TYPE_CLASS_TEXT, kind and InputType.TYPE_MASK_CLASS)
        assertTrue("of many lines", kind and InputType.TYPE_TEXT_FLAG_MULTI_LINE != 0)
        assertEquals("nothing is corrected", 0, kind and InputType.TYPE_TEXT_FLAG_AUTO_CORRECT)
        val capitals = InputType.TYPE_TEXT_FLAG_CAP_SENTENCES or InputType.TYPE_TEXT_FLAG_CAP_WORDS or InputType.TYPE_TEXT_FLAG_CAP_CHARACTERS
        assertEquals("nothing is capitalised", 0, kind and capitals)
    }
}
