// The page of your rules (079) in the design catalogue: what a core would say of a person's
// rules, with no core behind it.
package com.tigercodes.webtiger.ui

import android.content.Context
import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.Ack
import com.tigercodes.webtiger.core.v1.Response
import com.tigercodes.webtiger.webview.SystemWebViewEngine
import kotlinx.coroutines.CoroutineScope

/** Rules as a person might write them. The hosts are the documentation's own; one line is longer than the field is wide. */
private const val RULES =
    "! What I do not want fetched.\n||ads.example.com^\n||tracker.example.net^\$third-party\n" +
        "@@||ads.example.com/consent.js\$script,domain=shop.example.org|news.example.org|a-site-whose-name-is-long.example.com\n" +
        "shop.example.org##+js(nowebrtc)\n"

/** One state of the page of a person's rules. */
internal enum class CatalogueRules(@StringRes val title: Int) {
    /** No rules yet: an empty field, nothing said of any, and nothing to save. */
    NONE(R.string.catalogue_state_rules_none),

    /** Rules that are saved: a comment, three rules in force, and a line that would put a script in a page, which Guard cannot use. */
    SAVED(R.string.catalogue_state_rules_saved),

    /** The same, with a rule typed since and not saved: "Cancel", and "Save" to be pressed. */
    CHANGED(R.string.catalogue_state_rules_changed),

    /** A text the core would not take for its length. */
    REFUSED(R.string.catalogue_state_rules_refused),
    ;

    /** What the page is drawn from. */
    private val picture: GuardRulesModel.Picture
        get() =
            when (this) {
                NONE -> GuardRulesModel.Picture(saved = "", text = "", inForce = 0, unused = 0)
                SAVED -> GuardRulesModel.Picture(saved = RULES, text = RULES, inForce = 3, unused = 1)
                CHANGED -> GuardRulesModel.Picture(saved = RULES, text = RULES + "||banners.example.org^\n", inForce = 3, unused = 1)
                REFUSED ->
                    GuardRulesModel.Picture(saved = RULES, text = RULES + "||banners.example.org^\n", inForce = 3, unused = 1, refusal = "guard.rules_too_long")
            }

    /** A model as the state has it: nothing is asked of any core. */
    fun model(context: Context, scope: CoroutineScope): GuardRulesModel {
        val core = ScriptedCore { Response(ack = Ack()) }
        return GuardRulesModel(BrowserSession(core, SystemWebViewEngine(context), scope), picture)
    }
}

/** The page of a person's rules in one state. */
@Composable
internal fun CatalogueRulesPage(state: CatalogueRules, modifier: Modifier = Modifier) {
    val context = LocalContext.current.applicationContext
    val scope = rememberCoroutineScope()
    val model = remember(state) { state.model(context, scope) }
    GuardRulesView(model, onDone = {}, modifier = modifier)
}
