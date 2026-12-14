// A page full screen in a window (112), drawn by Compose on Robolectric's Android over a scripted
// core and pages with no WebView behind them: the view the WebView hands over is shown over
// everything the window has, by the window that shows its page and by no other; the notice
// names the site the core says, for a few seconds, and again for another page, and is not drawn
// while the activity is in picture in picture (111); the system's Back has the page leave; and
// the view goes as the WebView takes it back, or as its page goes. And the core's word of
// picture in picture as the app is left (111).
package com.tigercodes.webtiger.ui

import android.content.res.Configuration
import android.view.View
import androidx.activity.ComponentActivity
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.AddressView
import com.tigercodes.webtiger.core.v1.EngineKind
import com.tigercodes.webtiger.core.v1.FullScreenView
import com.tigercodes.webtiger.core.v1.HostRequest
import com.tigercodes.webtiger.core.v1.LoadState
import com.tigercodes.webtiger.core.v1.LoginSet
import com.tigercodes.webtiger.core.v1.TabView
import com.tigercodes.webtiger.core.v1.WebViewCreate
import com.tigercodes.webtiger.core.v1.WebViewDestroy
import com.tigercodes.webtiger.core.v1.WindowSnapshot
import com.tigercodes.webtiger.design.WebTigerTheme
import com.tigercodes.webtiger.webview.FakePages
import com.tigercodes.webtiger.webview.SystemWebViewEngine
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.cancel
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

@RunWith(RobolectricTestRunner::class)
class FullScreenTest {
    @get:Rule val compose = createAndroidComposeRule<ComponentActivity>()

    private val scope = CoroutineScope(Dispatchers.Unconfined)
    private val core = ScriptedCore(::windowScript)
    private val pages = FakePages()
    private val engine = SystemWebViewEngine(pages)
    private val session = BrowserSession(core, engine, scope)
    private val model = BrowserModel(session)

    @After
    fun end() {
        scope.cancel()
    }

    /** Web views 4 and 6, as the core has them made; and the window, drawn. */
    private fun aWindow() {
        for (id in listOf(4L, 6L)) {
            val create = WebViewCreate(web_view_id = id, engine = EngineKind.ENGINE_KIND_CHROMIUM, login_set = LoginSet(id = "0f8b1c9e-2d47-4a6b-9c3e-5a1d7e8f9a0b"))
            runBlocking { engine.answer(HostRequest(web_view_create = create)) }
        }
        compose.setContent { WebTigerTheme { BrowserWindow(session, model) } }
        compose.waitForIdle()
    }

    /** The window as the core says it: tab 2 in front, its page in web view 4, which can go back where said; full screen as said. */
    private fun window(full: FullScreenView? = null, canGoBack: Boolean = false, onLeave: Boolean = false): WindowSnapshot =
        WindowSnapshot(
            window_id = 1,
            tab =
                TabView(
                    tab_id = 2,
                    web_view_id = 4,
                    title = "Films",
                    can_go_back = canGoBack,
                    load_state = LoadState.LOAD_STATE_IDLE,
                    address = AddressView(url = "https://films.example.com/", display = "films.example.com"),
                ),
            full_screen = full,
            picture_on_leave = onLeave,
        )

    private fun theCoreSays(snapshot: WindowSnapshot) {
        compose.runOnIdle { core.emit(snapshot, subscription = 3) }
        aFrame()
    }

    /** The WebView of web view `id` hands over its view of its page full screen, or takes it back (null). */
    private fun handed(id: Long, view: View?) {
        compose.runOnIdle { pages.made.first { it.id == id }.host.fullScreen(id, view) }
        aFrame()
    }

    /**
     * The window draws what it was told: where the test holds its clock, that waits for a frame,
     * once the change has reached the window's composition.
     */
    private fun aFrame() {
        compose.waitForIdle()
        compose.mainClock.advanceTimeByFrame()
        compose.waitForIdle()
    }

    private fun aView(): View = View(compose.activity)

    private fun shown(): Int = compose.onAllNodesWithTag("full-screen").fetchSemanticsNodes().size

    private fun notices(): Int = compose.onAllNodesWithTag("full-screen-notice").fetchSemanticsNodes().size

    /** The system puts the activity in picture in picture, or takes it out, and says so. */
    private fun inPicture(there: Boolean) {
        compose.runOnIdle { compose.activity.onPictureInPictureModeChanged(there, Configuration(compose.activity.resources.configuration)) }
        aFrame()
    }

    /** Time goes by on the window's clock. */
    private fun after(millis: Long) {
        compose.mainClock.advanceTimeBy(millis)
        compose.waitForIdle()
    }

    @Test
    fun theModelHasTheTabTheCoreSaysIsFullScreen() {
        aWindow()
        theCoreSays(window())
        assertNull(model.fullScreen)
        theCoreSays(window(FullScreenView(tab_id = 2, host = "films.example.com")))
        assertEquals(FullScreenView(tab_id = 2, host = "films.example.com"), model.fullScreen)
        theCoreSays(window())
        assertNull("none once the page has left", model.fullScreen)
    }

