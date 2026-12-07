// The launcher's shortcuts (103): which the launcher is given for the Spaces there are, what the
// window reads of the intent a shortcut starts, what it then asks of the core, and what becomes
// of a shortcut the person pinned. The core here is a script; the launcher is Robolectric's,
// which says here what it was asked to disable, and can be made to take nothing.
package com.tigercodes.webtiger

import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.content.pm.ShortcutInfo
import android.content.pm.ShortcutManager
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.LifecycleRegistry
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.test.core.app.ApplicationProvider
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.Error
import com.tigercodes.webtiger.core.v1.Response
import com.tigercodes.webtiger.core.v1.SpaceSummary
import com.tigercodes.webtiger.core.v1.SpacesPage
import com.tigercodes.webtiger.core.v1.WindowSnapshot
import com.tigercodes.webtiger.ui.BrowserModel
import com.tigercodes.webtiger.ui.BrowserSession
import com.tigercodes.webtiger.ui.unconfinedSession
import com.tigercodes.webtiger.ui.windowScript
import com.tigercodes.webtiger.webview.FakePages
import com.tigercodes.webtiger.webview.SystemWebViewEngine
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.Implementation
import org.robolectric.annotation.Implements
import org.robolectric.shadow.api.Shadow
import org.robolectric.shadows.ShadowShortcutManager

@RunWith(RobolectricTestRunner::class)
@Config(shadows = [TellingShortcutManager::class])
class ShortcutsTest {
    @get:Rule val compose = createComposeRule()

    private val context: Context = ApplicationProvider.getApplicationContext()

    private val words = ShortcutWords(newTab = "New Tab", privateWindow = "Private Window", newPrivateWindow = "New Private Window", home = "Home", spaceGone = "Gone")

    /** Three Spaces in the person's order: the one the app made, unnamed, and two named. */
    private val three = listOf(SpaceSummary(space_id = 1, name = ""), SpaceSummary(space_id = 4, name = "Work"), SpaceSummary(space_id = 7, name = "Play"))

    /** The shortcuts the launcher has been given, by key, in their order. */
    private fun given(): List<String> = context.getSystemService(ShortcutManager::class.java).dynamicShortcuts.sortedBy { it.rank }.map { it.id }

    /** What the shortcut the launcher has been given by this key says. */
    private fun says(key: String): String = context.getSystemService(ShortcutManager::class.java).dynamicShortcuts.single { it.id == key }.shortLabel.toString()

    /** What the core was asked, of the kinds a shortcut asks for. */
    private fun asked(core: ScriptedCore): List<String> =
        core.requests.mapNotNull { request ->
            request.open_tab?.let { "tab in ${it.window_id}" }
                ?: request.switch_space?.let { "space ${it.space_id} in ${it.window_id}" }
                ?: request.open_window?.takeIf { it.private_window }?.let { "private window" }
        }

    @Test
    fun theLauncherIsOfferedANewTabAPrivateWindowAndTheFirstTwoSpacesInTheirOrder() {
        // One Space: there is no Space to choose.
        val one = Shortcuts.planned(three.take(1), words)
        assertEquals(listOf("new-tab", "new-private-window"), one.map { it.id })
        assertEquals(listOf(ShortcutAsk.NewTab, ShortcutAsk.NewPrivateWindow), one.map { it.ask })
        // The long words where there is room, the short where there is little.
        assertEquals(listOf("New Tab", "Private Window"), one.map { it.shortLabel })
        assertEquals(listOf("New Tab", "New Private Window"), one.map { it.longLabel })
        assertEquals(one, Shortcuts.planned(emptyList(), words))

        // Three: the first two, by their names, the unnamed one as "Home"; the third is not
        // offered, launchers showing four.
        val all = Shortcuts.planned(three, words)
        assertEquals(listOf("new-tab", "new-private-window", "space-1", "space-4"), all.map { it.id })
        assertEquals(listOf("Home", "Work"), all.drop(2).map { it.shortLabel })
        assertEquals(listOf("Home", "Work"), all.drop(2).map { it.longLabel })
        assertEquals(listOf(ShortcutAsk.ShowSpace(1), ShortcutAsk.ShowSpace(4)), all.drop(2).map { it.ask })
        // In another order, the other two.
        assertEquals(listOf("space-7", "space-1"), Shortcuts.planned(listOf(three[2], three[0], three[1]), words).drop(2).map { it.id })
    }

