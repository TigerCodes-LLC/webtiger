// The launcher's shortcuts (103): what the app offers when its icon is touched and held, and how
// the window hears that one was used. Each asks what one of the window's own commands asks: a new
// tab, a private window, another Space. Which Spaces there are, and whether one is still there,
// is the core's to say; nothing here decides anything of browsing.
package com.tigercodes.webtiger

import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.ShortcutInfo
import android.content.pm.ShortcutManager
import androidx.compose.runtime.Composable
import androidx.lifecycle.compose.LifecycleStartEffect
import com.tigercodes.webtiger.core.CoreError
import com.tigercodes.webtiger.core.v1.QuerySpaces
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.core.v1.SpaceSummary
import com.tigercodes.webtiger.ui.BrowserModel
import com.tigercodes.webtiger.ui.BrowserSession
import kotlinx.coroutines.launch

/** What a shortcut of the launcher asks of the window (103). */
sealed interface ShortcutAsk {
    /** An empty tab, in front, as the strip's button opens one. */
    data object NewTab : ShortcutAsk

    /** A private window (037): one is opened, or the one there is shown. */
    data object NewPrivateWindow : ShortcutAsk

    /** The window to show a Space, by its number: a number no other Space ever has (088). */
    data class ShowSpace(val id: Long) : ShortcutAsk
}

/** A shortcut as the launcher is to have it: its key, its words, and what it asks. */
data class PlannedShortcut(val id: String, val shortLabel: String, val longLabel: String, val ask: ShortcutAsk)

/**
 * The words the shortcuts are given, the app's own (`Localization/strings.json`): a launcher
 * shows the short one where there is little room, as under a shortcut pinned to the home screen.
 */
data class ShortcutWords(
    val newTab: String,
    val privateWindow: String,
    val newPrivateWindow: String,
    val home: String,
    val spaceGone: String,
) {
    companion object {
        fun of(context: Context): ShortcutWords =
            ShortcutWords(
                newTab = context.getString(R.string.tabs_new),
                privateWindow = context.getString(R.string.private_window),
                newPrivateWindow = context.getString(R.string.private_new),
                home = context.getString(R.string.space_home),
                spaceGone = context.getString(R.string.error_space_unknown),
            )
    }
}

object Shortcuts {
    /**
     * The activity every shortcut starts: an alias of the window's activity that is not
     * exported (the manifest), so that no other app can start it. The launcher starts it on the
     * app's behalf, as a shortcut may.
     */
    const val ALIAS = "com.tigercodes.webtiger.FromShortcut"

    const val ACTION_NEW_TAB = "com.tigercodes.webtiger.action.SHORTCUT_NEW_TAB"
    const val ACTION_NEW_PRIVATE_WINDOW = "com.tigercodes.webtiger.action.SHORTCUT_NEW_PRIVATE_WINDOW"
    const val ACTION_SHOW_SPACE = "com.tigercodes.webtiger.action.SHORTCUT_SHOW_SPACE"

    /** The number of the Space that [ACTION_SHOW_SPACE] asks for. */
    const val EXTRA_SPACE = "webtiger.shortcut.space"

    /** How many Spaces are offered: launchers show four shortcuts, and two are the app's own. */
    const val SPACES_OFFERED = 2

    /** The key of a Space's shortcut, by its number, which no other Space ever has (088). */
    fun spaceKey(id: Long): String = "$SPACE_KEY$id"

    private const val SPACE_KEY = "space-"

    /**
     * What an intent asks as a shortcut. Only an intent that names the alias, which only this
     * app can start, and the launcher on its behalf; and never one the system brings again when
     * the window is made again from the list of recent apps: that was done the first time.
     */
    fun asked(intent: Intent?): ShortcutAsk? {
        if (intent == null || intent.component?.className != ALIAS) return null
        if (intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0) return null
        return when (intent.action) {
            ACTION_NEW_TAB -> ShortcutAsk.NewTab
            ACTION_NEW_PRIVATE_WINDOW -> ShortcutAsk.NewPrivateWindow
            ACTION_SHOW_SPACE -> intent.getLongExtra(EXTRA_SPACE, 0L).takeIf { it > 0L }?.let(ShortcutAsk::ShowSpace)
            else -> null
        }
    }

    /** The intent a shortcut starts: the alias, in this app, with what it asks. */
    fun intent(context: Context, ask: ShortcutAsk): Intent {
        val alias = Intent().setComponent(ComponentName(context.packageName, ALIAS))
        return when (ask) {
            ShortcutAsk.NewTab -> alias.setAction(ACTION_NEW_TAB)
            ShortcutAsk.NewPrivateWindow -> alias.setAction(ACTION_NEW_PRIVATE_WINDOW)
            is ShortcutAsk.ShowSpace -> alias.setAction(ACTION_SHOW_SPACE).putExtra(EXTRA_SPACE, ask.id)
        }
    }

