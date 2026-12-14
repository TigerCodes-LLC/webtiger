// Picture in picture as the app is left (111 §3.5, D3): the system puts the window in its small
// window as the person leaves the app, where the core says that the page the window shows has a
// film full screen that plays. The core decides; this is how the system is told, by Android's
// version. And the person's close of the system's window, which pauses the sound of the tab whose
// page it showed (D10), told from its being brought back by what the system says, in either order.
package com.tigercodes.webtiger

import android.os.Build

/**
 * What the window's activity tells the system, and when it asks, for picture in picture as it is
 * left. From Android 12 the system is told beforehand, and puts the activity there by itself as
 * the person leaves it ([byItself]); on 10 and 11 nothing can be told beforehand, and the
 * activity asks as it is left.
 */
internal class PictureOnLeave(val byItself: Boolean) {
    /** The core's word, for the window shown: its page has a film full screen that plays. */
    var said = false

    /**
     * One of the window's own starts of something of the system's over it is under way (a
     * question, a picker, printing, sharing): the person is not leaving the app, whatever the
     * system says of it, until the window is in front again.
     */
    var ownStart = false

    /** Whether the system is to put the activity there by itself if it is left now (Android 12 and later). */
    val toldBeforehand: Boolean get() = byItself && said && !ownStart

    /** Whether the activity is to ask for it as it is left now (Android 10 and 11). */
    val asksAsItIsLeft: Boolean get() = !byItself && said && !ownStart

    /** The core's word, for the window shown: the tab whose page is full screen, where one is. */
    var fullScreenTab: Long? = null

    /** The tab whose page the system's window showed full screen as the activity went there. */
    private var shownThere: Long? = null

    /** Told it is out of picture in picture while it was started: brought back, or closed if it is stopped before it is in front. */
    private var outOfIt = false

    /** The activity is in picture in picture: the system's window shows the page full screen of [fullScreenTab]. */
    fun entered() {
        shownThere = fullScreenTab
        outOfIt = false
    }

    /**
     * The activity is out of picture in picture. Told so while it is [stopped], the person
     * closed the system's window, as Android 16 tells it (111 §3.1, trial 6): the tab whose sound
     * is paused (D10). Told so while it is started, it is brought back, unless it is stopped
     * before it is in front ([stopped]).
     */
    fun left(stopped: Boolean): Long? {
        if (stopped) return closed()
        outOfIt = true
        return null
    }

    /** The activity is stopped: after it was told it is out of picture in picture, and before it was in front, the person closed the system's window. */
    fun stopped(): Long? = if (outOfIt) closed() else null

    /** The activity is in front: brought back, nothing closed. */
    fun resumed() {
        outOfIt = false
    }

    /** The tab whose sound the close pauses, once. */
    private fun closed(): Long? = shownThere.also { shownThere = null }

    companion object {
        /** The first Android whose system can be told beforehand: 12. */
        const val TOLD_BEFOREHAND_FROM = Build.VERSION_CODES.S

        /** Whether the system is told beforehand: from Android 12, unless fake mode's launch asks for the way of 10 and 11. */
        fun byItself(sdk: Int, asked: Boolean): Boolean = sdk >= TOLD_BEFOREHAND_FROM && !asked
    }
}