    @Test
    fun aShortcutIsHeardOnlyByTheAliasThatNoOtherAppCanStartAndNeverAgainFromRecentApps() {
        // What each shortcut starts is heard as what it asks.
        for (ask in listOf(ShortcutAsk.NewTab, ShortcutAsk.NewPrivateWindow, ShortcutAsk.ShowSpace(4))) {
            val started = Shortcuts.intent(context, ask)
            assertEquals(ComponentName(context.packageName, Shortcuts.ALIAS), started.component)
            assertEquals(ask, Shortcuts.asked(started))
            // The same, sent to the window by its own name, which other apps can start: nothing.
            assertNull(Shortcuts.asked(Intent(started).setComponent(ComponentName(context, MainActivity::class.java))))
            // Or to nothing by name.
            assertNull(Shortcuts.asked(Intent(started).setComponent(null)))
            // Brought again by the system as the window is made again from the list of recent
            // apps: it was done the first time.
            assertNull(Shortcuts.asked(Intent(started).addFlags(Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY)))
        }
        // A Space by a number that is none.
        val space = Shortcuts.intent(context, ShortcutAsk.ShowSpace(4))
        assertNull(Shortcuts.asked(Intent(space).apply { removeExtra(Shortcuts.EXTRA_SPACE) }))
        assertNull(Shortcuts.asked(Intent(space).putExtra(Shortcuts.EXTRA_SPACE, 0L)))
        assertNull(Shortcuts.asked(Intent(space).putExtra(Shortcuts.EXTRA_SPACE, -4L)))
        // Anything else the alias could be asked.
        for (other in listOf(Intent.ACTION_MAIN, Intent.ACTION_VIEW, MainActivity.ACTION_SEARCH_WORDS, "com.tigercodes.webtiger.action.SHORTCUT_OTHER")) {
            assertNull(other, Shortcuts.asked(Intent(other).setComponent(ComponentName(context.packageName, Shortcuts.ALIAS))))
        }
        assertNull(Shortcuts.asked(null))
    }

    @Test
    fun theAliasIsTheWindowAndNoOtherAppCanStartOrFindIt() {
        val alias = context.packageManager.getActivityInfo(ComponentName(context.packageName, Shortcuts.ALIAS), 0)
        assertFalse("no other app can start it", alias.exported)
        assertEquals("it is the window", MainActivity::class.java.name, alias.targetActivity)
        // Nothing finds it by what it asks.
        for (action in listOf(Shortcuts.ACTION_NEW_TAB, Shortcuts.ACTION_NEW_PRIVATE_WINDOW, Shortcuts.ACTION_SHOW_SPACE)) {
            val found = context.packageManager.queryIntentActivities(Intent(action), PackageManager.MATCH_ALL)
            assertEquals(action, emptyList<String>(), found.map { it.activityInfo.name })
        }
    }

    @Test
    fun theLauncherIsGivenTheShortcutsEachStartingTheAliasWithWhatItAsks() {
        val launcher = context.getSystemService(ShortcutManager::class.java)
        LauncherShortcuts(context).give(three)

        val given = launcher.dynamicShortcuts.sortedBy { it.rank }
        assertEquals(listOf("new-tab", "new-private-window", "space-1", "space-4"), given.map { it.id })
        // The app's own words.
        assertEquals(
            listOf(context.getString(R.string.tabs_new), context.getString(R.string.private_window), context.getString(R.string.space_home), "Work"),
            given.map { it.shortLabel.toString() },
        )
        assertEquals(context.getString(R.string.private_new), given[1].longLabel.toString())
        // Each starts the alias, with what it asks; nothing else is in it.
        for (shortcut in given) {
            val started = checkNotNull(shortcut.intent)
            assertEquals(ComponentName(context.packageName, Shortcuts.ALIAS), started.component)
            assertEquals(shortcut.id, Shortcuts.planned(three, words).single { it.id == shortcut.id }.ask, Shortcuts.asked(started))
        }
        assertEquals(setOf(Shortcuts.EXTRA_SPACE), given[3].intent?.extras?.keySet())
        assertTrue(given[0].intent?.extras?.isEmpty ?: true)

        // One Space left: the app's own two.
        LauncherShortcuts(context).give(three.take(1))
        assertEquals(listOf("new-tab", "new-private-window"), launcher.dynamicShortcuts.sortedBy { it.rank }.map { it.id })
    }

