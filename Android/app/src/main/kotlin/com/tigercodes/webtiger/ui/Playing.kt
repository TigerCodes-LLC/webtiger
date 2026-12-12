// What is playing among the window's tabs (110): a row at the sidebar's foot, above its
// buttons. The core says which tab it is, of any of the window's Spaces, and whether the person
// paused it from the window; the row draws that, and sends what is pressed. Nothing here is
// decided. A phone, and a window with the strip, have the command bar's commands only (D4).
package com.tigercodes.webtiger.ui

import androidx.compose.foundation.Image
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LocalMinimumInteractiveComponentSize
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.design.Tokens

/**
 * The row of what is playing (110 §3.4): the tab's icon and its name, which go to the tab, and a
 * button that pauses what it plays or plays it again. Nothing is drawn while nothing plays.
 */
@Composable
internal fun PlayingRow(model: BrowserModel) {
    val playing = model.playing ?: return
    val playingTab = playing.tab ?: return
    // A tab's name, as its row in the strip has it: its page's title, or its site.
    val name = playingTab.title.ifEmpty { playingTab.host.ifEmpty { stringResource(R.string.tabs_untitled) } }
    val icon = model.icons[playingTab.icon_id]
    HorizontalDivider(modifier = Modifier.padding(horizontal = Tokens.Space.s))
    Row(modifier = Modifier.fillMaxWidth().padding(horizontal = Tokens.Space.s).testTag("playing"), verticalAlignment = Alignment.CenterVertically) {
        // The name, with the icon: pressed, the window shows the tab, in its Space (§3.3). A
        // screen reader hears the name, and what pressing it does.
        Row(
            modifier =
                Modifier
                    .weight(1f)
                    .heightIn(min = LocalMinimumInteractiveComponentSize.current)
                    .clip(RoundedCornerShape(Tokens.Radius.field))
                    .clickable(onClickLabel = stringResource(R.string.playing_go), onClick = model::goToPlaying)
                    .padding(start = Tokens.Space.m)
                    .testTag("playing-go"),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(Tokens.Space.xs),
        ) {
            // Its site's icon (046); for a site with none, the mark of a tab that plays (058).
            if (icon != null) {
                Image(bitmap = icon, contentDescription = null, modifier = Modifier.size(16.dp).testTag("playing-icon"))
            } else {
                Icon(painter = painterResource(R.drawable.ic_sound), contentDescription = null, modifier = Modifier.size(16.dp).testTag("playing-mark"))
            }
            Text(text = name, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
        // Pause while it plays; Play while the person has it paused.
        IconButton(onClick = if (playing.paused) model::playPlaying else model::pausePlaying, modifier = Modifier.testTag("playing-button")) {
            Icon(
                painter = painterResource(if (playing.paused) R.drawable.ic_play else R.drawable.ic_pause),
                contentDescription = stringResource(if (playing.paused) R.string.playing_play else R.string.playing_pause),
            )
        }
    }
}
