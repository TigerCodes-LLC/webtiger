// The page of lists (081 §3.5), its model: the lists a person added to Guard as the core has
// them, the address being typed, and what the core says of each. Which address is a list's,
// what a list is called, how many of its lines are rules, and when it is fetched are the
// core's to say: the shell asks.
package com.tigercodes.webtiger.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.tigercodes.webtiger.core.CoreError
import com.tigercodes.webtiger.core.v1.AddGuardList
import com.tigercodes.webtiger.core.v1.GuardList
import com.tigercodes.webtiger.core.v1.QueryGuardLists
import com.tigercodes.webtiger.core.v1.RefreshGuardLists
import com.tigercodes.webtiger.core.v1.RemoveGuardList
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.core.v1.SetGuardListOn
import kotlinx.coroutines.launch

/** One thing the page says of a list, under its address. */
internal sealed interface ListLine {
    /** It is being fetched now. */
    data object Fetching : ListLine

    /** Why its last fetch failed, by the core's code. */
    data class Failed(val code: String) : ListLine

    /** How many of its lines are rules in force here. */
    data class InForce(val count: Int) : ListLine

    /** How many are lines Guard cannot use here. */
    data class Unused(val count: Int) : ListLine

    /** When it last arrived, in milliseconds since 1970. */
    data class Fetched(val at: Long) : ListLine

    /** It has never arrived, and is not on its way. */
    data object Never : ListLine
}

/**
 * What the page says of a list, in order: that it is being fetched, or why it could not be; how
 * many of its lines are rules here, and how many are not, when there are any; and when it last
 * arrived, or that it never has. The core counts a list by itself, on or off: of one that is
 * off nothing is said to be in force, for nothing of it is.
 */
internal fun listLines(list: GuardList): List<ListLine> =
    buildList {
        if (list.fetching) {
            add(ListLine.Fetching)
        } else if (list.error.isNotEmpty()) {
            add(ListLine.Failed(list.error))
        }
        if (list.fetched_at > 0) {
            if (list.on) {
                add(ListLine.InForce(list.in_force))
                if (list.unused > 0) add(ListLine.Unused(list.unused))
            }
            add(ListLine.Fetched(list.fetched_at))
        } else if (!list.fetching) {
            add(ListLine.Never)
        }
    }

/**
 * The lists a person added, for the page they are on. Used on the main thread, as the window's
 * model is.
 *
 * One made with `picture` is a picture of the page (004): what a core said, what is in the
 * field, and why an address was refused, with nothing asked of anybody.
 */
class GuardListsModel(private val session: BrowserSession, picture: Picture? = null) {
    /** What a picture of the page shows: the lists, the field's text, and a refusal's code. */
    class Picture(val lists: List<GuardList>, val address: String = "", val refusal: String? = null)

    /** The lists as the core has them, in the order they were added. */
    var lists by mutableStateOf(picture?.lists.orEmpty())
        private set

    /** What is in the field: an address, the person's to type. */
    var address by mutableStateOf(picture?.address.orEmpty())

    /**
     * The core has said what the lists are. Until then nothing is said of them: a page that is
     * empty because nobody has answered does not say "no lists".
     */
    var loaded by mutableStateOf(picture != null)
        private set

    /** Why the core would not take the address, by its code; null when it did, or when nothing has been sent. */
    var refusal by mutableStateOf(picture?.refusal)
        private set

    /** An address is on its way to the core. */
    var isAdding by mutableStateOf(false)
        private set

    /** Counts what was asked: an answer to anything but the last question is out of date. */
    private var asked = 0

    /** There is something in the field to send, and nothing on its way. Whether it is an address is the core's to say. */
    val canAdd: Boolean get() = loaded && !isAdding && address.isNotEmpty()

    /** The core has said there are no lists. Until it has answered, the page says nothing of lists: not that there are none. */
    val saysNone: Boolean get() = loaded && lists.isEmpty()

    /** There is a list to ask for again: one that is on. */
    val canUpdate: Boolean get() = lists.any { it.on }

    /**
     * A list is being fetched: what the core says of it changes with nobody pressing anything,
     * and there is no topic for lists (081 §4), so the page asks again in a while.
     */
    val isFetching: Boolean get() = lists.any { it.fetching }

    /** Asks the core what the lists are. */
    fun reload() {
        asked += 1
        val question = asked
        session.scope.launch {
            val said =
                try {
                    session.core.request(Request(query_guard_lists = QueryGuardLists())).guard_lists
                } catch (_: CoreError) {
                    null
                } ?: return@launch
            if (question != asked) return@launch
            lists = said.lists
            loaded = true
        }
    }

    /**
     * Sends what is in the field, as it was typed. Taken, the field is emptied and the core is
     * asked what the lists are: the new one is among them, being fetched. Refused, nothing has
     * changed, and what was typed stays in the field.
     */
    fun add() {
        if (!canAdd) return
        val sent = address
        isAdding = true
        refusal = null
        session.scope.launch {
            val refused =
                try {
                    val answer = session.core.request(Request(add_guard_list = AddGuardList(address = sent)))
                    if (answer.guard_list_added != null) null else "guard.list_not_added"
                } catch (no: CoreError.Refused) {
                    no.code
                } catch (_: CoreError) {
                    "guard.list_not_added"
                }
            isAdding = false
            refusal = refused
            if (refused == null) {
                // (Unless something else has been typed since.)
                if (address == sent) address = ""
                reload()
            }
        }
    }

    /** Turns a list on, or off: said at once, and then as the core says it. */
    fun turn(id: Long, on: Boolean) {
        lists = lists.map { if (it.id == id) it.copy(on = on) else it }
        ask(Request(set_guard_list_on = SetGuardListOn(id = id, on = on)))
    }

    /** Takes a list away: gone at once, and then as the core says. */
    fun remove(id: Long) {
        lists = lists.filterNot { it.id == id }
        ask(Request(remove_guard_list = RemoveGuardList(id = id)))
    }

    /** Has every list that is on fetched again now. */
    fun update() {
        if (!canUpdate) return
        ask(Request(refresh_guard_lists = RefreshGuardLists()))
    }

    /**
     * Asks the core for something that changes the lists, and then, whatever it answered, what
     * the lists are. What was asked before this is out of date from now; and where something
     * more was asked before this is answered, the lists are that one's to ask for.
     */
    private fun ask(request: Request) {
        asked += 1
        val question = asked
        session.scope.launch {
            try {
                session.core.request(request)
            } catch (_: CoreError) {
                // What the lists are is asked all the same: the page shows what the core says.
            }
            if (question == asked) reload()
        }
    }

    internal companion object {
        /** How long the page waits before it asks again, while a list is being fetched. */
        const val ASK_AGAIN_MS = 500L
    }
}