    @Test
    fun theLauncherIsGivenTheShortcutsAgainOnlyWhenTheSpacesOrTheirNamesHaveChanged() {
        val launcher = context.getSystemService(ShortcutManager::class.java)
        val shortcuts = LauncherShortcuts(context)
        shortcuts.give(three)
        // Taken from the launcher behind the app's back, to see whether it is given them again.
        launcher.removeAllDynamicShortcuts()

        // The same Spaces by the same names, as the core says them again: nothing is given.
        // (The system limits how often an app may give them, 103 §3.3.)
        shortcuts.give(three.map { it.copy() })
        assertEquals(emptyList<String>(), launcher.dynamicShortcuts.map { it.id })

        // A Space named anew: given again, by its new name.
        shortcuts.give(listOf(three[0], three[1].copy(name = "Office"), three[2]))
        assertEquals(listOf("new-tab", "new-private-window", "space-1", "space-4"), launcher.dynamicShortcuts.sortedBy { it.rank }.map { it.id })
        assertEquals("Office", launcher.dynamicShortcuts.single { it.id == "space-4" }.shortLabel.toString())
    }

    @Test
    fun aPinnedShortcutOfASpaceThatIsGoneIsDisabledAndOneOfASpaceThatIsThereSaysItsNameNow() {
        val offered = Shortcuts.planned(three, words)
        // Pinned: the app's own, the first Space's, the third's, and those of two Spaces
        // that went, one of them the second before the third was made.
        val pinned = listOf("new-tab", "space-1", "space-7", "space-2", "space-9")

        val changes = Shortcuts.pinned(pinned, listOf(three[0], three[1], three[2].copy(name = "Games")), offered, words)

        // Those of Spaces that are gone; never the app's own.
        assertEquals(listOf("space-2", "space-9"), changes.disabled)
        // The third Space's, which is not offered, by its name now; the first's is given its
        // name with those offered.
        assertEquals(listOf(PlannedShortcut("space-7", "Games", "Games", ShortcutAsk.ShowSpace(7))), changes.named)

        // Nothing pinned, nothing to do.
        assertEquals(PinnedChanges(emptyList(), emptyList()), Shortcuts.pinned(emptyList(), three, offered, words))
    }

    @Test
    fun aShortcutsAskIsAskedOfTheCoreAsTheWindowsOwnCommandAsksIt() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = BrowserModel(unconfinedSession(core))
            model.open()

            assertTrue(MainActivity.handedOver(Shortcuts.intent(context, ShortcutAsk.NewTab), model))
            assertTrue(MainActivity.handedOver(Shortcuts.intent(context, ShortcutAsk.ShowSpace(4)), model))
            // A private window is the activity's to show: the first window is asked nothing.
            assertFalse(MainActivity.handedOver(Shortcuts.intent(context, ShortcutAsk.NewPrivateWindow), model))

            assertEquals(listOf("tab in 1", "space 4 in 1"), asked(core))
            assertFalse(model.showingSpaces)

