// A Preview over a Site (100): the page a link pressed in the Site opened. Where the window is
// wide enough for a sidebar (043), it is a panel over the place for pages, the Site dimmed behind
// it, which takes no press but the one that closes the Preview (D8). Where it is not (a phone's
// window), it is a sheet over the whole window (D7), which a swipe down by its header closes, as
// its button does and a press above it (D4); the sheet covers the window's bar for what a page
// asks, and so asks what the Preview's page asks itself, under its header (D9). Each says the
// page's title and its address (once it has committed, as the core says it), how far it has come
// while it loads, as the window's line does, and has a way to keep it as a tab and a way to close
// it. The toolbar's Back, Forward, Reload and Stop are the Preview's while it is shown, and so is
// the system's Back (§3): the Preview's page goes back while it can, and then the Preview
// closes. What the core says of the Preview is the window's to draw: it keeps nothing of its own.
package com.tigercodes.webtiger.ui

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.draggable
import androidx.compose.foundation.gestures.rememberDraggableState
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.core.v1.LoadState
import com.tigercodes.webtiger.core.v1.TabView
import com.tigercodes.webtiger.design.Tokens
import com.tigercodes.webtiger.webview.SystemWebViewEngine
import kotlin.math.roundToInt

/** How far the panel stands in from the edges of the place for pages. */
private val PANEL_INSET = 32.dp

/** How much of the window the sheet leaves showing above it, dimmed. */
private val SHEET_TOP = 24.dp

/** How far the sheet must be swiped down by its header to close the Preview. */
private val SWIPE_AWAY = 120.dp

/** What is behind a Preview: the Site's page, or the window, dimmed. */
private val DIMMED = Color.Black.copy(alpha = 0.25f)

/**
 * The panel over the place for pages, where the window is wide. The Site behind is dimmed, and
 * a press on it closes the Preview and does nothing else (D8).
 */
@Composable
internal fun PreviewPanel(engine: SystemWebViewEngine, model: BrowserModel, preview: TabView, modifier: Modifier = Modifier) {
    val close = stringResource(R.string.preview_close)
    val shape = RoundedCornerShape(Tokens.Radius.tile)
    Box(modifier = modifier) {
        Box(
            modifier =
                Modifier
                    .fillMaxSize()
                    .background(DIMMED)
                    .clickable(interactionSource = remember { MutableInteractionSource() }, indication = null, onClickLabel = close, role = Role.Button, onClick = model::closePreview)
                    .semantics { contentDescription = close }
                    .testTag("preview-behind"),
        )
        PreviewPage(
            engine,
            model,
            preview,
            asks = false,
            modifier =
                Modifier
                    .fillMaxSize()
                    .padding(PANEL_INSET)
                    // The shadow is the panel's outline's, under its ground: it falls from no word.
                    .shadow(16.dp, shape)
                    .clip(shape)
                    .background(MaterialTheme.colorScheme.background)
                    .border(1.dp, Tokens.Palette.hairline.current, shape),
        )
    }
}

/**
 * The sheet over the whole window, where the window has no room for a panel. Swiped down far
 * enough by its header, it closes the Preview, as its button does, and a press on the window
 * above it; let go sooner, it goes back. It asks, under its header, what the Preview's page asks.
 */
@Composable
internal fun PreviewSheet(engine: SystemWebViewEngine, model: BrowserModel, preview: TabView, modifier: Modifier = Modifier) {
    var dragged by remember { mutableFloatStateOf(0f) }
    val far = with(LocalDensity.current) { SWIPE_AWAY.toPx() }
    val swipe =
        Modifier.draggable(
            orientation = Orientation.Vertical,
            state = rememberDraggableState { delta -> dragged = (dragged + delta).coerceAtLeast(0f) },
            onDragStopped = {
                val away = dragged > far
                if (!away) dragged = 0f
                if (away) model.closePreview()
            },
        )
    val shape = RoundedCornerShape(topStart = Tokens.Radius.tile, topEnd = Tokens.Radius.tile)
    // Nothing under the sheet takes a press: what it covers is out of reach while it is there.
    Box(modifier = modifier.background(DIMMED).pointerInput(Unit) {}) {
        // The window above the sheet, dimmed: a press there closes the Preview. A screen reader
        // is offered the sheet's own button for it, and not a strip too thin to find: the press
        // is a finger's alone.
        Box(
            modifier =
                Modifier
                    .fillMaxWidth()
                    .height(SHEET_TOP)
                    .testTag("preview-above")
                    .pointerInput(model) { detectTapGestures { model.closePreview() } },
        )
        PreviewPage(
            engine,
            model,
            preview,
            asks = true,
            header = swipe,
            modifier =
                Modifier
                    .fillMaxSize()
                    .padding(top = SHEET_TOP)
                    .offset { IntOffset(0, dragged.roundToInt()) }
                    .shadow(16.dp, shape)
                    .clip(shape)
                    .background(MaterialTheme.colorScheme.background),
        )
    }
}

