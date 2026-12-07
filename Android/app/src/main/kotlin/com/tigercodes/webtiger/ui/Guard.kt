// Guard's mark and its panel (078), drawn. The mark is a shield in the address row that says
// whether Guard is on for the page that is shown; the panel behind it turns Guard off for the
// site with one press, and has the Space's switch and everywhere's a step further in. What
// each switch says, which wins, and what is loaded again are the core's: this draws what the
// window is told, and asks.
package com.tigercodes.webtiger.ui

import androidx.activity.compose.BackHandler
import androidx.annotation.StringRes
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
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalMinimumInteractiveComponentSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.core.v1.GuardLevel
import com.tigercodes.webtiger.core.v1.GuardSwitch
import com.tigercodes.webtiger.design.Tokens

/** What the mark in the address row says of Guard: on for the page that is shown, or off, whichever switch says so. */
enum class GuardMark { ON, OFF }

/**
 * What Guard's panel says and offers, for the page in front.
 *
 * `site`: the name the page's site goes by. `saidBy`: which of the three switches says what
 * Guard is. `siteSays`, `spaceSays`: what each of those switches says, on, off or nothing; the
 * Space's says nothing in a private window, which has no Space (`hasSpace` is then false).
 * `spaceName`: the Space's name as the core has it, empty for the one the app made.
 */
data class GuardPanel(
    val site: String,
    val isOn: Boolean,
    val saidBy: GuardLevel,
    val siteSays: GuardSwitch,
    val spaceSays: GuardSwitch,
    val everywhereOn: Boolean,
    val hasSpace: Boolean,
    val spaceName: String,
) {
    /** The sentence that says what Guard is for the site, and, where it matters, why. */
    @get:StringRes
    val sentence: Int
        get() =
            when {
                isOn && saidBy == GuardLevel.GUARD_LEVEL_SITE -> R.string.guard_says_on_site
                isOn -> R.string.guard_says_on
                saidBy == GuardLevel.GUARD_LEVEL_SITE -> R.string.guard_says_off_site
                saidBy == GuardLevel.GUARD_LEVEL_SPACE -> R.string.guard_says_off_space
                else -> R.string.guard_says_off_everywhere
            }

    /** The one press: its words, and what it sets the site's switch to. Off where Guard is on for the page, on where it is off. */
    val press: Pair<Int, GuardSwitch>
        get() =
            if (isOn) {
                R.string.guard_site_turn_off to GuardSwitch.GUARD_SWITCH_OFF
            } else {
                R.string.guard_site_turn_on to GuardSwitch.GUARD_SWITCH_ON
            }

    /** The words of the press that makes the site say nothing again: there once the site says anything. */
    @get:StringRes
    val follow: Int?
        get() =
            when {
                siteSays != GuardSwitch.GUARD_SWITCH_ON && siteSays != GuardSwitch.GUARD_SWITCH_OFF -> null
                hasSpace -> R.string.guard_site_follow
                else -> R.string.guard_site_follow_private
            }
}

/** What the panel can ask: each switch; and, by `rules`, the page of a person's own rules (079). */
class GuardWays(
    val site: (GuardSwitch) -> Unit = {},
    val space: (GuardSwitch) -> Unit = {},
    val everywhere: (Boolean) -> Unit = {},
    val rules: () -> Unit = {},
    /** Opens the page of the lists a person added (081). */
    val lists: () -> Unit = {},
)

/**
 * Gives a control less room in its row than it can be pressed in: it is measured as it is, laid
 * out as `width` wide, and ends where that room ends, reaching back over what is before it, which
 * is to be no control. Nothing after it is reached over: what comes next draws over the room's
 * end and takes the presses there (standing across the room's middle, the mark lost ten of its
 * 48 dp to the address, which an accessibility check found in a tablet's window).
 */
private fun Modifier.inTheRoomOf(width: Dp): Modifier =
    layout { measurable, constraints ->
        val placeable = measurable.measure(constraints.copy(minWidth = 0, maxWidth = Constraints.Infinity))
        val room = width.roundToPx()
        layout(room, placeable.height) { placeable.placeRelative(room - placeable.width, 0) }
    }

