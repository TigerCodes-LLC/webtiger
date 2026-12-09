// The default browser (109), on Apple's systems: what the system says of the browser that links of
// the web open in, said to the core, and the system's way of asking the person to make WebTiger
// it. On a Mac, the app the system opens an address of the web with, by its bundle identifier, and
// the system's own dialog. On an iPhone and an iPad, unavailable, until Apple grants the app the
// browser entitlement (§3.7). Not in fake mode, nor in any session a test makes: there a stand-in
// says what a suite told it to, and answers yes when it is asked, with nothing of the system's
// shown (§3.8). The core decides whether to ask and to offer; the shell only reads and asks.
#if os(macOS)
    import AppKit
#endif
public import WTContract
import Foundation

/// What a session reads the default browser from, and asks the system by (109 §3.1).
@MainActor
public protocol SystemBrowser: AnyObject {
    /// What the system says now.
    func state() -> WTDefaultBrowserState
    /// Asks the system, its way, to make WebTiger the default browser; returns once the system
    /// has answered, or at once where it shows nothing.
    func ask() async
}

/// Fake mode's stand-in for the system (109 §3.8), and every session a test makes: it says what
/// it was told to, WebTiger being the default unless a suite says otherwise, and answers yes when
/// it is asked, with nothing of the system's shown.
@MainActor
public final class StandInBrowser: SystemBrowser {
    /// What it says.
    public var says: WTDefaultBrowserState
    /// How many times it was asked.
    public private(set) var asked = 0

    public init(saying says: WTDefaultBrowserState = .isDefault) {
        self.says = says
    }

    /// What fake mode's stand-in says for a run (109 §3.8): not the default where a suite said
    /// so (`WEBTIGER_FAKE_DEFAULT_BROWSER=no`), and the default otherwise.
    public nonisolated static func says(environment: [String: String]) -> WTDefaultBrowserState {
        environment["WEBTIGER_FAKE_DEFAULT_BROWSER"] == "no" ? .notDefault : .isDefault
    }

    public func state() -> WTDefaultBrowserState {
        says
    }

    public func ask() async {
        asked += 1
        says = .isDefault
    }
}

#if os(macOS)
    /// A Mac's default browser (109 §3.5): the app the system opens an address of the web with.
    /// A Mac always lets an app ask, with a dialog of the system's own before anything changes.
    @MainActor
    final class MacBrowser: SystemBrowser {
        /// What is said for the app the system opens an address of the web with: this app's,
        /// from any build of it (the same bundle identifier), is the default; another's, or
        /// none, is not.
        nonisolated static func state(handler: String?, own: String?) -> WTDefaultBrowserState {
            guard let own, handler == own else { return .notDefault }
            return .isDefault
        }

        func state() -> WTDefaultBrowserState {
            Self.state(handler: Self.handler(of: "https"), own: Bundle.main.bundleIdentifier)
        }

        /// The bundle identifier of the app the system opens an address of this scheme with.
        private static func handler(of scheme: String) -> String? {
            guard let address = URL(string: "\(scheme)://example.com/"),
                  let app = NSWorkspace.shared.urlForApplication(toOpen: address) else { return nil }
            return Bundle(url: app)?.bundleIdentifier
        }

        /// The system's dialog, for `http`; and once the person has said yes to it, for `https`
        /// as well, where the system did not change that with `http` (§3.5). A refusal asks
        /// nothing more, and changes nothing.
        func ask() async {
            let own = Bundle.main.bundleURL
            do {
                try await NSWorkspace.shared.setDefaultApplication(at: own, toOpenURLsWithScheme: "http")
            } catch {
                return
            }
            if Self.handler(of: "https") != Bundle.main.bundleIdentifier {
                try? await NSWorkspace.shared.setDefaultApplication(at: own, toOpenURLsWithScheme: "https")
            }
        }
    }
#else
    /// An iPhone's and an iPad's default browser (109 §3.7): the system lets WebTiger neither be
    /// the default nor ask, until Apple grants the app the browser entitlement.
    @MainActor
    final class UnavailableBrowser: SystemBrowser {
        func state() -> WTDefaultBrowserState {
            .unavailable
        }

        func ask() async {}
    }
#endif

extension BrowserSession {
    /// Says to the core what the system says of the default browser (109 §3.1). Nothing is
    /// waited for.
    func sayDefaultBrowser() {
        var said = WTSayDefaultBrowser()
        said.state = systemBrowser.state()
        _ = core.send(.sayDefaultBrowser(said))
    }

    /// Says it now; and on a Mac again each time the app becomes active (§3.5): what the system
    /// says may have changed meanwhile, in its settings or by another browser's asking, and
    /// the app becomes active again as the system's dialog closes. Listened for once, however
    /// often it is started. `centre`: where the app's becoming active is posted; a test passes
    /// one of its own.
    func sayDefaultBrowserFromNowOn(centre: NotificationCenter = .default) {
        sayDefaultBrowser()
        #if os(macOS)
            guard becomingActive == nil else { return }
            becomingActive = centre
                .addObserver(forName: NSApplication.didBecomeActiveNotification, object: nil, queue: .main) { [weak self] _ in
                    MainActor.assumeIsolated {
                        self?.sayDefaultBrowser()
                    }
                }
        #endif
    }

    /// Asks the system, its way, to make WebTiger the default browser, the core having said yes
    /// (109 §3.2); and says what the system says once it has answered.
    func askToBeDefaultBrowser() async {
        await systemBrowser.ask()
        sayDefaultBrowser()
    }
}
