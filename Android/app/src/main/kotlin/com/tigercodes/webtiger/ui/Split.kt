// Split view (084), the window's part: which pages the window draws side by side, whether it
// has room for them, and the pages themselves, two or three (093), each as wide as its share
// (092), a line between each two that is dragged, and a frame round the one in use. Which tabs
// are shown together, which of them is in use, and how they share the width, are the core's:
// the window says how much room it has, and draws what it is told. A tap in a page asks the core
// to make it the one in use, and is the page's all the same. A line that is dragged is drawn
// under the finger, and the core is asked once, when it is let go.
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

/** The most pages a split shows (093 D1): the core's bound, past which "Split View" is not offered. */
internal const val MOST_PAGES = 3

/**
 * A line between two pages while it is dragged (092): which line it is, counted from nought in
 * the order the pages are drawn (093), and the width the finger has given the page before it, in
 * dp.
 */
internal data class SplitDrag(val line: Int, val widthDp: Float)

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

/** A side of the page in use, as the pages are drawn (094 D3). */
internal enum class PageSide {
    LEFT,
    RIGHT,
}

/**
 * The tab whose page is drawn on that side of the one in use, in a split that is shown (094 D5);
 * none at either end, which does not go round to the other (D4). Left is as the pages are drawn
 * (D3): in a window whose language reads from the right they are drawn from the right, the first
 * page rightmost.
 */
internal fun BrowserModel.tabBeside(side: PageSide, rightToLeft: Boolean): Long? {
    if (!showsSplit) return null
    val here = panes.indexOfFirst { it.tab_id == tab.tab_id }
    if (here < 0) return null
    val after = (side == PageSide.RIGHT) != rightToLeft
    return panes.getOrNull(if (after) here + 1 else here - 1)?.tab_id
}

/**
 * Makes the page drawn on that side of the one in use the one in use (094), as a tap in it does:
 * the core is asked to bring its tab in front. Nothing where there is none.
 */
internal fun BrowserModel.usePageBeside(side: PageSide, rightToLeft: Boolean) {
    tabBeside(side, rightToLeft)?.let { activate(it) }
}

/**
 * "Split View" has something to do: the tab in front is of no split, or of a split of fewer
 * pages than the most (093 D1), and there is room for a page more.
 */
internal val BrowserModel.canOpenSplit: Boolean
    get() {
        val pages = if (isSplit) panes.size else 1
        return windowId != null && pages < MOST_PAGES && hasRoom(pages + 1)
    }

/** Each page's share of the width, in thousandths, as the core says it (092); a core before 1.82 says none, and each page has an even share. */
internal val BrowserModel.splitShares: List<Int>
    get() = if (panes.any { it.share > 0 }) panes.map { it.share } else panes.map { 1000 / panes.size.coerceAtLeast(1) }

/**
 * The widths the pages are drawn at, side by side, in a place this many dp wide (092, 093): each
 * its share, none narrower than the narrowest page (084 D12) nor than the core's least share. A
 * page that would be is drawn at that, and the width it takes is given up by the pages from the
 * last. `dragged`, while a line is dragged, is the width the finger has given the page before it:
 * the two pages either side of the line share what they had between them so, within the same
 * bounds, and the others are as they were.
 */
internal fun BrowserModel.pageWidthsDp(widthDp: Float, dragged: SplitDrag? = null): List<Float> {
    val count = panes.size.coerceAtLeast(1)
    val room = (widthDp - LINE_BETWEEN_PAGES_DP * (count - 1)).coerceAtLeast(0f)
    val shares = splitShares.map { it.toFloat() }
    val total = shares.sum()
    if (count < 2 || shares.size != count || total <= 0f) return List(count) { room / count }
    val least = maxOf(NARROWEST_PAGE_DP, room * LEAST_SHARE / 1000)
    val widths = shares.map { maxOf(room * it / total, least) }.toMutableList()
    var over = widths.sum() - room
    for (page in widths.indices.reversed()) {
        if (over <= 0f) break
        val taken = minOf(over, (widths[page] - least).coerceAtLeast(0f))
        widths[page] -= taken
        over -= taken
    }
    if (dragged != null && dragged.line >= 0 && dragged.line + 1 < count) {
        val page = dragged.line
        val pair = widths[page] + widths[page + 1]
        val first = dragged.widthDp.coerceIn(least, maxOf(least, pair - least))
        widths[page] = first
        widths[page + 1] = pair - first
    }
    return widths
}

