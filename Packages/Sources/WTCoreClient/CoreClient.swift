// The core as Swift sees it (docs/features/001-foundations.md §6): requests in, answers and
// snapshots out, host services answered. The shell holds no browser logic; it asks here.
public import WTContract

/// Why a call to the core failed.
public enum CoreError: Error, Equatable, Sendable {
    /// The core answered with an error. `code` is stable ("tab.unknown"); the shell turns it
    /// into words.
    case refused(code: String, field: String)
    /// The core would not start, with the code its CoreStatus carried ("start.data_dir").
    case startRefused(code: String)
    /// The library speaks another major version of the contract.
    case contractMismatch(library: UInt32)
    /// `wt_core_send` returned this status instead of taking the message.
    case notSent(status: Int32)
    /// The core has stopped.
    case stopped
}

/// What the navigation policy says about a navigation a web view is about to make.
public enum NavigationVerdict: Equatable, Sendable {
    case allow
    case cancel
    /// Not a page: refuse it in the web view and hand the address to the system.
    case external
}

/// Whether a navigation of the whole page goes to a Preview, or back out of one (100).
public enum PreviewVerdict: Equatable, Sendable {
    /// Load it.
    case none
    /// A link a person pressed in a Site's page, to another site: refuse it, and report
    /// `PreviewRequested`.
    case open
    /// In a Preview's page, to the site its link was pressed in: refuse it, and report
    /// `PreviewCameBack`.
    case back
}

/// What a thing a page asks for is for, as far as whoever asks the core can say (064): the
/// kinds the fast path knows that an engine's adapter names.
public enum RequestKind: Equatable, Sendable {
    /// The top frame's own document: never refused, and where a page's count of what was
    /// refused begins again (083).
    case document
    case script
    case stylesheet
    case image
    case media
    case other
}

/// What the core asks the platform for (000 §5.5). The engine adapter answers.
public protocol HostServices: AnyObject, Sendable {
    /// Answers one host request. Requests arrive, and are answered, in the order the core
    /// made them: a web view's creation always comes before its first load.
    @MainActor func answer(_ request: WTHostRequest.OneOf_Kind) async -> WTHostResponse.OneOf_Kind

    /// Begins a host request that takes its time, now, in its turn, and gives back the wait
    /// for its answer: the requests after it are answered meanwhile, and its own answer is
    /// sent when it comes. `nil` for a request that is answered in its turn, which is every
    /// one but a web view's picture (059): an engine may take seconds to draw one, and the
    /// next request may be the web view of the tab a person has just opened.
    @MainActor func begin(_ request: WTHostRequest.OneOf_Kind) -> (@MainActor @Sendable () async -> WTHostResponse.OneOf_Kind)?
}

public extension HostServices {
    /// A host that takes its time over nothing.
    @MainActor func begin(_: WTHostRequest.OneOf_Kind) -> (@MainActor @Sendable () async -> WTHostResponse.OneOf_Kind)? {
        nil
    }
}