    @Test
    fun theViewHandedOverIsShownOverTheWindowWithANoticeOfTheSiteForAFewSeconds() {
        compose.mainClock.autoAdvance = false
        aWindow()
        theCoreSays(window())
        assertEquals(0, shown())

        val view = aView()
        handed(4, view)
        theCoreSays(window(FullScreenView(tab_id = 2, host = "films.example.com")))
        assertEquals(1, shown())
        assertTrue("the view is in the window", view.isAttachedToWindow)
        compose.onNodeWithTag("full-screen-notice").assertTextEquals("films.example.com is full screen", "Go back to leave")

        // It goes by itself, and the page stays full screen.
        after(FULL_SCREEN_NOTICE_MS - 500)
        assertEquals("still there just before its time", 1, notices())
        after(1_000)
        assertEquals(0, notices())
        assertEquals(1, shown())

        // The same word again shows nothing; the tab's next page, of another site, shows it again.
        theCoreSays(window(FullScreenView(tab_id = 2, host = "films.example.com")))
        assertEquals(0, notices())
        theCoreSays(window(FullScreenView(tab_id = 2, host = "news.example.com")))
        compose.onNodeWithTag("full-screen-notice").assertTextEquals("news.example.com is full screen", "Go back to leave")
        // Another tab's page, of the same site (one beside it, 084), shows it again too.
        after(FULL_SCREEN_NOTICE_MS + 500)
        assertEquals(0, notices())
        theCoreSays(window(FullScreenView(tab_id = 9, host = "news.example.com")))
        assertEquals(1, notices())
        after(FULL_SCREEN_NOTICE_MS + 500)
        assertEquals("each goes by itself", 0, notices())

        // The WebView takes its view back: the window is as it was.
        handed(4, null)
        theCoreSays(window())
        assertEquals(0, shown())
        assertEquals(0, notices())
        assertFalse("the view is out of the window", view.isAttachedToWindow)
    }

    @Test
    fun theSystemsWindowClosedAsksTheCoreToPauseTheTabWhosePageItShowed() {
        model.pictureClosed(5)
        assertEquals(listOf(5L), core.requests.mapNotNull { request -> request.pause_sound?.tab_id })
    }

    @Test
    fun theModelHasTheCoresWordOfPictureInPictureAsTheAppIsLeft() {
        aWindow()
        theCoreSays(window())
        assertFalse(model.pictureOnLeave)
        theCoreSays(window(FullScreenView(tab_id = 2, host = "films.example.com"), onLeave = true))
        assertTrue(model.pictureOnLeave)
        theCoreSays(window(FullScreenView(tab_id = 2, host = "films.example.com")))
        assertFalse("not once the core says no: the film stopped", model.pictureOnLeave)
    }

    @Test
    fun theNoticeIsNotDrawnInPictureInPictureAndOutOfItIsDrawnForTheRestOfItsTime() {
        compose.mainClock.autoAdvance = false
        aWindow()
        handed(4, aView())
        theCoreSays(window(FullScreenView(tab_id = 2, host = "films.example.com"), onLeave = true))
        assertEquals(1, notices())

        // The system puts the activity in its small window: the film alone is drawn there.
        inPicture(true)
        assertEquals(0, notices())
        assertEquals("the page is full screen still", 1, shown())

        // Out of it within the notice's time, the notice is drawn for the rest of it, not again from the start.
        after(1_000)
        inPicture(false)
        assertEquals(1, notices())
        after(FULL_SCREEN_NOTICE_MS - 500)
        assertEquals(0, notices())
        assertEquals(1, shown())
    }

    @Test
    fun theSystemsBackHasThePageLeaveAndDoesNotGoBack() {
        aWindow()
        // A page that can go back, which the system's Back does while nothing is full screen.
        theCoreSays(window(canGoBack = true))
        handed(4, aView())
        compose.runOnIdle { compose.activity.onBackPressedDispatcher.onBackPressed() }
        compose.waitForIdle()
        assertEquals("the page of web view 4 was asked to leave", 1, pages.made.first { it.id == 4L }.leftFullScreen)
        assertEquals("and no other", 0, pages.made.first { it.id == 6L }.leftFullScreen)
        assertTrue("the page did not go back", core.requests.none { it.tab_command != null })
        // Until the WebView takes the view back, the page is full screen still.
        assertEquals(1, shown())
    }

    @Test
    fun anotherPagesViewIsNotThisWindowsToShowAndOneHandedOverSinceStays() {
        aWindow()
        theCoreSays(window())
        // Web view 6 is no page this window shows.
        handed(6, aView())
        assertEquals(0, shown())
        // This window's page, handed over since, is shown; another page's taken back changes nothing.
        val view = aView()
        handed(4, view)
        assertEquals(1, shown())
        handed(6, null)
        assertEquals(1, shown())
        assertSame(view, engine.fullScreen?.view)
    }

    @Test
    fun aPageThatGoesTakesItsViewWithIt() {
        aWindow()
        theCoreSays(window())
        handed(4, aView())
        assertEquals(1, shown())
        runBlocking { engine.answer(HostRequest(web_view_destroy = WebViewDestroy(web_view_id = 4))) }
        compose.waitForIdle()
        assertNull(engine.fullScreen)
        assertEquals(0, shown())
    }
}
