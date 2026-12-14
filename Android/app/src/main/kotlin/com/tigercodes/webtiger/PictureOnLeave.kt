// Picture in picture as the app is left (111 §3.5, D3): the system puts the window in its small
// window as the person leaves the app, where the core says that the page the window shows has a
// film full screen that plays. The core decides; this is how the system is told, by Android's
// version.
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

    companion object {
        /** The first Android whose system can be told beforehand: 12. */
        const val TOLD_BEFOREHAND_FROM = Build.VERSION_CODES.S

        /** Whether the system is told beforehand: from Android 12, unless fake mode's launch asks for the way of 10 and 11. */
        fun byItself(sdk: Int, asked: Boolean): Boolean = sdk >= TOLD_BEFOREHAND_FROM && !asked
    }
}
