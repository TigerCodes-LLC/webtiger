// A tab moved to another Space (090): "Move to Space…" in a tab's own menu opens a page that
// lists the other Spaces, asked for anew as it opens, and says of each that has other logins
// that the tab's page does not go with it. A Space pressed is where the tab goes. What moving
// does is the core's; which Spaces share logins is what the core listed.
package com.tigercodes.webtiger.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.LocalMinimumInteractiveComponentSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.core.v1.SpaceSummary
import com.tigercodes.webtiger.design.Tokens

/**
 * The tab that is to be moved to another Space: the page that asks which is open while the
 * model has one. `refusal`: why the core would not move it, by the code the page is to say.
 */
data class SpaceMoveAsk(val tab: Long, val refusal: String? = null)

/** A Space a tab can be moved to; `hasOtherLogins`: its logins are not those of the Space the tab is in, and the tab's page does not go. */
internal data class SpaceMoveChoice(val space: SpaceSummary, val hasOtherLogins: Boolean)

/**
 * The Spaces a tab of the Space `current` can be moved to: every other, in the core's order,
 * each with whether its logins are other ones. Where the core did not list the Space the tab
 * is in, every Space is said to have other logins: which is the safe thing to say of logins
 * nothing is known of.
 */
internal fun spaceMoveChoices(current: Long, spaces: List<SpaceSummary>): List<SpaceMoveChoice> {
    val own = spaces.firstOrNull { it.space_id == current }?.logins
    return spaces.filter { it.space_id != current }.map { SpaceMoveChoice(it, hasOtherLogins = it.logins != own) }
}

/**
 * The code a move was refused with, as the page is to say it: the core's own, where it is one
 * the core says of a move the page can have asked for; and that the tab could not be moved,
 * where no more is known.
 */
internal fun spaceMoveRefusal(code: String): String = code.takeIf { it == "tab.unknown" || it == "space.unknown" } ?: "space.move_failed"

/**
 * The page that asks which Space a tab is moved to: the other Spaces, each a press; under one
 * with other logins, that the page loads again there; what the core refused; and "Cancel",
 * which the system's Back is too.
 */
@Composable
internal fun SpaceMovePage(
    /** The Spaces as the core listed them, in their order. Null until it has. */
    spaces: List<SpaceSummary>?,
    /** The Space the tab is in: the one the window shows. */
    current: Long,
    refusal: String?,
    onMove: (Long) -> Unit,
    onCancel: () -> Unit,
    modifier: Modifier = Modifier,
) {
    BackHandler(onBack = onCancel)
    Column(
        modifier =
            modifier
                .fillMaxSize()
                .background(MaterialTheme.colorScheme.background)
                .verticalScroll(rememberScrollState())
                .padding(vertical = Tokens.Space.l)
                .testTag("space-move"),
    ) {
        Column(modifier = Modifier.padding(horizontal = Tokens.Space.l), verticalArrangement = Arrangement.spacedBy(Tokens.Space.s)) {
            Text(
                text = stringResource(R.string.space_move_title),
                style = MaterialTheme.typography.headlineSmall,
                fontWeight = FontWeight.SemiBold,
                modifier = Modifier.semantics { heading() },
            )
            Text(text = stringResource(R.string.space_move_detail), color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
        if (spaces != null) {
            val choices = spaceMoveChoices(current, spaces)
            Column(modifier = Modifier.padding(top = Tokens.Space.m)) {
                for (choice in choices) {
                    HorizontalDivider(color = Tokens.Palette.hairline.current)
                    SpaceMoveRow(choice, withIcons = spaces.any { it.icon.isNotEmpty() }, onMove = onMove)
                }
                HorizontalDivider(color = Tokens.Palette.hairline.current)
            }
            if (choices.isEmpty()) {
                Text(
                    text = stringResource(R.string.space_move_none),
                    modifier = Modifier.padding(horizontal = Tokens.Space.l, vertical = Tokens.Space.m).testTag("space-move-none"),
                )
            }
        }
        if (refusal != null) {
            val context = LocalContext.current
            Text(
                text = spaceRefusalWords(context.resources, context.packageName, refusal, unknown = R.string.error_space_move_failed),
                modifier = Modifier.padding(horizontal = Tokens.Space.l, vertical = Tokens.Space.s).testTag("space-move-refusal"),
            )
        }
        Row(modifier = Modifier.padding(horizontal = Tokens.Space.s, vertical = Tokens.Space.s)) {
            TextButton(onClick = onCancel, modifier = Modifier.testTag("space-move-cancel")) { Text(stringResource(R.string.space_move_cancel)) }
        }
    }
}

/**
 * A Space to move the tab to: its mark, its icon where any Space has one, its name, and under
 * it what its other logins mean for the tab.
 */
@Composable
private fun SpaceMoveRow(choice: SpaceMoveChoice, withIcons: Boolean, onMove: (Long) -> Unit) {
    val space = choice.space
    Row(
        modifier =
            Modifier
                .fillMaxWidth()
                .clickable(role = Role.Button) { onMove(space.space_id) }
                .heightIn(min = LocalMinimumInteractiveComponentSize.current)
                .padding(horizontal = Tokens.Space.l, vertical = Tokens.Space.s)
                .semantics(mergeDescendants = true) {}
                .testTag("space-move-${space.space_id}"),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Tokens.Space.m),
    ) {
        // Its colour (025): a mark, and a ring for a Space with none.
        SpaceMark(space.colour)
        // Its icon (050), drawn and not read out: the row says the name.
        if (withIcons) {
            Box(modifier = Modifier.widthIn(min = 28.dp).clearAndSetSemantics {}, contentAlignment = Alignment.Center) {
                Text(text = space.icon)
            }
        }
        Column(modifier = Modifier.weight(1f)) {
            Text(text = spaceName(space.name), style = MaterialTheme.typography.bodyLarge)
            if (choice.hasOtherLogins) {
                Text(
                    text = stringResource(R.string.space_move_other_logins),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.testTag("space-move-other-logins"),
                )
            }
        }
    }
}
