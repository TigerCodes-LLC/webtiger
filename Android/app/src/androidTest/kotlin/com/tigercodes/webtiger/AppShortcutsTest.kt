// The launcher's shortcuts (103), in the app itself on a device, in fake mode: the real core,
// the window on a real screen, the system's own launcher service, and the system's handling of
// a window that is asked for again by another name. The window is asked by the alias, as the
// launcher asks it; no other app is started, and the launcher is not driven (that is done by
// hand, 103 §8). Nothing is left that the window's closing does not take back: no Space is made,
// and a window a shortcut makes afresh is closed by its test.
package com.tigercodes.webtiger

import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.ShortcutManager
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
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
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
internal class AppShortcutsTest {
    @get:Rule val compose = createEmptyComposeRule()

    private lateinit var scenario: ActivityScenario<MainActivity>
    private val context: Context get() = ApplicationProvider.getApplicationContext()

    /** The process's one site: the app's core starts once, and every window opens on it. */
    private val site get() = AppWindowTest.site

    @Before
    fun launch() {
        InstrumentationRegistry.getInstrumentation().setInTouchMode(true)
        val intent =
            Intent(context, MainActivity::class.java)
                .putExtra(MainActivity.EXTRA_FAKE, true)
                .putExtra(MainActivity.EXTRA_FAKE_START, site.url("/"))
        scenario = ActivityScenario.launch(intent)
    }

    @After
    fun close() {
        scenario.close()
    }

