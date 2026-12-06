// Preview (100), through the Kotlin client and the real core's library, as Android's adapter
// asks and says it. The fast path's question of a navigation of the whole page, with whether a
// press began it and whether that press was on a link; and a Preview the core opens when the
// adapter says one was asked for, closed and kept through the contract. Which navigations go
// to a Preview is the core's own suite's; this is the client's half, and the order Android's
// adapter says things in: that the Site's navigation was refused, after the Preview was asked
// for, as it says of every navigation it refuses.
package com.tigercodes.webtiger.core

import com.tigercodes.webtiger.core.v1.Ack
import com.tigercodes.webtiger.core.v1.ClosePreview
import com.tigercodes.webtiger.core.v1.CoreConfig
import com.tigercodes.webtiger.core.v1.EngineEvent
import com.tigercodes.webtiger.core.v1.EngineInfo
import com.tigercodes.webtiger.core.v1.EngineKind
import com.tigercodes.webtiger.core.v1.HostRequest
import com.tigercodes.webtiger.core.v1.HostResponse
import com.tigercodes.webtiger.core.v1.KeepPreview
import com.tigercodes.webtiger.core.v1.KeepTab
import com.tigercodes.webtiger.core.v1.NavigationCommitted
import com.tigercodes.webtiger.core.v1.NavigationFailed
import com.tigercodes.webtiger.core.v1.OpenWindow
import com.tigercodes.webtiger.core.v1.Platform
import com.tigercodes.webtiger.core.v1.PreviewRequested
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.core.v1.SubmitAddress
import com.tigercodes.webtiger.core.v1.Subscribe
import com.tigercodes.webtiger.core.v1.TestMode
import com.tigercodes.webtiger.core.v1.WindowSnapshot
import com.tigercodes.webtiger.core.v1.WindowTopic
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.Executors
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** A host that answers every request as a shell whose engine did it, and keeps them. */
private class PreviewHost : HostServices {
    val requests = CopyOnWriteArrayList<HostRequest>()

    override suspend fun answer(request: HostRequest): HostResponse {
        requests.add(request)
        return HostResponse(ack = Ack())
    }

    /** The web views the core has asked for, in order. */
    val made: List<Long> get() = requests.mapNotNull { it.web_view_create?.web_view_id }

    /** The web views the core has asked to be destroyed, in order. */
    val destroyed: List<Long> get() = requests.mapNotNull { it.web_view_destroy?.web_view_id }

    /** The web views the core has asked to load something, a load to each, in order. */
    val loaded: List<Long> get() = requests.mapNotNull { it.web_view_load?.web_view_id }
}

/** How long a test waits for the core to say something. */
private const val PATIENCE_MS = 10_000L

class NativeCorePreviewTest {
    /** Stands in for the main thread: the one thread host requests are answered on. */
    private val hostThread = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
    private val collecting = CoroutineScope(Dispatchers.Default)
    private val cores = ArrayList<NativeCore>()

    private val inbox = "https://mail.example.com/inbox"
    private val order = "https://shop.example.net/order"

    @After
    fun stopEverything() {
        cores.forEach { it.stop() }
        collecting.cancel()
        hostThread.close()
    }

    private fun start(host: HostServices): NativeCore {
        val config =
            CoreConfig(
                platform = Platform.PLATFORM_ANDROID,
                locale = "en-GB",
                test_mode = TestMode.TEST_MODE_FAKE,
                app_version = "0.0.0-test",
                engines = listOf(EngineInfo(kind = EngineKind.ENGINE_KIND_CHROMIUM, version = "test")),
            )
        return NativeCore.start(config, host, hostThread).also { cores.add(it) }
    }

    private suspend fun waitUntil(done: () -> Boolean) {
        withTimeout(PATIENCE_MS) { while (!done()) delay(5) }
    }

    /** A window, watched: every snapshot of it, kept. */
    private class Window(val id: Long, val tab: Long, val snapshots: CopyOnWriteArrayList<WindowSnapshot>) {
        val last: WindowSnapshot? get() = snapshots.lastOrNull()
    }

    /** A window whose tab is at a page of mail.example.com, kept as a Site; and its web view. */
    private suspend fun aSite(core: NativeCore, host: PreviewHost): Pair<Window, Long> {
        val opened = checkNotNull(core.request(Request(open_window = OpenWindow())).window_opened) { "expected WindowOpened" }
        val snapshots = CopyOnWriteArrayList<WindowSnapshot>()
        collecting.launch { core.events.collect { event -> event.snapshot?.window?.takeIf { it.window_id == opened.window_id }?.let(snapshots::add) } }
        checkNotNull(core.request(Request(subscribe = Subscribe(window = WindowTopic(window_id = opened.window_id)))).subscribed)
        core.request(Request(submit_address = SubmitAddress(tab_id = opened.tab_id, text = inbox)))
        val site = host.made.first()
        core.report(EngineEvent(web_view_id = site, navigation_committed = NavigationCommitted(url = inbox)))
        core.request(Request(keep_tab = KeepTab(tab_id = opened.tab_id)))
        return Window(opened.window_id, opened.tab_id, snapshots) to site
    }

