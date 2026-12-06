// A core that does what a test tells it to: a screen is tested without the Rust core, by
// scripting the answers and pushing the snapshots it should draw.
package com.tigercodes.webtiger.core

import com.tigercodes.webtiger.core.v1.Ack
import com.tigercodes.webtiger.core.v1.EngineEvent
import com.tigercodes.webtiger.core.v1.Event
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.core.v1.Response
import com.tigercodes.webtiger.core.v1.Snapshot
import com.tigercodes.webtiger.core.v1.WindowSnapshot
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.receiveAsFlow

/** A frame whose storage a [ScriptedCore] was asked about (071): what was said of it. */
data class FrameAsked(val origin: String, val topOrigin: String, val pageUrl: String, val webViewId: Long)

/** A pressed link a [ScriptedCore] was asked about (074): the link, the page it was said to be in, and the web view. */
data class LinkAsked(val url: String, val pageUrl: String, val webViewId: Long)

/** A navigation a [ScriptedCore] was asked about, whether it is to be tried securely first (077). */
data class NavigationAsked(val url: String, val webViewId: Long)

/**
 * A navigation a [ScriptedCore] was asked about, whether it goes to a Preview or back out of one
 * (100): where to, the page the web view showed, the web view, whether a press began it, and
 * whether that press was on a link.
 */
data class PreviewAsked(val url: String, val pageUrl: String, val webViewId: Long, val userGesture: Boolean, val link: Boolean)

/** A page a [ScriptedCore] was asked about, what is hidden in it (080): the page as it was said, and the web view. */
data class PageAsked(val pageUrl: String, val webViewId: Long)

/** A question about what is hidden in a page by the names it has (082): the page, the names as they were asked (a name to a line), and the web view. */
data class NamesAsked(val pageUrl: String, val names: String, val webViewId: Long)

/**
 * A core that answers every request with what [script] returns; the default answers Ack. A
 * script refuses by throwing [CoreError.Refused].
 */
class ScriptedCore(private val script: (Request) -> Response = { Response(ack = Ack()) }) : CoreClient {
    private val lock = Any()
    private val made = ArrayList<Request>()
    private val reported = ArrayList<EngineEvent>()
    private val navigationVerdicts = HashMap<String, NavigationVerdict>()
    private val requestVerdicts = HashMap<String, RequestVerdict>()
    private val asked = ArrayList<Pair<String, ResourceType>>()
    private val framesAsked = ArrayList<FrameAsked>()
    private val cleaned = HashMap<String, String>()
    private val linksAskedOf = ArrayList<LinkAsked>()
    private val securelyFirst = HashSet<String>()
    private val navigationsAskedOf = ArrayList<NavigationAsked>()
    private val previews = HashMap<String, PreviewVerdict>()
    private val previewsAskedOf = ArrayList<PreviewAsked>()
    private var storage: (FrameAsked) -> StorageVerdict = { StorageVerdict.OWN }
    private var hides: (PageAsked) -> String = { "" }
    private val pagesAskedOf = ArrayList<PageAsked>()
    private var hidesHaving: (NamesAsked) -> String = { "" }
    private val namesAskedOf = ArrayList<NamesAsked>()
    private var stopped = false
    private val channel = Channel<Event>(Channel.UNLIMITED)

    override val events: Flow<Event> = channel.receiveAsFlow()

    /** Every request made, in order. */
    val requests: List<Request> get() = synchronized(lock) { made.toList() }

    /** Every report made, in order. */
    val reports: List<EngineEvent> get() = synchronized(lock) { reported.toList() }

    /** Every request a page made that was put to Guard, in order: its address, and what it was said to be for. */
    val guarded: List<Pair<String, ResourceType>> get() = synchronized(lock) { asked.toList() }

    /** Every frame whose storage was asked about (071), in order. */
    val frames: List<FrameAsked> get() = synchronized(lock) { framesAsked.toList() }

    val isStopped: Boolean get() = synchronized(lock) { stopped }

    /** Sends the shell an event, as the core would. */
    fun emit(event: Event) {
        channel.trySend(event)
    }

    /** Sends the shell a window's snapshot. */
    fun emit(window: WindowSnapshot, subscription: Long) {
        emit(Event(snapshot = Snapshot(subscription_id = subscription, window = window)))
    }

    /** Sets the navigation policy's answer for an address. Addresses not set are allowed. */
    fun setVerdict(verdict: NavigationVerdict, url: String) {
        synchronized(lock) { navigationVerdicts[url] = verdict }
    }

    /** Sets Guard's answer for a request's address. Addresses not set are allowed. */
    fun setVerdict(verdict: RequestVerdict, url: String) {
        synchronized(lock) { requestVerdicts[url] = verdict }
    }

    /** Sets where a pressed link is to lead instead (074). A link not set is followed as it is written. */
    fun setCleaned(clean: String, url: String) {
        synchronized(lock) { cleaned[url] = clean }
    }

