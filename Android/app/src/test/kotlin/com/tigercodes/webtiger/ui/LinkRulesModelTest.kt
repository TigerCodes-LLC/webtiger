// The page of link rules (087 §3.6), its model against a scripted core whose answers the test
// holds back: the Spaces and the rules asked for and said as rows; a rule sent as it was
// typed; a refusal, with what was typed kept; a rule taken away at once and then as the core
// says; answers that are out of date; and a page that has gone.
package com.tigercodes.webtiger.ui

import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.core.CoreClient
import com.tigercodes.webtiger.core.CoreError
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.Ack
import com.tigercodes.webtiger.core.v1.LinkRule
import com.tigercodes.webtiger.core.v1.LinkRuleAdded
import com.tigercodes.webtiger.core.v1.LinkRuleHow
import com.tigercodes.webtiger.core.v1.LinkRules
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.core.v1.Response
import com.tigercodes.webtiger.core.v1.SpaceSummary
import com.tigercodes.webtiger.core.v1.SpacesPage
import com.tigercodes.webtiger.webview.FakePages
import com.tigercodes.webtiger.webview.SystemWebViewEngine
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

private val CONTAINS = LinkRuleHow.LINK_RULE_HOW_CONTAINS
private val IS = LinkRuleHow.LINK_RULE_HOW_IS

/**
 * A core whose answers, while it `holds`, wait until the test lets each go. What it answers,
 * or refuses with, is made when it is asked, as a core's is.
 */
private class HeldRuleAnswers(private val core: ScriptedCore) : CoreClient by core {
    var holds = false
    val held = ArrayList<CompletableDeferred<Unit>>()

    override suspend fun request(request: Request): Response {
        val answer = runCatching { core.request(request) }
        if (holds) CompletableDeferred<Unit>().also { held.add(it) }.await()
        return answer.getOrThrow()
    }
}

@OptIn(ExperimentalCoroutinesApi::class)
class LinkRulesModelTest {
    /** What the scripted core keeps: rules, which it adds to and takes from as it is asked. */
    private var kept = listOf<LinkRule>()

    /** The Spaces it says: the app's own, with no name; Work; and Play. */
    private var spaces = listOf("", "Work", "Play").mapIndexed { place, name -> SpaceSummary(space_id = place + 1L, name = name) }

    /** The code it refuses a rule with; null, and it takes it. */
    private var refusesBy: String? = null

    /** It answers an added rule with something that is no answer to it. */
    private var answersOddly = false

    /** Nothing reaches it. */
    private var fails = false

    private fun script(request: Request): Response {
        if (fails) throw CoreError.NotSent(1)
        val add = request.add_link_rule
        val remove = request.remove_link_rule
        return when {
            request.query_spaces != null -> Response(spaces_page = SpacesPage(spaces = spaces))
            request.query_link_rules != null -> Response(link_rules = LinkRules(rules = kept))
            add != null -> {
                refusesBy?.let { throw CoreError.Refused(it, "") }
                if (answersOddly) return Response(ack = Ack())
                val id = (kept.maxOfOrNull { it.id } ?: 0L) + 1
                // A core keeps a rule's text as one line, with no space round it.
                kept = kept + LinkRule(id = id, pattern = add.pattern.trim(), how = add.how, space_id = add.space_id)
                Response(link_rule_added = LinkRuleAdded(id = id))
            }
            remove != null -> {
                if (kept.none { it.id == remove.id }) throw CoreError.Refused("link_rule.unknown", "id")
                kept = kept.filterNot { it.id == remove.id }
                Response(ack = Ack())
            }
            else -> Response(ack = Ack())
        }
    }

    private val scripted = ScriptedCore(::script)
    private val core = HeldRuleAnswers(scripted)

    private fun TestScope.model(shown: Long = 2): LinkRulesModel {
        val scope = CoroutineScope(backgroundScope.coroutineContext + UnconfinedTestDispatcher(testScheduler))
        return LinkRulesModel(BrowserSession(core, SystemWebViewEngine(FakePages()), scope), shown)
    }

    /** What the core was asked, in order, of what this page asks. */
    private fun asked(): List<String> =
        scripted.requests.mapNotNull { request ->
            val add = request.add_link_rule
            when {
                request.query_spaces != null -> "spaces"
                request.query_link_rules != null -> "rules"
                add != null -> "add ${if (add.how == IS) "is" else "contains"} <${add.pattern}> -> ${add.space_id}"
                request.remove_link_rule != null -> "remove ${request.remove_link_rule!!.id}"
                else -> null
            }
        }

