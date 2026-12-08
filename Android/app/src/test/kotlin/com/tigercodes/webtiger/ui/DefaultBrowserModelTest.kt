// The default browser (109) in the window, against a scripted core: the first run's question is
// over the window where the core says to ask, once where searches go is answered; Make Default
// tells the core, and only once it has said yes asks the system, by the question's way or the
// command's; Not Now tells the core and asks the system nothing; the command is offered only
// while the core says; the session says what the system says, and again once it was asked. The
// system is a stand-in here, as in fake mode; the system's browser role is read through
// Robolectric's.
package com.tigercodes.webtiger.ui

import android.app.role.RoleManager
import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.os.Process
import android.provider.Settings
import androidx.test.core.app.ApplicationProvider
import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.DefaultBrowserState
import com.tigercodes.webtiger.core.v1.DefaultBrowserView
import com.tigercodes.webtiger.core.v1.Error
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.core.v1.Response
import com.tigercodes.webtiger.core.v1.SearchSettings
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
import org.robolectric.shadow.api.Shadow
import org.robolectric.shadows.ShadowRoleManager

private val NOT_DEFAULT = DefaultBrowserState.DEFAULT_BROWSER_STATE_NOT_DEFAULT
private val IS_DEFAULT = DefaultBrowserState.DEFAULT_BROWSER_STATE_IS_DEFAULT
private val UNAVAILABLE = DefaultBrowserState.DEFAULT_BROWSER_STATE_UNAVAILABLE

@RunWith(RobolectricTestRunner::class)
class DefaultBrowserModelTest {
    /** What a core says at a first run where WebTiger is not the default and may ask; and after the question is answered. */
    private val asked = DefaultBrowserView(ask = true, offer = true)
    private val offered = DefaultBrowserView(ask = false, offer = true)

    /** Whether the scripted core says that somebody chose where searches go (020). */
    private var searchChosen = true

    /** A core that says yes to Make Default, or refuses it by `refusal`; and says where searches go. */
    private fun core(refusal: String? = null): ScriptedCore =
        ScriptedCore { request ->
            when {
                request.make_default_browser != null && refusal != null -> Response(error = Error(code = refusal))
                request.query_search != null -> Response(search_settings = SearchSettings(chosen_id = "duckduckgo", chosen = searchChosen))
                else -> windowScript(request)
            }
        }

    /** A session over `core` whose coroutines run at once, with `system` for the system's default browser. */
    @OptIn(ExperimentalCoroutinesApi::class)
    private fun TestScope.session(core: ScriptedCore, system: SystemBrowser): BrowserSession =
        BrowserSession(
            core,
            SystemWebViewEngine(FakePages()),
            CoroutineScope(backgroundScope.coroutineContext + UnconfinedTestDispatcher(testScheduler)),
            systemBrowser = system,
        )

    private fun window(view: DefaultBrowserView?): WindowSnapshot = WindowSnapshot(window_id = 1, tab = TabView(tab_id = 2), default_browser = view)

    /** What the core was told of the default browser, in order. */
    private fun told(core: ScriptedCore): List<String> =
        core.requests.mapNotNull { request ->
            request.say_default_browser?.let { said ->
                when (said.state) {
                    IS_DEFAULT -> "said default"
                    NOT_DEFAULT -> "said not"
                    UNAVAILABLE -> "said unavailable"
                    else -> "said nothing"
                }
            }
                ?: request.make_default_browser?.let { "make" }
                ?: request.decline_default_browser?.let { "decline" }
        }

    @Test
    fun theQuestionIsOverTheWindowWhereTheCoreSaysAndOnlyOnceWhereSearchesGoIsAnswered() =
        runTest {
            searchChosen = false
            val core = core()
            val model = BrowserModel(session(core, StandInBrowser(NOT_DEFAULT))).also { it.open() }
            core.emit(window(null), subscription = 3)
            assertFalse("the core says nothing", model.asksDefaultBrowser)
            core.emit(window(offered), subscription = 3)
            assertFalse("the core offers the command, and does not ask", model.asksDefaultBrowser)

            core.emit(window(asked), subscription = 3)
            assertTrue(model.asksWhereSearchesGo)
            assertFalse("the first run's questions come one at a time, where searches go first", model.asksDefaultBrowser)
            searchChosen = true
            model.chooseSearchEngine("duckduckgo")
            assertFalse(model.asksWhereSearchesGo)
            assertTrue(model.asksDefaultBrowser)
            // Answered in another window: the core goes on offering the command, and asks no more.
            core.emit(window(offered), subscription = 3)
            assertFalse("offered is not asked", model.asksDefaultBrowser)
            assertEquals("nothing was told of it by being shown", emptyList<String>(), told(core))
        }

