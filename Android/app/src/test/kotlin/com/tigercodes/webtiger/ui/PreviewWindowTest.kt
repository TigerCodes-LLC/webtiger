// A window's Preview (100), drawn by Compose on Robolectric's Android over a scripted core. In a
// window wide enough for a sidebar it is a panel over the place for pages: its buttons keep it
// and close it, a press on the Site behind closes it, and the window's toolbar and bar for what
// a page asks are its own while it is shown (D9). On a phone it is a sheet over the window, which
// asks what its page asks under its header; the window under it is nothing to a screen reader;
// its button, a press above it and a swipe down by its header close it; and the system's Back
// takes its page back while it can, and then closes it (§3). Esc and Ctrl+O are the window's
// only while there is a Preview, and the keys of what a sheet covers are not the window's then.
package com.tigercodes.webtiger.ui

import android.view.KeyEvent as NativeKey
import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeDown
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.AddressView
import com.tigercodes.webtiger.core.v1.DownloadPrompt
import com.tigercodes.webtiger.core.v1.LoadState
import com.tigercodes.webtiger.core.v1.NavigationCommand
import com.tigercodes.webtiger.core.v1.PromptView
import com.tigercodes.webtiger.core.v1.TabView
import com.tigercodes.webtiger.core.v1.WindowSnapshot
import com.tigercodes.webtiger.core.v1.ZoomView
import com.tigercodes.webtiger.design.WebTigerTheme
import com.tigercodes.webtiger.webview.FakePages
import com.tigercodes.webtiger.webview.SystemWebViewEngine
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.cancel
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** A window as wide as a tablet's: room for a sidebar, and so for a panel. */
private const val WIDE = "w720dp-h560dp"

/** A phone's window: no room for either. */
private const val PHONE = "w411dp-h820dp"

@RunWith(RobolectricTestRunner::class)
class PreviewWindowTest {
    @get:Rule val compose = createAndroidComposeRule<ComponentActivity>()

    private val scope = CoroutineScope(Dispatchers.Unconfined)
    private val core = ScriptedCore(::windowScript)
    private val keys = WindowKeys()

    @After
    fun end() {
        scope.cancel()
    }

    private lateinit var model: BrowserModel

    private fun aWindow() {
        val session = BrowserSession(core, SystemWebViewEngine(FakePages()), scope)
        model = BrowserModel(session)
        compose.setContent { WebTigerTheme { CompositionLocalProvider(LocalWindowKeys provides keys) { BrowserWindow(session, model) } } }
        compose.waitForIdle()
    }

    /**
     * The Site in front, at mail.example.com; and over it, when asked for, a Preview at an order
     * of a shop, which can go back where `canGoBack` and asks what `asks` asks.
     */
    private fun window(preview: Boolean, canGoBack: Boolean = true, asks: PromptView? = null): WindowSnapshot =
        WindowSnapshot(
            window_id = 1,
            tab =
                TabView(
                    tab_id = 2,
                    web_view_id = 5,
                    title = "Mail",
                    kept = true,
                    load_state = LoadState.LOAD_STATE_IDLE,
                    address = AddressView(url = "https://mail.example.com/", display = "mail.example.com"),
                    zoom = ZoomView(percent = 100, can_zoom_in = true, can_zoom_out = true),
                ),
            preview =
                TabView(
                    tab_id = 7,
                    web_view_id = 8,
                    title = "Your order has shipped",
                    can_go_back = canGoBack,
                    load_state = LoadState.LOAD_STATE_IDLE,
                    address = AddressView(url = "https://shop.example.net/orders/1234", display = "shop.example.net/orders/1234"),
                    zoom = ZoomView(percent = 100, can_zoom_in = true, can_zoom_out = true),
                    prompt = asks,
                ).takeIf { preview },
        )

    private fun theCoreSays(snapshot: WindowSnapshot) {
        compose.runOnIdle { core.emit(snapshot, subscription = 3) }
        compose.waitForIdle()
    }

