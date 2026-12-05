// A divider that moves (092): the window drawn by Compose on Robolectric's Android, over a
// scripted core. How wide the pages are drawn from the shares the core says, within their
// bounds; what the line asks of the core when it is dragged, tapped twice, or moved by a screen
// reader; what a screen reader is told of it; and where there is no line.
package com.tigercodes.webtiger.ui

import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.doubleClick
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeRight
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.LoadState
import com.tigercodes.webtiger.core.v1.Pane
import com.tigercodes.webtiger.core.v1.TabSummary
import com.tigercodes.webtiger.core.v1.TabView
import com.tigercodes.webtiger.core.v1.WindowSnapshot
import com.tigercodes.webtiger.design.WebTigerTheme
import com.tigercodes.webtiger.webview.FakePages
import com.tigercodes.webtiger.webview.SystemWebViewEngine
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.cancel
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** A window as wide as a large tablet's: room for each page to have its share. */
private const val WIDER = "w1200dp-h900dp"

/** A window as narrow as a phone's. */
private const val PHONE = "w411dp-h820dp"

@RunWith(RobolectricTestRunner::class)
class SplitDividerTest {
    @get:Rule val compose = createComposeRule()

    private val core = ScriptedCore(::windowScript)
    private val scope = CoroutineScope(Dispatchers.Unconfined)
    private val session = BrowserSession(core, SystemWebViewEngine(FakePages()), scope)
    private val model = BrowserModel(session)

    @After
    fun end() {
        scope.cancel()
    }

    /** The window as the core says it: tab 2 in front and, beside it, tab 7, sharing the width as said; or with no split. */
    private fun said(first: Int? = 500, second: Int = 500): WindowSnapshot {
        val front = TabView(tab_id = 2, web_view_id = 4, load_state = LoadState.LOAD_STATE_IDLE)
        if (first == null) return WindowSnapshot(window_id = 1, tab = front, tabs = listOf(TabSummary(tab_id = 2)))
        val panes =
            listOf(
                Pane(tab_id = 2, web_view_id = 4, title = "Notes", load_state = LoadState.LOAD_STATE_IDLE, share = first),
                Pane(tab_id = 7, web_view_id = 9, title = "Other", load_state = LoadState.LOAD_STATE_IDLE, share = second),
            )
        return WindowSnapshot(window_id = 1, tab = front, tabs = panes.map { TabSummary(tab_id = it.tab_id, title = it.title, split_id = 1) }, panes = panes)
    }

    private fun show(snapshot: WindowSnapshot) {
        compose.setContent { WebTigerTheme { BrowserWindow(session, model) } }
        compose.waitForIdle()
        tell(snapshot)
    }

    private fun tell(snapshot: WindowSnapshot) {
        compose.runOnIdle { core.emit(snapshot, subscription = 3) }
        compose.waitForIdle()
    }

    /** The shares the core was asked for, in order: each "tab: shares". */
    private fun asked(): List<String> = core.requests.mapNotNull { it.set_split_shares }.map { "${it.tab_id}: ${it.shares.joinToString(" ")}" }

    /** The pages as drawn, from the left: each one's width, in dp. (The page in use has the frame round it, and is named by it.) */
    private fun widthsDp(): List<Float> =
        compose.onAllNodes(hasTestTag("page-box") or hasTestTag("page-frame")).fetchSemanticsNodes().sortedBy { it.boundsInRoot.left }.map {
            it.boundsInRoot.width / compose.density.density
        }

    /** The width the pages are drawn in, in dp, without the line between them. */
    private fun roomDp(): Float = compose.runOnIdle { model.widthForPagesDp } - LINE_BETWEEN_PAGES_DP

    @Test
    @Config(qualifiers = WIDER)
    fun thePagesAreDrawnAsWideAsTheirSharesWithinTheirBounds() {
        show(said(700, 300))
        val room = roomDp()
        assertEquals(listOf(room * 0.7f, room * 0.3f), widthsDp(), 1f)
        // A core before 1.82 says no shares: half and half.
        tell(said(0, 0))
        assertEquals(listOf(room / 2, room / 2), widthsDp(), 1f)

        // No page narrower than 320 dp where it is drawn, and none narrower than a fifth of the width.
        tell(said(800, 200))
        assertEquals(listOf(379f, 320f), compose.runOnIdle { model.pageWidthsDp(700f) })
        tell(said(950, 50))
        assertEquals(listOf(1600f, 400f), compose.runOnIdle { model.pageWidthsDp(2001f) })
        // While the line is dragged, where the finger puts it, within the same bounds.
        tell(said(500, 500))
        assertEquals(listOf(610f, 390f), compose.runOnIdle { model.pageWidthsDp(1001f, 610f) })
        assertEquals(listOf(320f, 680f), compose.runOnIdle { model.pageWidthsDp(1001f, 100f) })
        assertEquals(listOf(680f, 320f), compose.runOnIdle { model.pageWidthsDp(1001f, 990f) })
    }

