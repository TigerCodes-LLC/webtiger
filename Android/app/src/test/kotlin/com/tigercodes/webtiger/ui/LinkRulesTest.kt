// The page of link rules (087 §3.6), drawn in the window against a scripted core: the command
// opens it; the rules are said as sentences, the Space the app made by the shell's word for
// it; a rule is added with the way of looking and the Space that were chosen, the Space the
// window shows chosen at first; a refusal is said in words; a rule is taken away; and "Done"
// and the system's Back put the page away. A private window has no page.
package com.tigercodes.webtiger.ui

import androidx.activity.ComponentActivity
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextReplacement
import com.tigercodes.webtiger.core.CoreClient
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.Ack
import com.tigercodes.webtiger.core.v1.AddressSuggestion
import com.tigercodes.webtiger.core.v1.AddressView
import com.tigercodes.webtiger.core.v1.Error
import com.tigercodes.webtiger.core.v1.LinkRule
import com.tigercodes.webtiger.core.v1.LinkRuleAdded
import com.tigercodes.webtiger.core.v1.LinkRuleHow
import com.tigercodes.webtiger.core.v1.LinkRules
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.core.v1.Response
import com.tigercodes.webtiger.core.v1.SpaceSummary
import com.tigercodes.webtiger.core.v1.SpacesPage
import com.tigercodes.webtiger.core.v1.TabSummary
import com.tigercodes.webtiger.core.v1.TabView
import com.tigercodes.webtiger.core.v1.WindowSnapshot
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
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h1100dp-notnight-xhdpi")
class LinkRulesTest {
    @get:Rule val compose = createAndroidComposeRule<ComponentActivity>()

    /** What the scripted core keeps: rules, as a core does. */
    private var kept =
        listOf(
            LinkRule(id = 1, pattern = "tracker.example.com", how = LinkRuleHow.LINK_RULE_HOW_CONTAINS, space_id = 2),
            LinkRule(id = 2, pattern = "example.com/board", how = LinkRuleHow.LINK_RULE_HOW_IS, space_id = 1),
        )

    /** The Spaces: the app's own, with no name; Work, which the window shows; and Play. */
    private val spaces = listOf("", "Work", "Play").mapIndexed { place, name -> SpaceSummary(space_id = place + 1L, name = name) }

    /** The code the core refuses a rule with; null, and it takes it. */
    private var refusesBy: String? = null

    private fun script(request: Request): Response {
        val add = request.add_link_rule
        val remove = request.remove_link_rule
        return when {
            request.query_spaces != null -> Response(spaces_page = SpacesPage(spaces = spaces))
            request.query_link_rules != null -> Response(link_rules = LinkRules(rules = kept))
            add != null ->
                refusesBy?.let { Response(error = Error(code = it)) } ?: run {
                    val id = (kept.maxOfOrNull { it.id } ?: 0L) + 1
                    kept = kept + LinkRule(id = id, pattern = add.pattern.trim(), how = add.how, space_id = add.space_id)
                    Response(link_rule_added = LinkRuleAdded(id = id))
                }
            remove != null -> {
                kept = kept.filterNot { it.id == remove.id }
                Response(ack = Ack())
            }
            else -> windowScript(request)
        }
    }

    private val core = ScriptedCore(::script)

    /** The scripted core, whose answer to a rule taken away waits, while the test says so, until the test lets it go. */
    private val slow =
        object : CoreClient by core {
            var holdsRemovals = false
            val held = ArrayList<CompletableDeferred<Unit>>()

            override suspend fun request(request: Request): Response {
                val answer = core.request(request)
                if (holdsRemovals && request.remove_link_rule != null) CompletableDeferred<Unit>().also { held.add(it) }.await()
                return answer
            }
        }
    private val scope = CoroutineScope(Dispatchers.Unconfined)
    private val session = BrowserSession(slow, SystemWebViewEngine(FakePages()), scope)
    private val model = BrowserModel(session)

    @After
    fun end() {
        scope.cancel()
    }

    /** The window as the core says it is: one tab, with a page, in the Space called Work; private or not. */
    private fun said(private: Boolean = false): WindowSnapshot =
        WindowSnapshot(
            window_id = 1,
            tab = TabView(tab_id = 2, web_view_id = 4, address = AddressView(url = "https://example.com/", display = "example.com")),
            tabs = listOf(TabSummary(tab_id = 2, host = "example.com")),
            space_id = 2,
            space_name = "Work",
            private_window = private,
        )

