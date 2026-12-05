// Split view (084): the window's model against a scripted core, and the window drawn by Compose
// on Robolectric's Android at a tablet's width and at a phone's. Which pages a window draws of
// what the core says it shows, when two have room, what the two commands ask, what the command
// bar offers, and what is said of a tab of a split.
package com.tigercodes.webtiger.ui

import android.view.View
import android.view.ViewGroup
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.AddressView
import com.tigercodes.webtiger.core.v1.LoadState
import com.tigercodes.webtiger.core.v1.Pane
import com.tigercodes.webtiger.core.v1.TabSummary
import com.tigercodes.webtiger.core.v1.TabView
import com.tigercodes.webtiger.core.v1.WindowSnapshot
import com.tigercodes.webtiger.design.WebTigerTheme
import com.tigercodes.webtiger.webview.FakePages
import com.tigercodes.webtiger.webview.Pressed
import com.tigercodes.webtiger.webview.SystemWebViewEngine
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.cancel
import kotlinx.coroutines.test.runTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** A window as wide as a tablet's, and as tall as one. */
private const val WIDE = "w720dp-h900dp"

/** A window as narrow as a phone's. */
private const val NARROW = "w411dp-h820dp"

/** A phone on its side: wide enough for two pages, and a short window. */
private const val ON_ITS_SIDE = "w915dp-h411dp"

@RunWith(RobolectricTestRunner::class)
class SplitTest {
    @get:Rule val compose = createComposeRule()

    private val core = ScriptedCore(::windowScript)
    private val scope = CoroutineScope(Dispatchers.Unconfined)
    private val session = BrowserSession(core, SystemWebViewEngine(FakePages()), scope)
    private val model = BrowserModel(session)

    @After
    fun end() {
        scope.cancel()
    }

    private fun pane(tab: Long, webView: Long, title: String = "", host: String = "", state: LoadState = LoadState.LOAD_STATE_IDLE): Pane =
        Pane(tab_id = tab, web_view_id = webView, title = title, address = AddressView(host = host), load_state = state)

    /** The window as the core says it is: tab 2 in front with web view 4, and the pages it shows together. */
    private fun said(panes: List<Pane> = emptyList(), front: TabView = TabView(tab_id = 2, web_view_id = 4, load_state = LoadState.LOAD_STATE_IDLE), undoes: String = ""): WindowSnapshot =
        WindowSnapshot(
            window_id = 1,
            tab = front,
            tabs = panes.map { TabSummary(tab_id = it.tab_id, title = it.title, split_id = 1) }.ifEmpty { listOf(TabSummary(tab_id = front.tab_id)) },
            panes = panes,
            undo_arrangement = undoes,
        )

    /** What a core was asked of splits, in order. */
    private fun asked(core: ScriptedCore = this.core): List<String> =
        core.requests.mapNotNull { request ->
            request.split_tab?.let { "split ${it.tab_id} beside ${it.beside_tab_id}" }
                ?: request.end_split?.let { "end ${it.tab_id}" }
                ?: request.activate_tab?.let { "front ${it.tab_id}" }
        }

    private fun drawn(model: BrowserModel): List<String> =
        model.pagesShown.map { page ->
            "${page.place}: tab ${page.tabId} view ${page.webViewId} ${if (page.inUse) "in use" else "beside"} ${page.drawn.name.lowercase()}" +
                if (page.name.isEmpty()) "" else " \"${page.name}\""
        }

    @Test
    fun aWindowDrawsTheSplitTheCoreSaysWhereItHasRoomAndThePageInUseAloneWhereItHasNone() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = BrowserModel(unconfinedSession(core))
            model.open()
            core.emit(said(), subscription = 3)
            // No split: the page of the tab in front, alone, however wide the window is.
            model.widthForPagesDp = 2000f
            assertFalse(model.isSplit)
            assertFalse(model.showsSplit)
            assertEquals(listOf("0: tab 2 view 4 in use page"), drawn(model))

