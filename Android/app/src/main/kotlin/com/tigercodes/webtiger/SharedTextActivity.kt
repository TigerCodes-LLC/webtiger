// WebTiger in the share sheet of other apps (107).
//
// The system lists every app that takes text that is sent, when a person shares a page or some
// words from another app. This is WebTiger's entry there: an activity other apps can start,
// which shows nothing. It reads the text, brings the app's window forward with it (or starts
// it), and is gone. Whether the text has an address in it, and what is opened, is the core's to
// say: here it is only carried.
//
// Why not the window itself: as with the menu of selected text (028), the share sheet starts
// its choice inside the other app's task, and the window started there would be a second
// WebTiger window, living in another app.
package com.tigercodes.webtiger

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.os.Bundle

class SharedTextActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        text(intent)?.let { startActivity(windowIntent(this, it)) }
        // Nothing is handed back: what was shared stays the other app's.
        finish()
    }

    companion object {
        /**
         * How many characters are carried at the most: an address as long as one from another
         * app may be (031), and not another app's whole document.
         */
        const val MOST_CARRIED = MainActivity.LONGEST_ADDRESS

        /**
         * The text an intent carries that another app shared. Null for an intent that is not the
         * system's "send", or that carries no text. A longer text than is carried is cut where a
         * word ends, never in a word: a part of an address is another address (031).
         */
        fun text(from: Intent?): String? {
            if (from?.action != Intent.ACTION_SEND) return null
            val text = from.getCharSequenceExtra(Intent.EXTRA_TEXT)?.toString() ?: return null
            return carried(text).takeIf { it.isNotBlank() }
        }

        /**
         * The text as far as it is carried: whole, or up to the space or line's end that comes
         * last before the most that is carried. Nothing where there is none.
         */
        private fun carried(text: String): String {
            if (text.length <= MOST_CARRIED) return text
            val end = (MOST_CARRIED downTo 1).firstOrNull { text[it] in " \t\n\r" } ?: return ""
            return text.substring(0, end)
        }

        /**
         * What starts the app's window with the text, in the window's own task and not in the task
         * of the app it came from. The window is one (the manifest's `singleTask`): the one there
         * is comes forward and is told of it.
         */
        fun windowIntent(context: Context, text: String): Intent =
            Intent(context, MainActivity::class.java)
                .setAction(MainActivity.ACTION_OPEN_SHARED)
                .putExtra(MainActivity.EXTRA_SHARED, text)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    }
}
