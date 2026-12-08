// The app. Everything testable lives in Packages; this only starts the core and hosts
// WTUI's window.
import AppIntents
import SwiftUI
import WTCoreClient
import WTUI

@main
struct WebTigerApp: App {
    @State private var launch = Launch()
    #if os(iOS)
        /// Whether the app is in front: as it comes in front and as it goes behind, the system is
        /// given the Spaces the App Shortcuts name (103), which change only while it is in front.
        @Environment(\.scenePhase) private var scenePhase
    #endif
    #if os(macOS)
        /// The app's own way to open a window, there with no window open: what an ask from
        /// outside the app opens one with (103).
        @Environment(\.openWindow) private var openWindow
    #endif

    #if os(macOS)
        init() {
            BrowserCommands.useTheBrowsersOwnTabs()
            // The Mac's services (108), given to AppKit as the app finishes launching.
            ServicesOffered.offerAsTheAppFinishesLaunching()
        }
    #endif

    var body: some Scene {
        WindowGroup(id: BrowserWindowView.browserWindows) {
            switch launch.outcome {
            case let .started(session):
                #if os(macOS)
                    BrowserWindowView(session: session)
                #else
                    // One window at a time: a private window (037) is shown in its place.
                    BrowserWindowsView(session: session)
                #endif
            case let .refused(code):
                StartFailedView(code: code)
            case .catalogue:
                CatalogueView()
            }
        }
        #if os(macOS)
        .defaultSize(width: 1100, height: 760)
        // A browser window for an ask from outside the app where none is open, and a private
        // window asked for (103).
        .opensWindowsForAsks(of: launch.session, with: openWindow)
        #else
        .onChange(of: scenePhase, initial: true) { _, phase in
            if phase != .inactive {
                WebTigerShortcuts.updateAppShortcutParameters()
            }
        }
        #endif

        #if os(macOS)
            // Private windows (037): what New Private Window opens. The system does not put
            // one back when the app starts again, and hands it nothing from other apps.
            WindowGroup(id: BrowserWindowView.privateWindows) {
                switch launch.outcome {
                case let .started(session):
                    BrowserWindowView(privateIn: session)
                case let .refused(code):
                    StartFailedView(code: code)
                case .catalogue:
                    CatalogueView()
                }
            }
            .defaultSize(width: 1100, height: 760)
            .restorationBehavior(.disabled)
            .handlesExternalEvents(matching: [])

            // Quick windows (101): a link from another app that no rule sends to a Space opens
            // in one, apart from the Spaces. Each draws the window of the core's it is opened
            // for. The system opens none as the app starts, puts none back when it starts
            // again, and hands them nothing from other apps.
            WindowGroup(id: BrowserWindowView.quickWindows, for: UInt64.self) { $window in
                if case let .started(session) = launch.outcome, let window {
                    QuickWindowView(session: session, windowID: window)
                }
            }
            .defaultSize(width: 760, height: 600)
            .defaultLaunchBehavior(.suppressed)
            .restorationBehavior(.disabled)
            .handlesExternalEvents(matching: [])
            // The windows' commands in the menu bar, with their keys (034): one menu bar for
            // every window of the app. They are said on the last kind of window there is:
            // each kind brings the system's own File menu with it, and said on an earlier
            // one, the system's Close took the place of Close Tab and Close Window again.
            .commands { BrowserCommands() }
        #endif
    }
}

/// The core, started once for the process. Every window shares it.
@MainActor
@Observable
final class Launch {
    enum Outcome {
        case started(BrowserSession)
        case refused(code: String)
        /// The design catalogue was asked for instead of a browser (004).
        case catalogue
    }

    let outcome: Outcome

    /// The session, where the core started.
    var session: BrowserSession? {
        if case let .started(session) = outcome {
            session
        } else {
            nil
        }
    }

    init() {
        outcome = Self.start()
        // The session the app's intents ask (103); none where the core did not start, and then
        // each of them fails.
        BrowserSession.forIntents = session
    }

    private static func start() -> Outcome {
        // `WEBTIGER_CATALOGUE=1`: the design catalogue, which needs no core.
        guard ProcessInfo.processInfo.environment["WEBTIGER_CATALOGUE"] != "1" else {
            return .catalogue
        }
        do {
            return try .started(BrowserSession.live())
        } catch let CoreError.startRefused(code) {
            return .refused(code: code)
        } catch CoreError.contractMismatch {
            return .refused(code: "start.contract_major")
        } catch {
            return .refused(code: "start.failed")
        }
    }
}
