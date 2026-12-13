// The seam between the engine adapter's logic and the WebView itself, so the first is tested on
// the JVM without the second.
package com.tigercodes.webtiger.webview

import android.print.PrintDocumentAdapter
import android.view.View
import com.tigercodes.webtiger.core.NavigationVerdict
import com.tigercodes.webtiger.core.PreviewVerdict
import com.tigercodes.webtiger.core.RequestVerdict
import com.tigercodes.webtiger.core.ResourceType
import com.tigercodes.webtiger.core.StorageVerdict
import com.tigercodes.webtiger.core.v1.DialogKind
import com.tigercodes.webtiger.core.v1.EngineEvent
import com.tigercodes.webtiger.core.v1.NavigationCommand
import com.tigercodes.webtiger.core.v1.PermissionKind

/** One web view, as the engine holds it. [WebViewPage] is the real one. */
internal interface Page {
    /** The view a window shows for the page. Null when there is none: after its renderer died, or in a test. */
    val view: View?

    /** Loads an address. False when no web view could be made to load it in. */
    fun load(url: String): Boolean

    /**
     * Sends the web view to an address as a page sends it (072), and not as the person's own:
     * by a script in the document the web view has, which for one just made is the empty
     * document it begins with. Whether the script ran: when it did not, nothing is loaded.
     */
    suspend fun loadAsAPage(url: String): Boolean

    /** Back, forward, reload or stop. Nothing happens when the web view has nowhere to go. */
    fun command(command: NavigationCommand)

    /**
     * Finds text in the page and shows the match (010): the first, or with the same text again
     * the next, or the one before with `backwards`. Empty text clears what was found.
     */
    fun find(text: String, backwards: Boolean)

    /**
     * Sets the page's zoom, in per cent (012): it stays, whatever page the web view goes on to,
     * until it is set again.
     */
    fun zoom(percent: Int)

    /**
     * Pauses what the page plays that can be heard, in every frame, or plays again what was
     * paused (110). What became of it is said as the page's activity (052): played again, also
     * where it is what was said before, as the core waits for it.
     */
    fun sound(pause: Boolean)

    /**
     * Has the page leave full screen (112), as the core asks of a tab that is no longer shown,
     * and as the system's Back does: the WebView is told that its view of the page full screen
     * is put away, and takes it back. Nothing where the page is not full screen.
     */
    fun leaveFullScreen()

    /**
     * Offers the file at `url` as a download the person chose in a menu (022): what a link
     * leads to, or a picture. Nothing is fetched until the core has said.
     */
    fun save(url: String)

    /**
     * The web view's own state (051): what another web view can be made from, as far as the
     * engine keeps it. Null when it has none to give.
     */
    fun state(): ByteArray?

    /**
     * Makes the web view what a state says, at `url`, the page the state is of; or, where the
     * engine will not take the state, or the state is at another page, loads `url`. False when
     * no web view could be made to do either in.
     */
    fun restore(state: ByteArray, url: String): Boolean

    /**
     * The web view's picture as it is now (059): a JPEG no wider than `mostWide` pixels and of
     * no more than `mostBytes` bytes. Null when it has none to give, or none that small.
     */
    fun picture(mostWide: Int, mostBytes: Int): Pictured?

    /**
     * The page's document for printing (105 §3.6), named `name`, as the WebView makes it: the
     * page laid out in pages when the system asks. Null where there is no WebView to make it.
     */
    fun printDocument(name: String): PrintDocumentAdapter?

    /** Destroys the web view and releases what it held. */
    fun close()
}

/** A page's view full screen, as the WebView handed it over (112), and the web view whose page it is. */
class FullScreenShown(val webViewId: Long, val view: View)

/**
 * What the person pressed and held in a page (018, 022): where the link leads, and the
 * picture's address. A link, a picture, or a picture that is a link. And whose document has
 * it (073), as the engine said; null when the engine did not say.
 */
data class Pressed(val link: String = "", val picture: String = "", val document: InDocument? = null)

/** An address of the web: one a tab can start from, and a download can be fetched from. */
internal fun isOfTheWeb(url: String): Boolean = url.startsWith("http://", ignoreCase = true) || url.startsWith("https://", ignoreCase = true)

/** What a page needs of the engine: where its reports go, and who answers its questions. */
internal interface PageHost {
    fun report(event: EngineEvent)

    /** The certificates a person went on past (026): what is let through, and what each web view holds. */
    val certificates: Certificates

    fun navigationVerdict(url: String, webViewId: Long, mainFrame: Boolean, userGesture: Boolean): NavigationVerdict

    /** Called on the WebView's own threads. */
    fun requestVerdict(url: String, sourceUrl: String, webViewId: Long, resource: ResourceType): RequestVerdict

    /**
     * Whether a frame has its site's own storage (071): asked as the frame's document starts,
     * on a thread of the WebView's own. [pageUrl] is the page's address as the adapter knows it.
     */
    fun storageVerdict(origin: String, topOrigin: String, pageUrl: String, webViewId: Long): StorageVerdict

    /**
     * Where a link a person pressed in the page is to lead instead (074), as the core says:
     * null when it is to be followed as it is written. Asked at the click, on a thread of the
     * WebView's own. [pageUrl] is the page's address as the adapter knows it.
     */
    fun cleanedLink(link: String, pageUrl: String, webViewId: Long): String?

    /**
     * Whether a navigation the page is about to make is to be tried at its secure address
     * first (077), as the core says. Asked where the WebView asks about a navigation.
     */
    fun secureFirst(url: String, webViewId: Long): Boolean

