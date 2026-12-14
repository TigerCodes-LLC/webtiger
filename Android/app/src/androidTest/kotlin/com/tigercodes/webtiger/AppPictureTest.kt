// Picture in picture as the app is left (111 §3.5), on a device, in fake mode: the real core, the
// real WebView and the system's own picture in picture. The test site's film is played and put
// full screen, as a person's two presses do; the system's Home, pressed as a person presses it,
// has the system put the window in its small window, the film playing there and the page full
// screen still, whether the system was told beforehand (Android 12 and later) or the window asks
// as it is left (Android 10 and 11, fake mode's knob); started again, as its icon starts it, the
// window is out of it, the page full screen still. A film full screen that does not play is not
// taken there. A start of the window's own, of something over it in a task of its own, is not a
// leaving, either way; and Home after it is. The system's small window closed, as accessibility
// closes it, pauses the sound of the tab whose page it showed (D10), and the core no longer says
// the tab plays: paused, or playing nothing where the page's word from before the pause reached
// it after (111 §8); and the page is full screen still. Brought back from the system's window,
// as accessibility asks, nothing is paused, nor when the app is left afterwards with no picture
// in picture. Home shows the device's home screen, and the system's small window over it: on the
// emulator's screen.
package com.tigercodes.webtiger

import android.accessibilityservice.AccessibilityService
import android.accessibilityservice.AccessibilityServiceInfo
import android.content.Context
import android.content.Intent
import android.view.View
import android.view.ViewGroup
import android.view.accessibility.AccessibilityNodeInfo
import android.webkit.WebView
import androidx.activity.ComponentActivity
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performImeAction
import androidx.compose.ui.test.performTextReplacement
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.ViewModelProvider
import androidx.test.core.app.ActivityScenario
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import androidx.test.runner.lifecycle.ActivityLifecycleMonitorRegistry
import androidx.test.runner.lifecycle.Stage
import com.tigercodes.webtiger.ui.LaunchOptions
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
internal class AppPictureTest {
    @get:Rule val compose = createEmptyComposeRule()

    private lateinit var scenario: ActivityScenario<MainActivity>
    private val context: Context get() = ApplicationProvider.getApplicationContext()
    private val site get() = AppWindowTest.site
    private val instrumentation get() = InstrumentationRegistry.getInstrumentation()

    /** The window, in fake mode: told beforehand where Android can be, or asking as it is left as on Android 10 and 11. */
    private fun launch(asked: Boolean) {
        instrumentation.setInTouchMode(true)
        val intent =
            Intent(context, MainActivity::class.java)
                .putExtra(MainActivity.EXTRA_FAKE, true)
                // The process's one start address: the app's core starts once, and every window
                // of every test after this one opens on it.
                .putExtra(MainActivity.EXTRA_FAKE_START, site.url("/"))
                .putExtra(MainActivity.EXTRA_FAKE_PICTURE_ASKED, asked)
        scenario = ActivityScenario.launch(intent)
    }

    @After
    fun close() {
        if (!::scenario.isInitialized) return
        // The window in front, out of picture in picture, and its page out of full screen, before
        // it is closed: the test's own activity put over it to close it would otherwise have the
        // system put it in picture in picture again (111 §3.1, trial 5).
        if (inPicture()) settled()
        bringBack()
        if (count("full-screen") > 0) {
            scenario.onActivity { activity -> activity.onBackPressedDispatcher.onBackPressed() }
            awaitCount("full-screen", 0)
        }
        until("the core never said the film was no longer to go there") { !saysOnLeave() }
        // A page that was heard is left: the tab keeps no sound, nor a pause, for the tests after
        // this one, whose core is this one's.
        if (heard) go("/", "Home")
        scenario.close()
    }

    /** The page was played with its sound. */
    private var heard = false

