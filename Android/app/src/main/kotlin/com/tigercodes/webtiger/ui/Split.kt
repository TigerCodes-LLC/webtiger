// Split view (084), the window's part: which pages the window draws side by side, whether it
// has room for them, and the pages themselves, a line between them and a frame round the one
// in use. Which tabs are shown together, and which of them is in use, are the core's: the
// window says how much room it has, and draws what it is told. A tap in a page asks the core
// to make it the one in use, and is the page's all the same.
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
    Row(modifier = modifier.onSizeChanged { size -> model.widthForPagesDp = with(density) { size.width.toDp().value } }) {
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
                            .weight(1f)
                            .fillMaxHeight()
                            .then(if (split && page.inUse) Modifier.border(PAGE_FRAME_DP.dp, Tokens.Palette.accent.current).testTag("page-frame") else Modifier)
                            .then(if (split) Modifier.padding(PAGE_FRAME_DP.dp) else Modifier),
                ) {
                    PageDrawnHere(session, model, page)
                }
            }
        }
    }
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