/// The core. `NativeCore` is the real one; `ScriptedCore` stands in for it in tests.
public protocol CoreClient: AnyObject, Sendable {
    /// Sends a request now, and returns the wait for its answer. The request has left for the
    /// core when this returns, so requests sent one after the other from one thread reach the
    /// core in that order: what a person did first, the core hears first. (An `async` function
    /// does not promise that by itself: two tasks that each call one may run in either order.)
    ///
    /// The answer's wait throws `CoreError.refused` when the answer is an error. It need not
    /// be waited for.
    func send(_ kind: WTRequest.OneOf_Kind) -> CoreAnswer
    /// Reports what a web view did. A notification: nothing comes back.
    func report(_ event: WTEngineEvent)
    /// Everything the core says unasked, in order. One consumer.
    var events: AsyncStream<WTEvent.OneOf_Kind> { get }
    /// The fast path: whether a web view may make a navigation. Synchronous, and callable
    /// from any thread.
    func navigationVerdict(for url: String, webViewID: UInt64, mainFrame: Bool, userGesture: Bool) -> NavigationVerdict
    /// The fast path: where a link is to lead instead (074), that a person pressed in the
    /// page at `pageURL` and that takes the whole page somewhere: its address without what
    /// is there to follow a click from one site to another. Nil when the link is to be
    /// followed as it is written. Synchronous, and callable from any thread.
    func cleanedLink(_ url: String, inPage pageURL: String, webViewID: UInt64) -> String?
    /// The fast path: whether a navigation a web view is about to make, to `url`, is to be
    /// tried at its secure address first (077): an address in the clear that has a secure
    /// address to try, whose host the person has not gone on to in the clear. Asked of the
    /// main frame's own new navigations that ask for a page. Synchronous, and callable
    /// from any thread.
    func secureFirst(_ url: String, webViewID: UInt64) -> Bool
    /// The fast path: whether Guard is on for the page at `pageURL` in a web view, by the
    /// nearest switch that says anything (067). For an engine that holds requests against
    /// Guard's rules by itself (076), asked as the web view is about to go to the page.
    /// Synchronous, and callable from any thread.
    func guardIsOn(forPage pageURL: String, webViewID: UInt64) -> Bool
    /// The fast path: whether Guard's rules refuse a thing the page at `pageURL` asked for in
    /// a web view (064). What the core says it refuses is counted for the page, and a
    /// question about the page's own document begins the count again (083). For an engine
    /// that holds requests against the rules by itself (076) and tells nobody what it
    /// refused: its adapter asks about what it heard was not fetched, and about a page's own
    /// document as it commits. Synchronous, and callable from any thread.
    func guardRefuses(_ url: String, inPage pageURL: String, webViewID: UInt64, kind: RequestKind) -> Bool
    /// The fast path: whether a navigation of the whole page, to `url`, that a web view showing
    /// the page at `pageURL` is about to make, goes to a Preview or back out of one (100).
    /// Asked by a shell that draws a Preview, of each navigation of the main frame the core has
    /// allowed: with whether a person's press began it, and whether that press was on a link.
    /// Synchronous, and callable from any thread.
    func preview(for url: String, inPage pageURL: String, webViewID: UInt64, userGesture: Bool, link: Bool) -> PreviewVerdict
    /// Stops the core. Requests still waiting throw `CoreError.stopped`.
    func stop()
}

public extension CoreClient {
    /// A core that has nothing to say of a pressed link: it is followed as it is written.
    func cleanedLink(_: String, inPage _: String, webViewID _: UInt64) -> String? {
        nil
    }

    /// A core that has nothing to say of a navigation in the clear: it is made as written.
    func secureFirst(_: String, webViewID _: UInt64) -> Bool {
        false
    }

    /// A core that has nothing to say of Guard: off, and no request is held against a rule.
    func guardIsOn(forPage _: String, webViewID _: UInt64) -> Bool {
        false
    }

    /// A core that has nothing to say of a request: it refuses none, and counts none.
    func guardRefuses(_: String, inPage _: String, webViewID _: UInt64, kind _: RequestKind) -> Bool {
        false
    }

    /// A core that has nothing to say of a Preview: every navigation is loaded.
    func preview(for _: String, inPage _: String, webViewID _: UInt64, userGesture _: Bool, link _: Bool) -> PreviewVerdict {
        .none
    }
}

/// The wait for the answer to a request that has been sent.
public typealias CoreAnswer = Task<WTResponse.OneOf_Kind, any Error>

public extension CoreClient {
    /// Sends a request and waits for its answer. Throws `CoreError.refused` when the answer
    /// is an error.
    func request(_ kind: WTRequest.OneOf_Kind) async throws -> WTResponse.OneOf_Kind {
        try await send(kind).value
    }

    /// Sends a request whose answer must be an Ack.
    func perform(_ kind: WTRequest.OneOf_Kind) async throws {
        _ = try await request(kind)
    }
}
