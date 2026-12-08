// Sharing the page the window shows (106), against a scripted core: Share… can be chosen where the
// core says what the page would be shared as, and hands over what it said, as it said it: to the
// system's share sheet where the session has a way to it, and otherwise, as in fake mode and in
// every session a test makes, to the session's own clipboard. The core is asked nothing. The
// command bar offers it above Print….
package com.tigercodes.webtiger.ui

import android.content.Intent
import androidx.core.content.IntentCompat
import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.ShareView
import com.tigercodes.webtiger.core.v1.TabView
import com.tigercodes.webtiger.core.v1.WindowSnapshot
import com.tigercodes.webtiger.webview.FakePages
import com.tigercodes.webtiger.webview.SystemWebViewEngine
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

@RunWith(RobolectricTestRunner::class)
class ShareModelTest {
    private val clean = "https://shop.example.org/item?id=42&colour=sea%20green"

    /** A session over `core` whose coroutines run at once, with a way to the system's share sheet where one is given. */
    @OptIn(ExperimentalCoroutinesApi::class)
    private fun TestScope.session(core: ScriptedCore, sharer: AppSharer? = null): BrowserSession =
        BrowserSession(
            core,
            SystemWebViewEngine(FakePages()),
            CoroutineScope(backgroundScope.coroutineContext + UnconfinedTestDispatcher(testScheduler)),
            sharer = sharer,
        )

    /** The window with tab 2 in front: what its page would be shared as, where the core says, and whether it may be printed. */
    private fun window(share: ShareView? = null, printable: Boolean = false): WindowSnapshot =
        WindowSnapshot(
            window_id = 1,
            tab = TabView(tab_id = 2, web_view_id = 5, title = "Sea green"),
            share = share,
            printable = printable,
        )

    @Test
    fun withNoWayToTheSystemsSheetThePageGoesToTheSessionsOwnClipboard() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val session = session(core)
            val model = BrowserModel(session).also { it.open() }
            val clipboard = session.clipboard as MemoryClipboard
            core.emit(window(), subscription = 3)
            assertFalse("a page the core says nothing of: an empty tab's, or one on its way", model.canShare)
            model.shareThePage()
            assertNull("nothing is shared", clipboard.copied)

            core.emit(window(ShareView(url = clean, title = "Sea green")), subscription = 3)
            assertTrue(model.canShare)
            val asked = core.requests.size
            model.shareThePage()
            assertEquals("the address, as the core said it", clean, clipboard.copied)
            assertEquals("and the core was asked nothing", asked, core.requests.size)
        }

    @Test
    fun withAWayToTheSystemsSheetTheAddressAndTheTitleGoThere() =
        runTest {
            val started = ArrayList<Intent>()
            val sharer = AppSharer().apply { starter = { started += it } }
            val core = ScriptedCore(::windowScript)
            val session = session(core, sharer)
            val model = BrowserModel(session).also { it.open() }
            core.emit(window(ShareView(url = clean, title = "Sea green")), subscription = 3)
            model.shareThePage()

            val chooser = started.single()
            assertEquals(Intent.ACTION_CHOOSER, chooser.action)
            val send = checkNotNull(IntentCompat.getParcelableExtra(chooser, Intent.EXTRA_INTENT, Intent::class.java))
            assertEquals(Intent.ACTION_SEND, send.action)
            assertEquals("text/plain", send.type)
            assertEquals(clean, send.getStringExtra(Intent.EXTRA_TEXT))
            assertEquals("the title, as a subject", "Sea green", send.getStringExtra(Intent.EXTRA_SUBJECT))
            assertEquals("and at the head of the sheet", "Sea green", send.getStringExtra(Intent.EXTRA_TITLE))
            assertNull("the clipboard is not touched", (session.clipboard as MemoryClipboard).copied)
        }

    @Test
    fun aWayToTheSheetWithNoWindowStartsNothing() {
        assertFalse("no window to start it from", AppSharer().share(clean, "Sea green"))
    }

    @Test
    fun theCommandBarOffersShareAbovePrintWhereThereIsSomethingToShare() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val session = session(core)
            val model = BrowserModel(session).also { it.open() }
            fun offered(): List<String> = model.barCommands().map { it.name }.filter { it.startsWith("page.") && it != "page.find" && it != "page.zoom" }
            core.emit(window(printable = true), subscription = 3)
            assertEquals("not where there is nothing to share", listOf("page.print"), offered())

            core.emit(window(ShareView(url = clean, title = "Sea green"), printable = true), subscription = 3)
            assertEquals(listOf("page.share", "page.print"), offered())
            val share = model.barCommands().single { it.name == "page.share" }
            assertEquals(R.string.share_page, share.words)
            share.action()
            assertEquals(clean, (session.clipboard as MemoryClipboard).copied)
        }
}