/**
 * The mark in the address row: a shield, quiet while Guard is on for the page, and filled and
 * struck through, in the colour of what a person should notice, while it is off. It opens the
 * panel. There is none where there is no page of a site to speak of. It takes a glyph's room
 * in the row, and can be pressed as any control can: over the mark before it, which is none, and
 * not over the address after it.
 */
@Composable
internal fun GuardMarkButton(model: BrowserModel) {
    val mark = model.guardMark ?: return
    val on = mark == GuardMark.ON
    val words = stringResource(if (on) R.string.guard_mark_on else R.string.guard_mark_off)
    Box(
        modifier =
            Modifier
                .inTheRoomOf(20.dp)
                .size(LocalMinimumInteractiveComponentSize.current)
                .clickable(role = Role.Button, onClick = model::openGuard)
                .testTag(if (on) "guard-on" else "guard-off")
                .semantics { contentDescription = words },
        contentAlignment = Alignment.CenterEnd,
    ) {
        // The glyph in the middle of its room, which is the end of what can be pressed.
        Icon(
            painter = painterResource(if (on) R.drawable.ic_guard else R.drawable.ic_guard_off),
            contentDescription = null,
            tint = if (on) MaterialTheme.colorScheme.onSurfaceVariant else Tokens.Palette.accent.current,
            modifier = Modifier.padding(end = 1.dp).size(18.dp),
        )
    }
}

/**
 * The panel, over the window: what Guard is for the site, in a sentence; how many requests it
 * refused for the page (`refused`, where the core says that is known: 083); the one press;
 * what off means; and, behind "More", the Space's switch and everywhere's. `startsWithMore`:
 * with those shown from the start, for a picture of the panel.
 */
@Composable
internal fun GuardPage(
    panel: GuardPanel,
    ways: GuardWays,
    onDone: () -> Unit,
    modifier: Modifier = Modifier,
    startsWithMore: Boolean = false,
    refused: Int? = null,
) {
    BackHandler(onBack = onDone)
    var showsMore by rememberSaveable { mutableStateOf(startsWithMore) }
    Column(
        modifier =
            modifier
                .fillMaxSize()
                .background(MaterialTheme.colorScheme.background)
                .verticalScroll(rememberScrollState())
                .padding(Tokens.Space.l)
                .testTag("guard-page"),
        verticalArrangement = Arrangement.spacedBy(Tokens.Space.m),
    ) {
        Text(
            text = stringResource(R.string.guard_title),
            style = MaterialTheme.typography.headlineSmall,
            fontWeight = FontWeight.SemiBold,
            modifier = Modifier.semantics { heading() },
        )
        Text(text = stringResource(panel.sentence, panel.site), modifier = Modifier.testTag("guard-says"))
        // What Guard refused for the page (083), where the core says it is known; and not
        // under a sentence that says Guard is off, whatever was last said of a count. While
        // Guard is on the line has its place whether it is said yet or not: the count is
        // asked for, and comes a moment after the panel does, or after Guard is turned on
        // again. Rows that moved when it came would move under a finger that was pressing
        // one of them, and the press would be lost (078 §7).
        if (panel.isOn) {
            if (refused != null) {
                Text(text = stringResource(R.string.guard_refused, refused), modifier = Modifier.testTag("guard-refused"))
            } else {
                Text(text = stringResource(R.string.guard_refused, 0), modifier = Modifier.alpha(0f).clearAndSetSemantics {})
            }
        }
        Column {
            val (word, sets) = panel.press
            // The one that does something stands out by its weight.
            TextButton(onClick = { ways.site(sets) }, modifier = Modifier.testTag("guard-site")) {
                Text(stringResource(word), fontWeight = FontWeight.SemiBold)
            }
            panel.follow?.let { follow ->
                TextButton(onClick = { ways.site(GuardSwitch.GUARD_SWITCH_UNSPECIFIED) }, modifier = Modifier.testTag("guard-site-follow")) {
                    Text(stringResource(follow))
                }
            }
        }
        Text(text = stringResource(R.string.guard_off_means), style = MaterialTheme.typography.bodyMedium)
        HorizontalDivider()
        More(shown = showsMore, onToggle = { showsMore = !showsMore })
        if (showsMore) {
            if (panel.hasSpace) {
                Level(
                    title = stringResource(R.string.guard_space, spaceName(panel.spaceName)),
                    tag = "guard-space",
                    says = panel.spaceSays,
                    mayFollow = true,
                    set = ways.space,
                )
            }
            Level(
                title = stringResource(R.string.guard_everywhere),
                tag = "guard-everywhere",
                says = if (panel.everywhereOn) GuardSwitch.GUARD_SWITCH_ON else GuardSwitch.GUARD_SWITCH_OFF,
                mayFollow = false,
                set = { ways.everywhere(it == GuardSwitch.GUARD_SWITCH_ON) },
            )
            Text(text = stringResource(R.string.guard_more_note), style = MaterialTheme.typography.bodyMedium)
            // A person's own rules (079), and the lists they added (081): a page each, one
            // under the other.
            TextButton(onClick = ways.rules, modifier = Modifier.testTag("guard-rules")) { Text(stringResource(R.string.guard_rules_open)) }
            TextButton(onClick = ways.lists, modifier = Modifier.testTag("guard-lists")) { Text(stringResource(R.string.guard_lists_open)) }
        }
        TextButton(onClick = onDone, modifier = Modifier.testTag("guard-done")) { Text(stringResource(R.string.guard_done)) }
    }
}

