// The Rust core behind its C ABI (Core/crates/wt-ffi/include/webtiger_core.h), through the JNI
// glue in the same library (Core/crates/wt-ffi/src/android.rs).
package com.tigercodes.webtiger.core

import com.tigercodes.webtiger.core.v1.CoreConfig
import com.tigercodes.webtiger.core.v1.CoreStatus
import com.tigercodes.webtiger.core.v1.EngineEvent
import com.tigercodes.webtiger.core.v1.Envelope
import com.tigercodes.webtiger.core.v1.Error
import com.tigercodes.webtiger.core.v1.Event
import com.tigercodes.webtiger.core.v1.HostRequest
import com.tigercodes.webtiger.core.v1.HostResponse
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.core.v1.Response
import java.io.IOException
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.coroutines.CoroutineContext
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.coroutines.launch

/** Receives every envelope the core sends: on the core's own thread, one call at a time. */
fun interface EnvelopeListener {
    /** The bytes are a copy the receiver keeps. What this throws is dropped by the glue. */
    fun onEnvelope(envelope: ByteArray)
}

/** What the C ABI's functions return (`WT_OK` and the rest in webtiger_core.h). */
object Status {
    const val OK = 0
    const val UNKNOWN_CORE = 1
    const val NULL_ARGUMENT = 2
    const val TOO_LARGE = 3
    const val MALFORMED = 4
    const val WRONG_THREAD = 5
    const val PANIC = 6
    const val BAD_ARGUMENT = 7
}

/**
 * The eight functions of the C ABI, as the JNI glue exports them: libwebtiger_core.so on Android,
 * the same library built for this machine in the JVM tests.
 */
internal object CoreLibrary {
    const val NAV_MAIN_FRAME = 1
    const val NAV_USER_GESTURE = 2
    const val NAV_LINK = 4
    const val NAV_ALLOW = 0
    const val NAV_CANCEL = 1
    const val NAV_EXTERNAL = 2
    const val VERDICT_ALLOW = 0
    const val VERDICT_BLOCK = 1
    const val STORAGE_OWN = 0
    const val STORAGE_APART = 1
    const val SECURE_FIRST_NO = 0
    const val SECURE_FIRST_YES = 1
    const val PREVIEW_NONE = 0
    const val PREVIEW_OPEN = 1
    const val PREVIEW_BACK = 2

    /** The longest message either way (`WT_MAX_MESSAGE_LEN`). */
    const val MAX_MESSAGE_LEN = 4 * 1024 * 1024

    init {
        System.loadLibrary("webtiger_core")
    }

    /** The contract the library implements: (major shl 16) or minor. */
    @JvmStatic external fun version(): Int

    /**
     * Starts a core from an encoded CoreConfig. Its handle, or 0: the listener has then had
     * CoreStatus FATAL with the code, on this thread, when it was the core that refused.
     */
    @JvmStatic external fun start(config: ByteArray, listener: EnvelopeListener): Long

    /** Hands the core an encoded Envelope. [Status.OK] when it was taken. Any thread. */
    @JvmStatic external fun send(core: Long, envelope: ByteArray): Int

    /**
     * Stops a core and waits for its thread to end: the listener is not called once this has
     * returned [Status.OK]. Called from inside the listener it stops nothing
     * ([Status.WRONG_THREAD]).
     */
    @JvmStatic external fun stop(core: Long): Int

    /** The navigation policy's verdict (`NAV_*`); [NAV_CANCEL] on any failure. Any thread. */
    @JvmStatic external fun navCheck(core: Long, url: String, webViewId: Long, flags: Int): Int

    /**
     * Where a pressed link is to lead instead (074), written into [out] as UTF-8: how many
     * bytes of it, or 0 when the link is to be followed as it is written, when the answer
     * does not fit [out], and on any failure. Any thread.
     */
    @JvmStatic external fun navClean(core: Long, url: String, pageUrl: String, webViewId: Long, flags: Int, out: ByteArray): Int

    /** Guard's verdict (`VERDICT_*`); [VERDICT_ALLOW] on any failure. Any thread. */
    @JvmStatic external fun guardCheck(core: Long, url: String, sourceUrl: String, webViewId: Long, resourceType: Int): Int

