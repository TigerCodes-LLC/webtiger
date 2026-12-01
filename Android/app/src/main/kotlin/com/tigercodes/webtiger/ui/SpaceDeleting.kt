// What cannot be undone of a Space (088 §3.7, 089 §3.6), the page's part: the two presses on
// the page that edits the Space the window shows, "Clear Data…" and "Delete Space…", and the
// question each asks before anything goes. What goes is the core's to do; the words say it,
// from what the core listed of whose logins the Space has.
package com.tigercodes.webtiger.ui

import androidx.annotation.StringRes
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.core.v1.SpaceSummary

/**
 * Whether the page offers to delete the Space `shown`, from the Spaces the core listed, and,
 * where it does, whether another Space has that Space's logins. Null for the only Space there
 * is, and for one the list does not have.
 */
internal fun spaceDeletingOffer(shown: Long, spaces: List<SpaceSummary>): Boolean? {
    val space = spaces.firstOrNull { it.space_id == shown } ?: return null
    if (spaces.size < 2) return null
    return spaces.any { it.logins == space.logins && it.space_id != shown }
}

/** What the question says goes: with the Space's logins, or without them. */
internal fun spaceDeletingDetail(sharesLogins: Boolean): Int = if (sharesLogins) R.string.space_delete_detail_shared else R.string.space_delete_detail

/**
 * Whether the page offers to clear the data of the Space `shown` (089), from the Spaces the
 * core listed, and, where it does, whether other Spaces have that Space's logins. For the only
 * Space too; null for one the list does not have.
 */
internal fun spaceClearingOffer(shown: Long, spaces: List<SpaceSummary>): Boolean? {
    val space = spaces.firstOrNull { it.space_id == shown } ?: return null
    return spaces.any { it.logins == space.logins && it.space_id != shown }
}

/** What the question says goes: this Space's, or this Space's and those of the Spaces that share its logins. */
internal fun spaceClearingDetail(sharesLogins: Boolean): Int = if (sharesLogins) R.string.space_clear_detail_shared else R.string.space_clear_detail

/**
 * A press that asks before it does what cannot be undone: its words, the question, what the
 * question says goes, and the two choices. `named` is the press's name for tests, and its
 * question's choices are named by it too. `onYes`: the person said yes.
 */
@Composable
private fun SpaceAsking(
    @StringRes press: Int,
    title: String,
    @StringRes detail: Int,
    @StringRes confirm: Int,
    @StringRes cancel: Int,
    named: String,
    onYes: () -> Unit,
    modifier: Modifier = Modifier,
) {
    var asking by rememberSaveable { mutableStateOf(false) }
    TextButton(onClick = { asking = true }, modifier = modifier.testTag(named)) { Text(stringResource(press)) }
    if (asking) {
        AlertDialog(
            onDismissRequest = { asking = false },
            title = { Text(title) },
            text = { Text(stringResource(detail)) },
            confirmButton = {
                TextButton(
                    onClick = {
                        asking = false
                        onYes()
                    },
                    modifier = Modifier.testTag("$named-confirm"),
                ) { Text(stringResource(confirm)) }
            },
            dismissButton = {
                TextButton(onClick = { asking = false }, modifier = Modifier.testTag("$named-cancel")) { Text(stringResource(cancel)) }
            },
        )
    }
}

/**
 * "Clear Data…" and its question (089), which names the Space by `name`, the name it is shown
 * by. It cannot be undone, and the question says so. `onClear`: the person said yes.
 */
@Composable
internal fun SpaceClearing(name: String, sharesLogins: Boolean, onClear: () -> Unit, modifier: Modifier = Modifier) {
    SpaceAsking(
        press = R.string.space_clear,
        title = stringResource(R.string.space_clear_title, name),
        detail = spaceClearingDetail(sharesLogins),
        confirm = R.string.space_clear_confirm,
        cancel = R.string.space_clear_cancel,
        named = "space-clear",
        onYes = onClear,
        modifier = modifier,
    )
}

/**
 * "Delete Space…" and its question (088), which names the Space by `name`, the name it is
 * shown by. It cannot be undone, and the question says so. `onDelete`: the person said yes.
 */
@Composable
internal fun SpaceDeleting(name: String, sharesLogins: Boolean, onDelete: () -> Unit, modifier: Modifier = Modifier) {
    SpaceAsking(
        press = R.string.space_delete,
        title = stringResource(R.string.space_delete_title, name),
        detail = spaceDeletingDetail(sharesLogins),
        confirm = R.string.space_delete_confirm,
        cancel = R.string.space_delete_cancel,
        named = "space-delete",
        onYes = onDelete,
        modifier = modifier,
    )
}