    /** The pressed links the core was asked about, in order. */
    val linksAsked: List<LinkAsked> get() = synchronized(lock) { linksAskedOf.toList() }

    /** Sets whether a navigation to an address is to be tried at its secure address first (077). One not set is not. */
    fun setSecureFirst(first: Boolean, url: String) {
        synchronized(lock) { if (first) securelyFirst.add(url) else securelyFirst.remove(url) }
    }

    /** The navigations the core was asked about, whether each is to be tried securely first, in order. */
    val navigationsAsked: List<NavigationAsked> get() = synchronized(lock) { navigationsAskedOf.toList() }

    /** Sets whether a navigation to an address goes to a Preview, or back out of one (100). An address not set is loaded. */
    fun setPreview(verdict: PreviewVerdict, url: String) {
        synchronized(lock) { previews[url] = verdict }
    }

    /** The navigations the core was asked about, whether each goes to a Preview or back out of one, in order. */
    val previewsAsked: List<PreviewAsked> get() = synchronized(lock) { previewsAskedOf.toList() }

    /** Sets what is hidden in a page (080): selectors, a selector to a line. Until it is set, nothing is. */
    fun setHidden(hidden: (PageAsked) -> String) {
        synchronized(lock) { hides = hidden }
    }

    /** The pages the core was asked about, what is hidden in each, in order. */
    val pagesAsked: List<PageAsked> get() = synchronized(lock) { pagesAskedOf.toList() }

    /** What is hidden in a page by the names it has (082): the selectors, a selector to a line, for each question. Nothing until this is said. */
    fun setHiddenHaving(hidden: (NamesAsked) -> String) {
        synchronized(lock) { hidesHaving = hidden }
    }

    /** Every question about the names a page has, in order. */
    val namesAsked: List<NamesAsked> get() = synchronized(lock) { namesAskedOf.toList() }

    /**
     * Sets what is said of a frame's storage (071). Until it is set, every frame has its
     * site's own: an engine under this core is as it is by itself.
     */
    fun setStorage(verdict: (FrameAsked) -> StorageVerdict) {
        synchronized(lock) { storage = verdict }
    }

    override suspend fun request(request: Request): Response {
        val wasStopped =
            synchronized(lock) {
                made.add(request)
                stopped
            }
        if (wasStopped) throw CoreError.Stopped()
        val response = script(request)
        response.error?.let { throw CoreError.Refused(it.code, it.field_) }
        return response
    }

    override fun report(event: EngineEvent) {
        synchronized(lock) { reported.add(event) }
    }

    override fun navigationVerdict(url: String, webViewId: Long, mainFrame: Boolean, userGesture: Boolean): NavigationVerdict =
        synchronized(lock) { navigationVerdicts[url] } ?: NavigationVerdict.ALLOW

    override fun requestVerdict(url: String, sourceUrl: String, webViewId: Long, resource: ResourceType): RequestVerdict =
        synchronized(lock) {
            asked.add(url to resource)
            requestVerdicts[url]
        } ?: RequestVerdict.ALLOW

    override fun secureFirst(url: String, webViewId: Long): Boolean =
        synchronized(lock) {
            navigationsAskedOf.add(NavigationAsked(url, webViewId))
            url in securelyFirst
        }

    override fun preview(url: String, pageUrl: String, webViewId: Long, userGesture: Boolean, link: Boolean): PreviewVerdict =
        synchronized(lock) {
            previewsAskedOf.add(PreviewAsked(url, pageUrl, webViewId, userGesture, link))
            previews[url]
        } ?: PreviewVerdict.NONE

    override fun cleanedLink(url: String, pageUrl: String, webViewId: Long): String? =
        synchronized(lock) {
            linksAskedOf.add(LinkAsked(url, pageUrl, webViewId))
            cleaned[url]
        }

    override fun hidden(pageUrl: String, webViewId: Long): String {
        val page = PageAsked(pageUrl, webViewId)
        val says =
            synchronized(lock) {
                pagesAskedOf.add(page)
                hides
            }
        return says(page)
    }

    override fun hiddenHaving(pageUrl: String, names: String, webViewId: Long): String {
        val asked = NamesAsked(pageUrl, names, webViewId)
        val says =
            synchronized(lock) {
                namesAskedOf.add(asked)
                hidesHaving
            }
        return says(asked)
    }

    override fun storageVerdict(origin: String, topOrigin: String, pageUrl: String, webViewId: Long): StorageVerdict {
        val frame = FrameAsked(origin, topOrigin, pageUrl, webViewId)
        val says =
            synchronized(lock) {
                framesAsked.add(frame)
                storage
            }
        return says(frame)
    }

    override fun stop() {
        synchronized(lock) { stopped = true }
        channel.close()
    }
}
