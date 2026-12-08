// Printing a page (105 §3.6), on the System WebView: what a page's own print() asks, and the
// system's printing for a page.
//
// The WebView does nothing with a page's print() for an app. A script of the adapter's, in every
// page and every frame, gives the page a print() that says it asked, and nothing else; whose
// document asked is the WebView's word. Whether the system's printing is shown for it is the
// core's (105 §3.4).
//
// The system's printing is another app's screen: only the app itself, started for real, shows it,
// from its window, as Android prints from an activity only. It is handed the WebView's own document
// for printing, as Android's guide does. The page's pages are laid out and written by the WebView
// alone, through the system's callbacks, whose makers are hidden from apps: nothing private is used,
// and WebTiger makes no PDF of its own on Android (105 D4).
package com.tigercodes.webtiger.webview

import android.print.PrintDocumentAdapter
import android.print.PrintJob
import com.tigercodes.webtiger.core.v1.PrintAsked

/** What a page's own print() asks (105 §3.4): heard from a script of the adapter's, with whose document it was as the WebView says. */
internal object PrintAsks {
    /** The name the ear is given in a page, for as long as it takes the script to take it away. */
    const val NAME = "webtigerPrint"

    /** What the script says: that print() was called, and nothing more. */
    const val WORD = "print"

    /**
     * What a document's script said, read, with whose document the WebView said it was: an
     * ask, from that origin, of the page's own document or of a frame's. Null for anything but
     * the word. A document with no origin of its own (a sandboxed frame's) is said as "null",
     * which is no site's.
     */
    fun parse(message: String, origin: String, mainFrame: Boolean): PrintAsked? {
        if (message != WORD) return null
        return PrintAsked(origin = origin.ifEmpty { "null" }, top_frame = mainFrame)
    }

    /**
     * The script, put in every page and every frame as its document starts. It takes the ear for
     * itself and takes its name out of the page, before any script of the page's runs: the page
     * cannot see it, call it, or say anything in its name but by print(), which then says the
     * page asked, and does nothing else. A page that puts a print() of its own in its place has
     * none of the adapter's.
     */
    val SCRIPT =
        """
        (function () {
            'use strict';
            var tell = window.$NAME;
            try { delete window.$NAME; } catch (ignored) {}
            if (!tell) { return; }
            window.print = function print() { tell.postMessage('$WORD'); };
        }());
        """.trimIndent()
}

/** How a page is printed (105 §3.6): the system's printing, which the app itself gives the engine. */
fun interface Printer {
    /**
     * Shows the system's printing for a page's document, which [document] makes under the name
     * it is given, and names the job `jobName`. False where it cannot be shown. Otherwise
     * `closed` is told once, when the system's printing has closed, whether the page was printed.
     */
    fun print(document: (String) -> PrintDocumentAdapter?, jobName: String, closed: (Boolean) -> Unit): Boolean
}

/**
 * The system's printing, while a window gives the way to start it: Android prints from an
 * activity only, and shows its printing over it. With no window, nothing is shown, and the print
 * is refused.
 *
 * The system does not say when its printing has closed. It is shown in front of the app's window,
 * which is in front again only once it has gone: so every print open is said closed when the
 * window is back in front, or when the window goes, and the system's printing with it. By then
 * the system has decided its job, and says whether it was printed.
 */
class AppPrinter(
    /** The name a job is given where the core gives none (a private window's, 105 D3): the app's, never anything of the page's. */
    private val appName: String,
) : Printer {
    /**
     * Starts the system's printing of a document under a job's name, and gives back how to ask,
     * later, whether its job was printed; null where no job was made. Null while there is no
     * window to start it from.
     */
    var starter: ((PrintDocumentAdapter, String) -> (() -> Boolean)?)? = null

    /** The prints shown and not yet said closed, in the order they were shown: whether each was printed, and whom to tell. */
    private val open = ArrayList<Pair<() -> Boolean, (Boolean) -> Unit>>()

    override fun print(document: (String) -> PrintDocumentAdapter?, jobName: String, closed: (Boolean) -> Unit): Boolean {
        val start = starter ?: return false
        val name = jobName.ifEmpty { appName }
        val made = document(name) ?: return false
        val printed = start(made, name) ?: return false
        open.add(printed to closed)
        return true
    }

    /**
     * The system's printing is no longer in front of the app's window: the window is in front
     * again, or has gone. Each print open is said closed, once, printed or not as its job says.
     */
    fun printingClosed() {
        val ended = open.toList()
        open.clear()
        ended.forEach { (printed, closed) -> closed(printed()) }
    }

    companion object {
        /**
         * Whether a job was printed, as its state says: handed on to be printed, or done (as a
         * PDF saved is). Not where it was cancelled or failed, nor where it is still being made:
         * the system's printing went without deciding it.
         */
        fun printed(job: PrintJob): Boolean = job.isQueued || job.isStarted || job.isBlocked || job.isCompleted
    }
}