    private fun show(window: WindowSnapshot = said()) {
        compose.setContent { WebTigerTheme { BrowserWindow(session, model) } }
        compose.waitForIdle()
        compose.runOnIdle { core.emit(window, subscription = 3) }
        compose.waitForIdle()
    }

    /** Opens the page as the command bar does: by the row for the command that was offered. */
    private fun open() {
        compose.runOnIdle {
            model.commandsToAsk()
            assertTrue(model.chooseOfTheCommandBar(AddressSuggestion(command = "links.rules", title = "Link Rules")))
        }
        compose.waitForIdle()
    }

    /** What the core was asked, in order, of what this page asks. */
    private fun asked(): List<String> =
        core.requests.mapNotNull { request ->
            val add = request.add_link_rule
            when {
                request.query_spaces != null -> "spaces"
                request.query_link_rules != null -> "rules"
                add != null -> "add ${if (add.how == LinkRuleHow.LINK_RULE_HOW_IS) "is" else "contains"} <${add.pattern}> -> ${add.space_id}"
                request.remove_link_rule != null -> "remove ${request.remove_link_rule!!.id}"
                else -> null
            }
        }

    private fun exists(tag: String): Boolean = compose.onAllNodesWithTag(tag).fetchSemanticsNodes().isNotEmpty()

    private fun press(tag: String, at: Int = 0) {
        compose.onAllNodesWithTag(tag)[at].performScrollTo().performClick()
        compose.waitForIdle()
    }

    private fun type(text: String) {
        compose.onNodeWithTag("links-pattern").performTextReplacement(text)
        compose.waitForIdle()
    }

    /** What every text with a tag says, in order. */
    private fun texts(tag: String): List<String> =
        compose.onAllNodesWithTag(tag).fetchSemanticsNodes().map { node ->
            node.config.getOrNull(SemanticsProperties.Text).orEmpty().joinToString("") { it.text }
        }

    @Test
    fun theCommandOpensThePageAndEachRuleIsSaidAsASentence() {
        show()
        assertFalse(exists("links-page"))
        open()
        assertTrue(exists("links-page"))
        assertEquals(listOf("spaces", "rules"), asked())
        // The rules, in the order they are tried; the Space the app made by the shell's word.
        assertEquals(
            listOf("Addresses that contain “tracker.example.com” open in Work", "The address “example.com/board” opens in Home"),
            texts("link-rule"),
        )
        assertFalse(exists("links-none"))
        // A rule to add: nothing typed, nothing to add; the first way of looking, and the
        // Space the window shows, are the ones chosen.
        compose.onNodeWithTag("links-add").assertIsNotEnabled()
        compose.onNodeWithTag("links-how-contains").assertIsSelected()
        compose.onNodeWithTag("links-how-is").assertIsNotSelected()
        compose.onNodeWithTag("links-space-1").assertIsNotSelected().assertTextEquals("Home")
        compose.onNodeWithTag("links-space-2").assertIsSelected().assertTextEquals("Work")
        compose.onNodeWithTag("links-space-3").assertIsNotSelected().assertTextEquals("Play")
        assertFalse(exists("links-refusal"))
    }

    @Test
    fun aRuleIsAddedWithTheWayAndTheSpaceThatWereChosen() {
        show()
        open()
        type("meet.example.org")
        compose.onNodeWithTag("links-add").assertIsEnabled()
        press("links-how-is")
        press("links-space-3")
        compose.onNodeWithTag("links-how-is").assertIsSelected()
        compose.onNodeWithTag("links-how-contains").assertIsNotSelected()
        compose.onNodeWithTag("links-space-3").assertIsSelected()
        compose.onNodeWithTag("links-space-2").assertIsNotSelected()
        press("links-add")
        assertEquals("add is <meet.example.org> -> 3", asked()[2])
        // Taken: the field is empty again, and the rule is the last of the rules.
        assertEquals("The address “meet.example.org” opens in Play", texts("link-rule").last())
        assertEquals(3, texts("link-rule").size)
        compose.onNodeWithTag("links-add").assertIsNotEnabled()
        // One that looks in an address, for the Space the window shows.
        press("links-how-contains")
        press("links-space-2")
        type("docs")
        press("links-add")
        assertEquals("Addresses that contain “docs” open in Work", texts("link-rule").last())
    }

