// A page full screen (112): the WebView's view of it over everything the window has, the
// system's bars hidden, and for a moment a notice of whose page it is and how to leave. The
// view is the engine's; the notice's site is the core's; the system's Back has the page leave.
// In the system's small window (picture in picture, 111 §3.5) the page is drawn alone.
package com.tigercodes.webtiger.ui

import android.app.Activity
import android.content.Context
import android.content.ContextWrapper
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.core.app.PictureInPictureModeChangedInfo
import androidx.core.util.Consumer
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.core.v1.FullScreenView
import com.tigercodes.webtiger.design.Tokens
import com.tigercodes.webtiger.webview.SystemWebViewEngine
import kotlinx.coroutines.delay

/** How long the notice of a page full screen is shown (112 D2). */
internal const val FULL_SCREEN_NOTICE_MS = 3_000L

/**
 * The page of the window that is full screen, where one is: the view the WebView handed over,
 * over everything the window has, for as long as the engine has it and the window shows that
 * page. Another window's page full screen is that window's to show.
 */
@Composable
internal fun FullScreenPage(engine: SystemWebViewEngine, model: BrowserModel) {
    val shown = engine.fullScreen?.takeIf { full -> model.pagesShown.any { it.webViewId == full.webViewId } } ?: return
    // The system's Back has the page leave (112 §3.4): the WebView takes its view back.
    BackHandler { engine.leaveFullScreen(shown.webViewId) }
    SystemBarsHidden()
    Box(modifier = Modifier.fillMaxSize().background(Color.Black).testTag("full-screen")) {
        AndroidView(
            modifier = Modifier.fillMaxSize(),
            factory = { context -> FrameLayout(context) },
            update = { place -> place.holds(shown.view) },
            onRelease = { place -> place.removeAllViews() },
        )
        // Not over the film in the system's small window (111 §3.5): its time goes on there.
        FullScreenNotices(model, drawn = !inPictureInPicture(), Modifier.align(Alignment.TopCenter).windowInsetsPadding(WindowInsets.safeDrawing))
    }
}

/**
 * Whether the activity the window is drawn in is in picture in picture (111 §3.5): the window is
 * then the system's small one, over whatever the person went to.
 */
@Composable
private fun inPictureInPicture(): Boolean {
    val activity = LocalView.current.context.activity() as? ComponentActivity
    var inPicture by remember(activity) { mutableStateOf(activity?.isInPictureInPictureMode == true) }
    DisposableEffect(activity) {
        val heard = Consumer<PictureInPictureModeChangedInfo> { info -> inPicture = info.isInPictureInPictureMode }
        activity?.addOnPictureInPictureModeChangedListener(heard)
        onDispose { activity?.removeOnPictureInPictureModeChangedListener(heard) }
    }
    return inPicture
}

/**
 * The notice of the page full screen, as the core names it (112 D2): shown as a page goes full
 * screen, again for another tab's page or another site, for a few seconds each time, and put
 * away as none is. Where it is not [drawn] its time goes on all the same.
 */
@Composable
private fun FullScreenNotices(model: BrowserModel, drawn: Boolean, modifier: Modifier = Modifier) {
    val full = model.fullScreen ?: return
    // What the notice was shown for its time: the same word again shows it no more.
    var shownFor by remember { mutableStateOf<FullScreenView?>(null) }
    LaunchedEffect(full.tab_id, full.host) {
        delay(FULL_SCREEN_NOTICE_MS)
        shownFor = full
    }
    if (drawn && (shownFor?.tab_id != full.tab_id || shownFor?.host != full.host)) FullScreenNotice(full.host, modifier)
}

/** The notice itself: the site whose page is full screen, and how to leave. */
@Composable
internal fun FullScreenNotice(host: String, modifier: Modifier = Modifier) {
    Surface(
        modifier = modifier.padding(Tokens.Space.l).semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Polite }.testTag("full-screen-notice"),
        shape = RoundedCornerShape(Tokens.Radius.tile),
        color = MaterialTheme.colorScheme.surface,
        shadowElevation = 6.dp,
        border = BorderStroke(1.dp, Tokens.Palette.hairline.current),
    ) {
        Column(modifier = Modifier.padding(horizontal = Tokens.Space.l, vertical = Tokens.Space.m), horizontalAlignment = Alignment.CenterHorizontally) {
            Text(text = stringResource(R.string.full_screen_notice, host), style = MaterialTheme.typography.titleSmall, textAlign = TextAlign.Center)
            Text(
                text = stringResource(R.string.full_screen_leave_back),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                textAlign = TextAlign.Center,
            )
        }
    }
}

/**
 * Hides the system's bars while it is drawn (112 D4): a swipe from the screen's edge shows
 * them for a moment. They are shown again as it goes.
 */
@Composable
private fun SystemBarsHidden() {
    val view = LocalView.current
    DisposableEffect(view) {
        val bars = view.context.activity()?.window?.let { window -> WindowCompat.getInsetsController(window, view) }
        bars?.systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
        bars?.hide(WindowInsetsCompat.Type.systemBars())
        onDispose { bars?.show(WindowInsetsCompat.Type.systemBars()) }
    }
}

/** The activity a context is, or is inside. */
private fun Context.activity(): Activity? {
    var inside: Context? = this
    while (inside is ContextWrapper) {
        if (inside is Activity) return inside
        inside = inside.baseContext
    }
    return null
}

/** Puts `view` in this place, out of wherever it was, and takes out whatever was there. */
private fun FrameLayout.holds(view: View) {
    if (getChildAt(0) === view) return
    removeAllViews()
    (view.parent as? ViewGroup)?.removeView(view)
    addView(view, ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
}