    /**
     * The shortcuts for the Spaces there are, in the person's order: a new tab, a private
     * window, and, where there are two Spaces or more, the first two, each by its name (the
     * Space the app made itself is "Home" until it is named). With one Space there is no Space
     * to choose, and none is offered.
     */
    fun planned(spaces: List<SpaceSummary>, words: ShortcutWords): List<PlannedShortcut> {
        val own =
            listOf(
                PlannedShortcut("new-tab", words.newTab, words.newTab, ShortcutAsk.NewTab),
                PlannedShortcut("new-private-window", words.privateWindow, words.newPrivateWindow, ShortcutAsk.NewPrivateWindow),
            )
        if (spaces.size < 2) return own
        return own + spaces.take(SPACES_OFFERED).map { space -> ofSpace(space, words) }
    }

    /** A Space's shortcut, by its name as it is now. */
    fun ofSpace(space: SpaceSummary, words: ShortcutWords): PlannedShortcut {
        val name = space.name.ifEmpty { words.home }
        return PlannedShortcut(spaceKey(space.space_id), name, name, ShortcutAsk.ShowSpace(space.space_id))
    }

    /** Whether a shortcut's key is a Space's. */
    fun isSpaceKey(key: String): Boolean = key.startsWith(SPACE_KEY)

    /**
     * What becomes of the shortcuts the person pinned to their home screen (`pinned`: the keys
     * of those that are enabled), for the Spaces there are. A Space's that is gone is disabled:
     * its number is never another Space's (088), so it can show nothing again. A Space's that
     * is there and is not among those `offered` is given the Space's name as it is now; one
     * that is offered is given it with them, as are the app's own two.
     */
    fun pinned(pinned: List<String>, spaces: List<SpaceSummary>, offered: List<PlannedShortcut>, words: ShortcutWords): PinnedChanges {
        val there = spaces.associateBy { spaceKey(it.space_id) }
        val ofSpaces = pinned.filter(::isSpaceKey)
        return PinnedChanges(
            disabled = ofSpaces.filter { it !in there },
            named = ofSpaces.filter { key -> offered.none { it.id == key } }.mapNotNull { there[it] }.map { ofSpace(it, words) },
        )
    }
}

/** What [Shortcuts.pinned] says becomes of the pinned shortcuts: those disabled, by key, and those given a Space's name anew. */
data class PinnedChanges(val disabled: List<String>, val named: List<PlannedShortcut>)

/**
 * Keeps the launcher's shortcuts with the Spaces a window knows (103), while the app is in front:
 * given as it comes in front, which gives what the system would not take before, and anew when
 * the Space the window shows changes, or that Space's name, or the list of Spaces it was last
 * given. Nothing is given while the app is out of sight: the system limits how often an app may
 * give them then.
 */
@Composable
fun ShortcutsFollowSpaces(window: BrowserModel, session: BrowserSession, shortcuts: LauncherShortcuts) {
    LifecycleStartEffect(window.spaceId, window.spaceName, window.spaces) {
        shortcuts.refresh(session)
        onStopOrDispose {}
    }
}

/**
 * Gives the launcher the app's shortcuts (103): asks the core for the Spaces there are, and
 * gives what [Shortcuts.planned] makes of them. Asked while the app is in front, as it comes in
 * front and when the person changes a Space: the system limits how often an app may give them
 * while it is not. What was given last is not given again.
 */
class LauncherShortcuts(private val context: Context) {
    /** The Spaces, by number and name, and the words, that were given last; null before. */
    private var given: Pair<List<Pair<Long, String>>, ShortcutWords>? = null

    /** Asks the core for its Spaces, and gives the launcher their shortcuts. Nothing, where the core does not answer. */
    fun refresh(session: BrowserSession) {
        session.scope.launch {
            val page =
                try {
                    session.core.request(Request(query_spaces = QuerySpaces())).spaces_page
                } catch (_: CoreError) {
                    null
                }
            if (page != null) give(page.spaces)
        }
    }

    /**
     * Gives the launcher the shortcuts for these Spaces. A shortcut the person pinned to their
     * home screen is kept as the Space is: one of a Space that is gone is disabled, with the
     * app's words for a Space that is gone, which the launcher shows when it is touched; one of
     * a Space that is there has the Space's name as it is now.
     */
    fun give(spaces: List<SpaceSummary>) {
        val words = ShortcutWords.of(context)
        val now = spaces.map { it.space_id to it.name } to words
        if (now == given) return
        val manager = context.getSystemService(ShortcutManager::class.java) ?: return
        val planned = Shortcuts.planned(spaces, words)
        try {
            // False where the system would not take them now: given again the next time.
            if (!manager.setDynamicShortcuts(planned.mapIndexed { rank, shortcut -> info(shortcut, rank) })) return
            val pinned = Shortcuts.pinned(manager.pinnedShortcuts.filter { it.isEnabled }.map { it.id }, spaces, planned, words)
            if (pinned.disabled.isNotEmpty()) manager.disableShortcuts(pinned.disabled, words.spaceGone)
            if (pinned.named.isNotEmpty()) manager.updateShortcuts(pinned.named.map { info(it, 0) })
        } catch (_: IllegalStateException) {
            // The system says so while the device is locked after a restart: given the next time.
            return
        }
        given = now
    }

    private fun info(shortcut: PlannedShortcut, rank: Int): ShortcutInfo =
        ShortcutInfo
            .Builder(context, shortcut.id)
            .setShortLabel(shortcut.shortLabel)
            .setLongLabel(shortcut.longLabel)
            .setIntent(Shortcuts.intent(context, shortcut.ask))
            .setRank(rank)
            .build()
}
