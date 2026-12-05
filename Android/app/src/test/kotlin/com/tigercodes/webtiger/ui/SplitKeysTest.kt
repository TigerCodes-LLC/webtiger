// Keys for split view (094): which page is on the left of the one in use and which on the right,
// as the pages are drawn, in a split of two and of three, the model's against a scripted core;
// which keys ask for them, and for "Split View"; what the window asks of the core for each key,
// drawn by Compose on Robolectric's Android in a window wide enough for three pages, from the left
// and from the right; and the command bar's two commands.
package com.tigercodes.webtiger.ui

import android.view.KeyEvent as NativeKey
import android.view.View
import android.view.ViewGroup
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.unit.LayoutDirection
import com.tigercodes.webtiger.R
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
import kotlinx.coroutines.test.runTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** A window wide enough for three pages. */
private const val WIDER = "w1000dp-h700dp"

private const val CTRL = NativeKey.META_CTRL_ON
private const val CTRL_ALT = NativeKey.META_CTRL_ON or NativeKey.META_ALT_ON

@RunWith(RobolectricTestRunner::class)
class SplitKeysTest {
    @get:Rule val compose = createComposeRule()

    private val core = ScriptedCore(::windowScript)
    private val scope = CoroutineScope(Dispatchers.Unconfined)
    private val session = BrowserSession(core, SystemWebViewEngine(FakePages()), scope)
    private val model = BrowserModel(session)
    private val keys = WindowKeys()

    @After
    fun end() {
        scope.cancel()
    }

    /** The window as the core says it is: this tab in front, and these tabs shown together, in the order they are drawn. */
    private fun said(front: Long, vararg tabs: Long): WindowSnapshot =
        WindowSnapshot(
            window_id = 1,
            tab = TabView(tab_id = front, web_view_id = front + 100, load_state = LoadState.LOAD_STATE_IDLE),
            tabs = tabs.map { TabSummary(tab_id = it, split_id = 1) }.ifEmpty { listOf(TabSummary(tab_id = front)) },
            panes = tabs.map { Pane(tab_id = it, web_view_id = it + 100) },
        )

    /** What a core was asked of splits, in order. */
    private fun asked(core: ScriptedCore = this.core): List<String> =
        core.requests.mapNotNull { request ->
            request.split_tab?.let { "split ${it.tab_id}" }
                ?: request.end_split?.let { "end ${it.tab_id}" }
                ?: request.activate_tab?.let { "front ${it.tab_id}" }
        }

    /** The tabs on the left and on the right of the one in use, as "left right", with "-" for none. */
    private fun beside(model: BrowserModel, rightToLeft: Boolean = false): String =
        listOf(PageSide.LEFT, PageSide.RIGHT).joinToString(" ") { model.tabBeside(it, rightToLeft)?.toString() ?: "-" }

