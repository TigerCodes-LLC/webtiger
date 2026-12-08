// Sharing a page with another app (106), on Android: the system's share sheet, an activity of the
// system's started from the window, as Android starts every screen of another app's. Not in fake
// mode, nor in any session a test makes: there what would have been shared goes to the session's
// own clipboard (106 §3.5), and nothing is started.
package com.tigercodes.webtiger.ui

import android.content.Intent

/**
 * The app's way to the system's share sheet (106). The window gives it the way to start an
 * activity while it is there, and takes that away as it goes.
 */
class AppSharer {
    /** Starts an activity from the window; null while there is no window to start it from. */
    var starter: ((Intent) -> Unit)? = null

    /**
     * Shows the system's share sheet for a page: its address, which is what is shared, and its
     * title, at the head of the sheet and as a subject. False where there is no window to show
     * it from.
     */
    fun share(url: String, title: String): Boolean {
        val start = starter ?: return false
        start(chooser(url, title))
        return true
    }

    companion object {
        /** The system's share sheet over a page's address, as text, under the page's title. */
        fun chooser(url: String, title: String): Intent =
            Intent.createChooser(
                Intent(Intent.ACTION_SEND)
                    .setType("text/plain")
                    .putExtra(Intent.EXTRA_TEXT, url)
                    .putExtra(Intent.EXTRA_SUBJECT, title)
                    .putExtra(Intent.EXTRA_TITLE, title),
                null,
            )
    }
}
