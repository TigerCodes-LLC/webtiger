// The Spaces in another order (091), the page's part: on the page that edits the Space the
// window shows, where the Space is in the list, and two presses that move it a place, each
// grey where it has nowhere to go. Which Space is beside which is the core's order, as it
// listed the Spaces; the moving is the core's.
package com.tigercodes.webtiger.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.core.v1.RowStep
import com.tigercodes.webtiger.core.v1.SpaceSummary
import com.tigercodes.webtiger.design.Tokens

/** Where a Space is in the list of Spaces: its place, counted from one, and how many Spaces there are. */
internal data class SpacePlace(val place: Int, val count: Int) {
    /** It has a Space before it to change places with. */
    val canGoUp: Boolean get() = place > 1

    /** It has a Space after it to change places with. */
    val canGoDown: Boolean get() = place < count
}

/**
 * The place of the Space `shown` among the Spaces the core listed. None for a Space the list
 * has not; and none for the only Space there is, which has no order to be in.
 */
internal fun spacePlace(shown: Long, spaces: List<SpaceSummary>): SpacePlace? {
    val index = spaces.indexOfFirst { it.space_id == shown }
    if (index < 0 || spaces.size < 2) return null
    return SpacePlace(place = index + 1, count = spaces.size)
}

/** A Space's place, and the two presses that move it: towards the list's start, and towards its end. */
@Composable
internal fun SpaceOrdering(place: SpacePlace, onMove: (RowStep) -> Unit, modifier: Modifier = Modifier) {
    Column(modifier = modifier) {
        Text(text = stringResource(R.string.space_order_place, place.place, place.count), modifier = Modifier.testTag("space-order-place"))
        Row(horizontalArrangement = Arrangement.spacedBy(Tokens.Space.s)) {
            TextButton(onClick = { onMove(RowStep.ROW_STEP_BACK) }, enabled = place.canGoUp, modifier = Modifier.testTag("space-order-up")) {
                Text(stringResource(R.string.space_order_up))
            }
            TextButton(onClick = { onMove(RowStep.ROW_STEP_FORWARD) }, enabled = place.canGoDown, modifier = Modifier.testTag("space-order-down")) {
                Text(stringResource(R.string.space_order_down))
            }
        }
    }
}
