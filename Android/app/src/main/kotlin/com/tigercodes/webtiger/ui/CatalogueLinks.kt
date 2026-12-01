// The page of link rules (087) in the design catalogue: what a core would say of a person's
// rules and Spaces, with no core behind it.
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
import com.tigercodes.webtiger.core.v1.LinkRule
import com.tigercodes.webtiger.core.v1.LinkRuleHow
import com.tigercodes.webtiger.core.v1.Response
import com.tigercodes.webtiger.core.v1.SpaceSummary
import com.tigercodes.webtiger.webview.SystemWebViewEngine
import kotlinx.coroutines.CoroutineScope

/** Spaces as a core would say them: the app's own, unnamed; and two a person made. */
private val SPACES =
    listOf("", "Work", "A Space whose name is longer than the page is wide, as a name may be")
        .mapIndexed { place, name -> SpaceSummary(space_id = place + 1L, name = name) }

/** Rules as a core would say them. The hosts are the documentation's own. */
private val RULES =
    listOf(
        LinkRule(id = 1, pattern = "tracker.example.com", how = LinkRuleHow.LINK_RULE_HOW_CONTAINS, space_id = 2),
        LinkRule(id = 2, pattern = "example.com/board", how = LinkRuleHow.LINK_RULE_HOW_IS, space_id = 1),
        LinkRule(
            id = 3,
            pattern = "tracker.example.com/projects/a-project-with-a-long-name/boards/the-board-everybody-looks-at?view=mine",
            how = LinkRuleHow.LINK_RULE_HOW_CONTAINS,
            space_id = 3,
        ),
    )

/** One state of the page of link rules. */
internal enum class CatalogueLinks(@StringRes val title: Int) {
    /** No rules yet: an empty field, the first Space chosen. */
    NONE(R.string.catalogue_state_links_none),

    /**
     * Three rules: one that looks in an address, for a Space with a name; one that means an
     * address, for the Space the app made, which has none; and one whose text and whose
     * Space's name are each longer than the page is wide.
     */
    SOME(R.string.catalogue_state_links_some),

    /** A rule the core would not take, still in the field, over one rule. */
    REFUSED(R.string.catalogue_state_links_refused),
    ;

    /** What the page is drawn from. */
    private val picture: LinkRulesModel.Picture
        get() =
            when (this) {
                NONE -> LinkRulesModel.Picture(rules = emptyList(), spaces = SPACES)
                SOME -> LinkRulesModel.Picture(rules = RULES, spaces = SPACES)
                REFUSED -> LinkRulesModel.Picture(rules = RULES.take(1), spaces = SPACES, pattern = "tracker.example.com", refusal = "link_rule.exists")
            }

    /** A model as the state has it: nothing is asked of any core. */
    fun model(context: Context, scope: CoroutineScope): LinkRulesModel {
        val core = ScriptedCore { Response(ack = Ack()) }
        return LinkRulesModel(BrowserSession(core, SystemWebViewEngine(context), scope), shown = 1, picture = picture)
    }
}

/** The page of link rules in one state. */
@Composable
internal fun CatalogueLinksPage(state: CatalogueLinks, modifier: Modifier = Modifier) {
    val context = LocalContext.current.applicationContext
    val scope = rememberCoroutineScope()
    val model = remember(state) { state.model(context, scope) }
    LinkRulesView(model, onDone = {}, modifier = modifier)
}