    @Test
    fun aRefusedRuleIsSaidInWordsAndWhatWasTypedStays() {
        show()
        open()
        val words =
            mapOf(
                "link_rule.exists" to "There is such a rule already.",
                "link_rule.too_many" to "There are as many rules as there may be. Remove one to add another.",
                "link_rule.pattern_long" to "That is too long for a rule.",
                "link_rule.pattern_empty" to "Type the text to look for.",
                "space.unknown" to "That Space isn’t there any more.",
                "something.else" to "The rule couldn’t be added.",
            )
        type("tracker.example.com")
        for ((code, said) in words) {
            refusesBy = code
            press("links-add")
            compose.onNodeWithTag("links-refusal").assertTextEquals(said)
            compose.onNodeWithTag("links-pattern").assertTextEquals("tracker.example.com")
            assertEquals(2, texts("link-rule").size)
        }
        // Taken at last: why the last was not is said no more.
        refusesBy = null
        press("links-add")
        assertFalse(exists("links-refusal"))
        assertEquals(3, texts("link-rule").size)
    }

    @Test
    fun aRuleIsTakenAwayAndWithNoneThePageSaysSo() {
        show()
        open()
        press("link-remove", at = 0)
        assertEquals("remove 1", asked()[2])
        assertEquals(listOf("The address “example.com/board” opens in Home"), texts("link-rule"))
        // Each "Remove" says which rule it is for.
        val named =
            compose
                .onNodeWithTag("link-remove")
                .fetchSemanticsNode()
                .config
                .getOrNull(SemanticsProperties.ContentDescription)
                .orEmpty()
        assertEquals(listOf("Remove the rule for “example.com/board”"), named)
        press("link-remove")
        assertFalse(exists("link-rule"))
        compose.onNodeWithTag("links-none").assertTextEquals("No rules yet.")
    }

    @Test
    fun doneAndTheSystemsBackPutThePageAwayAndItIsAskedAfreshWhenOpenedAgain() {
        show()
        open()
        type("half typed")
        press("links-done")
        assertFalse(exists("links-page"))
        assertFalse(model.asksForLinkRules)
        // Opened again, the page is a new one: nothing of what was typed, and the core is asked again.
        open()
        compose.onNodeWithTag("links-pattern").assertTextEquals("")
        assertEquals(listOf("spaces", "rules", "spaces", "rules"), asked())
        compose.runOnIdle { compose.activity.onBackPressedDispatcher.onBackPressed() }
        compose.waitForIdle()
        assertFalse(exists("links-page"))
        assertTrue("the window is still there: Back put the page away, and nothing else", exists("address-field"))
    }

    @Test
    fun aPageThatIsPutAwayAsksNothingMoreWhenWhatItAskedIsAnswered() {
        show()
        open()
        // A rule is taken away, and the page is put away before the core has answered.
        slow.holdsRemovals = true
        press("link-remove", at = 0)
        assertEquals(listOf("spaces", "rules", "remove 1"), asked())
        press("links-done")
        assertFalse(exists("links-page"))
        // The answer comes: nobody is there to be told what the rules are, and nobody asks.
        compose.runOnIdle { slow.held.single().complete(Unit) }
        compose.waitForIdle()
        assertEquals(listOf("spaces", "rules", "remove 1"), asked())
    }

    @Test
    fun aPrivateWindowAndAWindowThatIsNotOpenHaveNoPageOfRules() {
        val unopened = BrowserModel(session)
        assertFalse(unopened.canMakeLinkRules)
        unopened.openLinkRules()
        assertFalse(unopened.asksForLinkRules)

        show(window = said(private = true))
        assertFalse(model.canMakeLinkRules)
        assertFalse(model.barCommands().any { it.name == "links.rules" })
        compose.runOnIdle { model.openLinkRules() }
        compose.waitForIdle()
        assertFalse(model.asksForLinkRules)
        assertFalse(exists("links-page"))
    }
}