    /** Whether a frame has its site's own storage (`STORAGE_*`); [STORAGE_APART] on any failure. Any thread. */
    @JvmStatic external fun storageCheck(core: Long, origin: String, topOrigin: String, pageUrl: String, webViewId: Long): Int

    /**
     * Whether a navigation is to be tried at its secure address first (`SECURE_FIRST_*`, 077);
     * [SECURE_FIRST_NO] on any failure. Any thread.
     */
    @JvmStatic external fun navSecureFirst(core: Long, url: String, webViewId: Long): Int

    /**
     * Whether a navigation of the whole page goes to a Preview, or back out of one (`PREVIEW_*`,
     * 100); [PREVIEW_NONE] on any failure. Any thread.
     */
    @JvmStatic external fun navPreview(core: Long, url: String, pageUrl: String, webViewId: Long, flags: Int): Int

    /**
     * What is hidden in a page (080), written into [out] as UTF-8, a selector to a line, where
     * [out] has room for all of it: how many bytes it is, written or not, so that more than
     * [out] holds says how much room to ask again with. 0 when nothing is hidden, and on any
     * failure. Any thread.
     */
    @JvmStatic external fun guardHides(core: Long, pageUrl: String, webViewId: Long, out: ByteArray): Int

    @JvmStatic external fun guardHidesHaving(core: Long, pageUrl: String, names: String, webViewId: Long, out: ByteArray): Int
}

/**
 * The library's verdict on a frame's storage (`STORAGE_*`), read: a frame has its site's
 * storage on that one word, and anything else, a verdict this client does not know among
 * them, keeps it apart.
 */
internal fun storageVerdictOf(code: Int): StorageVerdict = if (code == CoreLibrary.STORAGE_OWN) StorageVerdict.OWN else StorageVerdict.APART