    /** What the core was asked of a Preview, and of a page: each request as a short word. */
    private fun asked(): List<String> =
        core.requests.mapNotNull { request ->
            request.keep_preview?.let { "keep ${it.window_id}" }
                ?: request.close_preview?.let { "close ${it.window_id}" }
                ?: request.tab_command?.let { "tab ${it.tab_id} ${it.command}" }
                ?: request.answer_prompt?.let { "answer ${it.tab_id} ${it.prompt_id} ${it.allow}" }
        }

    /** A key goes down, as the activity hears it from the system; true when the window answered it. */
    private fun press(code: Int, held: Int = 0): Boolean {
        var answered = false
        compose.runOnIdle { answered = keys.handle(NativeKey(0L, 0L, NativeKey.ACTION_DOWN, code, 0, held)) }
        compose.waitForIdle()
        return answered
    }

    private fun systemBack() {
        compose.runOnIdle { compose.activity.onBackPressedDispatcher.onBackPressed() }
        compose.waitForIdle()
    }

    /** A page offers a file, which no page waits for. */
    private val aFile = PromptView(prompt_id = 9, download = DownloadPrompt(site = "shop.example.net", file_name = "Order.pdf"))

    @Test @Config(qualifiers = WIDE)
    fun aWideWindowsPanelIsKeptOrClosedByItsButtonsOrAPressBehindIt() {
        aWindow()
        theCoreSays(window(preview = false))
        compose.onAllNodesWithTag("preview").assertCountEquals(0)

        theCoreSays(window(preview = true))
        compose.onNodeWithTag("preview-title").assertTextEquals("Your order has shipped")
        compose.onNodeWithTag("preview-address").assertTextEquals("shop.example.net/orders/1234")
        compose.onAllNodesWithTag("preview-above").assertCountEquals(0)
        // The window is there round the panel, and its toolbar is the Preview's.
        compose.onAllNodesWithTag("address-field").assertCountEquals(1)
        compose.onNodeWithTag("back").assertIsEnabled().performClick()

        compose.onNodeWithTag("preview-keep").performClick()
        compose.onNodeWithTag("preview-close").performClick()
        // A press on the panel that nothing in it takes is not the Site's behind it.
        compose.onNodeWithTag("preview-title").performTouchInput { click() }
        compose.onNodeWithTag("preview-address").performTouchInput { click() }
        // The Site behind, pressed at its edge, round the panel.
        compose.onNodeWithTag("preview-behind").performTouchInput { click(Offset(centerX, top + 8 * density)) }
        assertEquals(listOf("tab 7 ${NavigationCommand.NAVIGATION_COMMAND_BACK}", "keep 1", "close 1", "close 1"), asked())
    }

    @Test @Config(qualifiers = WIDE)
    fun aWideWindowsBarAsksWhatThePanelsPageAsks() {
        aWindow()
        theCoreSays(window(preview = true, asks = aFile))

        // The window's bar, over the panel's place and not in it, asks it, for the Preview's tab.
        compose.onAllNodesWithTag("prompt").assertCountEquals(1)
        compose.onAllNodes(hasTestTag("prompt") and hasAnyAncestor(hasTestTag("preview"))).assertCountEquals(0)
        compose.onNodeWithTag("prompt-allow").performClick()
        assertEquals(listOf("answer 7 9 true"), asked())
    }

    @Test @Config(qualifiers = PHONE)
    fun aPhonesSheetCoversTheWindowAndAsksWhatItsPageAsksUnderItsHeader() {
        aWindow()
        theCoreSays(window(preview = true, asks = aFile))

        compose.onNodeWithTag("preview-title").assertTextEquals("Your order has shipped")
        compose.onAllNodesWithTag("preview-behind").assertCountEquals(0)
        // The window under the sheet is nothing to a screen reader: its field, its toolbar and
        // its bar are not there.
        compose.onAllNodesWithTag("address-field").assertCountEquals(0)
        compose.onAllNodesWithTag("back").assertCountEquals(0)
        // What the page asks is asked in the sheet, once.
        compose.onAllNodesWithTag("prompt").assertCountEquals(1)
        compose.onAllNodes(hasTestTag("prompt") and hasAnyAncestor(hasTestTag("preview"))).assertCountEquals(1)
        compose.onNodeWithTag("prompt-allow").performClick()
        assertEquals(listOf("answer 7 9 true"), asked())

        // Gone: the window is there again.
        theCoreSays(window(preview = false))
        compose.onAllNodesWithTag("preview").assertCountEquals(0)
        compose.onAllNodesWithTag("address-field").assertCountEquals(1)
    }

