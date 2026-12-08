// The first run's question of the default browser (109 §3.3), drawn in a window against a scripted
// core: it is over the window once where searches go is answered, where the core says to ask;
// Make Default has the system asked by its own question, once the core has said yes; Not Now and
// the system's Back leave the system as it is. Each closes it. The system is a stand-in.
package com.tigercodes.webtiger.ui

import androidx.activity.ComponentActivity
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.Ack
import com.tigercodes.webtiger.core.v1.DefaultBrowserState
import com.tigercodes.webtiger.core.v1.DefaultBrowserView
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.core.v1.Response
import com.tigercodes.webtiger.core.v1.SearchEngine
import com.tigercodes.webtiger.core.v1.SearchSettings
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
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

@RunWith(RobolectricTestRunner::class)
class DefaultBrowserQuestionTest {
    @get:Rule val compose = createAndroidComposeRule<ComponentActivity>()

    private val scope = CoroutineScope(Dispatchers.Unconfined)

    /** Whether the scripted core says that somebody chose where searches go (020). */
    private var searchChosen = true
    private val core = ScriptedCore(::script)
    private val system = StandInBrowser(DefaultBrowserState.DEFAULT_BROWSER_STATE_NOT_DEFAULT)

    private fun script(request: Request): Response =
        when {
            request.query_search != null ->
                Response(
                    search_settings =
                        SearchSettings(engines = listOf(SearchEngine(id = "duckduckgo", name = "DuckDuckGo", host = "duckduckgo.com")), chosen_id = "duckduckgo", chosen = searchChosen),
                )
            request.choose_search_engine != null -> Response(ack = Ack()).also { searchChosen = true }
            else -> windowScript(request)
        }

    @After
    fun end() {
        scope.cancel()
    }

    /** A window whose core says to ask, at a first run where WebTiger is not the default and may ask. */
    private fun aWindow() {
        val session = BrowserSession(core, SystemWebViewEngine(FakePages()), scope, systemBrowser = system)
        compose.setContent { WebTigerTheme { BrowserWindow(session, BrowserModel(session)) } }
        compose.waitForIdle()
        core.emit(WindowSnapshot(window_id = 1, tab = TabView(tab_id = 2), default_browser = DefaultBrowserView(ask = true, offer = true)), subscription = 3)
        compose.waitForIdle()
    }

    private fun questions(): Int = compose.onAllNodesWithTag("default-browser-question").fetchSemanticsNodes().size

    /** What the core was told of the default browser, in order. */
    private fun told(): List<String> =
        core.requests.mapNotNull { request ->
            request.say_default_browser?.let { "said ${it.state.name.removePrefix("DEFAULT_BROWSER_STATE_").lowercase()}" }
                ?: request.make_default_browser?.let { "make" }
                ?: request.decline_default_browser?.let { "decline" }
        }

    @Test
    fun atAFirstRunItFollowsWhereSearchesGoAndMakeDefaultHasTheSystemAskItsOwnQuestion() {
        searchChosen = false
        aWindow()
        assertEquals("where searches go is asked first", 1, compose.onAllNodesWithTag("search-engines").fetchSemanticsNodes().size)
        assertEquals(0, questions())

        compose.onNodeWithTag("search-keep").performClick()
        compose.waitForIdle()
        assertEquals(1, questions())
        compose.onNodeWithText("Make WebTiger your default browser?").assertExists()
        compose.onNodeWithTag("default-browser-make").assertTextEquals("Make Default")
        compose.onNodeWithTag("default-browser-not-now").assertTextEquals("Not Now")

        compose.onNodeWithTag("default-browser-make").performClick()
        compose.waitForIdle()
        assertEquals(0, questions())
        assertEquals(listOf("make", "said is_default"), told())
        assertEquals("the system's own question for its role", listOf(DefaultBrowserWay.QUESTION), system.asked)
    }

    @Test
    fun notNowClosesItAndLeavesTheSystemAsItIs() {
        aWindow()
        assertEquals(1, questions())

        compose.onNodeWithTag("default-browser-not-now").performClick()
        compose.waitForIdle()
        assertEquals(0, questions())
        assertEquals(listOf("decline"), told())
        assertEquals(emptyList<DefaultBrowserWay>(), system.asked)
    }

    @Test
    fun theSystemsBackIsNotNow() {
        aWindow()
        assertEquals(1, questions())

        compose.runOnIdle { compose.activity.onBackPressedDispatcher.onBackPressed() }
        compose.waitForIdle()
        assertEquals(0, questions())
        assertEquals(listOf("decline"), told())
        assertEquals(emptyList<DefaultBrowserWay>(), system.asked)
    }
}