    @Test
    fun makeDefaultTellsTheCoreAndOnceItSaysYesAsksTheSystemByTheQuestionsWay() =
        runTest {
            val core = core()
            val system = StandInBrowser(NOT_DEFAULT)
            val model = BrowserModel(session(core, system)).also { it.open() }
            core.emit(window(asked), subscription = 3)
            assertTrue(model.asksDefaultBrowser)

            model.makeDefaultBrowser(DefaultBrowserWay.QUESTION)
            assertFalse("answered: the question goes before the core takes the answer down", model.asksDefaultBrowser)
            assertEquals(listOf(DefaultBrowserWay.QUESTION), system.asked)
            // The stand-in answers yes at once, as the system does once its question closes and
            // the window is in front again: what it says then is said.
            assertEquals(listOf("make", "said default"), told(core))
        }

    @Test
    fun aMakeDefaultTheCoreRefusesAsksTheSystemNothing() =
        runTest {
            for (refusal in listOf("default_browser.already", "default_browser.unavailable")) {
                val core = core(refusal)
                val system = StandInBrowser(NOT_DEFAULT)
                val model = BrowserModel(session(core, system)).also { it.open() }
                core.emit(window(asked), subscription = 3)
                model.makeDefaultBrowser(DefaultBrowserWay.QUESTION)
                assertEquals(refusal, emptyList<DefaultBrowserWay>(), system.asked)
                assertEquals(refusal, listOf("make"), told(core))
                assertEquals("$refusal: the system's own word is left as it was", NOT_DEFAULT, system.says)
            }
        }

    @Test
    fun notNowTellsTheCoreAndAsksTheSystemNothingAndTheCommandStays() =
        runTest {
            val core = core()
            val system = StandInBrowser(NOT_DEFAULT)
            val model = BrowserModel(session(core, system)).also { it.open() }
            core.emit(window(asked), subscription = 3)

            model.declineDefaultBrowser()
            assertFalse(model.asksDefaultBrowser)
            assertEquals(listOf("decline"), told(core))
            assertEquals(emptyList<DefaultBrowserWay>(), system.asked)
            // The core takes the answer down, and goes on offering the command.
            core.emit(window(offered), subscription = 3)
            assertFalse(model.asksDefaultBrowser)
            assertTrue(model.offersDefaultBrowser)
        }

    @Test
    fun theCommandIsOfferedAfterLinkRulesOnlyWhileTheCoreSaysAndAsksTheSystemBySettings() =
        runTest {
            val core = core()
            val system = StandInBrowser(NOT_DEFAULT)
            val model = BrowserModel(session(core, system)).also { it.open() }
            fun offeredNow(): Boolean = model.barCommands().any { it.name == "default_browser.make" }
            core.emit(window(null), subscription = 3)
            assertFalse(model.offersDefaultBrowser)
            assertFalse("not where the core does not say", offeredNow())

            core.emit(window(offered), subscription = 3)
            val names = model.barCommands().map { it.name }
            assertEquals("after where a link from another app opens", names.indexOf("links.rules") + 1, names.indexOf("default_browser.make"))
            val command = model.barCommands().single { it.name == "default_browser.make" }
            assertEquals(R.string.default_browser_command, command.words)

            command.action()
            assertEquals("the system's settings of default apps (D4)", listOf(DefaultBrowserWay.SETTINGS), system.asked)
            assertEquals(listOf("make", "said default"), told(core))
            // The core, told that WebTiger is the default now, says nothing more of it.
            core.emit(window(null), subscription = 3)
            assertFalse(offeredNow())
        }

    @Test
    fun theSessionSaysWhatTheSystemSays() =
        runTest {
            val core = core()
            val system = StandInBrowser(NOT_DEFAULT)
            val session = session(core, system)
            session.sayDefaultBrowser()
            system.says = UNAVAILABLE
            session.sayDefaultBrowser()
            system.says = IS_DEFAULT
            session.sayDefaultBrowser()
            assertEquals(listOf("said not", "said unavailable", "said default"), told(core))
        }

    @Test
    fun aSystemThatStartsNothingIsNotSaidAgain() =
        runTest {
            val core = core()
            val session = session(core, AppDefaultBrowser(ApplicationProvider.getApplicationContext()))
            session.askToBeDefaultBrowser(DefaultBrowserWay.SETTINGS)
            assertEquals("no window to start the system's screen from: nothing changed to say", emptyList<String>(), told(core))
        }