            // Sent to the window by its own name, as another app could: nothing.
            for (ask in listOf(ShortcutAsk.NewTab, ShortcutAsk.ShowSpace(4))) {
                assertFalse(MainActivity.handedOver(Shortcuts.intent(context, ask).setComponent(ComponentName(context, MainActivity::class.java)), model))
            }
            assertEquals(listOf("tab in 1", "space 4 in 1"), asked(core))
        }

    @Test
    fun aShortcutOfASpaceThatIsGoneOpensTheListOfSpacesSayingSo() =
        runTest {
            // The core's refusal of a Space: that it is gone, and then another.
            var refusal = "space.unknown"
            val core =
                ScriptedCore { request ->
                    if (request.switch_space != null) Response(error = Error(code = refusal)) else windowScript(request)
                }
            val model = BrowserModel(unconfinedSession(core))
            model.open()

            MainActivity.handedOver(Shortcuts.intent(context, ShortcutAsk.ShowSpace(9)), model)

            assertEquals(listOf("space 9 in 1"), asked(core))
            assertTrue("the list is open, for another to be chosen", model.showingSpaces)
            assertTrue("and says why", model.spaceGoneAsked)
            // No page's refusal: the list says it in its own line.
            assertNull(model.spaceRefusal)
            // The Spaces there are were asked for, to be listed.
            assertTrue(core.requests.any { it.query_spaces != null })

            // Closed, or another Space chosen, it says so no more; opened again by its chip,
            // it never did.
            model.closeSpaces()
            assertFalse(model.spaceGoneAsked)
            MainActivity.handedOver(Shortcuts.intent(context, ShortcutAsk.ShowSpace(9)), model)
            assertTrue(model.spaceGoneAsked)
            model.showSpace(1)
            assertFalse(model.spaceGoneAsked)
            MainActivity.handedOver(Shortcuts.intent(context, ShortcutAsk.ShowSpace(9)), model)
            model.openSpaces()
            assertFalse(model.spaceGoneAsked)
            model.closeSpaces()

            // Refused for another reason: the window is as it was, and nothing is said gone.
            refusal = "space.failed"
            MainActivity.handedOver(Shortcuts.intent(context, ShortcutAsk.ShowSpace(4)), model)
            assertEquals("space 4 in 1", asked(core).last())
            assertFalse(model.showingSpaces)
            assertFalse(model.spaceGoneAsked)
        }

    @Test
    fun theLauncherIsGivenTheShortcutsAnewAsTheSpacesTheWindowKnowsChange() {
        // The Spaces the core says there are, when asked: at first the one called Work alone.
        var there = listOf(three[1])
        val core = ScriptedCore { request -> if (request.query_spaces != null) Response(spaces_page = SpacesPage(spaces = there)) else windowScript(request) }
        val scope = CoroutineScope(Dispatchers.Unconfined)
        try {
            val session = BrowserSession(core, SystemWebViewEngine(FakePages()), scope)
            val window = BrowserModel(session)
            scope.launch { window.open() }
            core.emit(WindowSnapshot(window_id = 1, space_id = 4, space_name = "Work"), subscription = 3)
            compose.setContent { ShortcutsFollowSpaces(window, session, LauncherShortcuts(context)) }
            compose.waitForIdle()
            assertEquals(listOf("new-tab", "new-private-window"), given())

            // A Space is made by the same name, and the window shows it: given anew, with the
            // two Spaces'.
            there = listOf(three[1], SpaceSummary(space_id = 9, name = "Work"))
            compose.runOnIdle { core.emit(WindowSnapshot(window_id = 1, space_id = 9, space_name = "Work"), subscription = 3) }
            compose.waitForIdle()
            assertEquals(listOf("new-tab", "new-private-window", "space-4", "space-9"), given())

            // The Space it shows is named anew: given anew, by that name.
            there = listOf(three[1], SpaceSummary(space_id = 9, name = "Office"))
            compose.runOnIdle { core.emit(WindowSnapshot(window_id = 1, space_id = 9, space_name = "Office"), subscription = 3) }
            compose.waitForIdle()
            assertEquals("Office", says("space-9"))

            // The other is named anew, and the window's list of Spaces is asked for again: given
            // anew, by its name.
            there = listOf(three[1].copy(name = "Personal"), SpaceSummary(space_id = 9, name = "Office"))
            compose.runOnIdle { window.openSpaces() }
            compose.waitForIdle()
            assertEquals("Personal", says("space-4"))
        } finally {
            scope.cancel()
        }
    }

    @Test
    fun whatTheSystemWouldNotTakeIsGivenAsTheAppComesInFrontAndNothingIsGivenWhileItIsOutOfSight() {
        var there = three
        val core = ScriptedCore { request -> if (request.query_spaces != null) Response(spaces_page = SpacesPage(spaces = there)) else windowScript(request) }
        val system = Shadow.extract<TellingShortcutManager>(context.getSystemService(ShortcutManager::class.java))
        val sight = Sight()
        val scope = CoroutineScope(Dispatchers.Unconfined)
        try {
            val session = BrowserSession(core, SystemWebViewEngine(FakePages()), scope)
            val window = BrowserModel(session)
            scope.launch { window.open() }
            core.emit(WindowSnapshot(window_id = 1, space_id = 4, space_name = "Work"), subscription = 3)
            // The system takes none as the window is first drawn: it limits how often an app may
            // give them, and takes none while the device is locked after a restart.
            system.refusing = true
            compose.setContent { CompositionLocalProvider(LocalLifecycleOwner provides sight) { ShortcutsFollowSpaces(window, session, LauncherShortcuts(context)) } }
            compose.waitForIdle()
            assertEquals(emptyList<String>(), given())

            // Out of sight, and in front again, the system taking them now: given.
            system.refusing = false
            compose.runOnIdle { sight.registry.currentState = Lifecycle.State.CREATED }
            compose.runOnIdle { sight.registry.currentState = Lifecycle.State.RESUMED }
            compose.waitForIdle()
            assertEquals(listOf("new-tab", "new-private-window", "space-1", "space-4"), given())

            // Out of sight, the Space the window shows is named anew: nothing is given until the
            // app is in front again.
            there = listOf(three[0], three[1].copy(name = "Office"), three[2])
            compose.runOnIdle { sight.registry.currentState = Lifecycle.State.CREATED }
            compose.runOnIdle { core.emit(WindowSnapshot(window_id = 1, space_id = 4, space_name = "Office"), subscription = 3) }
            compose.waitForIdle()
            assertEquals("Work", says("space-4"))
            compose.runOnIdle { sight.registry.currentState = Lifecycle.State.RESUMED }
            compose.waitForIdle()
            assertEquals("Office", says("space-4"))
        } finally {
            scope.cancel()
        }
    }

    @Test
    fun theSystemIsToldToDisableAPinnedShortcutOfASpaceThatIsGoneInTheAppsWordsAndToNameOneThatIsThereAnew() {
        val launcher = context.getSystemService(ShortcutManager::class.java)
        val system = Shadow.extract<TellingShortcutManager>(launcher)
        // Pinned by the person: the third Space's, by its name then, and that of a Space that
        // went since.
        for ((space, name) in listOf(7L to "Play", 9L to "Old")) {
            launcher.requestPinShortcut(ShortcutInfo.Builder(context, "space-$space").setShortLabel(name).setIntent(Shortcuts.intent(context, ShortcutAsk.ShowSpace(space))).build(), null)
        }

        LauncherShortcuts(context).give(listOf(three[0], three[1], three[2].copy(name = "Games")))

        // The gone one is disabled, in the app's words for a Space that is gone, which the
        // launcher shows when it is touched.
        assertEquals(listOf(listOf("space-9") to context.getString(R.string.error_space_unknown)), system.disabled.map { (keys, words) -> keys to words?.toString() })
        // The third Space's, which is not offered, says the Space's name as it is now.
        assertEquals("Games", launcher.pinnedShortcuts.single { it.id == "space-7" }.shortLabel.toString())
    }

    @Test
    fun whatShortcutsAskBeforeTheWindowIsOpenWaitsForItInOrder() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = BrowserModel(unconfinedSession(core))

            MainActivity.handedOver(Shortcuts.intent(context, ShortcutAsk.ShowSpace(4)), model)
            MainActivity.handedOver(Shortcuts.intent(context, ShortcutAsk.NewTab), model)
            MainActivity.handedOver(Shortcuts.intent(context, ShortcutAsk.ShowSpace(7)), model)
            assertEquals("there is no window to ask for yet", emptyList<String>(), asked(core))

            model.open()

            assertEquals(listOf("space 4 in 1", "tab in 1", "space 7 in 1"), asked(core))
            // Once: a window closed and opened again does not ask them again.
            model.close()
            model.open()
            assertEquals(listOf("space 4 in 1", "tab in 1", "space 7 in 1"), asked(core))
        }
}