/** "More": shows the two switches above the site's, and hides them again; a screen reader is told which. */
@Composable
private fun More(shown: Boolean, onToggle: () -> Unit) {
    val state = stringResource(if (shown) R.string.guard_choice_on else R.string.guard_choice_off)
    TextButton(onClick = onToggle, modifier = Modifier.testTag("guard-more").semantics { stateDescription = state }) {
        Text(stringResource(R.string.guard_more))
        Icon(
            painter = painterResource(if (shown) R.drawable.ic_up else R.drawable.ic_down),
            contentDescription = null,
            modifier = Modifier.padding(start = Tokens.Space.xs).size(18.dp),
        )
    }
}

/** One level's switch, as a choice of one: on, off, and, for a level that has one above it, the same as that. */
@Composable
private fun Level(title: String, tag: String, says: GuardSwitch, mayFollow: Boolean, set: (GuardSwitch) -> Unit) {
    Column(modifier = Modifier.selectableGroup()) {
        Text(text = title, fontWeight = FontWeight.SemiBold, modifier = Modifier.semantics { heading() })
        Choice(R.string.guard_choice_on, chosen = says == GuardSwitch.GUARD_SWITCH_ON, tag = "$tag-on") { set(GuardSwitch.GUARD_SWITCH_ON) }
        Choice(R.string.guard_choice_off, chosen = says == GuardSwitch.GUARD_SWITCH_OFF, tag = "$tag-off") { set(GuardSwitch.GUARD_SWITCH_OFF) }
        if (mayFollow) {
            Choice(R.string.guard_choice_follow, chosen = says == GuardSwitch.GUARD_SWITCH_UNSPECIFIED, tag = "$tag-follow") {
                set(GuardSwitch.GUARD_SWITCH_UNSPECIFIED)
            }
        }
    }
}

/** One of a level's choices: its name, and whether it is the one in force. */
@Composable
private fun Choice(@StringRes word: Int, chosen: Boolean, tag: String, onChoose: () -> Unit) {
    Row(
        modifier =
            Modifier
                .fillMaxWidth()
                .selectable(selected = chosen, role = Role.RadioButton, onClick = onChoose)
                .heightIn(min = LocalMinimumInteractiveComponentSize.current)
                .testTag(tag),
        horizontalArrangement = Arrangement.spacedBy(Tokens.Space.s),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        RadioButton(selected = chosen, onClick = null)
        Text(text = stringResource(word), style = MaterialTheme.typography.bodyLarge)
    }
}
