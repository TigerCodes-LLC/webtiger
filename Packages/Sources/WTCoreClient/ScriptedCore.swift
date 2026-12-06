public import WTContract

// A core that does what a test tells it to: a screen is tested without the Rust core, by
// scripting the answers and pushing the snapshots it should draw.
import Foundation
import Synchronization

/// A pressed link a `ScriptedCore` was asked about (074): the link, the page it was said to
/// be in, and the web view.
public struct LinkAsked: Equatable, Sendable {
    public let url: String
    public let page: String
    public let webViewID: UInt64
}

/// A navigation a `ScriptedCore` was asked about, whether it goes to a Preview or back out of
/// one (100): where to, the page the web view showed, the web view, whether a press began it,
/// and whether that press was on a link.
public struct PreviewAsked: Equatable, Sendable {
    public let url: String
    public let page: String
    public let webViewID: UInt64
    public let userGesture: Bool
    public let link: Bool

    public init(url: String, page: String, webViewID: UInt64, userGesture: Bool, link: Bool) {
        self.url = url
        self.page = page
        self.webViewID = webViewID
        self.userGesture = userGesture
        self.link = link
    }
}

/// An address a `ScriptedCore` was asked about on the fast path, and the web view: a page,
/// whether Guard is on for it (076); or where a navigation is going, whether it is to be
/// tried securely first (077).
/// A thing a page asked for that a `ScriptedCore` was asked about, whether Guard's rules
/// refuse it (083): its address, the page that asked, the web view, and what it is for.
public struct RefusalAsked: Equatable, Sendable {
    public let url: String
    public let page: String
    public let webViewID: UInt64
    public let kind: RequestKind

    public init(url: String, page: String, webViewID: UInt64, kind: RequestKind) {
        self.url = url
        self.page = page
        self.webViewID = webViewID
        self.kind = kind
    }
}

public struct GuardAsked: Equatable, Sendable {
    public let page: String
    public let webViewID: UInt64

    public init(page: String, webViewID: UInt64) {
        self.page = page
        self.webViewID = webViewID
    }
}

public final class ScriptedCore: CoreClient {
    public typealias Script = @Sendable (WTRequest.OneOf_Kind) throws -> WTResponse.OneOf_Kind

    private struct State {
        var requests: [WTRequest.OneOf_Kind] = []
        var reports: [WTEngineEvent] = []
        var verdicts: [String: NavigationVerdict] = [:]
        var cleaned: [String: String] = [:]
        var askedClean: [LinkAsked] = []
        var guardOff: [String] = []
        var askedGuard: [GuardAsked] = []
        var refused: [String] = []
        var askedRefusal: [RefusalAsked] = []
        var secureFirst: Set<String> = []
        var askedSecureFirst: [GuardAsked] = []
        var previews: [String: PreviewVerdict] = [:]
        var askedPreview: [PreviewAsked] = []
        var stopped = false
    }

    private let state = Mutex(State())
    private let script: Script
    public let events: AsyncStream<WTEvent.OneOf_Kind>
    private let continuation: AsyncStream<WTEvent.OneOf_Kind>.Continuation

    /// A core that answers every request with what `script` returns. The default answers Ack.
    public init(script: @escaping Script = { _ in .ack(WTAck()) }) {
        self.script = script
        (events, continuation) = AsyncStream.makeStream()
    }

    /// Every request made, in order.
    public var requests: [WTRequest.OneOf_Kind] {
        state.withLock { $0.requests }
    }

    /// Every report made, in order.
    public var reports: [WTEngineEvent] {
        state.withLock { $0.reports }
    }

    public var isStopped: Bool {
        state.withLock { $0.stopped }
    }

    /// Sends the shell an event, as the core would.
    public func emit(_ event: WTEvent.OneOf_Kind) {
        continuation.yield(event)
    }

    /// Sends the shell a window's snapshot.
    public func emit(_ window: WTWindowSnapshot, subscription: UInt64) {
        var snapshot = WTSnapshot()
        snapshot.subscriptionID = subscription
        snapshot.window = window
        emit(.snapshot(snapshot))
    }

    /// Sets where a pressed link is to lead instead (074). A link not set is followed as it
    /// is written.
    public func setCleaned(_ clean: String, for url: String) {
        state.withLock { $0.cleaned[url] = clean }
    }

    /// The pressed links the core was asked about, in order: the link, the page it was said
    /// to be in, and the web view.
    public var askedClean: [LinkAsked] {
        state.withLock { $0.askedClean }
    }

