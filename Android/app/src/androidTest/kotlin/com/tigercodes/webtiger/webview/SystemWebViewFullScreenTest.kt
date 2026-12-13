// A page full screen (112), through the adapter, against the device's real WebView and the test
// site. A finger on the page's button has the WebView hand over its view of the page's box full
// screen, which the test puts over the window as the app's window does, and the adapter says
// the page is full screen; it says the page has left as the WebView takes its view back, by the
// page's own way out, as the core asks, and as another page loads; and the view goes with a
// page that goes. The page's own script, with no finger, puts nothing full screen: the WebView
// refuses it. The Apple suite's WebKitFullScreenTests.swift, for Android.
package com.tigercodes.webtiger.webview

import android.view.View
import android.view.ViewGroup
import com.tigercodes.webtiger.core.v1.HostRequest
import com.tigercodes.webtiger.core.v1.WebViewLeaveFullScreen
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

internal class SystemWebViewFullScreenTest : AdapterTestCase() {
    /** What the adapter has said of the page of web view `id` being full screen, in order. */
    private fun fullScreens(id: Long = 1): List<Boolean> = reports(id).mapNotNull { it.page_activity_changed?.full_screen }

    /** What the page says has happened to it, in order. */
    private fun events(id: Long = 1): String = run(id, "return document.getElementById('events').textContent;").orEmpty()

    /** The test site's page whose box goes full screen, in a web view in a window. */
    private fun page(id: Long = 1) {
        assertNotNull(create(id).ack)
        load(id, site.url("/full-screen"))
        await(id, "the page") { finished(it) && hasTitle("Full screen")(it) }
        show(id)
    }

    private fun leave(id: Long) = HostRequest(web_view_leave_full_screen = WebViewLeaveFullScreen(web_view_id = id))

    private fun awaitFullScreens(vararg said: Boolean, id: Long = 1) {
        repeat(1500) {
            if (fullScreens(id) == said.toList()) return
            Thread.sleep(10)
        }
        throw AssertionError("the page was said full screen ${fullScreens(id)}, not ${said.toList()}; the page says ${events(id)}")
    }

    private fun awaitEvent(event: String, id: Long = 1) {
        repeat(150) {
            if (events(id).contains(event)) return
            Thread.sleep(100)
        }
        throw AssertionError("the page never said <$event>; it says ${events(id)}")
    }

    /** The view the WebView handed over, once it has, put over the window as the app's window puts it. */
    private fun handed(): View {
        repeat(1500) {
            onMain { engine.fullScreen?.view }?.let { view ->
                onStage { activity ->
                    if (view.parent == null) activity.addContentView(view, ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
                }
                return view
            }
            Thread.sleep(10)
        }
        throw AssertionError("the WebView handed over no view; the page says ${events()}")
    }

    /** Waits until the WebView has taken its view back, and takes the view out of the window. */
    private fun takenBack(view: View) {
        repeat(1500) {
            if (onMain { engine.fullScreen } == null) {
                onStage { (view.parent as? ViewGroup)?.removeView(view) }
                return
            }
            Thread.sleep(10)
        }
        throw AssertionError("the WebView never took its view back; the page says ${events()}")
    }

    /** A finger on the page's button: its box full screen. */
    private fun fullScreen(): View {
        tap(1, "full")
        val view = handed()
        awaitFullScreens(true)
        awaitEvent("Event fullscreenchange box")
        return view
    }

    @Test
    fun aFingerOnThePagesButtonPutsItFullScreenUntilThePageLeavesByItself() {
        page()
        assertEquals(emptyList<Boolean>(), fullScreens())
        val view = fullScreen()
        // The page's own way out, which the WebView takes from its script.
        run(1, "leave(); return true;")
        takenBack(view)
        awaitFullScreens(true, false)
        awaitEvent("Event fullscreenchange none")
    }

    @Test
    fun theCoresAskHasThePageLeave() {
        page()
        val view = fullScreen()
        assertNotNull(answer(leave(1)).ack)
        takenBack(view)
        awaitFullScreens(true, false)
        awaitEvent("Event fullscreenchange none")
        // Asked again, of a page that is not full screen, nothing changes; and of a web view that
        // is not there, it is refused.
        assertNotNull(answer(leave(1)).ack)
        assertEquals("webview.unknown", answer(leave(9)).error?.code)
        Thread.sleep(500)
        assertEquals(listOf(true, false), fullScreens())
    }

    @Test
    fun anotherPageLoadedTakesTheViewBack() {
        page()
        val view = fullScreen()
        load(1, site.url("/landed"))
        await(1, "the next page") { hasTitle("Landed")(it) }
        takenBack(view)
        // Said to have left, or not said at all where the next page committed first: the core
        // forgets a page's full screen as another commits.
        val said = fullScreens()
        assertTrue("said $said", said == listOf(true, false) || said == listOf(true))
    }

    @Test
    fun aPageThatGoesTakesItsViewWithIt() {
        page()
        val view = fullScreen()
        assertNotNull(destroy(1).ack)
        takenBack(view)
        Thread.sleep(500)
        assertEquals("nothing more is said of the page that went", listOf(true), fullScreens())
    }

    @Test
    fun aRendererThatDiesTakesTheViewWithIt() {
        page()
        val view = fullScreen()
        val terminated = onMain { (engine.webView(1) as? android.webkit.WebView)?.webViewRenderProcess?.terminate() }
        assertEquals("the renderer could be terminated", true, terminated)
        await(1, "the renderer's death") { reports -> reports.any { it.renderer_gone != null } }
        takenBack(view)
        Thread.sleep(500)
        // The WebView may take its view back as the renderer dies, which is said as the page
        // leaving; and after its death nothing more is said of the page that went with it.
        val reports = reports(1)
        val kinds = reports.map { if (it.renderer_gone != null) "gone" else if (it.page_activity_changed != null) "full ${it.page_activity_changed?.full_screen}" else "other" }
        val gone = reports.indexOfFirst { it.renderer_gone != null }
        assertTrue("said $kinds", reports.drop(gone + 1).none { it.page_activity_changed != null })
        assertTrue("said $kinds", fullScreens() == listOf(true) || fullScreens() == listOf(true, false))
    }

    @Test
    fun thePagesScriptWithNoFingerPutsNothingFullScreen() {
        page()
        run(1, "full(); return true;")
        awaitEvent("Full refused")
        Thread.sleep(500)
        assertEquals(emptyList<Boolean>(), fullScreens())
        assertNull(onMain { engine.fullScreen })
    }
}
