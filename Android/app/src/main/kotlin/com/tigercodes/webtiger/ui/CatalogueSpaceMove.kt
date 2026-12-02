// The page that asks which Space a tab is moved to (090) in the design catalogue: what a core
// would list, with no core behind it.
package com.tigercodes.webtiger.ui

import androidx.activity.compose.LocalOnBackPressedDispatcherOwner
import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.lifecycle.compose.LocalLifecycleOwner
import com.tigercodes.webtiger.R

/**
 * One state of the page: a tab of "Work" with the catalogue's Spaces to go to, one of which
 * shares Work's logins and two of which do not; the same, when the core would not; and a tab
 * of the only Space there is.
 */
internal enum class CatalogueSpaceMove(@StringRes val title: Int) {
    CHOOSING(R.string.catalogue_state_space_move),
    REFUSED(R.string.catalogue_state_space_move_refused),
    NONE(R.string.catalogue_state_space_move_none),
}

/** The page in one state. The system's Back is not its to take: it is a picture. */
@Composable
internal fun CatalogueSpaceMovePage(state: CatalogueSpaceMove, modifier: Modifier = Modifier) {
    val lifecycle = LocalLifecycleOwner.current.lifecycle
    val nobody = remember(lifecycle) { DetachedBack(lifecycle) }
    Box(modifier = modifier) {
        CompositionLocalProvider(LocalOnBackPressedDispatcherOwner provides nobody) {
            SpaceMovePage(
                spaces = if (state == CatalogueSpaceMove.NONE) CatalogueSpaces.spaces.take(1) else CatalogueSpaces.spaces,
                current = if (state == CatalogueSpaceMove.NONE) 1 else 2,
                refusal = "space.unknown".takeIf { state == CatalogueSpaceMove.REFUSED },
                onMove = {},
                onCancel = {},
            )
        }
    }
}