    /** Waits for a condition, asked every tenth of a second: what is asked must not need Compose, which sees no window in picture in picture. */
    private fun until(
        failure: String,
        within: Long = 15_000,
        condition: () -> Boolean,
    ) {
        val end = System.currentTimeMillis() + within
        while (!condition()) {
            if (System.currentTimeMillis() > end) throw AssertionError(failure)
            Thread.sleep(100)
        }
    }

    private fun webViewIn(view: View): WebView? {
        if (view is WebView) return view
        if (view is ViewGroup) {
            for (index in 0 until view.childCount) webViewIn(view.getChildAt(index))?.let { return it }
        }
        return null
    }

    /** The title of the page the window shows; empty when it shows none. */
    private fun pageTitle(): String {
        var title = ""
        scenario.onActivity { activity -> title = webViewIn(activity.window.decorView)?.title.orEmpty() }
        return title
    }

    private fun awaitPage(title: String) = until("the page <$title> never showed; the window shows <${pageTitle()}>") { pageTitle() == title }

    /** The page the window shows, to be touched. */
    private fun page(): WebView {
        var found: WebView? = null
        scenario.onActivity { activity -> found = webViewIn(activity.window.decorView) }
        return found ?: throw AssertionError("the window shows no page")
    }

    /** Sends the tab in front to a page of the test site, and waits for it by its title. */
    private fun go(path: String, title: String) {
        compose.onNodeWithTag("address-field").performClick()
        compose.onNodeWithTag("address-field").performTextReplacement(site.url(path))
        compose.onNodeWithTag("address-field").performImeAction()
        awaitPage(title)
    }

    private fun count(tag: String): Int = compose.onAllNodesWithTag(tag).fetchSemanticsNodes().size

    private fun awaitCount(tag: String, count: Int) {
        try {
            compose.waitUntil(15_000) { count(tag) == count }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("there were never $count of <$tag>; there are ${count(tag)}, and the page says <${pageTitle()}>")
        }
    }

    /** What the page's own script answers, as words. */
    private fun asked(script: String): String = PageTouch.evaluate(page(), "String($script)") ?: "nothing"

    /** What the page heard, in order: the WebView pauses a film and plays it again as it puts it full screen (trial 5). */
    private fun events(): String = asked("document.getElementById('events').textContent")

    /** The film of `/film-full-screen`, played where asked (with its sound where asked), and put full screen: as a person's presses do. */
    private fun aFilmFullScreen(
        play: Boolean,
        heard: Boolean = false,
    ) {
        this.heard = heard
        go(if (heard) "/film-full-screen?heard=yes" else "/film-full-screen", "Ready")
        PageTouch.awaitShown(page())
        if (play) {
            PageTouch.tap(page(), "play")
            awaitPage("Playing")
        }
        PageTouch.tap(page(), "full")
        awaitCount("full-screen", 1)
        until("the page never heard it was full screen; it heard <${events()}>") { events().contains("Event fullscreenchange film") }
        // The core's word reached the window: the page shown is full screen.
        until("the window never had the page full screen") { model().fullScreen != null }
    }

    /** The window the app shows, as the activity holds it. */
    private fun model(): com.tigercodes.webtiger.ui.BrowserModel {
        var shown: com.tigercodes.webtiger.ui.BrowserModel? = null
        scenario.onActivity { activity ->
            val running = checkNotNull((activity.application as WebTigerApp).session(LaunchOptions(fake = true)).getOrNull()) { "the app has no core" }
            shown = ViewModelProvider(activity)[WindowHolder::class.java].shown(running)
        }
        return checkNotNull(shown)
    }

    /** Whether the core says the system is to put the window in picture in picture if it is left now. */
    private fun saysOnLeave(): Boolean = model().pictureOnLeave

    private fun inPicture(): Boolean {
        var there = false
        scenario.onActivity { activity -> there = activity.isInPictureInPictureMode }
        return there
    }