/** The running core. One per process. */
class NativeCore private constructor(
    /** Immutable, so the fast path reads it without a lock. */
    private val handle: Long,
    private val receiver: Receiver,
    host: HostServices,
    hostContext: CoroutineContext,
) : CoreClient {
    private val stopped = AtomicBoolean(false)

    /**
     * One coroutine answers host requests, one after the other, so they are performed in the
     * order the core made them.
     */
    private val answering: Job =
        CoroutineScope(hostContext + SupervisorJob()).launch {
            for ((id, request) in receiver.hostRequests) {
                val response =
                    try {
                        host.answer(request)
                    } catch (cancelled: CancellationException) {
                        throw cancelled
                    } catch (_: Exception) {
                        // A code and nothing else: an exception's words could name an address.
                        HostResponse(error = Error(code = "host.failed"))
                    }
                send(Envelope(id = id, host_response = response))
            }
        }

    override val events: Flow<Event> = receiver.events.receiveAsFlow()

    override suspend fun request(request: Request): Response {
        val answer = CompletableDeferred<Response>()
        val id = receiver.wait(answer) ?: throw CoreError.Stopped()
        val status = send(Envelope(id = id, request = request))
        if (status != Status.OK) {
            receiver.forget(id)
            throw if (status == Status.UNKNOWN_CORE) CoreError.Stopped() else CoreError.NotSent(status)
        }
        try {
            return answer.await()
        } catch (cancelled: CancellationException) {
            // The caller stopped waiting; the answer, when it comes, is for nobody.
            receiver.forget(id)
            throw cancelled
        }
    }

    override fun report(event: EngineEvent) {
        // Id 0: a notification, which the core does not answer.
        send(Envelope(request = Request(engine_event = event)))
    }

    override fun navigationVerdict(url: String, webViewId: Long, mainFrame: Boolean, userGesture: Boolean): NavigationVerdict {
        var flags = 0
        if (mainFrame) flags = flags or CoreLibrary.NAV_MAIN_FRAME
        if (userGesture) flags = flags or CoreLibrary.NAV_USER_GESTURE
        return when (CoreLibrary.navCheck(handle, url, webViewId, flags)) {
            CoreLibrary.NAV_ALLOW -> NavigationVerdict.ALLOW
            CoreLibrary.NAV_EXTERNAL -> NavigationVerdict.EXTERNAL
            else -> NavigationVerdict.CANCEL
        }
    }

    override fun requestVerdict(url: String, sourceUrl: String, webViewId: Long, resource: ResourceType): RequestVerdict =
        when (CoreLibrary.guardCheck(handle, url, sourceUrl, webViewId, resource.code)) {
            CoreLibrary.VERDICT_BLOCK -> RequestVerdict.BLOCK
            else -> RequestVerdict.ALLOW
        }

    override fun storageVerdict(origin: String, topOrigin: String, pageUrl: String, webViewId: Long): StorageVerdict =
        storageVerdictOf(CoreLibrary.storageCheck(handle, origin, topOrigin, pageUrl, webViewId))

    override fun secureFirst(url: String, webViewId: Long): Boolean =
        CoreLibrary.navSecureFirst(handle, url, webViewId) == CoreLibrary.SECURE_FIRST_YES

    override fun preview(url: String, pageUrl: String, webViewId: Long, userGesture: Boolean, link: Boolean): PreviewVerdict {
        var flags = CoreLibrary.NAV_MAIN_FRAME
        if (userGesture) flags = flags or CoreLibrary.NAV_USER_GESTURE
        if (link) flags = flags or CoreLibrary.NAV_LINK
        // The library answers NONE on any failure, a stopped core's among them.
        return when (CoreLibrary.navPreview(handle, url, pageUrl, webViewId, flags)) {
            CoreLibrary.PREVIEW_OPEN -> PreviewVerdict.OPEN
            CoreLibrary.PREVIEW_BACK -> PreviewVerdict.BACK
            else -> PreviewVerdict.NONE
        }
    }

    override fun cleanedLink(url: String, pageUrl: String, webViewId: Long): String? {
        // Room for the link and a little more: what is left of an address is seldom longer
        // than it was. One that does not fit is not written.
        val room = ByteArray(url.toByteArray(Charsets.UTF_8).size + ROOM_TO_SPARE)
        val pressed = CoreLibrary.NAV_MAIN_FRAME or CoreLibrary.NAV_USER_GESTURE
        val written = CoreLibrary.navClean(handle, url, pageUrl, webViewId, pressed, room)
        return if (written in 1..room.size) String(room, 0, written, Charsets.UTF_8) else null
    }

    override fun hidden(pageUrl: String, webViewId: Long): String {
        // Room for what a person's few rules name. Where they name more, the core says how
        // much room that takes, and is asked once more with as much. (Rules that grew
        // between the two questions do not fit again: nothing is hidden in that one
        // document, as on any failure.)
        var room = ByteArray(HIDDEN_ROOM)
        var length = CoreLibrary.guardHides(handle, pageUrl, webViewId, room)
        if (length > room.size) {
            room = ByteArray(length)
            length = CoreLibrary.guardHides(handle, pageUrl, webViewId, room)
        }
        return if (length in 1..room.size) String(room, 0, length, Charsets.UTF_8) else ""
    }

    override fun hiddenHaving(pageUrl: String, names: String, webViewId: Long): String {
        // As `hidden`: asked once more with the room the core says it takes.
        var room = ByteArray(HIDDEN_ROOM)
        var length = CoreLibrary.guardHidesHaving(handle, pageUrl, names, webViewId, room)
        if (length > room.size) {
            room = ByteArray(length)
            length = CoreLibrary.guardHidesHaving(handle, pageUrl, names, webViewId, room)
        }
        return if (length in 1..room.size) String(room, 0, length, Charsets.UTF_8) else ""
    }

    override fun stop() {
        if (!stopped.compareAndSet(false, true)) return
        answering.cancel()
        // Returns once the core's thread has ended: the listener is silent from here on.
        if (CoreLibrary.stop(handle) == Status.WRONG_THREAD) {
            // Called from inside the listener, where the core cannot wait for its own thread:
            // another thread stops it.
            Thread({
                CoreLibrary.stop(handle)
                receiver.finish()
            }, "wt-core-stop").start()
            return
        }
        receiver.finish()
    }

    private fun send(envelope: Envelope): Int = CoreLibrary.send(handle, envelope.encode())

    companion object {
        /** The contract this shell was built with (`WT_CONTRACT_*` in webtiger_core.h). */
        const val CONTRACT_MAJOR = 1
        const val CONTRACT_MINOR = 99

        /** How much longer than a pressed link the room for its clean address is (074). */
        private const val ROOM_TO_SPARE = 64

        /** The room for what is hidden in a page (080) the first time it is asked: more than a person's few rules name. */
        private const val HIDDEN_ROOM = 4096

        /**
         * Starts the core. [config] needs no contract version: it is filled in here. Host
         * requests are answered by [host] in [hostContext]: the main thread for an engine
         * adapter. Throws [CoreError.StartRefused] with the core's code, or
         * [CoreError.ContractMismatch].
         */
        fun start(config: CoreConfig, host: HostServices, hostContext: CoroutineContext): NativeCore {
            val library = CoreLibrary.version()
            if (library ushr 16 != CONTRACT_MAJOR) throw CoreError.ContractMismatch(library)
            val bytes = config.copy(contract_major = CONTRACT_MAJOR, contract_minor = CONTRACT_MINOR).encode()
            val receiver = Receiver()
            val handle = CoreLibrary.start(bytes, receiver)
            if (handle == 0L) throw CoreError.StartRefused(receiver.fatalCode ?: "start.failed")
            return NativeCore(handle, receiver, host, hostContext)
        }
    }
}

