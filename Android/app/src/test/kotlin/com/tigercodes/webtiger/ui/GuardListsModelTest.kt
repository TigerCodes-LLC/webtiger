// The page of lists (081), the model against a core whose answers the test holds back: a
// switch and "Remove" said at once, and then as the core says; an answer that is out of date;
// one question after two changes; and what is typed while an address is on its way.
package com.tigercodes.webtiger.ui

import com.tigercodes.webtiger.core.CoreClient
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.Ack
import com.tigercodes.webtiger.core.v1.GuardList
import com.tigercodes.webtiger.core.v1.GuardListAdded
import com.tigercodes.webtiger.core.v1.GuardLists
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.core.v1.Response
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
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * A core whose every answer waits until the test lets it go: answers that come in any order.
 * What it answers is made when it is asked, as a core's is.
 */
private class HeldListAnswers(private val core: ScriptedCore) : CoreClient by core {
    val held = ArrayList<CompletableDeferred<Unit>>()

    override suspend fun request(request: Request): Response {
        val answer = core.request(request)
        CompletableDeferred<Unit>().also { held.add(it) }.await()
        return answer
    }
}

@OptIn(ExperimentalCoroutinesApi::class)
class GuardListsModelTest {
    /** What the scripted core keeps: lists, which it turns and takes away as it is asked. */
    private var kept = listOf<GuardList>()

    private fun list(id: Long, name: String, on: Boolean = true) =
        GuardList(id = id, address = "https://lists.example.org/$id.txt", name = name, on = on, in_force = 3, fetched_at = 1_795_953_600_000L)

    private fun script(request: Request): Response {
        val turn = request.set_guard_list_on
        val remove = request.remove_guard_list
        val add = request.add_guard_list
        return when {
            request.query_guard_lists != null -> Response(guard_lists = GuardLists(lists = kept))
            turn != null -> {
                kept = kept.map { if (it.id == turn.id) it.copy(on = turn.on) else it }
                Response(ack = Ack())
            }
            remove != null -> {
                kept = kept.filterNot { it.id == remove.id }
                Response(ack = Ack())
            }
            add != null -> {
                val id = kept.size + 1L
                kept = kept + GuardList(id = id, address = add.address, name = "a list", on = true, fetching = true)
                Response(guard_list_added = GuardListAdded(id = id))
            }
            else -> Response(ack = Ack())
        }
    }

    private val scripted = ScriptedCore(::script)
    private val core = HeldListAnswers(scripted)

    private fun TestScope.model(picture: GuardListsModel.Picture? = null): GuardListsModel {
        val scope = CoroutineScope(backgroundScope.coroutineContext + UnconfinedTestDispatcher(testScheduler))
        return GuardListsModel(BrowserSession(core, SystemWebViewEngine(FakePages()), scope), picture)
    }

    /** What the core was asked, in order, of what this page asks. */
    private fun asked(): List<String> =
        scripted.requests.mapNotNull { request ->
            when {
                request.query_guard_lists != null -> "query"
                request.add_guard_list != null -> "add"
                request.set_guard_list_on != null -> request.set_guard_list_on!!.let { "turn ${it.id} ${if (it.on) "on" else "off"}" }
                request.remove_guard_list != null -> "remove ${request.remove_guard_list!!.id}"
                else -> null
            }
        }

    @Test
    fun aSwitchAndRemoveAreSaidAtOnceAndThenAsTheCoreSays() =
        runTest {
            kept = listOf(list(1, "Ads"), list(2, "Privacy"), list(3, "Annoyances"))
            val model = model(GuardListsModel.Picture(lists = kept))

            // Off: said before the core has answered; and when it has, the lists are asked for.
            model.turn(2, on = false)
            assertEquals("at once", listOf(true, false, true), model.lists.map { it.on })
            assertEquals(listOf("turn 2 off"), asked())
            // (What the core calls the second by then is what the page shows: the page shows
            // what the core says, when it has said it.)
            kept = kept.map { if (it.id == 2L) it.copy(name = "Privacy, as the core says it") else it }
            core.held[0].complete(Unit)
            assertEquals(listOf("turn 2 off", "query"), asked())
            assertEquals("Privacy", model.lists[1].name)
            core.held[1].complete(Unit)
            assertEquals("Privacy, as the core says it", model.lists[1].name)
            assertEquals(listOf(true, false, true), model.lists.map { it.on })

            // Taken away: gone at once, and then as the core says.
            model.remove(1)
            assertEquals("at once", listOf("Privacy, as the core says it", "Annoyances"), model.lists.map { it.name })
            core.held[2].complete(Unit)
            assertEquals(listOf("turn 2 off", "query", "remove 1", "query"), asked())
            core.held[3].complete(Unit)
            assertEquals(listOf("Privacy, as the core says it", "Annoyances"), model.lists.map { it.name })
            assertEquals(listOf(false, true), model.lists.map { it.on })
        }