    @Test
    fun theSystemsBrowserRoleSaysWhetherWebTigerIsTheDefaultAndWhetherItMayAsk() {
        val context: Context = ApplicationProvider.getApplicationContext()
        val roles = Shadow.extract<ShadowRoleManager>(context.getSystemService(RoleManager::class.java))
        val system = AppDefaultBrowser(context)
        assertEquals("a system with no browser role", UNAVAILABLE, system.state())
        roles.addAvailableRole(RoleManager.ROLE_BROWSER)
        assertEquals(NOT_DEFAULT, system.state())
        roles.addHeldRole(RoleManager.ROLE_BROWSER)
        assertEquals(IS_DEFAULT, system.state())
        // Another browser takes the role: WebTiger is not the default again, and may ask.
        ShadowRoleManager.addRoleHolder(RoleManager.ROLE_BROWSER, "com.example.browser", Process.myUserHandle())
        roles.removeHeldRole(RoleManager.ROLE_BROWSER)
        assertEquals(NOT_DEFAULT, system.state())
    }

    @Test
    fun theSystemsBrowserRoleIsAskedForFromTheWindowByTheQuestionAndBySettings() {
        val context: Context = ApplicationProvider.getApplicationContext()
        val system = AppDefaultBrowser(context)
        assertFalse("no window to start it from", system.ask(DefaultBrowserWay.QUESTION))
        assertFalse(system.ask(DefaultBrowserWay.SETTINGS))

        val questions = ArrayList<Intent>()
        val screens = ArrayList<Intent>()
        system.questioner = { questions += it }
        system.starter = { screens += it }
        assertTrue(system.ask(DefaultBrowserWay.QUESTION))
        val question = questions.single()
        assertEquals("the system's own question for a role", "android.app.role.action.REQUEST_ROLE", question.action)
        assertEquals(RoleManager.ROLE_BROWSER, question.getStringExtra("android.intent.extra.ROLE_NAME"))
        assertEquals("and nothing else was started", emptyList<Intent>(), screens)

        assertTrue(system.ask(DefaultBrowserWay.SETTINGS))
        assertEquals(Settings.ACTION_MANAGE_DEFAULT_APPS_SETTINGS, screens.single().action)
        assertEquals(1, questions.size)

        // A device whose system has no such screen: nothing was shown.
        system.starter = { throw ActivityNotFoundException() }
        assertFalse(system.ask(DefaultBrowserWay.SETTINGS))
        system.questioner = { throw ActivityNotFoundException() }
        assertFalse(system.ask(DefaultBrowserWay.QUESTION))
    }

    @Test
    fun fakeModeAndEverySessionATestMakesHaveAStandInAndTheAppStartedForRealTheSystem() =
        runTest {
            val context: Context = ApplicationProvider.getApplicationContext()
            val standIn = BrowserSession.systemBrowser(LaunchOptions(fake = true), context)
            assertTrue(standIn is StandInBrowser)
            assertEquals("the default, unless a suite says otherwise (D5)", IS_DEFAULT, standIn.state())
            assertEquals(NOT_DEFAULT, BrowserSession.systemBrowser(LaunchOptions(fake = true, notDefaultBrowser = true), context).state())
            assertTrue(BrowserSession.systemBrowser(LaunchOptions(), context) is AppDefaultBrowser)
            val made = BrowserSession(ScriptedCore(), SystemWebViewEngine(FakePages()), CoroutineScope(backgroundScope.coroutineContext))
            assertTrue("a session a test makes", made.systemBrowser is StandInBrowser)
            assertEquals(IS_DEFAULT, made.systemBrowser.state())

            // The stand-in answers yes, by either way, and shows nothing.
            val stand = StandInBrowser(NOT_DEFAULT)
            assertTrue(stand.ask(DefaultBrowserWay.SETTINGS))
            assertEquals(IS_DEFAULT, stand.state())
            assertEquals(listOf(DefaultBrowserWay.SETTINGS), stand.asked)
        }

    @Test
    fun aQuestionTheCoreStopsAskingIsGone() =
        runTest {
            val core = core()
            val model = BrowserModel(session(core, StandInBrowser(NOT_DEFAULT))).also { it.open() }
            core.emit(window(asked), subscription = 3)
            assertTrue(model.asksDefaultBrowser)
            // Answered in another window, or WebTiger made the default meanwhile.
            core.emit(window(null), subscription = 3)
            assertFalse(model.asksDefaultBrowser)
            assertNull(model.defaultBrowser)
        }
}