    /// Sets whether a navigation to an address goes to a Preview, or back out of one (100). An
    /// address not set is loaded.
    public func setPreview(_ verdict: PreviewVerdict, for url: String) {
        state.withLock { $0.previews[url] = verdict }
    }

    /// The navigations the core was asked about, whether each goes to a Preview or back out of
    /// one, in order.
    public var askedPreview: [PreviewAsked] {
        state.withLock { $0.askedPreview }
    }

    /// Sets whether a navigation to an address is to be tried at its secure address first
    /// (077). An address not set is not.
    public func setSecureFirst(_ first: Bool, for url: String) {
        state.withLock { state in
            if first {
                state.secureFirst.insert(url)
            } else {
                state.secureFirst.remove(url)
            }
        }
    }

    /// The navigations the core was asked about, whether each is to be tried securely
    /// first, in order: the address, and the web view.
    public var askedSecureFirst: [GuardAsked] {
        state.withLock { $0.askedSecureFirst }
    }

    /// Sets whether Guard is on for the pages whose address begins with `prefix` (076).
    /// Guard is on for every page that nothing was set for.
    public func setGuard(_ on: Bool, forPagesAt prefix: String) {
        state.withLock { state in
            state.guardOff.removeAll { $0 == prefix }
            if !on {
                state.guardOff.append(prefix)
            }
        }
    }

    /// The pages the core was asked about, whether Guard is on for them, in order.
    public var askedGuard: [GuardAsked] {
        state.withLock { $0.askedGuard }
    }

    /// Sets which things Guard's rules refuse (083): those whose address has `part` in it.
    /// None is refused that nothing was set for.
    public func setRefused(_ parts: [String]) {
        state.withLock { $0.refused = parts }
    }

    /// The things the core was asked about, whether Guard's rules refuse each, in order.
    public var askedRefusal: [RefusalAsked] {
        state.withLock { $0.askedRefusal }
    }

    /// Sets the navigation policy's answer for an address. Addresses not set are allowed.
    public func setVerdict(_ verdict: NavigationVerdict, for url: String) {
        state.withLock { $0.verdicts[url] = verdict }
    }

    public func send(_ kind: WTRequest.OneOf_Kind) -> CoreAnswer {
        // Taken down, and answered, before this returns: `requests` is in the order sent.
        let stopped = state.withLock { state in
            state.requests.append(kind)
            return state.stopped
        }
        let answer: Result<WTResponse.OneOf_Kind, any Error> = stopped ? .failure(CoreError.stopped) : Result { try script(kind) }
        return Task { try answer.get() }
    }

    public func report(_ event: WTEngineEvent) {
        state.withLock { $0.reports.append(event) }
    }

    public func navigationVerdict(for url: String, webViewID _: UInt64, mainFrame _: Bool, userGesture _: Bool) -> NavigationVerdict {
        state.withLock { $0.verdicts[url] } ?? .allow
    }

    public func cleanedLink(_ url: String, inPage pageURL: String, webViewID: UInt64) -> String? {
        state.withLock { state in
            state.askedClean.append(LinkAsked(url: url, page: pageURL, webViewID: webViewID))
            return state.cleaned[url]
        }
    }

    public func secureFirst(_ url: String, webViewID: UInt64) -> Bool {
        state.withLock { state in
            state.askedSecureFirst.append(GuardAsked(page: url, webViewID: webViewID))
            return state.secureFirst.contains(url)
        }
    }

    public func guardIsOn(forPage pageURL: String, webViewID: UInt64) -> Bool {
        state.withLock { state in
            state.askedGuard.append(GuardAsked(page: pageURL, webViewID: webViewID))
            return !state.guardOff.contains { pageURL.hasPrefix($0) }
        }
    }

    public func guardRefuses(_ url: String, inPage pageURL: String, webViewID: UInt64, kind: RequestKind) -> Bool {
        state.withLock { state in
            state.askedRefusal.append(RefusalAsked(url: url, page: pageURL, webViewID: webViewID, kind: kind))
            return kind != .document && state.refused.contains { url.contains($0) }
        }
    }

    public func preview(for url: String, inPage pageURL: String, webViewID: UInt64, userGesture: Bool, link: Bool) -> PreviewVerdict {
        state.withLock { state in
            state.askedPreview.append(PreviewAsked(url: url, page: pageURL, webViewID: webViewID, userGesture: userGesture, link: link))
            return state.previews[url] ?? PreviewVerdict.none
        }
    }

    public func stop() {
        state.withLock { $0.stopped = true }
        continuation.finish()
    }
}