    @Test
    fun whatTheCoreSaidBeforeAListWasTakenAwayIsNotShownAfter() =
        runTest {
            kept = listOf(list(1, "Ads"), list(2, "Privacy"))
            val model = model(GuardListsModel.Picture(lists = kept))
            // The lists are asked for, and before that is answered one is taken away.
            model.reload()
            model.remove(1)
            assertEquals(listOf("Privacy"), model.lists.map { it.name })
            // The first question's answer arrives: it is of what was so before, and is not shown.
            core.held[0].complete(Unit)
            assertEquals("an answer to an older question is out of date", listOf("Privacy"), model.lists.map { it.name })
            // The removal is answered, and then the lists are asked for, and shown.
            kept = listOf(list(2, "Privacy, as the core says it"))
            core.held[1].complete(Unit)
            assertEquals(listOf("query", "remove 1", "query"), asked())
            assertEquals(listOf("Privacy"), model.lists.map { it.name })
            core.held[2].complete(Unit)
            assertEquals(listOf("Privacy, as the core says it"), model.lists.map { it.name })
        }

    @Test
    fun twoThingsAskedOneAfterTheOtherAreFollowedByOneQuestion() =
        runTest {
            kept = listOf(list(1, "Ads"), list(2, "Privacy"), list(3, "Annoyances"))
            val model = model(GuardListsModel.Picture(lists = kept))
            model.turn(2, on = false)
            model.remove(3)
            assertEquals(listOf("Ads", "Privacy"), model.lists.map { it.name })
            assertEquals(listOf(true, false), model.lists.map { it.on })
            // The first is answered: the lists are the second's to ask for.
            core.held[0].complete(Unit)
            assertEquals(listOf("turn 2 off", "remove 3"), asked())
            core.held[1].complete(Unit)
            assertEquals(listOf("turn 2 off", "remove 3", "query"), asked())
            core.held[2].complete(Unit)
            assertEquals(listOf("Ads", "Privacy"), model.lists.map { it.name })
        }

    @Test
    fun whatIsTypedWhileAnAddressIsOnItsWayIsKeptAndOneAddressGoesAtATime() =
        runTest {
            val model = model(GuardListsModel.Picture(lists = emptyList(), address = "https://lists.example.org/ads.txt"))
            model.add()
            assertTrue(model.isAdding)
            assertFalse("one at a time", model.canAdd)
            // Another address is begun before the first is answered: it is not emptied away,
            // and it is not sent while the first is on its way.
            model.address = "https://lists.example.net/"
            model.add()
            assertEquals(listOf("add"), asked())
            core.held[0].complete(Unit)
            assertFalse(model.isAdding)
            assertEquals("https://lists.example.net/", model.address)
            assertEquals("taken: the lists are asked for", listOf("add", "query"), asked())
            core.held[1].complete(Unit)
            assertEquals(1, model.lists.size)
            assertTrue("on its way: the page asks again in a while", model.isFetching)
        }

    @Test
    fun anAnswerThatIsNeitherTakenNorRefusedIsSaidAsNotAdded() =
        runTest {
            val scope = CoroutineScope(backgroundScope.coroutineContext + UnconfinedTestDispatcher(testScheduler))
            val picture = GuardListsModel.Picture(lists = emptyList(), address = "https://lists.example.org/ads.txt")
            // A core that answers with something else.
            val other = ScriptedCore { Response(ack = Ack()) }
            var model = GuardListsModel(BrowserSession(other, SystemWebViewEngine(FakePages()), scope), picture)
            model.add()
            assertEquals("guard.list_not_added", model.refusal)
            assertEquals("what was typed stays", "https://lists.example.org/ads.txt", model.address)
            assertFalse(model.isAdding)
            assertEquals("nothing changed, so nothing was asked again", 1, other.requests.size)
            // And one that has stopped.
            val stopped = ScriptedCore { Response(ack = Ack()) }
            stopped.stop()
            model = GuardListsModel(BrowserSession(stopped, SystemWebViewEngine(FakePages()), scope), picture)
            model.add()
            assertEquals("guard.list_not_added", model.refusal)
            assertFalse(model.isAdding)
            // A switch pressed with nobody to answer changes nothing that is kept, and the
            // page goes on showing what it shows.
            model.turn(1, on = false)
            assertTrue(model.lists.isEmpty())
        }

    @Test
    fun aRefusalIsSaidNoMoreFromTheMomentAnotherAddressIsSent() =
        runTest {
            val model = model(GuardListsModel.Picture(lists = emptyList(), address = "https://lists.example.org/ads.txt", refusal = "guard.list_not_secure"))
            assertEquals("guard.list_not_secure", model.refusal)
            model.add()
            assertEquals("while it is on its way, what was said of the one before is not said of it", null, model.refusal)
            core.held[0].complete(Unit)
            assertEquals(null, model.refusal)
        }

    @Test
    fun aFieldThatIsAsItWasSentIsEmptiedWhenTheAddressIsTaken() =
        runTest {
            val model = model(GuardListsModel.Picture(lists = emptyList(), address = "https://lists.example.org/ads.txt"))
            model.add()
            core.held[0].complete(Unit)
            assertEquals("", model.address)
            assertFalse(model.canAdd)
        }
}