/**
 * A Preview's page and what is said of it: its title and address, how far it has come, and the
 * ways to keep it and to close it. Where `asks`, what the page asks is under the header: the
 * sheet's, which covers the window's bar.
 */
@Composable
private fun PreviewPage(engine: SystemWebViewEngine, model: BrowserModel, preview: TabView, asks: Boolean, modifier: Modifier = Modifier, header: Modifier = Modifier) {
    val label = stringResource(R.string.preview_label)
    // A press on the Preview that nothing in it takes is not the Site's behind it, nor the
    // window's under a sheet: it is the Preview's, and does nothing.
    Column(modifier = modifier.semantics { paneTitle = label }.testTag("preview").pointerInput(Unit) {}) {
        if (asks) Handle(header)
        PreviewHeader(model, preview, header)
        if (asks) model.prompt?.let { asked -> PromptBar(asked, onAnswer = model::answerPrompt) }
        PreviewProgress(preview)
        WebViewHost(engine, preview.web_view_id, Modifier.fillMaxWidth().weight(1f).testTag("preview-page"))
    }
}

/** The mark at the top of a sheet that says it can be swiped. A screen reader is offered the close button in its place. */
@Composable
private fun Handle(swipe: Modifier) {
    Box(modifier = swipe.fillMaxWidth().padding(top = Tokens.Space.s).clearAndSetSemantics {}, contentAlignment = Alignment.Center) {
        Box(modifier = Modifier.width(32.dp).height(4.dp).clip(RoundedCornerShape(2.dp)).background(Tokens.Palette.hairline.current))
    }
}

/** The page's title and address, whole on as many lines as they take, and the two buttons. */
@Composable
private fun PreviewHeader(model: BrowserModel, preview: TabView, swipe: Modifier) {
    Row(
        modifier = swipe.fillMaxWidth().heightIn(min = Tokens.Size.toolbarHeight).padding(start = Tokens.Space.m, end = Tokens.Space.xs),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Tokens.Space.s),
    ) {
        Column(modifier = Modifier.weight(1f).padding(vertical = Tokens.Space.xs)) {
            Text(
                text = preview.title.ifEmpty { stringResource(R.string.tabs_untitled) },
                style = MaterialTheme.typography.titleSmall,
                modifier = Modifier.testTag("preview-title"),
            )
            Text(text = preview.address?.display.orEmpty(), style = MaterialTheme.typography.bodySmall, modifier = Modifier.testTag("preview-address"))
        }
        TextButton(onClick = model::keepPreview, modifier = Modifier.testTag("preview-keep")) { Text(stringResource(R.string.preview_keep)) }
        IconButton(onClick = model::closePreview, modifier = Modifier.testTag("preview-close")) {
            Icon(painter = painterResource(R.drawable.ic_close), contentDescription = stringResource(R.string.preview_close), modifier = Modifier.size(20.dp))
        }
    }
}

/** The line under the header: how far the page has come while it loads, as the window's. It says nothing to a screen reader. */
@Composable
private fun PreviewProgress(preview: TabView) {
    val loading = preview.load_state == LoadState.LOAD_STATE_LOADING
    val fraction by animateFloatAsState(targetValue = if (loading) preview.progress.toFloat().coerceIn(0.05f, 1f) else 0f, label = "preview-progress")
    Box(modifier = Modifier.fillMaxWidth().height(Tokens.Size.progressHeight).background(Tokens.Palette.hairline.current).clearAndSetSemantics {}) {
        Box(modifier = Modifier.fillMaxHeight().fillMaxWidth(fraction).background(Tokens.Palette.accent.current))
    }
}
