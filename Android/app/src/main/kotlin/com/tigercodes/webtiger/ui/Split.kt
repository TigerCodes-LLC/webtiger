// Split view (084), the window's part: which pages the window draws side by side, whether it
// has room for them, and the pages themselves, each as wide as its share (092), a line between
// them that is dragged, and a frame round the one in use. Which tabs are shown together, which
// of them is in use, and how they share the width, are the core's: the window says how much
// room it has, and draws what it is told. A tap in a page asks the core to make it the one in
// use, and is the page's all the same. A line that is dragged is drawn under the finger, and
// the core is asked once, when it is let go.
package com.tigercodes.webtiger.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.key
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.offset
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.semantics.stateDescription
import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.core.v1.LoadState
import com.tigercodes.webtiger.core.v1.NavigationCommand
import com.tigercodes.webtiger.design.Tokens

/** The narrowest a page is drawn beside another, in dp (084 D12): the width of the narrowest phone, which pages are made to fit. */
internal const val NARROWEST_PAGE_DP = 320f

/** The line between two pages, in dp. */
internal const val LINE_BETWEEN_PAGES_DP = 1f

/** How wide the frame round the page in use is, in dp (084 D9). */
internal const val PAGE_FRAME_DP = 2f

/** A window under this many dp tall is a short one, by the system's own line for it: a phone on its side. */
internal const val SHORT_WINDOW_DP = 480

/** The least share of the width a page has, in thousandths: the core's bound (092 D2), which a line that is dragged keeps to as it is drawn, so that it does not jump back when it is let go. */
internal const val LEAST_SHARE = 200f

/** How wide the place to take hold of the line between two pages is, in dp: as wide as a finger needs, over the pages. */
internal const val DIVIDER_HOLD_DP = 24f

/** What stands in a page's place. */
internal enum class PageDrawn {
    /** Its web view. */
    PAGE,

    /** The page that says a load failed, with its buttons: for the one in use. */
    FAILED,

    /** The empty tab's words: for the one in use. */
    EMPTY,

    /** Its name, quietly: for one that is not in use and has no page to draw. */
    NAMED,
}

/**
 * A page as the window draws it: the one in use, or one shown beside it. `place` is where it
 * is drawn among the pages, from 0: a place keeps what it is across a change of tab, so that
 * a page's web view is not taken out of the window and put back.
 */
internal data class ShownPage(
    val place: Int,
    val tabId: Long,
    /** The web view the engine has for it; 0 while it has none. */
    val webViewId: Long,
    /** The window's bars and keys act on it. */
    val inUse: Boolean,
    val drawn: PageDrawn,
    /** What it is called where it has nothing to draw: its title, or else its site; empty for a tab with neither. */
    val name: String = "",
)

/** The tab in front is of a split: the core says the pages shown together, the one in front among them. */
internal val BrowserModel.isSplit: Boolean
    get() = panes.size > 1 && panes.any { it.tab_id == tab.tab_id }

/**
 * The window has room for so many pages side by side: each would be as wide as the narrowest
 * page is, with a line between. A short window has none, however wide: a phone on its side.
 */
internal fun BrowserModel.hasRoom(pages: Int): Boolean {
    if (isShort || pages <= 0) return false
    val lines = LINE_BETWEEN_PAGES_DP * (pages - 1)
    return widthForPagesDp - lines >= NARROWEST_PAGE_DP * pages
}

/** The window draws its pages side by side: the tab in front is of a split, and there is room. With no room it draws the page in use alone, and nothing is ended. */
internal val BrowserModel.showsSplit: Boolean
    get() = isSplit && hasRoom(panes.size)

/** "Split View" has something to do: there is room for two pages, and the tab in front is of no split. */
internal val BrowserModel.canOpenSplit: Boolean
    get() = windowId != null && !isSplit && hasRoom(2)

/** Each page's share of the width, in thousandths, as the core says it (092); a core before 1.82 says none, and each page has an even share. */
internal val BrowserModel.splitShares: List<Int>
    get() = if (panes.any { it.share > 0 }) panes.map { it.share } else panes.map { 1000 / panes.size.coerceAtLeast(1) }

/**
 * The widths the pages are drawn at, side by side, in a place this many dp wide (092): each its
 * share, none narrower than the narrowest page (084 D12), and none narrower than the core's least
 * share. `draggedDp`, while the line is being dragged, is the first page's width where the finger
 * puts it.
 */
