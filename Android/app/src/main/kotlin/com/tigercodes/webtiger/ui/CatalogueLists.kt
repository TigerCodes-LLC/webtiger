// The page of lists (081) in the design catalogue: what a core would say of the lists a person
// added, with no core behind it.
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
import com.tigercodes.webtiger.core.v1.GuardList
import com.tigercodes.webtiger.core.v1.Response
import com.tigercodes.webtiger.webview.SystemWebViewEngine
import kotlinx.coroutines.CoroutineScope
import java.time.ZoneOffset
import java.util.Locale

/** Midday on the twenty-ninth of November 2026, in milliseconds. */
private const val ARRIVED = 1_795_953_600_000L
private const val A_DAY = 86_400_000L

/**
 * Lists as a core would say them. The hosts are the documentation's own; one address is longer
 * than the page is wide. One arrived, with lines Guard cannot use here; one is being fetched
 * for the first time, named by its host until it says what it is called; one's last fetch
 * failed, with the rules that arrived before still in force; and one is off, of which no count
 * is said though the core counts it.
 */
private val LISTS =
    listOf(
        GuardList(id = 1, address = "https://lists.example.org/ads.txt", name = "Example Ads", on = true, in_force = 41_234, unused = 21_204, fetched_at = ARRIVED),
        GuardList(
            id = 2,
            address = "https://a-host-whose-name-is-long.example.com/filters/lists/of/everything/that-tracks-anybody-anywhere.txt",
            name = "a-host-whose-name-is-long.example.com",
            on = true,
            fetching = true,
        ),
        GuardList(
            id = 3,
            address = "https://lists.example.net/privacy.txt",
            name = "Example Privacy",
            on = true,
            in_force = 18_020,
            fetched_at = ARRIVED - A_DAY,
            error = "guard.list_unreachable",
        ),
        GuardList(id = 4, address = "https://lists.example.org/annoyances.txt", name = "Example Annoyances", in_force = 5_200, unused = 310, fetched_at = ARRIVED - 3 * A_DAY),
    )

/** One state of the page of lists. */
internal enum class CatalogueLists(@StringRes val title: Int) {
    /** No lists yet: an empty field, and nothing to update. */
    NONE(R.string.catalogue_state_lists_none),

    /** Four lists: arrived, on its way, failed, and off. */
    SOME(R.string.catalogue_state_lists_some),

    /** An address the core would not take, still in the field, over one list. */
    REFUSED(R.string.catalogue_state_lists_refused),
    ;

    /** What the page is drawn from. */
    private val picture: GuardListsModel.Picture
        get() =
            when (this) {
                NONE -> GuardListsModel.Picture(lists = emptyList())
                SOME -> GuardListsModel.Picture(lists = LISTS)
                REFUSED -> GuardListsModel.Picture(lists = LISTS.take(1), address = "http://lists.example.org/more.txt", refusal = "guard.list_not_secure")
            }

    /** A model as the state has it: nothing is asked of any core. */
    fun model(context: Context, scope: CoroutineScope): GuardListsModel {
        val core = ScriptedCore { Response(ack = Ack()) }
        return GuardListsModel(BrowserSession(core, SystemWebViewEngine(context), scope), picture)
    }
}

/**
 * The page of lists in one state. Its times are shown as one place and one language show them,
 * so a picture of it is the same wherever it is drawn.
 */
@Composable
internal fun CatalogueListsPage(state: CatalogueLists, modifier: Modifier = Modifier) {
    val context = LocalContext.current.applicationContext
    val scope = rememberCoroutineScope()
    val model = remember(state) { state.model(context, scope) }
    GuardListsView(model, onDone = {}, modifier = modifier, zone = ZoneOffset.UTC, locale = Locale.UK)
}
