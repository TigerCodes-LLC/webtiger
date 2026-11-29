// The page of your rules (079), its model: a person's own rules for Guard as the core has
// them, the text being written, and what the core says of the rules that are saved. Which line
// is a rule, and how many are in force, are the core's to say: the shell asks.
package com.tigercodes.webtiger.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.tigercodes.webtiger.core.CoreError
import com.tigercodes.webtiger.core.v1.QueryGuardRules
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.core.v1.SetGuardRules
import kotlinx.coroutines.launch

/**
 * A person's rules, for the page they are written in. Used on the main thread, as the window's
 * model is.
 *
 * One made with `picture` is a picture of the page (004): what a core said, what is in the
 * field, and why a text was refused, with nothing asked of anybody.
 */
class GuardRulesModel(private val session: BrowserSession, picture: Picture? = null) {
    /** What a picture of the page shows: the saved rules, the field's text, the core's counts, and a refusal's code. */
    class Picture(val saved: String, val text: String, val inForce: Int, val unused: Int, val refusal: String? = null)

    /** The rules as the core has them: what was saved. */
    var saved by mutableStateOf(picture?.saved.orEmpty())
        private set

    /** What is in the field: the person's to change. It is the saved text until they type. */
    var text by mutableStateOf(picture?.text.orEmpty())

    /** How many of the saved lines are rules in force: the core's count. */
    var inForce by mutableIntStateOf(picture?.inForce ?: 0)
        private set

    /** How many are lines Guard cannot use. */
    var unused by mutableIntStateOf(picture?.unused ?: 0)
        private set

    /**
     * The core has said what the rules are. Until then nothing is said of them, and nothing can
     * be saved: a field that is empty because nobody has answered is not "no rules".
     */
    var loaded by mutableStateOf(picture != null)
        private set

    /** Why the core would not take the text, by its code; null when it did, or when nothing has been sent. */
    var refusal by mutableStateOf(picture?.refusal)
        private set

    /** A text is on its way to the core. */
    var isSaving by mutableStateOf(false)
        private set

    /** Counts what was asked: an answer to anything but the last question is out of date. */
    private var asked = 0

    /** What is in the field differs from what is saved. */
    val hasChanges: Boolean get() = loaded && text != saved

    val canSave: Boolean get() = hasChanges && !isSaving

    /** There are saved rules to say something of: any line that is not blank. (Until the core has answered there are none to speak of.) */
    val saysCounts: Boolean get() = saved.isNotBlank()

    /** Asks the core what the rules are, and what it says of them. */
    fun reload() {
        asked += 1
        val question = asked
        session.scope.launch {
            val rules =
                try {
                    session.core.request(Request(query_guard_rules = QueryGuardRules())).guard_rules
                } catch (_: CoreError) {
                    null
                } ?: return@launch
            if (question != asked) return@launch
            // The field holds the saved text, unless something else has been typed since.
            if (!loaded || text == saved) text = rules.text
            saved = rules.text
            inForce = rules.in_force
            unused = rules.unused
            loaded = true
        }
    }

    /**
     * Sends the whole text, in the place of the rules there were. When the core has taken it,
     * the core is asked what the rules are again, counts and all. Refused, nothing has changed,
     * and what was typed stays in the field.
     */
    fun save() {
        if (!canSave) return
        val sent = text
        isSaving = true
        refusal = null
        session.scope.launch {
            val refused =
                try {
                    session.core.request(Request(set_guard_rules = SetGuardRules(text = sent)))
                    null
                } catch (no: CoreError.Refused) {
                    no.code
                } catch (_: CoreError) {
                    "guard.rules_failed"
                }
            isSaving = false
            refusal = refused
            if (refused == null) {
                // What was sent is what is saved: said at once, and then as the core says it.
                saved = sent
                reload()
            }
        }
    }
}