    @Test @Config(qualifiers = PHONE)
    fun aPhonesSheetIsClosedByItsButtonAPressAboveItOrASwipeDownAndKeptByItsOtherButton() {
        aWindow()
        theCoreSays(window(preview = true))

        compose.onNodeWithTag("preview-close").performClick()
        compose.onNodeWithTag("preview-above").performTouchInput { click() }
        // A press on the sheet that nothing in it takes is nothing of the window's under it.
        compose.onNodeWithTag("preview-address").performTouchInput { click() }
        // A swipe too short closes nothing, and the sheet goes back; a long one closes it.
        compose.onNodeWithTag("preview-title").performTouchInput { swipeDown(startY = centerY, endY = centerY + 40 * density) }
        compose.onNodeWithTag("preview-title").performTouchInput { swipeDown(startY = centerY, endY = centerY + 400 * density) }
        compose.onNodeWithTag("preview-keep").performClick()
        assertEquals(listOf("close 1", "close 1", "close 1", "keep 1"), asked())
    }

    @Test @Config(qualifiers = PHONE)
    fun theSystemsBackTakesThePreviewsPageBackWhileItCanAndThenClosesIt() {
        aWindow()
        theCoreSays(window(preview = true, canGoBack = true))
        systemBack()
        theCoreSays(window(preview = true, canGoBack = false))
        systemBack()
        assertEquals(listOf("tab 7 ${NavigationCommand.NAVIGATION_COMMAND_BACK}", "close 1"), asked())
    }

    @Test @Config(qualifiers = PHONE)
    fun noBarOfTheWindowsIsLeftUnderASheetToTakeTheSystemsBack() {
        aWindow()
        theCoreSays(window(preview = false))
        compose.runOnIdle { model.openZoom() }
        compose.onAllNodesWithTag("zoom-done").assertCountEquals(1)

        // The zoom bar is the window's, under the sheet: it is not drawn there, and Back is the
        // Preview's.
        theCoreSays(window(preview = true, canGoBack = false))
        compose.onAllNodesWithTag("zoom-done").assertCountEquals(0)
        systemBack()
        assertEquals(listOf("close 1"), asked())
        // Gone, the window is as it was, with its bar.
        theCoreSays(window(preview = false))
        compose.onAllNodesWithTag("zoom-done").assertCountEquals(1)
    }

    @Test @Config(qualifiers = PHONE)
    fun escAndCtrlOAreTheWindowsOnlyWhileThereIsAPreviewAndTheKeysOfWhatASheetCoversAreNot() {
        aWindow()
        theCoreSays(window(preview = false))
        assertFalse("Esc is the page's with no Preview", press(NativeKey.KEYCODE_ESCAPE))
        assertFalse("and Ctrl+O", press(NativeKey.KEYCODE_O, NativeKey.META_CTRL_ON))
        assertEquals(emptyList<String>(), asked())

        theCoreSays(window(preview = true))
        assertTrue(press(NativeKey.KEYCODE_O, NativeKey.META_CTRL_ON))
        assertTrue(press(NativeKey.KEYCODE_ESCAPE))
        // Esc with a key held is no Esc of the Preview's.
        assertFalse(press(NativeKey.KEYCODE_ESCAPE, NativeKey.META_SHIFT_ON))
        assertEquals(listOf("keep 1", "close 1"), asked())
        // Under the sheet, the address field and the find bar are out of sight: their keys are
        // left to the page, and open nothing.
        assertFalse(press(NativeKey.KEYCODE_F, NativeKey.META_CTRL_ON))
        assertFalse(press(NativeKey.KEYCODE_L, NativeKey.META_CTRL_ON))
        compose.onAllNodesWithTag("find-field").assertCountEquals(0)
        // Ctrl+R is the Preview's page's.
        assertTrue(press(NativeKey.KEYCODE_R, NativeKey.META_CTRL_ON))
        assertEquals("tab 7 ${NavigationCommand.NAVIGATION_COMMAND_RELOAD}", asked().last())
    }
}