/**
 * Where the middle of a line between two pages is, in dp from the left of the place the pages
 * are drawn in, when they are drawn this wide: after the pages before it and the lines between
 * them (093).
 */
internal fun splitLineDp(line: Int, widthsDp: List<Float>): Float = widthsDp.take(line + 1).sum() + LINE_BETWEEN_PAGES_DP * (line + 0.5f)

/** Where a line between two pages is across the width, as a fraction of it, as a screen reader is told it: the shares of the pages before it, as they are said (093). */
internal fun BrowserModel.splitLinePlace(line: Int): Float = splitSaid.take(line + 1).sum() / 100f

/**
 * Moves a line between two pages to a place across the width, a fraction of it, as a screen
 * reader steps it (092 D5, 093 D7): the two pages either side of it share what they had between
 * them as the line leaves it, and the others are as they were. It is asked of the core, which
 * keeps each page to its bounds.
 */
internal fun BrowserModel.moveSplitLine(line: Int, fraction: Float) {
    val asked = splitShares.map { it.toFloat() }.toMutableList()
    if (line < 0 || line + 1 >= asked.size) return
    val before = asked.take(line).sum()
    val pair = asked[line] + asked[line + 1]
    asked[line] = (fraction * 1000 - before).coerceIn(0f, pair)
    asked[line + 1] = pair - asked[line]
    shareSplit(asked)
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
    // The line between two pages that is being dragged, and the width the finger has given the
    // page before it (092, 093); none while none is, and from when the core says how the width
    // is shared after it.
    var dragged by remember { mutableStateOf<SplitDrag?>(null) }
    LaunchedEffect(model.splitShares, model.widthForPagesDp, split) { dragged = null }
    // Every page but the last as wide as its share; the last has what is left.
    val widths = if (split) model.pageWidthsDp(model.widthForPagesDp, dragged) else emptyList()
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
        // Each line between two pages is taken hold of over them, a little wider than it.
        if (split) {
            for (line in 0 until widths.size - 1) {
                key(line) { SplitDivider(model, line, widths, onDragged = { dragged = it }) }
            }
        }
    }
}

/**
 * A line between two pages (092), where it is dragged, tapped twice, and moved a step at a time by
 * a screen reader: a place wider than the line, over the pages. `line` is which, counted from
 * nought (093); `widthsDp` are the pages' widths as drawn; `onDragged` is told where the line is
 * while it is dragged, and none when a drag is given up.
 */
@Composable
private fun SplitDivider(model: BrowserModel, line: Int, widthsDp: List<Float>, onDragged: (SplitDrag?) -> Unit) {
    val said = model.splitSaid
    // Named by the pages it is between, where there are three (093 D8).
    val words = if (model.panes.size > 2) stringResource(R.string.split_divider_between, line + 1, line + 2) else stringResource(R.string.split_divider)
    val shares = if (line + 1 < said.size) stringResource(R.string.split_divider_shares, said[line], said[line + 1]) else ""
    val before by rememberUpdatedState(widthsDp.getOrElse(line) { 0f })
    Box(
        modifier =
            Modifier
                .offset(x = (splitLineDp(line, widthsDp) - DIVIDER_HOLD_DP / 2).dp)
                .width(DIVIDER_HOLD_DP.dp)
                .fillMaxHeight()
                .pointerInput(model, line) {
                    var at = 0f
                    detectHorizontalDragGestures(
                        onDragStart = { at = before },
                        onDragEnd = {
                            val letGo = SplitDrag(line, at)
                            onDragged(letGo)
                            model.shareSplit(model.pageWidthsDp(model.widthForPagesDp, letGo))
                        },
                        onDragCancel = { onDragged(null) },
                    ) { change, amount ->
                        change.consume()
                        at += amount.toDp().value
                        onDragged(SplitDrag(line, at))
                    }
                }.pointerInput(model) {
                    detectTapGestures(onDoubleTap = {
                        onDragged(null)
                        model.evenSplit()
                    })
                }
                // One thing a screen reader moves: a twentieth at a time, as it steps a slider
                // whose range has no steps of its own (092 D5); where it is, the shares of the
                // pages before it, and how the width is shared either side of it (093).
                .semantics {
                    contentDescription = words
                    stateDescription = shares
                    progressBarRangeInfo = ProgressBarRangeInfo(model.splitLinePlace(line), 0f..1f)
                    setProgress { fraction ->
                        model.moveSplitLine(line, fraction)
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