    private fun rule(id: Long, pattern: String, how: LinkRuleHow, space: Long) = LinkRule(id = id, pattern = pattern, how = how, space_id = space)

    @Test
    fun theSpacesAndTheRulesAreAskedForAndEachRuleIsSaidAsARow() =
        runTest {
            kept = listOf(rule(4, "tracker.example.com", CONTAINS, 2), rule(9, "example.com/board", IS, 1))
            core.holds = true
            val model = model()
            model.reload()
            assertEquals(listOf("spaces"), asked())
            // Until the core has answered both, nothing is said: not that there are no rules.
            assertFalse(model.loaded)
            assertFalse(model.saysNone)
            assertFalse(model.canAdd)
            core.held[0].complete(Unit)
            assertEquals(listOf("spaces", "rules"), asked())
            assertFalse("the Spaces alone are not enough", model.loaded)
            assertEquals(emptyList<LinkRuleRow>(), model.rows)
            core.held[1].complete(Unit)
            assertTrue(model.loaded)
            assertFalse(model.saysNone)
            // Each rule with the words of its sentence, what it looks for, and its Space's
            // name as the core has it: none, for the Space the app made.
            assertEquals(
                listOf(
                    LinkRuleRow(4, R.string.links_rule_contains, "tracker.example.com", "Work"),
                    LinkRuleRow(9, R.string.links_rule_is, "example.com/board", ""),
                ),
                model.rows,
            )
            assertEquals(listOf("", "Work", "Play"), model.spaces.map { it.name })
            assertEquals("a new rule names the Space the window shows, until another is chosen", 2L, model.space)
            assertEquals(CONTAINS, model.how)
        }

    @Test
    fun withNoRulesThePageSaysSoAndARuleForASpaceNobodyHasSaidOfSaysNothing() =
        runTest {
            val none = model()
            none.reload()
            assertTrue(none.saysNone)
            assertEquals(emptyList<LinkRuleRow>(), none.rows)
            // A rule that names a Space the page was not told of: nothing is said of it, and
            // the page does not say there are no rules.
            kept = listOf(rule(1, "meet", CONTAINS, 77), rule(2, "tracker", CONTAINS, 3))
            val model = model()
            model.reload()
            assertEquals(listOf(LinkRuleRow(2, R.string.links_rule_contains, "tracker", "Play")), model.rows)
            assertFalse(model.saysNone)
            // A window that shows a Space the core does not list: the first is chosen. With no
            // Space at all there is none to choose, and nothing to add.
            val lost = model(shown = 99)
            lost.reload()
            assertEquals(1L, lost.space)
            spaces = emptyList()
            val nowhere = model()
            nowhere.reload()
            nowhere.pattern = "meet"
            assertEquals(0L, nowhere.space)
            assertFalse(nowhere.canAdd)
            // A core that nothing reaches says nothing, and the page says nothing.
            fails = true
            val unsaid = model()
            unsaid.reload()
            assertFalse(unsaid.loaded)
            assertFalse(unsaid.saysNone)
        }

    @Test
    fun aRuleIsSentAsItWasTypedAndTheRulesAreAskedForAgain() =
        runTest {
            val model = model()
            model.reload()
            // Nothing typed: nothing to send.
            assertFalse(model.canAdd)
            model.add()
            assertEquals(listOf("spaces", "rules"), asked())
            // Typed, with the other way of looking and another Space chosen.
            model.pattern = "  Example.com/Board "
            model.how = IS
            model.space = 3
            assertTrue(model.canAdd)
            core.holds = true
            model.add()
            assertEquals("as it was typed: what a rule's text is is the core's to say", "add is <  Example.com/Board > -> 3", asked().last())
            // On its way: not sent twice.
            assertTrue(model.isAdding)
            assertFalse(model.canAdd)
            model.add()
            assertEquals(3, asked().size)
            core.held[0].complete(Unit)
            // Taken: the field is emptied, and the Spaces and the rules are asked for again.
            assertFalse(model.isAdding)
            assertEquals("", model.pattern)
            assertNull(model.refusal)
            assertEquals(listOf("spaces"), asked().drop(3))
            core.held[1].complete(Unit)
            core.held[2].complete(Unit)
            assertEquals(listOf(LinkRuleRow(1, R.string.links_rule_is, "Example.com/Board", "Play")), model.rows)
            // The choices are as they were left, for the next rule.
            assertEquals(IS, model.how)
            assertEquals(3L, model.space)
        }

