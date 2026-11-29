// Going on in the clear (075), drawn against a scripted core: what the failed page says and
// offers when the core offers the address in the clear, the request the one press sends, and
// that nothing is offered or asked where the core offers nothing.
package com.tigercodes.webtiger.ui

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.LoadState
import com.tigercodes.webtiger.core.v1.NavigationCommand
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

@RunWith(RobolectricTestRunner::class)
class InTheClearTest {
    @get:Rule val compose = createComposeRule()

    private val core = ScriptedCore(::windowScript)
    private val scope = CoroutineScope(Dispatchers.Unconfined)
    private val session = BrowserSession(core, SystemWebViewEngine(FakePages()), scope)
    private val model = BrowserModel(session)

    @After
    fun end() {
        scope.cancel()
    }

    private fun show() {
        compose.setContent { WebTigerTheme { BrowserWindow(session, model) } }
        compose.waitForIdle()
    }

    /** The core says of the tab in front: a state, a failure's code, and the host it offers in the clear ("" for none). */
    private fun says(
        offers: String = "old.example.com",
        code: String = "net.https_unavailable",
        state: LoadState = LoadState.LOAD_STATE_FAILED,
        tab: Long = 2,
    ) {
        compose.runOnIdle {
            core.emit(
                snapshot(url = "https://old.example.com/", display = "old.example.com", state = state, webView = 4) {
                    it.copy(tab_id = tab, error_code = if (state == LoadState.LOAD_STATE_FAILED) code else "", plain_fallback_host = offers)
                },
                subscription = 3,
            )
        }
        compose.waitForIdle()
    }

    /** The tabs the core was asked to go on in the clear in, in order. */
    private fun goneOn(): List<Long> = core.requests.mapNotNull { it.load_in_the_clear?.tab_id }

    private fun exists(tag: String): Boolean = compose.onAllNodesWithTag(tag).fetchSemanticsNodes().isNotEmpty()

    @Test
    fun thePageSaysTheSiteHasNoSecureConnectionAndOnePressAsksTheCore() {
        show()
        says()

        // What is wrong, with the way to try again; and under it what going on means, of
        // which site, and the one button that goes on, which says that it is not secure.
        compose.onNodeWithTag("failed-words").assertTextEquals("This site doesn’t offer a secure connection.")
        compose.onNodeWithTag("retry").assertIsDisplayed()
        compose
            .onNodeWithTag("in-the-clear-words")
            .assertTextEquals("If you go on, what you send to old.example.com and what it shows you can be read or changed by others on the network.")
        compose.onNodeWithTag("in-the-clear-go-on").assertTextEquals("Go On to old.example.com (Not Secure)")
        // It is no certificate's warning, and nothing was asked by offering.
        assertFalse(exists("certificate-advanced"))
        assertFalse(exists("certificate-go-on"))
        assertTrue(model.canGoOnInTheClear)
        assertEquals(emptyList<Long>(), goneOn())

        compose.onNodeWithTag("in-the-clear-go-on").performScrollTo().performClick()
        compose.waitForIdle()

        // The core is asked, for the tab in front, once; what comes of it is the core's.
        assertEquals(listOf(2L), goneOn())

        // Another tab in front that offers: its host, and the core is asked for that one.
        says(offers = "shop.example.org", tab = 7)
        compose.onNodeWithTag("in-the-clear-go-on").assertTextEquals("Go On to shop.example.org (Not Secure)")
        compose.onNodeWithTag("in-the-clear-go-on").performScrollTo().performClick()
        compose.waitForIdle()
        assertEquals(listOf(2L, 7L), goneOn())
    }

    @Test
    fun whereTheCoreOffersNothingNothingIsOfferedAndNothingAsked() {
        show()
        // A failure with nothing offered, of the same code and of others; and a tab that is
        // loading, or has its page, whatever host a core were to name with it.
        says(offers = "")
        compose.onNodeWithTag("failed-page").assertIsDisplayed()
        assertFalse(exists("in-the-clear"))
        says(offers = "", code = "net.connect")
        assertFalse(exists("in-the-clear"))
        says(offers = "", code = "net.tls.untrusted")
        assertFalse(exists("in-the-clear"))
        says(state = LoadState.LOAD_STATE_LOADING)
        assertFalse(exists("in-the-clear"))
        assertFalse(model.canGoOnInTheClear)
        says(state = LoadState.LOAD_STATE_IDLE)
        assertFalse(exists("in-the-clear"))
        assertFalse(model.canGoOnInTheClear)

        // And the model asks the core nothing, whoever calls it.
        compose.runOnIdle { model.goOnInTheClear() }
        assertEquals(emptyList<Long>(), goneOn())
    }

    @Test
    fun tryingAgainIsTheCoresToDo() {
        show()
        says()

        compose.onNodeWithTag("retry").performClick()
        compose.waitForIdle()

        // The core is told to load the tab again, and what that means for a tab that offers
        // is the core's to know (the secure address first, once more); nothing went on.
        assertEquals(
            listOf(NavigationCommand.NAVIGATION_COMMAND_RELOAD),
            core.requests.mapNotNull { it.tab_command?.command },
        )
        assertEquals(emptyList<Long>(), goneOn())
    }
}