    /** As Android's adapter says a press it refused for a Preview: asked for, and then refused. */
    private fun pressed(core: NativeCore, site: Long, link: String) {
        core.report(EngineEvent(web_view_id = site, preview_requested = PreviewRequested(url = link)))
        core.report(EngineEvent(web_view_id = site, navigation_failed = NavigationFailed(code = "net.cancelled", url = link, refused = true)))
    }

    @Test
    fun theQuestionIsAskedOfTheNavigationAsTheAdapterSaysIt() =
        runBlocking {
            val host = PreviewHost()
            val core = start(host)
            val (_, site) = aSite(core, host)

            fun asked(url: String, page: String = inbox, of: Long = site, press: Boolean, link: Boolean) = core.preview(url, page, of, press, link)
            // A link pressed to another site goes to a Preview. A form sent by a press, a
            // script's navigation, and a link within the site do not.
            assertEquals(PreviewVerdict.OPEN, asked(order, press = true, link = true))
            assertEquals("a form", PreviewVerdict.NONE, asked(order, press = true, link = false))
            assertEquals("a script", PreviewVerdict.NONE, asked(order, press = false, link = false))
            assertEquals("within the site", PreviewVerdict.NONE, asked("https://mail.example.com/sent", press = true, link = true))

            // The Preview, once the press is said: its page sent back to the Site's site goes
            // back, with no press and no link (a server's doing); sent elsewhere, it does not.
            pressed(core, site, order)
            waitUntil { host.made.size > 1 }
            val preview = host.made[1]
            assertEquals(PreviewVerdict.BACK, asked("https://mail.example.com/signed-in", page = order, of = preview, press = false, link = false))
            assertEquals(PreviewVerdict.NONE, asked("https://news.example.org/", page = order, of = preview, press = true, link = true))

            // A stopped core has nothing to say: the page goes where it is sent.
            core.stop()
            assertEquals(PreviewVerdict.NONE, asked(order, press = true, link = true))
        }

    @Test
    fun aPreviewAskedForIsOverTheSiteAndIsClosedOrKeptAsATab() =
        runBlocking {
            val host = PreviewHost()
            val core = start(host)
            val (window, site) = aSite(core, host)

            // Asked for, and the Site's navigation then said to be refused: the Preview is
            // over the Site, with a web view of its own, which is asked to load the link; once
            // its page has committed, it says the page. The Site is where it was, and the row's
            // one tab.
            pressed(core, site, order)
            waitUntil { window.last?.preview != null && host.made.size > 1 }
            val first = host.made[1]
            waitUntil { first in host.loaded }
            core.report(EngineEvent(web_view_id = first, navigation_committed = NavigationCommitted(url = order)))
            waitUntil { window.last?.preview?.address?.url == order }
            val shown = checkNotNull(window.last)
            assertEquals(first, shown.preview?.web_view_id)
            assertTrue("a tab of the core's own", shown.preview?.tab_id != window.tab)
            assertEquals(window.tab, shown.tab?.tab_id)
            assertEquals(inbox, shown.tab?.address?.url)
            assertEquals(listOf(window.tab), shown.tabs.map { it.tab_id })

            // Closed: gone, with its web view, and the Site is as it was.
            core.request(Request(close_preview = ClosePreview(window_id = window.id)))
            waitUntil { window.last?.preview == null && first in host.destroyed }
            assertEquals(inbox, window.last?.tab?.address?.url)
            assertEquals(listOf(window.tab), window.last?.tabs?.map { it.tab_id })

            // Asked for again, and kept: a tab of the row, in front, with its web view; nothing
            // is loaded again, and nothing is destroyed.
            pressed(core, site, order)
            waitUntil { window.last?.preview != null && host.made.size > 2 }
            val second = host.made[2]
            waitUntil { second in host.loaded }
            core.report(EngineEvent(web_view_id = second, navigation_committed = NavigationCommitted(url = order)))
            waitUntil { window.last?.preview?.address?.url == order }
            val loads = host.loaded.size
            core.request(Request(keep_preview = KeepPreview(window_id = window.id)))
            waitUntil { window.last?.preview == null && window.last?.tabs?.size == 2 }
            val kept = checkNotNull(window.last)
            assertNull(kept.preview)
            assertEquals(second, kept.tab?.web_view_id)
            assertEquals(order, kept.tab?.address?.url)
            assertEquals(window.tab, kept.tabs.first().tab_id)
            assertEquals("nothing loaded again", loads, host.loaded.size)
            assertEquals(listOf(first), host.destroyed)
            assertNotNull(kept.tabs.firstOrNull { it.tab_id == kept.tab?.tab_id })
        }
}