            // The core says two pages: they are drawn in the order it says them, the one in
            // front marked as in use, where each has 320 dp and the line between has one.
            core.emit(said(listOf(pane(2, 4, "Notes"), pane(7, 9, "Other", "example.com"))), subscription = 3)
            assertTrue(model.isSplit)
            model.widthForPagesDp = 641f
            assertTrue(model.showsSplit)
            assertEquals(listOf("0: tab 2 view 4 in use page", "1: tab 7 view 9 beside page \"Other\""), drawn(model))
            // A dp narrower, the page in use is drawn alone. The split is as it was.
            model.widthForPagesDp = 640f
            assertFalse(model.showsSplit)
            assertTrue(model.isSplit)
            assertEquals(listOf("0: tab 2 view 4 in use page"), drawn(model))
            // A short window (a phone on its side) has no room, however wide.
            model.widthForPagesDp = 2000f
            assertTrue(model.showsSplit)
            model.isShort = true
            assertFalse(model.showsSplit)
            assertFalse("a short window is asked for no pages side by side", model.hasRoom(1))
            model.isShort = false
            // Room is by how many pages there are: three need three times the width, and two lines.
            model.widthForPagesDp = 961f
            assertFalse(model.hasRoom(3))
            model.widthForPagesDp = 962f
            assertTrue(model.hasRoom(3))
            assertFalse(model.hasRoom(0))
            // Three pages, were a core to say three, are drawn where three have room, and the
            // one in use alone where two would have.
            core.emit(said(listOf(pane(2, 4), pane(7, 9), pane(8, 10))), subscription = 3)
            model.widthForPagesDp = 961f
            assertFalse(model.showsSplit)
            assertEquals(1, drawn(model).size)
            model.widthForPagesDp = 962f
            assertTrue(model.showsSplit)
            assertEquals(listOf("0: tab 2", "1: tab 7", "2: tab 8"), drawn(model).map { it.take(8) })

