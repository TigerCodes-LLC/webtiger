// The import page (085) in the design catalogue: what a core would say of a file, with no core
// behind it and no file.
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
import com.tigercodes.webtiger.core.v1.ImportNote
import com.tigercodes.webtiger.core.v1.ImportRead
import com.tigercodes.webtiger.core.v1.Response
import com.tigercodes.webtiger.webview.SystemWebViewEngine
import kotlinx.coroutines.CoroutineScope

/**
 * What a core would say of a file: where it came from, the Spaces it would add (one with a
 * name longer than the page is wide, one with none), the counts, and something of everything
 * that can be left out.
 */
private val READ =
    ImportRead(
        source = "arc",
        space_names = listOf("Work", "A Space whose name is longer than the page is wide, as a name may be", "", "Play"),
        groups = 31,
        sites = 212,
        favourites = 9,
        tabs = 40,
        archived = 120,
        link_rules = 4,
        left_out =
            listOf(
                "import.spaces_over" to 1L,
                "import.spaces_named_as_one_there_is" to 1L,
                "import.addresses_refused" to 3L,
                "import.favourites_over" to 2L,
                "import.groups_flattened" to 4L,
                "import.icons_not_kept" to 2L,
                "import.link_rules" to 6L,
                "import.archived_over" to 3L,
                "file.arc.boosts" to 5L,
            ).map { (code, count) -> ImportNote(code = code, count = count) },
    )

/** One state of the import page. */
internal enum class CatalogueImport(@StringRes val title: Int) {
    /** Before a file is chosen, with why the last one was not taken. */
    REFUSED(R.string.catalogue_state_import_refused),

    /** A file that was read. */
    FOUND(R.string.catalogue_state_import_found),

    /** The Spaces were made. */
    ADDED(R.string.catalogue_state_import_added),
    ;

    /** What the page is drawn from. */
    private val picture: ImportModel.Picture
        get() =
            when (this) {
                REFUSED -> ImportModel.Picture(ImportModel.Step.Choosing, refusal = "portable.newer")
                FOUND -> ImportModel.Picture(ImportModel.Step.Read(READ))
                ADDED -> ImportModel.Picture(ImportModel.Step.Made(4))
            }

    /** A model as the state has it: nothing is asked of any core. */
    fun model(context: Context, scope: CoroutineScope): ImportModel {
        val core = ScriptedCore { Response(ack = Ack()) }
        return ImportModel(BrowserSession(core, SystemWebViewEngine(context), scope), picture)
    }
}

/** The import page in one state. */
@Composable
internal fun CatalogueImportPage(state: CatalogueImport, modifier: Modifier = Modifier) {
    val context = LocalContext.current.applicationContext
    val scope = rememberCoroutineScope()
    val model = remember(state) { state.model(context, scope) }
    ImportView(model, onChoose = {}, onDone = {}, modifier = modifier)
}
