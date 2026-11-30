// The page of lists (081), drawn against a scripted core: the lists the core has and what it
// says of each; the page asking again while one is being fetched; an address sent as it was
// typed; a refusal, said in words, with what was typed kept; a switch, "Remove" and "Update
// Now"; and the ways to the page, from Guard's panel and from the command bar.
package com.tigercodes.webtiger.ui

import androidx.compose.ui.test.assertContentDescriptionEquals
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsOff
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performImeAction
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextReplacement
import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.Ack
import com.tigercodes.webtiger.core.v1.AddressView
import com.tigercodes.webtiger.core.v1.Error
import com.tigercodes.webtiger.core.v1.GuardLevel
import com.tigercodes.webtiger.core.v1.GuardList
import com.tigercodes.webtiger.core.v1.GuardListAdded
import com.tigercodes.webtiger.core.v1.GuardLists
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
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** Midday on the twenty-ninth of November 2026, in milliseconds. */
private const val ARRIVED = 1_795_953_600_000L

@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h900dp-notnight-xhdpi")
class GuardListsTest {
    @get:Rule val compose = createComposeRule()

    /**
     * What the scripted core keeps: lists as a core does. It adds what it is sent as a list
     * being fetched, which has arrived once it has been asked what the lists are so many times
     * more; turns one and takes one away.
     */
    private var kept = listOf<GuardList>()
    private var asksUntilArrived = 0

    /** The code the core refuses an address by, when the address holds the word "refuse". */
    private var refusesBy: String? = null

    /** Says "unknown" of any list it is asked to turn or take away, and does neither. */
    private var knowsNoList = false

    private fun list(id: Long, name: String, on: Boolean = true, fetching: Boolean = false): GuardList =
        GuardList(
            id = id,
            address = "https://lists.example.org/$id.txt",
            name = name,
            on = on,
            fetching = fetching,
            in_force = if (fetching) 0 else 3,
            fetched_at = if (fetching) 0 else ARRIVED,
        )