/** Whether the app is in front, as the test says: the lifecycle the shortcuts follow. */
private class Sight : LifecycleOwner {
    val registry = LifecycleRegistry(this).apply { currentState = Lifecycle.State.RESUMED }
    override val lifecycle: Lifecycle get() = registry
}

/**
 * The system's shortcut manager as Robolectric has it, which keeps no word of what it was asked
 * to disable, and takes every shortcut it is given: this one says what it was asked to disable,
 * and in what words, and takes none while a test says that the system would not.
 */
@Implements(ShortcutManager::class)
class TellingShortcutManager : ShadowShortcutManager() {
    /** Whether the system would take no shortcut now, as when it limits how often an app gives them. */
    var refusing = false

    /** What the app asked to disable, each time: the keys, and the words the launcher shows for them. */
    val disabled = mutableListOf<Pair<List<String>, CharSequence?>>()

    @Implementation
    override fun setDynamicShortcuts(shortcutInfoList: List<ShortcutInfo>): Boolean = !refusing && super.setDynamicShortcuts(shortcutInfoList)

    @Implementation
    override fun disableShortcuts(shortcutIds: List<String>, disabledMessage: CharSequence?) {
        disabled += shortcutIds.toList() to disabledMessage
        super.disableShortcuts(shortcutIds, disabledMessage)
    }
}
