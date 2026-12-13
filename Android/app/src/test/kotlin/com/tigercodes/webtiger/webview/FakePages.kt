// Pages with no WebView behind them, for the tests of everything above the WebView.
package com.tigercodes.webtiger.webview

import android.print.PrintDocumentAdapter
import android.view.View
import com.tigercodes.webtiger.core.v1.NavigationCommand

/** A page that records what it was asked to do. */
internal class FakePage(
    val id: Long,
    val loginSet: String,
    val host: PageHost,
    /** Whether it was made as a private window's page, whose keyboard is asked not to learn (037 §5.5). */
    val forgetful: Boolean = false,
    /** Whether its pages are to be told Global Privacy Control (069). */
    val privacySignal: Boolean = false,
) : Page {
    val loaded = ArrayList<String>()
    val commands = ArrayList<NavigationCommand>()
    var closed = false
    var loads = true

    /** What a real page keeps: the tracker its web view's callbacks would go to. */
    val tracker = PageTracker(id, host::report)

    override val view: View? = null

    override fun load(url: String): Boolean {
        if (!loads) return false
        loaded.add(url)
        tracker.willLoad(url)
        return true
    }

    /** The addresses the page was sent to as a page sends a web view (072), in order. */
    val loadedAsAPage = ArrayList<String>()

    /** Whether a script can be run in the page: it can, until a test says. */
    var runsScripts = true

    override suspend fun loadAsAPage(url: String): Boolean {
        if (!runsScripts) return false
        loadedAsAPage.add(url)
        return true
    }

    override fun command(command: NavigationCommand) {
        commands.add(command)
    }

    /** What the page gives as its state: none, until a test says. */
    var hasState: ByteArray? = null

    /** How many times the page was asked for its state. */
    var statesAsked = 0

    override fun state(): ByteArray? {
        statesAsked += 1
        return hasState
    }

    /** What the page gives as its picture: none, until a test says. */
    var hasPicture: Pictured? = null

    /** The pictures the page was asked for: how wide, and of how many bytes, each might be. */
    val picturesAsked = ArrayList<Pair<Int, Int>>()

    override fun picture(mostWide: Int, mostBytes: Int): Pictured? {
        picturesAsked.add(mostWide to mostBytes)
        return hasPicture
    }

    /** The states the page was handed, each with the address it came with. */
    val restored = ArrayList<Pair<String, String>>()

    /** Whether the page takes a state it is handed: one that does not loads the address. */
    var takesStates = true

    override fun restore(state: ByteArray, url: String): Boolean {
        if (!loads) return false
        restored.add(String(state) to url)
        if (!takesStates) return load(url)
        tracker.willLoad(url)
        return true
    }

    /** What the page was asked to find, in order: the text (empty to stop), and whether backwards. */
    val finds = ArrayList<Pair<String, Boolean>>()

    override fun find(text: String, backwards: Boolean) {
        finds.add(text to backwards)
    }

    /** Every zoom the page was given, in order. */
    val zooms = ArrayList<Int>()

    override fun zoom(percent: Int) {
        zooms.add(percent)
    }

    /** Every pause (true) and play again (false) of what the page plays, in order (110). */
    val sounds = ArrayList<Boolean>()

    override fun sound(pause: Boolean) {
        sounds.add(pause)
    }

    /** How many times the page was asked to leave full screen (112). */
    var leftFullScreen = 0

    override fun leaveFullScreen() {
        leftFullScreen += 1
    }

    /** The addresses the page was asked to save, in order. */
    val saved = ArrayList<String>()

    /** As a real page does: the file is offered as a download the person chose, with no name suggested. */
    override fun save(url: String) {
        saved.add(url)
        host.download(id, DownloadOffer(url = url, userAgent = "Agent/1", suggestedName = "", mimeType = "", length = 0, chosen = true))
    }

    /** The names its document for printing was asked for under, in order (105). */
    val documentsAsked = ArrayList<String>()

    /** A fake page has no document to print: a printer it is asked of is given none. */
    override fun printDocument(name: String): PrintDocumentAdapter? {
        documentsAsked.add(name)
        return null
    }

    override fun close() {
        closed = true
    }
}

/** Makes [FakePage]s, as a device whose WebView has profiles (or, told otherwise, has none). */
internal class FakePages(override var keepsLoginSetsApart: Boolean = true) : PageFactory {
    val made = ArrayList<FakePage>()
    var failure: RuntimeException? = null

    override fun create(webViewId: Long, loginSet: String, forgetful: Boolean, privacySignal: Boolean, host: PageHost): Page {
        failure?.let { throw it }
        did.add("make $loginSet")
        return FakePage(webViewId, loginSet, host, forgetful, privacySignal).also { made.add(it) }
    }

    /** What the adapter did about login sets, in order: "sweep", "throw away <name>", "clear <name>", "clear all of <name>", "delete <name>"; and "make <name>" for each page made. */
    val did = ArrayList<String>()

    /** Whether a private login set can be written down as one to throw away. */
    var remembers = true

    override fun willThrowAway(loginSet: String): Boolean {
        if (remembers) did.add("throw away $loginSet")
        return remembers
    }

    override fun clear(loginSet: String) {
        did.add("clear $loginSet")
    }

    override fun sweep() {
        did.add("sweep")
    }

    /** Whether this device's WebView clears a login set within its limit. */
    var clears = true

    override suspend fun cleared(loginSet: String): Boolean {
        did.add("clear all of $loginSet")
        return clears
    }

    /** Whether this device's WebView lets a login set's profile go now: not in a run that has used it. */
    var letsGo = true

    override fun delete(loginSet: String): Boolean {
        did.add("delete $loginSet")
        return letsGo
    }
}