    @Test
    fun thePagesBesideTheOneInUseAreTheOnesDrawnOnItsLeftAndOnItsRight() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = BrowserModel(unconfinedSession(core))
            model.open()
            model.widthForPagesDp = 2000f
            // No split: nothing beside.
            core.emit(said(2), subscription = 3)
            assertEquals("- -", beside(model))
            // A split of two: from the first, the second is on the right and nothing on the left;
            // from the second, the other way round. Neither end goes round to the other (D4).
            core.emit(said(2, 2, 7), subscription = 3)
            assertEquals("- 7", beside(model))
            core.emit(said(7, 2, 7), subscription = 3)
            assertEquals("2 -", beside(model))
            // A split of three: the middle page has one on either side.
            core.emit(said(2, 2, 7, 8), subscription = 3)
            assertEquals("- 7", beside(model))
            core.emit(said(7, 2, 7, 8), subscription = 3)
            assertEquals("2 8", beside(model))
            core.emit(said(8, 2, 7, 8), subscription = 3)
            assertEquals("7 -", beside(model))
            // In a window whose language reads from the right, the pages are drawn from the right:
            // the first is rightmost, and left and right are as they are drawn (D3).
            core.emit(said(2, 2, 7, 8), subscription = 3)
            assertEquals("7 -", beside(model, rightToLeft = true))
            core.emit(said(7, 2, 7, 8), subscription = 3)
            assertEquals("8 2", beside(model, rightToLeft = true))
            core.emit(said(8, 2, 7, 8), subscription = 3)
            assertEquals("- 7", beside(model, rightToLeft = true))
            // A split the window has no room to show is not beside anything (D5): the page in use is
            // drawn alone. With room again, the pages are beside it again.
            model.widthForPagesDp = 961f
            assertEquals("- -", beside(model))
            model.widthForPagesDp = 962f
            assertEquals("7 -", beside(model))
            model.isShort = true
            assertEquals("- -", beside(model))
            model.isShort = false
            // Pages that do not have the tab in front among them are no split of its.
            core.emit(said(2, 7, 8), subscription = 3)
            assertEquals("- -", beside(model))
        }

    @Test
    fun aPageBesideIsAskedToComeInFrontAndNothingIsAskedWhereThereIsNone() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = BrowserModel(unconfinedSession(core))
            model.open()
            model.widthForPagesDp = 2000f
            core.emit(said(7, 2, 7, 8), subscription = 3)
            model.usePageBeside(PageSide.LEFT, rightToLeft = false)
            model.usePageBeside(PageSide.RIGHT, rightToLeft = false)
            assertEquals("the page on the left, then the page on the right", listOf("front 2", "front 8"), asked(core))
            model.usePageBeside(PageSide.LEFT, rightToLeft = true)
            assertEquals("on the left where the pages are drawn from the right", listOf("front 2", "front 8", "front 8"), asked(core))
            // At an end, nothing is asked: the key does nothing, and it is no mistake.
            core.emit(said(2, 2, 7), subscription = 3)
            model.usePageBeside(PageSide.LEFT, rightToLeft = false)
            assertEquals(listOf("front 2", "front 8", "front 8"), asked(core))
            model.usePageBeside(PageSide.RIGHT, rightToLeft = false)
            assertEquals(listOf("front 2", "front 8", "front 8", "front 7"), asked(core))
            // Nor where no split is shown.
            model.widthForPagesDp = 400f
            model.usePageBeside(PageSide.RIGHT, rightToLeft = false)
            core.emit(said(2), subscription = 3)
            model.widthForPagesDp = 2000f
            model.usePageBeside(PageSide.RIGHT, rightToLeft = false)
            model.usePageBeside(PageSide.LEFT, rightToLeft = false)
            assertEquals(listOf("front 2", "front 8", "front 8", "front 7"), asked(core))
        }

    @Test
    fun theCommandBarOffersThePagesOnTheLeftAndOnTheRightWhereThereAreSuch() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = BrowserModel(unconfinedSession(core))
            model.open()
            model.widthForPagesDp = 2000f
            fun offered() = model.barCommands().map { it.name }.filter { it == "split.left" || it == "split.right" }
            core.emit(said(2), subscription = 3)
            assertEquals("no split", emptyList<String>(), offered())

            core.emit(said(7, 2, 7, 8), subscription = 3)
            assertEquals(listOf("split.left", "split.right"), offered())
            val commands = model.barCommands()
            val left = commands.first { it.name == "split.left" }
            val right = commands.first { it.name == "split.right" }
            assertEquals(R.string.split_left, left.words)
            assertEquals(R.string.split_right, right.words)
            left.action()
            right.action()
            assertEquals("each asks for its page", listOf("front 2", "front 8"), asked(core))

            // At either end, the one there is; where the window shows no split, neither.
            core.emit(said(2, 2, 7, 8), subscription = 3)
            assertEquals(listOf("split.right"), offered())
            core.emit(said(8, 2, 7, 8), subscription = 3)
            assertEquals(listOf("split.left"), offered())
            model.widthForPagesDp = 961f
            assertEquals(emptyList<String>(), offered())

            // In a window whose language reads from the right, the last page is drawn leftmost.
            model.widthForPagesDp = 2000f
            model.windowDoes = WindowDoes(rightToLeft = true)
            assertEquals(listOf("split.right"), offered())
            model.barCommands().first { it.name == "split.right" }.action()
            assertEquals("the page drawn on the right of the last is the one before it", listOf("front 2", "front 8", "front 7"), asked(core))
        }

    @Test
    fun ctrlAndBackslashIsSplitViewAndCtrlAltAndAnArrowIsThePageThatWay() {
        fun command(key: Key, ctrl: Boolean = true, shift: Boolean = false, alt: Boolean = false, meta: Boolean = false) =
            keyCommand(key, ctrl = ctrl, shift = shift, alt = alt, meta = meta)
        assertEquals(KeyCommand.SplitView, command(Key.Backslash))
        assertEquals(KeyCommand.PageLeft, command(Key.DirectionLeft, alt = true))
        assertEquals(KeyCommand.PageRight, command(Key.DirectionRight, alt = true))
        // Not a backslash by itself, nor with Shift, with Alt, or with the system's own key.
        assertNull(command(Key.Backslash, ctrl = false))
        assertNull(command(Key.Backslash, shift = true))
        assertNull(command(Key.Backslash, alt = true))
        assertNull(command(Key.Backslash, meta = true))
        // An arrow with Shift as well is moving in text; with the system's key, the system's.
        assertNull(command(Key.DirectionLeft, alt = true, shift = true))
        assertNull(command(Key.DirectionRight, alt = true, meta = true))
        // Up and down are nobody's, and Ctrl and Alt with a letter are still typing.
        assertNull(command(Key.DirectionUp, alt = true))
        assertNull(command(Key.DirectionDown, alt = true))
        assertNull(command(Key.T, alt = true))
        // Alt and an arrow is still back and forward; Ctrl and an arrow, moving in text.
        assertEquals(KeyCommand.Back, command(Key.DirectionLeft, ctrl = false, alt = true))
        assertEquals(KeyCommand.Forward, command(Key.DirectionRight, ctrl = false, alt = true))
        assertNull(command(Key.DirectionRight))
    }

    /** The view the window is drawn in. */
    private lateinit var root: View

    /** The window, drawn in a language read from the left, or from the right. */
    private fun show(snapshot: WindowSnapshot, direction: LayoutDirection = LayoutDirection.Ltr) {
        compose.setContent {
            root = LocalView.current
            CompositionLocalProvider(LocalLayoutDirection provides direction, LocalWindowKeys provides keys) {
                WebTigerTheme { BrowserWindow(session, model) }
            }
        }
        compose.waitForIdle()
        tell(snapshot)
    }

    private fun tell(snapshot: WindowSnapshot) {
        compose.runOnIdle { core.emit(snapshot, subscription = 3) }
        compose.waitForIdle()
    }

    /** A key goes down, as the activity hears it from the system; true when the window answered it. */
    private fun press(code: Int, held: Int): Boolean {
        var answered = false
        compose.runOnIdle { answered = keys.handle(NativeKey(0L, 0L, NativeKey.ACTION_DOWN, code, 0, held)) }
        compose.waitForIdle()
        return answered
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
    @Config(qualifiers = WIDER)
    fun theWindowAsksForThePageOnEitherSideAndForSplitViewByKey() {
        show(said(7, 2, 7, 8))
        assertTrue("three pages side by side", model.showsSplit)
        // The page drawn leftmost is the first.
        compose.runOnIdle { places().first().onTap?.invoke() }
        assertEquals(listOf("front 2"), asked())
        // Ctrl+Alt+Left and Ctrl+Alt+Right: the page on either side of the one in use.
        assertTrue(press(NativeKey.KEYCODE_DPAD_LEFT, CTRL_ALT))
        assertTrue(press(NativeKey.KEYCODE_DPAD_RIGHT, CTRL_ALT))
        assertEquals(listOf("front 2", "front 2", "front 8"), asked())
        // At an end the key is the window's all the same, and asks nothing.
        tell(said(8, 2, 7, 8))
        assertTrue(press(NativeKey.KEYCODE_DPAD_RIGHT, CTRL_ALT))
        assertEquals(listOf("front 2", "front 2", "front 8"), asked())

        // Ctrl+\: the split the tab in front is of ends; with no split, one is made of it.
        assertTrue(press(NativeKey.KEYCODE_BACKSLASH, CTRL))
        assertEquals(listOf("front 2", "front 2", "front 8", "end 8"), asked())
        tell(said(8))
        assertTrue(press(NativeKey.KEYCODE_BACKSLASH, CTRL))
        assertEquals(listOf("front 2", "front 2", "front 8", "end 8", "split 8"), asked())
        // With no split, there is no page beside: nothing is asked.
        assertTrue(press(NativeKey.KEYCODE_DPAD_LEFT, CTRL_ALT))
        assertEquals(listOf("front 2", "front 2", "front 8", "end 8", "split 8"), asked())
    }

    @Test
    @Config(qualifiers = WIDER)
    fun inALanguageReadFromTheRightThePagesAreDrawnFromTheRightAndTheKeysGoAsTheyAreDrawn() {
        show(said(7, 2, 7, 8), LayoutDirection.Rtl)
        assertTrue("three pages side by side", model.showsSplit)
        // The page drawn leftmost is the last.
        compose.runOnIdle { places().first().onTap?.invoke() }
        assertEquals(listOf("front 8"), asked())
        // Ctrl+Alt+Left: the page drawn on the left of the middle one, which is the last; and
        // Ctrl+Alt+Right the one drawn on its right, the first.
        assertTrue(press(NativeKey.KEYCODE_DPAD_LEFT, CTRL_ALT))
        assertTrue(press(NativeKey.KEYCODE_DPAD_RIGHT, CTRL_ALT))
        assertEquals(listOf("front 8", "front 8", "front 2"), asked())
        // The command bar's, the same way.
        assertEquals(
            listOf("split.left", "split.right"),
            compose.runOnIdle { model.barCommands().map { it.name }.filter { it == "split.left" || it == "split.right" } },
        )
        compose.runOnIdle { model.barCommands().first { it.name == "split.left" }.action() }
        assertEquals(listOf("front 8", "front 8", "front 2", "front 8"), asked())
    }
}
