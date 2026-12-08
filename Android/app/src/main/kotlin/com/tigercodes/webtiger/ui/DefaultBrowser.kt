// The default browser (109), on Android: what the system says of the browser that links of the
// web open in, read from its browser role; and the system's two ways of asking the person to make
// WebTiger that browser. The system's own question for the role, from the first run's question;
// its settings of default apps, from the command bar's command (D4), as Android stops asking for
// a role once a person has refused it and asked it not to ask again. Not in fake mode, nor in any
// session a test makes: there a stand-in says what a suite asked it to, and answers yes when it
// is asked, with nothing of the system's shown (109 §3.8).
package com.tigercodes.webtiger.ui

import android.app.role.RoleManager
import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.provider.Settings
import com.tigercodes.webtiger.core.v1.DefaultBrowserState

/** The two ways WebTiger asks the system to be the default browser (109 §3.6). */
enum class DefaultBrowserWay {
    /** The system's own question for its browser role: from the first run's question. */
    QUESTION,

    /** The system's settings of default apps, where the person picks a browser: from the command (D4). */
    SETTINGS,
}

/** What the session reads the default browser from, and asks the system by (109 §3.1). */
interface SystemBrowser {
    /** What the system says now. */
    fun state(): DefaultBrowserState

    /** Asks the system, its way. False where nothing could be started: no window to start it from, or no screen of the system's for it. */
    fun ask(way: DefaultBrowserWay): Boolean
}

/**
 * The system's browser role (109 §3.6). The window gives it the ways to start the system's
 * screens while it is there, and takes them away as it goes.
 */
class AppDefaultBrowser(private val context: Context) : SystemBrowser {
    /** Starts the system's question for the role, for a result, as Android asks; null while there is no window. */
    var questioner: ((Intent) -> Unit)? = null

    /** Starts a screen of the system's; null while there is no window. */
    var starter: ((Intent) -> Unit)? = null

    private val roles: RoleManager? get() = context.getSystemService(RoleManager::class.java)

    override fun state(): DefaultBrowserState {
        val roles = roles ?: return DefaultBrowserState.DEFAULT_BROWSER_STATE_UNAVAILABLE
        return when {
            !roles.isRoleAvailable(RoleManager.ROLE_BROWSER) -> DefaultBrowserState.DEFAULT_BROWSER_STATE_UNAVAILABLE
            roles.isRoleHeld(RoleManager.ROLE_BROWSER) -> DefaultBrowserState.DEFAULT_BROWSER_STATE_IS_DEFAULT
            else -> DefaultBrowserState.DEFAULT_BROWSER_STATE_NOT_DEFAULT
        }
    }

    override fun ask(way: DefaultBrowserWay): Boolean {
        val start =
            when (way) {
                DefaultBrowserWay.QUESTION -> questioner
                DefaultBrowserWay.SETTINGS -> starter
            } ?: return false
        val screen =
            when (way) {
                DefaultBrowserWay.QUESTION -> roles?.createRequestRoleIntent(RoleManager.ROLE_BROWSER) ?: return false
                DefaultBrowserWay.SETTINGS -> Intent(Settings.ACTION_MANAGE_DEFAULT_APPS_SETTINGS)
            }
        return try {
            start(screen)
            true
        } catch (_: ActivityNotFoundException) {
            // A device whose system has no such screen: nothing was shown.
            false
        }
    }
}

/** What fake mode's stand-in says for a launch (109 §3.8): not the default where a suite said so, the default otherwise. */
internal fun standInSays(launch: LaunchOptions): DefaultBrowserState =
    if (launch.notDefaultBrowser) DefaultBrowserState.DEFAULT_BROWSER_STATE_NOT_DEFAULT else DefaultBrowserState.DEFAULT_BROWSER_STATE_IS_DEFAULT

/**
 * Fake mode's stand-in for the system (109 §3.8), and every session a test makes: it says what
 * it was told to, WebTiger being the default unless a suite says otherwise, and answers yes when
 * it is asked, by either way, with nothing of the system's shown.
 */
class StandInBrowser(var says: DefaultBrowserState = DefaultBrowserState.DEFAULT_BROWSER_STATE_IS_DEFAULT) : SystemBrowser {
    /** The ways it was asked, in order. */
    val asked = mutableListOf<DefaultBrowserWay>()

    override fun state(): DefaultBrowserState = says

    override fun ask(way: DefaultBrowserWay): Boolean {
        asked += way
        says = DefaultBrowserState.DEFAULT_BROWSER_STATE_IS_DEFAULT
        return true
    }
}