    private fun script(request: Request): Response {
        val add = request.add_guard_list
        val turn = request.set_guard_list_on
        val remove = request.remove_guard_list
        return when {
            request.query_guard_lists != null -> {
                val said = Response(guard_lists = GuardLists(lists = kept))
                if (asksUntilArrived > 0) {
                    asksUntilArrived -= 1
                } else {
                    // What was on its way has arrived, from the next time it is said.
                    kept = kept.map { if (it.fetching) it.copy(fetching = false, in_force = 3, fetched_at = ARRIVED) else it }
                }
                said
            }
            add != null ->
                if (refusesBy != null && "refuse" in add.address) {
                    Response(error = Error(code = refusesBy!!, field_ = "address"))
                } else {
                    val id = kept.size + 1L
                    kept = kept + GuardList(id = id, address = add.address, name = "a list", on = true, fetching = true)
                    Response(guard_list_added = GuardListAdded(id = id))
                }
            turn != null ->
                if (knowsNoList) {
                    Response(error = Error(code = "guard.list_unknown", field_ = "id"))
                } else {
                    kept = kept.map { if (it.id == turn.id) it.copy(on = turn.on) else it }
                    Response(ack = Ack())
                }
            remove != null ->
                if (knowsNoList) {
                    Response(error = Error(code = "guard.list_unknown", field_ = "id"))
                } else {
                    kept = kept.filterNot { it.id == remove.id }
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
        compose.runOnIdle { model.openGuardLists() }
        compose.waitForIdle()
    }

    /** What the core was asked, in order, of what this page asks. */
    private fun asked(): List<String> =
        core.requests.mapNotNull { request ->
            when {
                request.query_guard_lists != null -> "query"
                request.add_guard_list != null -> "add ${request.add_guard_list!!.address}"
                request.set_guard_list_on != null -> request.set_guard_list_on!!.let { "turn ${it.id} ${if (it.on) "on" else "off"}" }
                request.remove_guard_list != null -> "remove ${request.remove_guard_list!!.id}"
                request.refresh_guard_lists != null -> "refresh ${request.refresh_guard_lists!!.id}"
                else -> null
            }
        }

    private fun exists(tag: String): Boolean = compose.onAllNodesWithTag(tag).fetchSemanticsNodes().isNotEmpty()

    private fun press(tag: String, at: Int = 0) {
        compose.onAllNodesWithTag(tag)[at].performScrollTo().performClick()
        compose.waitForIdle()
    }

    private fun type(text: String) {
        compose.onNodeWithTag("lists-address").performTextReplacement(text)
        compose.waitForIdle()
    }

    @Test
    fun thePageHoldsTheListsTheCoreHasAndWhatItSaysOfEach() {
        kept =
            listOf(
                list(1, "Ads").copy(in_force = 41_234, unused = 1_204),
                list(2, "Privacy").copy(error = "guard.list_unreachable"),
                list(3, "Annoyances", on = false).copy(in_force = 5_200, unused = 310),
            )
        show()
        assertFalse(exists("lists-page"))

        open()
        compose.onAllNodesWithTag("list-name").assertCountEquals(3)
        compose.onAllNodesWithTag("list-name")[0].assertTextEquals("Ads")
        compose.onAllNodesWithTag("list-address")[0].assertTextEquals("https://lists.example.org/1.txt")
        // Its switch says what it is for, and is as the core says.
        compose.onAllNodesWithTag("list-on")[0].assertIsOn().assertContentDescriptionEquals("Use Ads")
        compose.onAllNodesWithTag("list-on")[2].assertIsOff().assertContentDescriptionEquals("Use Annoyances")
        compose.onAllNodesWithTag("list-remove")[1].assertContentDescriptionEquals("Remove Privacy")
        // The counts are the core's; of the two lists that are on. The third is counted by
        // the core all the same, and nothing of it is said to be in force.
        compose.onAllNodesWithTag("list-in-force").assertCountEquals(2)
        compose.onAllNodesWithTag("list-in-force")[0].assertTextEquals("Rules in force: 41234")
        compose.onAllNodesWithTag("list-unused").assertCountEquals(1)
        compose.onAllNodesWithTag("list-unused")[0].assertTextEquals("Lines that are not rules Guard can use: 1204")
        // Why the second's last fetch failed, in the code's words; and each says when it arrived.
        compose.onAllNodesWithTag("list-error").assertCountEquals(1)
        compose.onAllNodesWithTag("list-error")[0].assertTextEquals("The list couldn’t be reached.")
        compose.onAllNodesWithTag("list-fetched").assertCountEquals(3)
        assertFalse(exists("list-fetching") || exists("list-never") || exists("lists-none") || exists("lists-refusal"))
        // Nothing is in the field; there is a list to fetch again.
        compose.onNodeWithTag("lists-add").assertIsNotEnabled()
        compose.onNodeWithTag("lists-update").assertIsEnabled()
        assertEquals("nothing was sent by a page that only opened", listOf("query"), asked())
    }

    @Test
    fun aFailureWithNoWordsOfItsOwnIsSaidAsNotFetchedAndAListThatNeverArrivedSaysSo() {
        kept =
            listOf(
                // (A code the shell has no words for is never shown as itself.)
                list(1, "Ads").copy(error = "guard.list_not_kept"),
                GuardList(id = 2, address = "https://lists.example.net/2.txt", name = "lists.example.net", on = true, error = "guard.list_not_found"),
            )
        show()
        open()
        compose.onAllNodesWithTag("list-error").assertCountEquals(2)
        compose.onAllNodesWithTag("list-error")[0].assertTextEquals("The list couldn’t be fetched.")
        compose.onAllNodesWithTag("list-error")[1].assertTextEquals("There’s no list at that address.")
        // The second never arrived: no count of it, and no day.
        compose.onNodeWithTag("list-never").assertTextEquals("Not fetched yet")
        compose.onAllNodesWithTag("list-in-force").assertCountEquals(1)
        compose.onAllNodesWithTag("list-fetched").assertCountEquals(1)
    }

    @Test
    fun withNoListsThePageSaysSoAndThereIsNothingToUpdate() {
        show()
        open()
        compose.onNodeWithTag("lists-none").assertTextEquals("No lists yet.")
        assertFalse(exists("list-name"))
        compose.onNodeWithTag("lists-add").assertIsNotEnabled()
        compose.onNodeWithTag("lists-update").assertIsNotEnabled()
        // A list that is off is none to update either.
        press("lists-done")
        assertFalse(exists("lists-page"))
        kept = listOf(list(1, "Ads", on = false))
        open()
        assertFalse(exists("lists-none"))
        compose.onNodeWithTag("lists-update").assertIsNotEnabled()
        assertEquals(listOf("query", "query"), asked())
    }

    @Test
    fun whileAListIsBeingFetchedThePageAsksAgainUntilNoneIs() {
        kept = listOf(list(1, "Ads"), list(2, "coming", fetching = true))
        asksUntilArrived = 1
        show()
        open()
        // (The clock is the test's from here: the page is drawn, and time passes as it is told to.)
        compose.mainClock.autoAdvance = false
        compose.onNodeWithTag("list-fetching").assertTextEquals("Fetching…")
        compose.onAllNodesWithTag("list-fetched").assertCountEquals(1)
        assertFalse("on its way for the first time: neither arrived, nor never", exists("list-never"))
        assertEquals("not asked again at once", listOf("query"), asked())

        // Said twice as on its way, and then as arrived: nothing is on its way then, and
        // nothing more is asked.
        compose.mainClock.advanceTimeBy(550)
        compose.waitForIdle()
        assertEquals(2, asked().size)
        assertTrue(exists("list-fetching"))
        compose.mainClock.advanceTimeBy(550)
        compose.waitForIdle()
        assertEquals(3, asked().size)
        assertFalse(exists("list-fetching"))
        compose.onAllNodesWithTag("list-fetched").assertCountEquals(2)
        compose.mainClock.advanceTimeBy(3_000)
        compose.waitForIdle()
        assertEquals("and no more", 3, asked().size)
    }

    @Test
    fun aPageThatIsPutAwayAsksNothingMore() {
        kept = listOf(list(1, "coming", fetching = true))
        asksUntilArrived = 1_000
        show()
        open()
        compose.mainClock.autoAdvance = false
        compose.mainClock.advanceTimeBy(1_100)
        compose.waitForIdle()
        assertEquals(3, asked().size)
        // Put away, and drawn so (the window's clock runs by itself while it is).
        compose.mainClock.autoAdvance = true
        compose.runOnIdle { model.closeGuardLists() }
        compose.waitForIdle()
        assertFalse(exists("lists-page"))
        val before = asked().size
        compose.mainClock.autoAdvance = false
        compose.mainClock.advanceTimeBy(3_000)
        compose.waitForIdle()
        assertEquals("nothing is asked for a page nobody sees", before, asked().size)
    }

    @Test
    fun anAddressIsSentAsItWasTypedAndTheFieldIsEmptiedWhenItIsTaken() {
        asksUntilArrived = 1
        show()
        open()
        compose.onNodeWithTag("lists-add").assertIsNotEnabled()

        // Sent as it was typed, spaces and all: what an address is, is the core's to say.
        type(" https://lists.example.org/ads.txt ")
        compose.onNodeWithTag("lists-add").assertIsEnabled()
        press("lists-add")
        assertEquals(listOf("query", "add  https://lists.example.org/ads.txt ", "query"), asked().take(3))
        compose.onNodeWithTag("lists-address").assertTextEquals("")
        assertFalse(exists("lists-refusal"))
        // The list is among the lists.
        compose.onAllNodesWithTag("list-address")[0].assertTextEquals(" https://lists.example.org/ads.txt ")
        assertFalse(exists("lists-none"))

        // The keyboard's own "Done" adds as the button does.
        type("https://lists.example.net/more.txt")
        compose.onNodeWithTag("lists-address").performImeAction()
        compose.waitForIdle()
        assertEquals(2, kept.size)
        compose.onAllNodesWithTag("list-name").assertCountEquals(2)
    }

    @Test
    fun aRefusalIsSaidInWordsAndWhatWasTypedStays() {
        kept = listOf(list(1, "Ads"))
        refusesBy = "guard.list_not_secure"
        show()
        open()

        type("http://lists.example.org/refuse.txt")
        press("lists-add")
        // Refused by its code, said in its words: nothing changed, the address is still there
        // to be mended, and the core was not asked again for lists that did not change.
        compose.onNodeWithTag("lists-refusal").assertTextEquals("A list must come from a secure address (https).")
        compose.onNodeWithTag("lists-address").assertTextEquals("http://lists.example.org/refuse.txt")
        compose.onAllNodesWithTag("list-name").assertCountEquals(1)
        compose.onNodeWithTag("lists-add").assertIsEnabled()
        assertEquals(listOf("query", "add http://lists.example.org/refuse.txt"), asked())

        // Each of the core's reasons has its words.
        for ((code, words) in listOf(
            "guard.list_address" to "That isn’t a web address.",
            "guard.list_exists" to "That list is already here.",
            "guard.lists_full" to "There’s no room for another list.",
            // A refusal the shell has no words for: that it could not be added, never the code.
            "guard.list_not_this_device" to "The list couldn’t be added.",
            "store.unreadable" to "The list couldn’t be added.",
        )) {
            refusesBy = code
            press("lists-add")
            compose.onNodeWithTag("lists-refusal").assertTextEquals(words)
        }

        // Mended and sent again: taken, and the refusal is said no more.
        type("https://lists.example.org/ads.txt")
        press("lists-add")
        assertFalse(exists("lists-refusal"))
        compose.onAllNodesWithTag("list-name").assertCountEquals(2)
    }

    @Test
    fun aSwitchAndRemoveAreSentAndThenTheListsAreAsTheCoreSays() {
        kept = listOf(list(1, "Ads"), list(2, "Privacy"), list(3, "Annoyances"))
        show()
        open()

        // Off: sent, and then asked for; nothing of it is said to be in force.
        press("list-on", at = 1)
        assertEquals(listOf("query", "turn 2 off", "query"), asked())
        compose.onAllNodesWithTag("list-on")[1].assertIsOff()
        compose.onAllNodesWithTag("list-in-force").assertCountEquals(2)
        // On again.
        press("list-on", at = 1)
        assertEquals(listOf("turn 2 on", "query"), asked().takeLast(2))
        compose.onAllNodesWithTag("list-on")[1].assertIsOn()
        compose.onAllNodesWithTag("list-in-force").assertCountEquals(3)

        // Taken away: gone from the page, and from what the core has.
        press("list-remove", at = 0)
        assertEquals(listOf("remove 1", "query"), asked().takeLast(2))
        compose.onAllNodesWithTag("list-name").assertCountEquals(2)
        compose.onAllNodesWithTag("list-name")[0].assertTextEquals("Privacy")
        assertEquals(listOf(2L, 3L), kept.map { it.id })

        // A core that will do neither: the page shows what the core says.
        knowsNoList = true
        press("list-on", at = 0)
        compose.onAllNodesWithTag("list-on")[0].assertIsOn()
        press("list-remove", at = 1)
        compose.onAllNodesWithTag("list-name").assertCountEquals(2)
    }

    @Test
    fun updateNowAsksForEveryListThatIsOn() {
        kept = listOf(list(1, "Ads"), list(2, "Privacy", on = false))
        show()
        open()
        press("lists-update")
        // With no list's id: every list that is on. And the lists are asked for.
        assertEquals(listOf("query", "refresh 0", "query"), asked())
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
        assertFalse("a step further in", exists("guard-lists"))
        press("guard-more")
        compose.onNodeWithTag("guard-lists").assertTextEquals("Filter Lists…")

        press("guard-lists")
        assertTrue(exists("lists-page"))
        assertFalse("the page of rules is another page", exists("rules-page"))
        assertEquals(listOf("query"), asked())

        // Done: the page goes, and the panel it was opened from is there again.
        press("lists-done")
        assertFalse(exists("lists-page"))
        assertTrue(exists("guard-page"))
    }

    @Test
    fun theCommandBarOffersThePageWithNoPageOpen() {
        show()
        // By its name and its words; and chosen, it opens the page by itself, with no panel.
        val command = compose.runOnIdle { model.barCommands().first { it.name == "guard.lists" } }
        assertEquals(R.string.lists_command, command.words)
        assertFalse(exists("guard-on") || exists("guard-off"))
        compose.runOnIdle { command.action() }
        compose.waitForIdle()
        assertTrue(exists("lists-page"))
        assertFalse(exists("guard-page") || exists("rules-page"))
        press("lists-done")
        assertFalse(exists("lists-page"))
    }

    // The model by itself: what the drawn page cannot be made to show.

    @Test
    fun beforeTheCoreHasAnsweredNothingIsSaidAndNothingCanBeAdded() {
        kept = listOf(list(1, "Ads"))
        val lists = GuardListsModel(session)
        assertFalse(lists.loaded)
        assertTrue(lists.lists.isEmpty())
        assertFalse("nobody has said there are none", lists.saysNone)
        lists.address = "https://lists.example.org/more.txt"
        assertFalse("nothing is added to lists nobody has said", lists.canAdd)
        assertFalse(lists.canUpdate)
        lists.add()
        lists.update()
        assertEquals("nothing is sent", emptyList<String>(), asked())

        lists.reload()
        assertTrue(lists.loaded)
        assertTrue(lists.canAdd)
        assertTrue(lists.canUpdate)
        assertFalse(lists.isFetching)
        assertFalse(lists.saysNone)
    }

    @Test
    fun aPageDrawnBeforeTheCoreHasAnsweredSaysNothingOfListsAndThenWhatTheCoreSays() {
        // The page over a model nobody has asked the core for yet: it does not say there are
        // no lists, for nobody has said so.
        val lists = GuardListsModel(session)
        compose.setContent { WebTigerTheme { GuardListsView(lists, onDone = {}) } }
        compose.waitForIdle()
        assertFalse(exists("lists-none") || exists("list-name"))
        compose.onNodeWithTag("lists-update").assertIsNotEnabled()
        // The core answers that there are none: said.
        compose.runOnIdle { lists.reload() }
        compose.waitForIdle()
        compose.onNodeWithTag("lists-none").assertTextEquals("No lists yet.")
    }

    @Test
    fun whatIsSaidOfAListIsWhatTheCoreSaysOfItAndNoCountOfOneThatIsOff() {
        var list = GuardList(id = 1, on = true)
        // Added, and neither arrived nor on its way (a fetch the shell could not begin).
        assertEquals(listOf(ListLine.Never), listLines(list))
        // On its way for the first time: that, and nothing of when.
        list = list.copy(fetching = true)
        assertEquals(listOf(ListLine.Fetching), listLines(list))
        // Arrived, every line a rule: its count, and when.
        list = list.copy(fetching = false, fetched_at = ARRIVED, in_force = 3)
        assertEquals(listOf(ListLine.InForce(3), ListLine.Fetched(ARRIVED)), listLines(list))
        // With lines Guard cannot use here: those too.
        list = list.copy(unused = 2)
        assertEquals(listOf(ListLine.InForce(3), ListLine.Unused(2), ListLine.Fetched(ARRIVED)), listLines(list))
        // Being fetched again: said first, with what arrived before.
        list = list.copy(fetching = true)
        assertEquals(listOf(ListLine.Fetching, ListLine.InForce(3), ListLine.Unused(2), ListLine.Fetched(ARRIVED)), listLines(list))
        // That fetch failed: why, by the core's code, and what arrived before is still there.
        list = list.copy(fetching = false, error = "guard.list_unreachable")
        assertEquals(listOf(ListLine.Failed("guard.list_unreachable"), ListLine.InForce(3), ListLine.Unused(2), ListLine.Fetched(ARRIVED)), listLines(list))
        // And while it is tried again, the failure before is not said.
        list = list.copy(fetching = true)
        assertEquals(listOf(ListLine.Fetching, ListLine.InForce(3), ListLine.Unused(2), ListLine.Fetched(ARRIVED)), listLines(list))
        // Off: the core counts it all the same, and nothing of it is said to be in force.
        list = list.copy(fetching = false, on = false)
        assertEquals(listOf(ListLine.Failed("guard.list_unreachable"), ListLine.Fetched(ARRIVED)), listLines(list))
        // One that never arrived, and failed: why, and that it never has.
        assertEquals(
            listOf(ListLine.Failed("guard.list_not_found"), ListLine.Never),
            listLines(GuardList(id = 2, on = true, error = "guard.list_not_found")),
        )
    }
}