            // The other page in front, as the core says when it is tapped: the same places,
            // and the other is the one in use.
            core.emit(said(listOf(pane(2, 4, "Notes"), pane(7, 9, "Other")), front = TabView(tab_id = 7, web_view_id = 9)), subscription = 3)
            assertEquals(listOf("0: tab 2 view 4 beside page \"Notes\"", "1: tab 7 view 9 in use page"), drawn(model))
        }

    @Test
    fun whatIsNoSplitIsDrawnAsOnePage() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = BrowserModel(unconfinedSession(core))
            model.open()
            model.widthForPagesDp = 2000f
            // Pages that do not have the tab in front among them are no split of this tab's;
            // nor is one page.
            core.emit(said(listOf(pane(7, 9), pane(8, 10))), subscription = 3)
            assertFalse(model.isSplit)
            assertEquals(listOf("0: tab 2 view 4 in use page"), drawn(model))
            core.emit(said(listOf(pane(2, 4))), subscription = 3)
            assertFalse(model.isSplit)
            assertFalse(model.showsSplit)
            assertEquals(listOf("0: tab 2 view 4 in use page"), drawn(model))
        }

    @Test
    fun aPageWithNothingToDrawSaysWhatItIsAndTheOneInUseIsDrawnAsATabInUseIs() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = BrowserModel(unconfinedSession(core))
            model.open()
            model.widthForPagesDp = 2000f
            // Beside the page in use: a tab with no web view yet is named by its title; with no
            // title, by its site; with neither, by nothing (the window has the words for it).
            // One whose load failed has no page of its own to draw, web view or none.
            core.emit(said(listOf(pane(2, 4), pane(7, 0, "Other", "example.com", LoadState.LOAD_STATE_LOADING))), subscription = 3)
            assertEquals("1: tab 7 view 0 beside named \"Other\"", drawn(model).last())
            core.emit(said(listOf(pane(2, 4), pane(7, 0, host = "example.com"))), subscription = 3)
            assertEquals("1: tab 7 view 0 beside named \"example.com\"", drawn(model).last())
            core.emit(said(listOf(pane(2, 4), pane(7, 0))), subscription = 3)
            assertEquals("1: tab 7 view 0 beside named", drawn(model).last())
            core.emit(said(listOf(pane(2, 4), pane(7, 9, "Gone", state = LoadState.LOAD_STATE_FAILED))), subscription = 3)
            assertEquals("1: tab 7 view 9 beside named \"Gone\"", drawn(model).last())
            // A page that is loading with a web view is drawn: the web view has what there is.
            core.emit(said(listOf(pane(2, 4), pane(7, 9, "Coming", state = LoadState.LOAD_STATE_LOADING))), subscription = 3)
            assertEquals("1: tab 7 view 9 beside page \"Coming\"", drawn(model).last())

            // The one in use is drawn from what the core says of the tab in front, as it is
            // when it is alone: the failed page, the empty tab's words, or its web view.
            val failed = TabView(tab_id = 2, web_view_id = 4, load_state = LoadState.LOAD_STATE_FAILED)
            core.emit(said(listOf(pane(2, 0), pane(7, 9)), front = failed), subscription = 3)
            assertEquals("0: tab 2 view 4 in use failed", drawn(model).first())
            core.emit(said(listOf(pane(7, 9), pane(2, 0)), front = TabView(tab_id = 2)), subscription = 3)
            assertEquals(listOf("0: tab 7 view 9 beside page", "1: tab 2 view 0 in use empty"), drawn(model))
            // Alone, the same.
            model.widthForPagesDp = 100f
            assertEquals(listOf("0: tab 2 view 0 in use empty"), drawn(model))
            core.emit(said(front = failed), subscription = 3)
            assertEquals(listOf("0: tab 2 view 4 in use failed"), drawn(model))
        }

    @Test
    fun splitViewAsksTheCoreForAnEmptyTabBesideTheTabInFrontAndCloseSplitToEndIt() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = BrowserModel(unconfinedSession(core))
            // Before the window is open there is nothing to split.
            model.widthForPagesDp = 2000f
            assertFalse(model.canOpenSplit)
            model.openSplit()
            model.closeSplit()
            model.open()
            core.emit(said(), subscription = 3)
            assertEquals(emptyList<String>(), asked(core))

            // With room for two pages and no split, the command asks for one of the tab in
            // front, with no other tab named: the core opens an empty one.
            assertTrue(model.canOpenSplit)
            model.openSplit()
            assertEquals(listOf("split 2 beside 0"), asked(core))
            // There is no split to end.
            model.closeSplit()
            assertEquals(listOf("split 2 beside 0"), asked(core))
            // With no room, nothing is asked: a dp too narrow, and a short window.
            model.widthForPagesDp = 640f
            assertFalse(model.canOpenSplit)
            model.openSplit()
            model.widthForPagesDp = 641f
            assertTrue(model.canOpenSplit)
            model.isShort = true
            assertFalse(model.canOpenSplit)
            model.openSplit()
            assertEquals(listOf("split 2 beside 0"), asked(core))
            model.isShort = false

            // The tab in front is of a split of two, in a window with no room for three: there is
            // no page to give it (093), and the split there is can be ended, room or no room.
            core.emit(said(listOf(pane(2, 4), pane(7, 9))), subscription = 3)
            assertFalse(model.canOpenSplit)
            model.openSplit()
            assertEquals(listOf("split 2 beside 0"), asked(core))
            model.closeSplit()
            assertEquals(listOf("split 2 beside 0", "end 2"), asked(core))
            model.widthForPagesDp = 100f
            model.closeSplit()
            assertEquals(listOf("split 2 beside 0", "end 2", "end 2"), asked(core))
        }

    @Test
    fun theCommandBarOffersSplitViewWhereThereIsRoomAndCloseSplitWhereThereIsASplit() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = BrowserModel(unconfinedSession(core))
            model.open()
            core.emit(said(), subscription = 3)
            // (The pages beside the one in use have commands of their own: 094.)
            fun offered() = model.barCommands().map { it.name }.filter { it == "split.open" || it == "split.close" }
            // A narrow window (a phone's) is offered neither.
            model.widthForPagesDp = 400f
            assertEquals(emptyList<String>(), offered())
            model.widthForPagesDp = 1000f
            assertEquals(listOf("split.open"), offered())
            val open = model.barCommands().first { it.name == "split.open" }
            assertEquals(R.string.split_open, open.words)
            open.action()
            assertEquals(listOf("split 2 beside 0"), asked(core))

            // A split of two, in a window with room for three: a third page (093), and the end.
            core.emit(said(listOf(pane(2, 4), pane(7, 9))), subscription = 3)
            assertEquals(listOf("split.open", "split.close"), offered())
            val close = model.barCommands().first { it.name == "split.close" }
            assertEquals(R.string.split_close, close.words)
            close.action()
            assertEquals(listOf("split 2 beside 0", "end 2"), asked(core))
            // With room for two and not three, the end only.
            model.widthForPagesDp = 961f
            assertEquals(listOf("split.close"), offered())
            // Made narrow, the window draws one page, and the split can still be ended.
            model.widthForPagesDp = 400f
            assertEquals(listOf("split.close"), offered())
            // A split of three is offered its end, and no fourth page.
            core.emit(said(listOf(pane(2, 4), pane(7, 9), pane(8, 10))), subscription = 3)
            model.widthForPagesDp = 4000f
            assertEquals(listOf("split.close"), offered())
        }

    @Test
    fun splitViewGivesASplitOfTwoAThirdPageWhereThereIsRoomForThreeAndAskedOfThreeDoesNothing() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = BrowserModel(unconfinedSession(core))
            model.open()
            core.emit(said(listOf(pane(2, 4), pane(7, 9))), subscription = 3)
            // Room for three pages of 320 dp and the two lines between them: "Split View" asks
            // the core for a third page beside the tab in front, as it asks for a second.
            model.widthForPagesDp = 961f
            assertFalse("no room for three", model.canOpenSplit)
            model.openSplit()
            model.widthForPagesDp = 962f
            assertTrue("room for three", model.canOpenSplit)
            model.openSplit()
            assertEquals(listOf("split 2 beside 0"), asked(core))

            // Three are the most: a split of three is given no fourth, however wide the window.
            core.emit(said(listOf(pane(2, 4), pane(7, 9), pane(8, 10))), subscription = 3)
            model.widthForPagesDp = 4000f
            assertFalse("three are the most", model.canOpenSplit)
            model.openSplit()
            assertEquals(listOf("split 2 beside 0"), asked(core))
            assertEquals(3, MOST_PAGES)
        }

    /** A link's menu (018) is the shell's own here: it is of whichever page the window shows was pressed in, and of no other. */
    @Test
    fun aLinksMenuIsOfWhicheverPageTheWindowShowsAndOfNoOther() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val session = unconfinedSession(core)
            val model = BrowserModel(session)
            model.open()
            model.widthForPagesDp = 2000f
            core.emit(said(listOf(pane(2, 4), pane(7, 9))), subscription = 3)
            val link = Pressed(link = "https://example.com/a")
            // Pressed and held in the page beside the one in use: the menu is that page's.
            session.engine.onPressed?.invoke(9, link)
            assertEquals(9L, model.pressedLink?.webViewId)
            model.dismissLinkMenu()
            // In the one in use, as ever; and in a page the window does not show, none.
            session.engine.onPressed?.invoke(4, link)
            assertEquals(4L, model.pressedLink?.webViewId)
            model.dismissLinkMenu()
            session.engine.onPressed?.invoke(11, link)
            assertNull(model.pressedLink)

            // The menu stays while its page is shown, whichever is in use, whatever else the
            // core says of the window meanwhile; and is put away when the window no longer
            // shows that page.
            session.engine.onPressed?.invoke(9, link)
            core.emit(said(listOf(pane(2, 4, "Notes"), pane(7, 9))), subscription = 3)
            assertEquals("the page beside is still shown: its menu stays", 9L, model.pressedLink?.webViewId)
            core.emit(said(listOf(pane(2, 4), pane(7, 9)), front = TabView(tab_id = 7, web_view_id = 9)), subscription = 3)
            assertEquals(9L, model.pressedLink?.webViewId)
            core.emit(said(), subscription = 3)
            assertNull(model.pressedLink)
            // With no room the page beside is not shown: what is pressed in it is not the window's.
            core.emit(said(listOf(pane(2, 4), pane(7, 9))), subscription = 3)
            model.widthForPagesDp = 100f
            session.engine.onPressed?.invoke(9, link)
            assertNull(model.pressedLink)
            session.engine.onPressed?.invoke(4, link)
            assertEquals(4L, model.pressedLink?.webViewId)
        }

    @Test
    fun anUndoNamesASplitMadeAndOneEnded() {
        assertEquals(R.string.undo_split_made, undoWords("split.made"))
        assertEquals(R.string.undo_split_ended, undoWords("split.ended"))
    }

    /** The view the window is drawn in. */
    private lateinit var root: View

    private fun show(snapshot: WindowSnapshot) {
        compose.setContent {
            root = LocalView.current
            WebTigerTheme { BrowserWindow(session, model) }
        }
        compose.waitForIdle()
        compose.runOnIdle { core.emit(snapshot, subscription = 3) }
        compose.waitForIdle()
    }

    /** What a node says of itself beside its name. */
    private fun saidOf(tag: String, index: Int): String =
        compose.onAllNodesWithTag(tag)[index].fetchSemanticsNode().config.getOrNull(SemanticsProperties.StateDescription).orEmpty()

    @Test
    @Config(qualifiers = WIDE)
    fun aWideWindowDrawsTwoPagesSideBySideWithTheFrameRoundTheOneInUse() {
        show(said(listOf(pane(2, 4, "Notes"), pane(7, 0, "Other"))))
        // The page in use is drawn as a page, with the frame; the other, which has no web
        // view yet, says what it is, after it and beside it.
        compose.onAllNodesWithTag("page").assertCountEquals(1)
        compose.onAllNodesWithTag("page-frame").assertCountEquals(1)
        compose.onAllNodesWithTag("page-place").assertCountEquals(1)
        val page = compose.onNodeWithTag("page").fetchSemanticsNode()
        val place = compose.onNodeWithTag("page-place").fetchSemanticsNode()
        assertTrue("the first is before the second", page.boundsInRoot.right < place.boundsInRoot.left)
        val dp = compose.density.density
        assertEquals("the page gives up the frame's width", PAGE_FRAME_DP * dp, page.boundsInRoot.left, 0.5f)
        assertEquals(
            "between the two: the frame's width twice, and the line",
            (PAGE_FRAME_DP * 2 + LINE_BETWEEN_PAGES_DP) * dp,
            place.boundsInRoot.left - page.boundsInRoot.right,
            0.5f,
        )
        assertEquals("both as tall", page.boundsInRoot.height, place.boundsInRoot.height, 1f)
        assertEquals("and as wide, to the dp", page.boundsInRoot.width, place.boundsInRoot.width, compose.density.density + 0.5f)
        // Each tab of the split says so in the row.
        assertEquals("In Split View", saidOf("tab", 0))
        assertEquals("In Split View", saidOf("tab", 1))
        compose.onAllNodesWithTag("split-mark", useUnmergedTree = true).assertCountEquals(2)

        // Pressed, the place asks the core to bring its tab in front.
        compose.onNodeWithTag("page-place").performClick()
        assertEquals(listOf("front 7"), asked())
        // The core says so: the frame is the other's, which is drawn as a tab in use is.
        compose.runOnIdle { core.emit(said(listOf(pane(2, 4, "Notes"), pane(7, 0, "Other")), front = TabView(tab_id = 7)), subscription = 3) }
        compose.waitForIdle()
        compose.onAllNodesWithTag("page-place").assertCountEquals(0)
        compose.onAllNodesWithTag("empty-tab").assertCountEquals(1)
        compose.onAllNodesWithTag("page").assertCountEquals(1)
        val frame = compose.onNodeWithTag("page-frame").fetchSemanticsNode()
        assertTrue("the frame is round the second page", frame.boundsInRoot.left > compose.onNodeWithTag("page").fetchSemanticsNode().boundsInRoot.right)
    }

    /** The places of the window's web views, from the left. */
    private fun places(): List<WebViewPlace> {
        fun inside(view: View, found: MutableList<WebViewPlace>): List<WebViewPlace> {
            if (view is WebViewPlace) {
                found += view
            } else if (view is ViewGroup) {
                for (index in 0 until view.childCount) inside(view.getChildAt(index), found)
            }
            return found
        }
        return inside(root.rootView, mutableListOf()).sortedBy { place -> IntArray(2).also(place::getLocationOnScreen)[0] }
    }

    @Test
    @Config(qualifiers = WIDE)
    fun aTapInAPageAsksTheCoreToMakeItTheOneInUse() {
        show(said(listOf(pane(2, 4, "Notes"), pane(7, 9, "Other"))))
        compose.onAllNodesWithTag("page").assertCountEquals(2)
        val (first, second) = compose.runOnIdle { places() }
        // A tap in the page in use asks nothing: it is the one in use. A tap in the other
        // asks the core to bring its tab in front.
        compose.runOnIdle { first.onTap?.invoke() }
        assertEquals(emptyList<String>(), asked())
        compose.runOnIdle { second.onTap?.invoke() }
        assertEquals(listOf("front 7"), asked())
        // The core says so: the frame is the second's, and a tap in the first asks for it.
        compose.runOnIdle { core.emit(said(listOf(pane(2, 4, "Notes"), pane(7, 9, "Other")), front = TabView(tab_id = 7, web_view_id = 9)), subscription = 3) }
        compose.waitForIdle()
        val frame = compose.onNodeWithTag("page-frame").fetchSemanticsNode()
        assertTrue("the frame is the second page's", frame.boundsInRoot.left > 0f)
        compose.runOnIdle { places()[0].onTap?.invoke() }
        assertEquals(listOf("front 7", "front 2"), asked())
    }

    @Test
    @Config(qualifiers = NARROW)
    fun aPhonesWindowDrawsThePageInUseAloneAndIsOfferedNoSplit() {
        show(said(listOf(pane(2, 4, "Notes"), pane(7, 9, "Other"))))
        compose.onAllNodesWithTag("page").assertCountEquals(1)
        compose.onAllNodesWithTag("page-frame").assertCountEquals(0)
        compose.onAllNodesWithTag("page-place").assertCountEquals(0)
        assertTrue(model.isSplit)
        assertFalse(model.showsSplit)
        assertFalse(model.canOpenSplit)
    }

    @Test
    @Config(qualifiers = ON_ITS_SIDE)
    fun aPhoneOnItsSideIsAShortWindowAndDrawsNoSplit() {
        show(said(listOf(pane(2, 4, "Notes"), pane(7, 9, "Other"))))
        assertTrue("the window said it is short", model.isShort)
        assertTrue("and is wide enough for two", model.widthForPagesDp >= 641f)
        compose.onAllNodesWithTag("page").assertCountEquals(1)
        compose.onAllNodesWithTag("page-frame").assertCountEquals(0)
    }

    @Test
    @Config(qualifiers = WIDE)
    fun aWideWindowSaysItsWidthAndIsOfferedASplit() {
        show(said())
        assertFalse(model.isShort)
        assertEquals("the window's place for pages is the window's width", 720f, model.widthForPagesDp, 1f)
        assertTrue(model.canOpenSplit)
        compose.onAllNodesWithTag("page-frame").assertCountEquals(0)
    }
}