internal fun BrowserModel.pageWidthsDp(widthDp: Float, draggedDp: Float? = null): List<Float> {
    val count = panes.size
    if (count != 2) {
        val room = (widthDp - LINE_BETWEEN_PAGES_DP * (count - 1).coerceAtLeast(0)).coerceAtLeast(0f)
        return List(count.coerceAtLeast(1)) { room / count.coerceAtLeast(1) }
    }
    val room = (widthDp - LINE_BETWEEN_PAGES_DP).coerceAtLeast(0f)
    val shares = splitShares
    val total = (shares[0] + shares[1]).toFloat()
    val wanted = draggedDp ?: if (total > 0) room * shares[0] / total else room / 2
    val least = maxOf(NARROWEST_PAGE_DP, room * LEAST_SHARE / 1000)
    val first = wanted.coerceIn(least, maxOf(least, room - least))
    return listOf(first, room - first)
}

/** The shares as a screen reader is told them: each page's, in hundredths, as they are drawn, the last what is left of a hundred, so that they make the whole as they are said. */
internal val BrowserModel.splitSaid: List<Int>
    get() {
        val shares = splitShares
        if (shares.isEmpty()) return emptyList()
        val first = shares.dropLast(1).map { (it + 5) / 10 }
        return first + (100 - first.sum())
    }

/** The pages the window draws, in the order it draws them: those of the split where it shows one, and otherwise the page in use alone. */
internal val BrowserModel.pagesShown: List<ShownPage>
    get() {
        val front = if (hasFailed) PageDrawn.FAILED else if (hasPage) PageDrawn.PAGE else PageDrawn.EMPTY
        if (!showsSplit) return listOf(ShownPage(0, tab.tab_id, tab.web_view_id, inUse = true, drawn = front))
        return panes.mapIndexed { place, pane ->
            if (pane.tab_id == tab.tab_id) {
                ShownPage(place, pane.tab_id, tab.web_view_id, inUse = true, drawn = front)
            } else {
                val hasPage = pane.web_view_id != 0L && pane.load_state != LoadState.LOAD_STATE_FAILED
                ShownPage(
                    place,
                    pane.tab_id,
                    pane.web_view_id,
                    inUse = false,
                    drawn = if (hasPage) PageDrawn.PAGE else PageDrawn.NAMED,
                    name = pane.title.ifEmpty { pane.address?.host.orEmpty() },
                )
            }
        }
    }

/**
 * The window's pages: the page of the tab in front; and, where the tab in front is of a split
 * and the window has room, the pages of the split side by side. The window says here how wide
 * its place for pages is, and whether it is a short window: the model says whether two fit.
 */
@Composable
internal fun Pages(session: BrowserSession, model: BrowserModel, modifier: Modifier = Modifier) {
    val density = LocalDensity.current
    val short = LocalConfiguration.current.screenHeightDp < SHORT_WINDOW_DP
    SideEffect { model.isShort = short }
    val split = model.showsSplit
    // The first page's width while the line between the pages is dragged (092); none while it
    // is not, and from when the core says how the width is shared after it.
    var draggedDp by remember { mutableStateOf<Float?>(null) }
    LaunchedEffect(model.splitShares, model.widthForPagesDp, split) { draggedDp = null }
    // Every page but the last as wide as its share; the last has what is left.
    val widths = if (split) model.pageWidthsDp(model.widthForPagesDp, draggedDp) else emptyList()
    Box(modifier = modifier.onSizeChanged { size -> model.widthForPagesDp = with(density) { size.width.toDp().value } }) {
        Row(modifier = Modifier.fillMaxSize()) {
            for (page in model.pagesShown) {
                // Each page keeps its place as the one in use changes.
                key(page.place) {
                    if (page.place > 0) {
                        Box(modifier = Modifier.fillMaxHeight().width(LINE_BETWEEN_PAGES_DP.dp).background(Tokens.Palette.hairline.current))
                    }
                    // Both pages give up the frame's width, so that neither changes its size as
                    // the frame goes from one to the other.
                    Box(
                        modifier =
                            Modifier
                                .then(if (page.place < widths.size - 1) Modifier.width(widths[page.place].dp) else Modifier.weight(1f))
                                .fillMaxHeight()
                                .then(if (split && page.inUse) Modifier.border(PAGE_FRAME_DP.dp, Tokens.Palette.accent.current).testTag("page-frame") else Modifier.testTag("page-box"))
                                .then(if (split) Modifier.padding(PAGE_FRAME_DP.dp) else Modifier),
                    ) {
                        PageDrawnHere(session, model, page)
                    }
                }
            }
        }
        // The line between two pages is taken hold of over them, a little wider than it.
        if (split && widths.size == 2) {
            SplitDivider(model, firstDp = widths[0], onDragged = { draggedDp = it })
        }
    }
}