    /** A shortcut is used: the window is asked by the alias, from outside it, as the launcher asks it. */
    private fun used(ask: ShortcutAsk) {
        context.startActivity(Shortcuts.intent(context, ask).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
    }

    private fun count(tag: String): Int = compose.onAllNodesWithTag(tag, useUnmergedTree = true).fetchSemanticsNodes().size

    /**
     * Whether the window says so yet; asked again while it cannot say. Once, just after the window
     * was sent an intent by its own name, the test found no Compose content in the app to ask;
     * and while the window changes, a node it asks of may not be there.
     */
    private fun yet(says: () -> Boolean): Boolean =
        try {
            says()
        } catch (_: IllegalStateException) {
            false
        } catch (_: AssertionError) {
            false
        }

    private fun awaitCount(tag: String, count: Int) {
        try {
            compose.waitUntil(15_000) { yet { count(tag) == count } }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("there were never $count of <$tag>; there are ${runCatching { count(tag) }.getOrNull()}")
        }
    }

    /** What the chip says to a screen reader: the Space the window shows, or that it is private. */
    private fun chip(): String =
        compose
            .onNodeWithTag("space-chip")
            .fetchSemanticsNode()
            .config
            .getOrNull(SemanticsProperties.ContentDescription)
            .orEmpty()
            .joinToString()

    private fun awaitChip(says: String) {
        try {
            compose.waitUntil(15_000) { yet { chip() == says } }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("the chip never said <$says>; it says <${runCatching { chip() }.getOrNull()}>")
        }
    }

    @Test
    fun theLauncherIsGivenANewTabAndAPrivateWindowEachStartingTheAlias() {
        awaitChip("Space: Home")
        val launcher = context.getSystemService(ShortcutManager::class.java)
        compose.waitUntil(15_000) { launcher.dynamicShortcuts.map { it.id }.containsAll(listOf("new-tab", "new-private-window")) }
        val given = launcher.dynamicShortcuts.sortedBy { it.rank }
        // The app's own two first, in the app's words; then Spaces, where the core has more
        // than one (fake mode has one, unless a test that makes Spaces left some), at most two.
        assertEquals(listOf("new-tab", "new-private-window"), given.take(2).map { it.id })
        assertEquals(listOf(context.getString(R.string.tabs_new), context.getString(R.string.private_window)), given.take(2).map { it.shortLabel.toString() })
        assertTrue(given.drop(2).all { Shortcuts.isSpaceKey(it.id) } && given.size <= 4)
        for (shortcut in given) {
            assertEquals(ComponentName(context.packageName, Shortcuts.ALIAS), shortcut.intent?.component)
        }
    }

    @Test
    fun aShortcutForANewTabOpensOneInFrontOfTheWindowThereIs() {
        awaitChip("Space: Home")
        awaitCount("tab", 1)

        used(ShortcutAsk.NewTab)

        awaitCount("tab", 2)
        compose.onAllNodesWithTag("tab")[1].assertIsSelected()
        // A new one each time.
        used(ShortcutAsk.NewTab)
        awaitCount("tab", 3)
        compose.onAllNodesWithTag("tab")[2].assertIsSelected()
    }

    @Test
    fun theWindowHearsAShortcutsAskByTheAliasOnlyAndNotByItsOwnName() {
        awaitChip("Space: Home")
        awaitCount("tab", 1)

        // What another app could send: the window by its own name, with a shortcut's ask.
        context.startActivity(Intent(Shortcuts.ACTION_NEW_TAB).setClass(context, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        context.startActivity(Intent(Shortcuts.ACTION_NEW_PRIVATE_WINDOW).setClass(context, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        // And then by the alias, which only the app and the launcher can start: what the
        // window does for it says that the two before it came, and were heard as nothing.
        used(ShortcutAsk.NewTab)

        awaitCount("tab", 2)
        compose.waitForIdle()
        assertEquals(2, count("tab"))
        // No private window was opened, behind or in front.
        var hasPrivate = true
        scenario.onActivity { activity -> hasPrivate = ViewModelProvider(activity)[WindowHolder::class.java].hasPrivate }
        assertFalse(hasPrivate)
        assertEquals("Space: Home", chip())
    }

    @Test
    fun aShortcutForAPrivateWindowShowsOneAndAShortcutForATabShowsTheOtherWindowAgain() {
        awaitChip("Space: Home")

        used(ShortcutAsk.NewPrivateWindow)
        awaitChip("Private Window")
        // Asked again: the one there is.
        used(ShortcutAsk.NewPrivateWindow)
        awaitChip("Private Window")
        awaitCount("tab", 1)

        // A new tab goes to the other window, which is shown again with it in front; the
        // private one stays open behind it, and goes with the window.
        used(ShortcutAsk.NewTab)
        awaitChip("Space: Home")
        awaitCount("tab", 2)
        compose.onAllNodesWithTag("tab")[1].assertIsSelected()
    }

    @Test
    fun aShortcutForAPrivateWindowThatMakesTheWindowShowsOneWithTheFirstWindowOpenBehindIt() {
        awaitChip("Space: Home")
        // The window is gone, and the shortcut makes it again, as the launcher does when it
        // starts the app by it. (The process and its core go on, as they do between tests.)
        scenario.close()
        used(ShortcutAsk.NewPrivateWindow)

        awaitChip("Private Window")
        val made = resumed()
        try {
            // The first window is open behind it: the core has told it which Space it shows.
            val running = checkNotNull((context as WebTigerApp).session(LaunchOptions(fake = true)).getOrNull()) { "the app has no core" }
            var shows = 0L
            try {
                compose.waitUntil(15_000) {
                    InstrumentationRegistry.getInstrumentation().runOnMainSync { shows = ViewModelProvider(made)[WindowHolder::class.java].model(running).spaceId }
                    shows != 0L
                }
            } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
                throw AssertionError("the first window was never told which Space it shows: it is not open")
            }
            assertEquals("Private Window", chip())
        } finally {
            finish(made)
        }
    }

    /** The window in front, which a shortcut made: no scenario of this test's holds it. */
    private fun resumed(): MainActivity {
        var found: MainActivity? = null
        InstrumentationRegistry.getInstrumentation().runOnMainSync {
            found = ActivityLifecycleMonitorRegistry.getInstance().getActivitiesInStage(Stage.RESUMED).filterIsInstance<MainActivity>().singleOrNull()
        }
        return checkNotNull(found) { "no window of the app's is in front" }
    }

    /** Closes a window a shortcut made, with both its windows of the core's, and waits until it is gone. */
    private fun finish(window: MainActivity) {
        InstrumentationRegistry.getInstrumentation().runOnMainSync { window.finish() }
        compose.waitUntil(15_000) { window.isDestroyed }
    }

    @Test
    fun aShortcutOfASpaceThatIsGoneOpensTheListOfSpacesSayingSo() {
        awaitChip("Space: Home")

        // A number no Space of fake mode's has.
        used(ShortcutAsk.ShowSpace(999_999))

        awaitCount("space-gone", 1)
        compose.onNodeWithTag("space-gone").assertTextEquals(context.getString(R.string.error_space_unknown))
        // The list is open over the window, which shows the Space it showed.
        awaitCount("spaces", 1)
        assertEquals("Space: Home", chip())
    }
}