/**
 * What the core delivers to: the requests waiting for an answer, and the channels events and
 * host requests leave through.
 */
private class Receiver : EnvelopeListener {
    private val lock = Any()
    private var nextId = 1L
    private val waiting = HashMap<Long, CompletableDeferred<Response>>()
    private var finished = false

    /** The code of a FATAL status, when one arrived: why a start was refused. */
    @Volatile var fatalCode: String? = null
        private set

    val events = Channel<Event>(Channel.UNLIMITED)
    val hostRequests = Channel<Pair<Long, HostRequest>>(Channel.UNLIMITED)

    /** Registers a request's answer. Its id, or null when the core has stopped. */
    fun wait(answer: CompletableDeferred<Response>): Long? =
        synchronized(lock) {
            if (finished) return null
            val id = nextId++
            waiting[id] = answer
            id
        }

    fun forget(id: Long) {
        synchronized(lock) { waiting.remove(id) }
    }

    override fun onEnvelope(envelope: ByteArray) {
        val decoded =
            try {
                Envelope.ADAPTER.decode(envelope)
            } catch (_: IOException) {
                return
            }
        val response = decoded.response
        val event = decoded.event
        val hostRequest = decoded.host_request
        when {
            response != null -> {
                val answer = synchronized(lock) { waiting.remove(decoded.id) } ?: return
                val error = response.error
                when {
                    error != null -> answer.completeExceptionally(CoreError.Refused(error.code, error.field_))
                    response.hasKind() -> answer.complete(response)
                    else -> answer.completeExceptionally(CoreError.Refused("response.empty", ""))
                }
            }
            event != null -> {
                val status = event.status
                if (status != null && status.state == CoreStatus.State.STATE_FATAL) fatalCode = status.code
                events.trySend(event)
            }
            hostRequest != null -> hostRequests.trySend(decoded.id to hostRequest)
        }
    }

    /** The core has stopped: nothing more will arrive. */
    fun finish() {
        val unanswered =
            synchronized(lock) {
                finished = true
                waiting.values.toList().also { waiting.clear() }
            }
        for (answer in unanswered) answer.completeExceptionally(CoreError.Stopped())
        events.close()
        hostRequests.close()
    }
}

/**
 * Whether an answer is one of the kinds this shell knows. Each kind the contract gains is named
 * here: one that is not was taken for no answer at all, which is how a new tab's answer, then a
 * page of history, and then the list of Spaces came back as "response.empty" (each found on a
 * device). A test now reads the contract's own list of kinds and fails for one that is missing.
 */
internal fun Response.hasKind(): Boolean =
    listOf(
        ack, pong, subscribed, window_opened, tab_opened, history_page, address_suggestions, downloads_page, permissions_page,
        search_settings, spaces_page, space_created, group_made, icons_page, archive_page, awake_page, pictures_page, guard_rules,
        cleaned_link, guard_lists, guard_list_added, guard_refused, split_made, import_read, import_applied,
        link_rules, link_rule_added, quick_window_opened, quick_window_moved, sites_page, site_opened, plugin_read,
        plugin_installed, plugins_page,
    ).any { it != null }