    /**
     * Whether a navigation of the whole page, to [url], goes to a Preview or back out of one
     * (100), as the core says: none where the shell draws none. Asked where the WebView asks
     * about a navigation of the main frame. [pageUrl] is the page's address as the adapter
     * knows it; [userGesture] a person's press, and [link] that the press was on a link.
     */
    fun preview(url: String, pageUrl: String, webViewId: Long, userGesture: Boolean, link: Boolean): PreviewVerdict

    /**
     * What is hidden in the page a web view shows (080), as the core says: selectors, a
     * selector to a line, or nothing. Asked as each document starts, on a thread of the
     * WebView's own. [page] is the origin of the page the tab shows, as the document that
     * asks has it.
     */
    fun hidden(page: String, webViewId: Long): String

    /**
     * What is hidden in the page a web view shows by the classes and ids a document of it has
     * (082), as the core says: selectors, a selector to a line, or nothing. Asked as a
     * document comes to have its elements, on a thread of the WebView's own. [names] is those
     * the document has not asked about before, a name to a line.
     */
    fun hiddenHaving(page: String, names: String, webViewId: Long): String

    /**
     * The page of the web view `askingId` asked for a new window (006). The engine makes the
     * page the window's web view is, in the asking page's login set, and reports it; what
     * becomes of it is the core's to say. Null when none could be made.
     */
    fun newWindow(askingId: Long, userGesture: Boolean): Page?

    /** The page of the web view `webViewId` offered something to be downloaded (013). */
    fun download(webViewId: Long, offer: DownloadOffer)

    /**
     * A page of the web view `webViewId` asks, as `origin`, to use something of the device's
     * (014). `answer` tells the page yes or no, once the core has said. The adapter's name for
     * the request, to withdraw it by.
     */
    fun permissionAsked(webViewId: Long, origin: String, kinds: List<PermissionKind>, answer: (Boolean) -> Unit): Long

    /** The page no longer waits for an answer to that request. */
    fun permissionWithdrawn(request: Long)

    /**
     * A page of the web view `webViewId` says `message`, or asks, from a frame at `url` (016).
     * `answer` gives the page its answer, once the core has said: whether it was accepted, and
     * for a prompt the text.
     */
    fun dialog(webViewId: Long, url: String, kind: DialogKind, message: String, defaultText: String, answer: (Boolean, String) -> Unit)

    /**
     * A server asks who is there in the web view `webViewId` (017): its `host` and `realm`,
     * where the web view's load was `heading`, and whether the server refused an answer
     * already. `answer` gives the engine the server's answer, once the core has said: what was
     * typed, or null for none.
     */
    fun signIn(webViewId: Long, host: String, realm: String, heading: String, again: Boolean, answer: (Typed?) -> Unit)

    /**
     * The person pressed and held a link or a picture of the page of the web view `webViewId`
     * (018, 022): where the link leads and the picture's address, as the engine gives them.
     * The press is not the page's any more; what comes of it is the menu.
     */
    fun pressed(webViewId: Long, pressed: Pressed)

    /**
     * The person chose, in the bar the WebView shows for selected text, to search for the words
     * they selected in the page of the web view `webViewId` (023).
     */
    fun searchFor(webViewId: Long, words: String)

    /**
     * The WebView handed over its view of the page of the web view `webViewId` full screen
     * (112), for a window to show over everything else; or it is no window's to show any
     * more (`view` null): taken back, or gone with its page.
     */
    fun fullScreen(webViewId: Long, view: View?)

    /**
     * A page of the web view `webViewId` asks for a file (019). `give` gives the engine what
     * was picked, once: the files' addresses, or null for none.
     */
    fun files(webViewId: Long, asked: FilesAsked, give: (List<String>?) -> Unit)
}

/** Makes pages. [WebViewPages] makes real ones. */
internal interface PageFactory {
    /** Whether this device's WebView can keep one login set's data apart from another's. */
    val keepsLoginSetsApart: Boolean

    /**
     * A page whose web view runs in the login set `loginSet`, a UUID. Throws when the device
     * has no usable WebView. `forgetful`: the login set is a private window's (037), and the
     * keyboard is asked not to learn from what is typed in the page's fields. `privacySignal`:
     * the web view's pages are told Global Privacy Control (069).
     */
    fun create(webViewId: Long, loginSet: String, forgetful: Boolean, privacySignal: Boolean, host: PageHost): Page

    /**
     * A login set is about to be used that is a private window's (037): to be thrown away.
     * It is written down before its profile is made, so that a profile the app is killed
     * with is still known to be one to delete. False when it cannot be written down: there
     * is no private window then.
     */
    fun willThrowAway(loginSet: String): Boolean

    /**
     * Removes everything the pages of a login set stored: cookies, storage, caches, workers.
     * A private window's, when its last page is gone. Its profile itself cannot be deleted
     * until the app starts again (003 §5.2).
     */
    fun clear(loginSet: String)

    /**
     * Deletes the profiles of the private login sets an earlier run left: before any web
     * view is made, which is the only time the WebView lets a profile be deleted.
     */
    fun sweep()

    /**
     * Removes everything the pages of a login set stored, as [clear] does, and says whether it
     * was done, once it is (089): the core asks for the login set's pages to be loaded again
     * straight after, and a page loaded again must find nothing. True when nothing is left,
     * or there never was anything; false when the WebView had not done within its limit. The
     * pages of the login set, and its profile, stay.
     */
    suspend fun cleared(loginSet: String): Boolean

    /**
     * Deletes a login set's profile, with everything its pages stored (088): the last Space
     * that had it went. True when nothing of it is left, or there never was one. False when
     * the WebView will not let it go, which is in any run that has used it (003 §5.2): what
     * its pages stored is removed then, as [clear] removes it, and the profile stays until
     * it is asked for again in a run that has not used it.
     */
    fun delete(loginSet: String): Boolean
}
