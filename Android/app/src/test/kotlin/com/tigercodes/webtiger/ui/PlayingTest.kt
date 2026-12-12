// What is playing among the window's tabs (110), on Android: the window's model against a
// scripted core, and the window drawn by Compose on Robolectric's Android. The row at the
// sidebar's foot is what the core says; its button pauses and plays the tab, and its name goes
// to the tab, in its Space; the command bar offers the same. A phone, and the strip, have the
// commands only (D4).
package com.tigercodes.webtiger.ui

import android.content.Context
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertContentDescriptionEquals
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.test.core.app.ApplicationProvider
import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.AddressView
import com.tigercodes.webtiger.core.v1.Layout
import com.tigercodes.webtiger.core.v1.PlayingView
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

/** A window as wide as a tablet's: wide enough for a sidebar beside a page. */
private const val WIDE = "w720dp-h900dp"

/** A window as narrow as a phone's. */
private const val NARROW = "w411dp-h820dp"

@RunWith(RobolectricTestRunner::class)
class PlayingTest {
    @get:Rule val compose = createComposeRule()

    private val words = ApplicationProvider.getApplicationContext<Context>()
    private val core = ScriptedCore(::windowScript)
    private val scope = CoroutineScope(Dispatchers.Unconfined)
    private val session = BrowserSession(core, SystemWebViewEngine(FakePages()), scope)
    private val model = BrowserModel(session)

    @After
    fun end() {
        scope.cancel()
    }

    /** A song in a tab of Space 2, playing, or paused from the window. */
    private fun song(paused: Boolean = false, icon: Long = 0): PlayingView =
        PlayingView(tab = TabSummary(tab_id = 9, title = "A song", host = "music.example.com", icon_id = icon), space_id = 2, paused = paused)

    /** The window as the core says it: tab 2 in front, in Space 1; what is playing, where something is. */
    private fun said(playing: PlayingView? = null, layout: Layout = Layout.LAYOUT_SIDEBAR, private: Boolean = false): WindowSnapshot =
        WindowSnapshot(
            window_id = 1,
            tab = TabView(tab_id = 2, web_view_id = 4, title = "Wiki", address = AddressView(url = "https://example.com/", display = "example.com")),
            tabs = listOf(TabSummary(tab_id = 2, title = "Wiki", host = "example.com")),
            space_id = 1,
            layout = layout,
            playing = playing,
            private_window = private,
        )

    private fun show(snapshot: WindowSnapshot) {
        compose.setContent { WebTigerTheme { BrowserWindow(session, model) } }
        compose.waitForIdle()
        emit(snapshot)
    }

    private fun emit(snapshot: WindowSnapshot) {
        compose.runOnIdle { core.emit(snapshot, subscription = 3) }
        compose.waitForIdle()
    }

    /** What a core was asked of what plays, and of where the window goes, in order. */
    private fun asked(core: ScriptedCore = this.core): List<String> =
        core.requests.mapNotNull { request ->
            request.pause_sound?.let { "pause ${it.tab_id}" }
                ?: request.play_sound?.let { "play ${it.tab_id}" }
                ?: request.switch_space?.let { "space ${it.space_id} in ${it.window_id}" }
                ?: request.activate_tab?.let { "tab ${it.tab_id}" }
        }

    @Test @Config(qualifiers = WIDE)
    fun theRowIsAtTheSidebarsFootWhileTheCoreSaysSomethingPlays() {
        show(said())
        compose.onAllNodesWithTag("playing").assertCountEquals(0)

        emit(said(song()))
        compose.onNodeWithTag("playing-go").assertTextEquals("A song")
        val going = compose.onNodeWithTag("playing-go").fetchSemanticsNode().config.getOrNull(SemanticsActions.OnClick)
        assertEquals("what pressing the name does, said", words.getString(R.string.playing_go), going?.label)
        compose.onNodeWithTag("playing-button").assertContentDescriptionEquals(words.getString(R.string.playing_pause))
        compose.onAllNodesWithTag("playing-mark", useUnmergedTree = true).assertCountEquals(1)

        emit(said(song(paused = true)))
        compose.onNodeWithTag("playing-button").assertContentDescriptionEquals(words.getString(R.string.playing_play))

        emit(said())
        compose.onAllNodesWithTag("playing").assertCountEquals(0)
    }

    @Test @Config(qualifiers = WIDE)
    fun itsButtonPausesAndPlaysAndItsNameGoesToTheTabInItsSpace() {
        show(said(song()))
        compose.onNodeWithTag("playing-button").performClick()
        assertEquals(listOf("pause 9"), asked())

        emit(said(song(paused = true)))
        compose.onNodeWithTag("playing-button").performClick()
        assertEquals(listOf("pause 9", "play 9"), asked())

        compose.onNodeWithTag("playing-go").performClick()
        assertEquals("its Space first, then the tab", listOf("pause 9", "play 9", "space 2 in 1", "tab 9"), asked())
    }

    @Test @Config(qualifiers = WIDE)
    fun aPrivateWindowHasNoSpaceToSwitchAndGoesToTheTab() {
        show(said(song(), private = true))
        compose.onNodeWithTag("playing-go").performClick()
        assertEquals(listOf("tab 9"), asked())
    }

    @Test @Config(qualifiers = WIDE)
    fun aWindowWithTheStripHasNoRow() {
        show(said(song(), layout = Layout.LAYOUT_STRIP))
        compose.onAllNodesWithTag("playing").assertCountEquals(0)
    }

    @Test @Config(qualifiers = NARROW)
    fun aPhoneHasNoRow() {
        show(said(song()))
        compose.onAllNodesWithTag("playing").assertCountEquals(0)
    }

    @Test
    fun theCommandBarPausesWhatPlaysAndPlaysWhatWasPaused() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = BrowserModel(unconfinedSession(core)).also { it.open() }
            fun offered(): List<String> = model.barCommands().map { it.name }.filter { it.startsWith("playing.") }

            core.emit(said(), subscription = 3)
            assertEquals("nothing plays", emptyList<String>(), offered())

            core.emit(said(song()), subscription = 3)
            assertEquals(listOf("playing.pause"), offered())
            val pause = model.barCommands().single { it.name == "playing.pause" }
            assertEquals(R.string.playing_command_pause, pause.words)
            pause.action()
            assertEquals(listOf("pause 9"), asked(core))

            core.emit(said(song(paused = true)), subscription = 3)
            assertEquals(listOf("playing.resume"), offered())
            val resume = model.barCommands().single { it.name == "playing.resume" }
            assertEquals(R.string.playing_command_resume, resume.words)
            resume.action()
            assertEquals(listOf("pause 9", "play 9"), asked(core))
        }

    @Test
    fun theIconOfATabOfAnotherSpaceIsAskedForAndNothingIsAskedWhileNothingPlays() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = BrowserModel(unconfinedSession(core)).also { it.open() }
            core.emit(said(), subscription = 3)
            assertNull(model.playing)
            model.pausePlaying()
            model.playPlaying()
            model.goToPlaying()
            assertEquals("with nothing playing, nothing is sent", emptyList<String>(), asked(core))

            // The tab that plays is in no row the window shows: its icon is asked for all the same.
            core.emit(said(song(icon = 7)), subscription = 3)
            assertTrue(core.requests.any { request -> request.query_icons?.icon_ids?.contains(7L) == true })
        }
}