    /**
     * The system's animation into its small window has ended: the events it makes for
     * accessibility have stopped for half a second, or five seconds have gone. A window started
     * again during it came out of it, and its activity was resumed, but was told it was in it
     * still (seen on the emulator, a quarter of a second after Home).
     */
    private fun settled() {
        try {
            instrumentation.uiAutomation.waitForIdle(500, 5_000)
        } catch (_: java.util.concurrent.TimeoutException) {
            // Something of the system's went on moving: the five seconds are enough for the animation.
        }
    }

    /** The system's Home, as a person presses it. */
    private fun home() {
        check(instrumentation.uiAutomation.performGlobalAction(AccessibilityService.GLOBAL_ACTION_HOME)) { "Home was not pressed" }
    }

    /** The app started again, as its icon starts it: the window comes forward, out of the system's small window. */
    private fun bringBack() {
        context.startActivity(Intent(context, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        until("the window never came forward") { scenario.state == Lifecycle.State.RESUMED && !inPicture() && seen() }
    }

    /**
     * Compose sees the window: it finds none of its hierarchies while the activity is in picture
     * in picture, nor, once, just after it was resumed out of it.
     */
    private fun seen(): Boolean =
        try {
            compose.onAllNodesWithTag("address-field").fetchSemanticsNodes()
            true
        } catch (_: IllegalStateException) {
            false
        }

    /** Home with the film playing full screen: the system's small window, the film playing there; and back. */
    private fun leftAndBroughtBack() {
        aFilmFullScreen(play = true)
        until("the core never said the window was to go there") { saysOnLeave() }
        home()
        until("the system never put the window in picture in picture") { inPicture() }
        settled()
        assertEquals("the film plays there", "false", asked("film.paused"))
        assertEquals("and the page is full screen still", "film", asked("document.fullscreenElement ? document.fullscreenElement.id : 'none'"))

        // Started again: out of it, the page full screen still.
        bringBack()
        awaitCount("full-screen", 1)
        assertEquals("false", asked("film.paused"))
    }

    @Test
    fun homeWithAFilmPlayingFullScreenPutsTheWindowInPictureInPictureAndBackItIsFullScreenStill() {
        launch(asked = false)
        leftAndBroughtBack()
    }

    @Test
    fun theWayOfAndroidTenAndElevenPutsItThereToo() {
        launch(asked = true)
        leftAndBroughtBack()
    }

    @Test
    fun aFilmFullScreenThatDoesNotPlayIsNotTakenThere() {
        launch(asked = false)
        aFilmFullScreen(play = false)
        assertFalse("the core does not say so", saysOnLeave())
        home()
        // Left: behind the home screen, and not in picture in picture.
        until("the window was never left") { scenario.state == Lifecycle.State.CREATED }
        assertFalse(inPicture())
    }

    /** The test's own activity, of the app's package, over the window: what is started over it, and goes, with its task. */
    private fun overTheWindow(): ComponentActivity? {
        var over: ComponentActivity? = null
        instrumentation.runOnMainSync {
            over =
                ActivityLifecycleMonitorRegistry
                    .getInstance()
                    .getActivitiesInStage(Stage.RESUMED)
                    .firstOrNull { it.javaClass == ComponentActivity::class.java } as? ComponentActivity
        }
        return over
    }

    /**
     * A start of the window's own, of something over it in a task of its own, as the system's
     * screens are started (the test's own activity stands for them): the window is left behind
     * it, and not put in picture in picture. Then the activity goes, and Home is a leaving.
     */
    private fun aStartOfItsOwnIsNoLeaving() {
        aFilmFullScreen(play = true)
        until("the core never said the window was to go there") { saysOnLeave() }
        scenario.onActivity { activity ->
            activity.ownStart {
                activity.startActivity(
                    Intent(activity, ComponentActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_MULTIPLE_TASK),
                )
            }
        }
        until("the window was never behind what it started") { scenario.state == Lifecycle.State.CREATED }
        assertFalse("not in picture in picture", inPicture())

        // What it started goes: the window is in front again, and Home now is a leaving.
        until("what the window started was never in front") { overTheWindow() != null }
        val over = overTheWindow()
        instrumentation.runOnMainSync { over?.finishAndRemoveTask() }
        until("the window was never in front again") { scenario.state == Lifecycle.State.RESUMED }
        home()
        until("the system never put the window in picture in picture") { inPicture() }
    }

    @Test
    fun aStartOfTheWindowsOwnIsNotALeavingAndHomeAfterItIs() {
        launch(asked = false)
        aStartOfItsOwnIsNoLeaving()
    }

    @Test
    fun norInTheWayOfAndroidTenAndEleven() {
        launch(asked = true)
        aStartOfItsOwnIsNoLeaving()
    }

    /**
     * One of the system's own actions of its small window, asked as accessibility asks it (111
     * §3.1, trial 6): its close, or its way back to the app. What accessibility retrieves is as it
     * was afterwards.
     */
    private fun theSystemsWindow(action: AccessibilityNodeInfo.AccessibilityAction) {
        val automation = instrumentation.uiAutomation
        val flags = automation.serviceInfo.flags
        automation.serviceInfo = automation.serviceInfo.apply { this.flags = flags or AccessibilityServiceInfo.FLAG_RETRIEVE_INTERACTIVE_WINDOWS }
        try {
            until("the system's window never took <${action.id}>") {
                automation.windows.firstOrNull { it.isInPictureInPictureMode }?.root?.performAction(action.id) == true
            }
        } finally {
            automation.serviceInfo = automation.serviceInfo.apply { this.flags = flags }
        }
    }

    /** Home with the film and its sound playing full screen: the system's small window, both playing there. */
    private fun heardAndLeft() {
        aFilmFullScreen(play = true, heard = true)
        until("the core never said the tab played") { model().playing?.paused == false }
        until("the core never said the window was to go there") { saysOnLeave() }
        home()
        until("the system never put the window in picture in picture") { inPicture() }
        settled()
        assertEquals("the sound plays there", "false", asked("tune.paused"))
    }

    @Test
    fun theSystemsWindowClosedPausesTheSoundOfItsTab() {
        launch(asked = false)
        heardAndLeft()
        theSystemsWindow(AccessibilityNodeInfo.AccessibilityAction.ACTION_DISMISS)
        until("the window was never left behind the home screen") { scenario.state == Lifecycle.State.CREATED && !inPicture() }
        until("the page's sound was never paused") { asked("tune.paused") == "true" }
        until("the core said the tab played still") { model().playing?.paused != false }
        assertEquals("the page is full screen still", "film", asked("document.fullscreenElement ? document.fullscreenElement.id : 'none'"))

        // Back in the app: the page full screen, and its sound paused still.
        bringBack()
        awaitCount("full-screen", 1)
        assertEquals("true", asked("tune.paused"))
        assertTrue("the core does not say the tab plays", model().playing?.paused != false)
    }

    @Test
    fun broughtBackFromTheSystemsWindowNothingIsPaused() {
        launch(asked = false)
        heardAndLeft()
        theSystemsWindow(AccessibilityNodeInfo.AccessibilityAction.ACTION_EXPAND)
        until("the window never came forward") { scenario.state == Lifecycle.State.RESUMED && !inPicture() && seen() }
        awaitCount("full-screen", 1)
        assertEquals("the sound plays still", "false", asked("tune.paused"))
        assertEquals("the tab plays still", false, model().playing?.paused)

        // Out of full screen, and the app left: no picture in picture, and nothing paused either.
        scenario.onActivity { activity -> activity.onBackPressedDispatcher.onBackPressed() }
        awaitCount("full-screen", 0)
        until("the core never said the film was no longer to go there") { !saysOnLeave() }
        home()
        until("the window was never left") { scenario.state == Lifecycle.State.CREATED }
        assertFalse(inPicture())
        assertEquals("the sound plays on", "false", asked("tune.paused"))
        assertEquals("the tab plays on", false, model().playing?.paused)
    }
}