/**
 * The line between two pages (092), where it is dragged, tapped twice, and moved a step at a time
 * by a screen reader: a place wider than the line, over the pages. `firstDp` is the first page's
 * width as drawn; `onDragged` is told it while the line is dragged, and none when a drag is
 * given up.
 */
@Composable
private fun SplitDivider(model: BrowserModel, firstDp: Float, onDragged: (Float?) -> Unit) {
    val said = model.splitSaid
    val words = stringResource(R.string.split_divider)
    val shares = if (said.size == 2) stringResource(R.string.split_divider_shares, said[0], said[1]) else ""
    val first by rememberUpdatedState(firstDp)
    Box(
        modifier =
            Modifier
                .offset(x = (firstDp + LINE_BETWEEN_PAGES_DP / 2 - DIVIDER_HOLD_DP / 2).dp)
                .width(DIVIDER_HOLD_DP.dp)
                .fillMaxHeight()
                .pointerInput(model) {
                    var at = 0f
                    detectHorizontalDragGestures(
                        onDragStart = { at = first },
                        onDragEnd = {
                            val widths = model.pageWidthsDp(model.widthForPagesDp, at)
                            onDragged(widths.first())
                            model.shareSplit(widths)
                        },
                        onDragCancel = { onDragged(null) },
                    ) { change, amount ->
                        change.consume()
                        at += amount.toDp().value
                        onDragged(at)
                    }
                }.pointerInput(model) {
                    detectTapGestures(onDoubleTap = {
                        onDragged(null)
                        model.evenSplit()
                    })
                }
                // One thing a screen reader moves: a twentieth at a time, as it steps a slider
                // whose range has no steps of its own (092 D5).
                .semantics {
                    contentDescription = words
                    stateDescription = shares
                    progressBarRangeInfo = ProgressBarRangeInfo((said.firstOrNull() ?: 50) / 100f, 0f..1f)
                    setProgress { fraction ->
                        model.shareSplit(listOf(fraction * 1000, (1 - fraction) * 1000))
                        true
                    }
                }.testTag("split-divider"),
    )
}

@Composable
private fun PageDrawnHere(session: BrowserSession, model: BrowserModel, page: ShownPage) {
    when (page.drawn) {
        PageDrawn.FAILED ->
            FailedPage(
                code = model.tab.error_code,
                onRetry = { model.perform(NavigationCommand.NAVIGATION_COMMAND_RELOAD) },
                goingOn =
                    if (model.canGoOnPastCertificate) {
                        GoingOn(
                            host = model.tab.certificate_host,
                            warned = model.isWarnedOfCertificate,
                            onAdvanced = model::warnOfCertificate,
                            onGoOn = model::goOnPastCertificate,
                        )
                    } else {
                        null
                    },
                inTheClear =
                    if (model.canGoOnInTheClear) {
                        InTheClear(host = model.tab.plain_fallback_host, onGoOn = model::goOnInTheClear)
                    } else {
                        null
                    },
            )
        PageDrawn.PAGE -> {
            WebViewHost(session.engine, page.webViewId, Modifier.fillMaxSize().testTag("page"), onTap = { model.activate(page.tabId) })
            // The page as it was, over its place, while a tab that slept is on its way (059).
            if (page.inUse) model.pagePicture?.let { PageAsItWas(it) }
        }
        PageDrawn.EMPTY -> EmptyTab(searchesGoTo = model.searchEngineName, onChangeSearch = model::changeSearch, private = model.isPrivate)
        PageDrawn.NAMED -> PagePlace(page.name, onPress = { model.activate(page.tabId) })
    }
}

/**
 * The place of a page that is not the one in use and has nothing to draw (084): an empty tab,
 * a load that failed, a page that is on its way. It says what its tab is called, quietly.
 * Pressed, the tab is the one in use, and is drawn as a tab in use is.
 */
@Composable
internal fun PagePlace(name: String, onPress: () -> Unit) {
    Box(
        modifier = Modifier.fillMaxSize().clickable(role = Role.Button, onClick = onPress).testTag("page-place"),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = name.ifEmpty { stringResource(R.string.tabs_untitled) },
            // As faint as the name of a tab that is asleep.
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            textAlign = TextAlign.Center,
            modifier = Modifier.padding(Tokens.Space.xl),
        )
    }
}
