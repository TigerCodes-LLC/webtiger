// Deleting a Space (088 §3.7), the page's part: the press that asks, on the page that edits the
// Space the window shows, and the question that is asked before anything goes. What goes is
// the core's to do; the words say it, from what the core listed of whose logins the Space has.
package com.tigercodes.webtiger.ui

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
 * "Delete Space…" and its question, which names the Space by `name`, the name it is shown by.
 * It cannot be undone, and the question says so. `onDelete`: the person said yes.
 */
@Composable
internal fun SpaceDeleting(name: String, sharesLogins: Boolean, onDelete: () -> Unit, modifier: Modifier = Modifier) {
    var asking by rememberSaveable { mutableStateOf(false) }
    TextButton(onClick = { asking = true }, modifier = modifier.testTag("space-delete")) { Text(stringResource(R.string.space_delete)) }
    if (asking) {
        AlertDialog(
            onDismissRequest = { asking = false },
            title = { Text(stringResource(R.string.space_delete_title, name)) },
            text = { Text(stringResource(spaceDeletingDetail(sharesLogins))) },
            confirmButton = {
                TextButton(
                    onClick = {
                        asking = false
                        onDelete()
                    },
                    modifier = Modifier.testTag("space-delete-confirm"),
                ) { Text(stringResource(R.string.space_delete_confirm)) }
            },
            dismissButton = {
                TextButton(onClick = { asking = false }, modifier = Modifier.testTag("space-delete-cancel")) { Text(stringResource(R.string.space_delete_cancel)) }
            },
        )
    }
}
