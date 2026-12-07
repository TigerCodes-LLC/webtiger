// A Quick window as the design catalogue shows it (101, 004): the real window over a scripted
// core that publishes it. On a Mac, the only system that draws one.
#if os(macOS)
    import SwiftUI
    import WTContract
    import WTCoreClient
    import WTWebKit

    struct CatalogueQuickWindow: View {
        @State private var session = CatalogueQuickWindow.session()

        var body: some View {
            QuickWindowView(session: session, windowID: Self.windowID)
        }

        static let windowID: UInt64 = 60

        /// The Quick window as a core would say it: a link from another app, to a newspaper's
        /// page, at rest, in the logins of a Space named Work, which is blue.
        static var snapshot: WTWindowSnapshot {
            var window = WTWindowSnapshot()
            window.windowID = windowID
            window.quickWindow = true
            window.tab.tabID = 61
            window.tab.webViewID = 62
            window.tab.title = "A new bridge for the river"
            window.tab.address.url = "https://news.example.org/2026/bridge"
            window.tab.address.display = "news.example.org/2026/bridge"
            window.tab.address.host = "news.example.org"
            window.tab.address.security = .secure
            window.tab.loadState = .idle
            window.tab.zoom.percent = 100
            window.spaceID = 1
            window.spaceName = "Work"
            window.spaceColour = "blue"
            return window
        }

        /// A core that answers the window's subscription with it, as a core does: the first
        /// snapshot comes with the answer.
        static func session() -> BrowserSession {
            let published = snapshot
            let emitter = Emitter()
            let core = ScriptedCore { request in
                guard case .subscribe = request else { return .ack(WTAck()) }
                emitter.core?.emit(published, subscription: 3)
                var subscribed = WTSubscribed()
                subscribed.subscriptionID = 3
                return .subscribed(subscribed)
            }
            emitter.core = core
            return BrowserSession(core: core, engine: WebKitEngine())
        }
    }

    /// Lets the scripted core's script reach the core it is the script of.
    private final class Emitter: @unchecked Sendable {
        var core: ScriptedCore?
    }
#endif