    @Test
    fun aRefusedRuleIsSaidByItsCodeAndWhatWasTypedStays() =
        runTest {
            kept = listOf(rule(1, "meet", CONTAINS, 2))
            val model = model()
            model.reload()
            model.pattern = "meet"
            refusesBy = "link_rule.exists"
            model.add()
            assertEquals("link_rule.exists", model.refusal)
            assertEquals("what was typed stays in the field", "meet", model.pattern)
            assertFalse(model.isAdding)
            assertEquals("nothing changed: the rules are not asked for again", 3, asked().size)
            assertEquals(1, model.rows.size)
            // The last refusal is not said of the next try, while that is on its way.
            core.holds = true
            refusesBy = "link_rule.too_many"
            model.add()
            assertNull(model.refusal)
            core.held[0].complete(Unit)
            assertEquals("link_rule.too_many", model.refusal)
            core.holds = false
            // A core that answers with something else, and one that nothing reaches, could
            // not add the rule.
            refusesBy = null
            answersOddly = true
            model.add()
            assertEquals("link_rule.not_added", model.refusal)
            assertEquals("meet", model.pattern)
            answersOddly = false
            fails = true
            model.add()
            assertEquals("link_rule.not_added", model.refusal)
            assertFalse(model.isAdding)
        }

    @Test
    fun whatIsTypedWhileARuleIsOnItsWayIsKept() =
        runTest {
            val model = model()
            model.reload()
            model.pattern = "meet"
            core.holds = true
            model.add()
            // Another is begun before the first is answered: it is not emptied away.
            model.pattern = "tracker"
            core.held[0].complete(Unit)
            assertFalse(model.isAdding)
            assertEquals("tracker", model.pattern)
        }

    @Test
    fun aRuleIsTakenAwayAtOnceAndThenTheRulesAreAsTheCoreSays() =
        runTest {
            kept = listOf(rule(1, "meet", CONTAINS, 2), rule(2, "tracker", CONTAINS, 3))
            val model = model()
            model.reload()
            // The rules are asked for: the core has said the Spaces, and what it says of the
            // rules, both of them, is on its way when one is taken away.
            core.holds = true
            model.reload()
            core.held[0].complete(Unit)
            assertEquals("rules", asked().last())
            model.remove(1)
            assertEquals("gone at once", listOf(2L), model.rows.map { it.id })
            assertEquals("remove 1", asked().last())
            // The older question's answer arrives: it is of what was so before, with the
            // rule that has gone in it, and nothing of it is shown.
            core.held[1].complete(Unit)
            assertEquals("an answer to an older question is out of date", listOf(2L), model.rows.map { it.id })
            // The removal is answered: the rules are asked for, and shown as the core says.
            kept = listOf(rule(2, "tracker, as the core says it", CONTAINS, 3))
            core.held[2].complete(Unit)
            assertEquals("spaces", asked().last())
            core.held[3].complete(Unit)
            core.held[4].complete(Unit)
            assertEquals(listOf("tracker, as the core says it"), model.rows.map { it.pattern })
            // One the core says it does not know is gone from the page all the same, and the
            // rules are asked for: the page shows what the core says.
            core.holds = false
            val before = asked().size
            model.remove(44)
            assertEquals(listOf("remove 44", "spaces", "rules"), asked().drop(before))
            assertEquals(listOf(2L), model.rows.map { it.id })
        }

    @Test
    fun aPageThatHasGoneShowsNothingOfWhatIsAnsweredAfter() =
        runTest {
            kept = listOf(rule(1, "meet", CONTAINS, 2))
            core.holds = true
            val model = model()
            model.reload()
            model.stop()
            core.held[0].complete(Unit)
            core.held[1].complete(Unit)
            assertFalse(model.loaded)
            assertEquals(emptyList<LinkRuleRow>(), model.rows)
            // And a rule taken away as the page goes is not followed by a question.
            core.holds = false
            val shown = model()
            shown.reload()
            val before = asked().size
            core.holds = true
            shown.remove(1)
            shown.stop()
            core.held.last().complete(Unit)
            assertEquals(listOf("remove 1"), asked().drop(before))
        }
}