    @Test
    @Config(qualifiers = WIDER)
    fun theLineIsDraggedAndTheCoreIsAskedOnceWhenItIsLetGo() {
        show(said(500, 500))
        val room = roomDp()

        compose.onNodeWithTag("split-divider").performTouchInput { swipeRight(startX = centerX, endX = centerX + 200f * density) }
        compose.waitForIdle()

        // Once, when it was let go: the widths it was left at, the first the wider.
        val shares = asked().single().substringAfter(": ").split(" ").map { it.toInt() }
        assertEquals("2", asked().single().substringBefore(":"))
        assertTrue("$shares", shares[0] > shares[1])
        assertEquals("the widths drawn, which are the room: $shares", room, (shares[0] + shares[1]).toFloat(), 2f)
        // Until the core says, it is drawn where it was let go.
        assertEquals(listOf(shares[0].toFloat(), shares[1].toFloat()), widthsDp(), 1.5f)
        // The core says its shares, and they are drawn.
        tell(said(650, 350))
        assertEquals(listOf(room * 0.65f, room * 0.35f), widthsDp(), 1f)
    }

    @Test
    @Config(qualifiers = WIDER)
    fun aDoubleTapPutsTheLineBackInTheMiddle() {
        show(said(650, 350))

        compose.onNodeWithTag("split-divider").performTouchInput { doubleClick() }

        assertEquals(listOf("2: 1 1"), asked())
    }

    @Test
    @Config(qualifiers = WIDER)
    fun aScreenReaderHearsHowTheWidthIsSharedAndMovesTheLine() {
        show(said(650, 350))
        val line = compose.onNodeWithTag("split-divider").fetchSemanticsNode().config
        assertEquals(listOf("Divider between the pages"), line[SemanticsProperties.ContentDescription])
        assertEquals("65 to 35", line[SemanticsProperties.StateDescription])
        assertEquals(0.65f, line[SemanticsProperties.ProgressBarRangeInfo].current, 0.001f)

        // Moved, as a screen reader moves a slider: a fraction of the width for the first page.
        compose.onNodeWithTag("split-divider").performSemanticsAction(SemanticsActions.SetProgress) { it(0.7f) }
        assertEquals(listOf("2: 700 300"), asked())

        // The shares as they are said make the whole: 565 and 435 are 57 and 43.
        tell(said(565, 435))
        assertEquals("57 to 43", compose.onNodeWithTag("split-divider").fetchSemanticsNode().config[SemanticsProperties.StateDescription])
        // A core before 1.82 says no shares: half and half, as the pages are drawn.
        tell(said(0, 0))
        val even = compose.onNodeWithTag("split-divider").fetchSemanticsNode().config
        assertEquals("50 to 50", even[SemanticsProperties.StateDescription])
        assertEquals(0.5f, even[SemanticsProperties.ProgressBarRangeInfo].current, 0.001f)
    }

    @Test
    @Config(qualifiers = WIDER)
    fun nothingIsAskedWithNoSplitNorForWidthsThatAreNotThePagesAndWidthsAreRounded() {
        show(said(null))
        compose.runOnIdle {
            model.shareSplit(listOf(600f, 400f))
            model.evenSplit()
        }
        assertEquals(emptyList<String>(), asked())
        tell(said(500, 500))
        compose.runOnIdle {
            model.shareSplit(listOf(600f))
            model.shareSplit(listOf(300f, 300f, 400f))
        }
        assertEquals(emptyList<String>(), asked())

        // The widths the pages were left at, rounded to the dp.
        compose.runOnIdle { model.shareSplit(listOf(649.6f, 350.4f)) }
        assertEquals(listOf("2: 650 350"), asked())
    }

    @Test
    @Config(qualifiers = WIDER)
    fun withNoSplitThereIsNoLine() {
        show(said(null))
        compose.onAllNodesWithTag("split-divider").assertCountEquals(0)
    }

    @Test
    @Config(qualifiers = PHONE)
    fun aPhonesWindowShowsNoSplitAndSoNoLine() {
        show(said(500, 500))
        compose.onAllNodesWithTag("split-divider").assertCountEquals(0)
        compose.onAllNodesWithTag("page-box").assertCountEquals(1)
    }

    private fun assertEquals(expected: List<Float>, actual: List<Float>, within: Float) {
        assertEquals("$actual", expected.size, actual.size)
        for ((wanted, got) in expected.zip(actual)) assertEquals("$actual", wanted, got, within)
    }
}
