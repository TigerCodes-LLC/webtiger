// The Quick window (101): on a Mac, a link from another app that no rule sends to a Space opens
// in a small window of its own, apart from the Spaces, with one page, which one key moves into
// its Space as a tab. The window, its one tab, and where its page goes are the core's: the app
// draws the window the core names, and asks.
#if os(macOS)
    import AppKit
#endif
import SwiftUI
import WTContract

/// What fake mode hands the app as the system hands it links pressed in other apps (101): the
/// addresses, so many seconds apart.
struct Handing: Equatable {
    let addresses: [String]
    let every: Duration
}

public extension BrowserWindowView {
    /// The name of the scene whose windows are Quick windows (101), on a Mac: each is opened
    /// for the window of the core's it draws, by its id.
    static let quickWindows = "quick"
}

public extension BrowserModel {
    /// The Quick window can be moved into its Space (101): it is open, and the core has not
    /// closed it.
    var canMoveIntoItsSpace: Bool {
        isQuick && !isClosedByTheCore && windowID != nil
    }

    /// What ⌘O and the window's own button say (101): "Open in" and the name of the Space
    /// whose logins the page has.
    var openInWords: String {
        Words.quickOpenIn.filled(SpaceName.shown(spaceName))
    }

    /// Moves the Quick window's page into its Space (101). The core says which window it went
    /// to, and that window comes forward; the Quick window, which the core has closed, goes.
    /// Where no browser window was open to go to, one is opened with the tab, as "Move Tab to
    /// New Window" opens one (097).
    func moveIntoItsSpace() {
        guard canMoveIntoItsSpace, let windowID else { return }
        var move = WTMoveQuickWindow()
        move.windowID = windowID
        let answer = session.core.send(.moveQuickWindow(move))
        let tab = tab.tabID
        Task { [weak self] in
            guard case let .quickWindowMoved(moved) = try? await answer.value else { return }
            self?.moved(to: moved.windowID, tab: tab)
        }
    }
}

extension BrowserModel {
    /// Whether an address from another app opens in a Quick window (101): on a Mac, which
    /// draws one. No other system hands the app such an address (031).
    static var systemDrawsQuickWindows: Bool {
        #if os(macOS)
            true
        #else
            false
        #endif
    }

    /// The core moved the Quick window's tab to `window`, or, where that is nought, to no
    /// window: none was open.
    private func moved(to window: UInt64, tab: UInt64) {
        if window != 0 {
            session.bringForward(window)
        } else if tab != 0 {
            session.moveToTheNextWindow(tab)
            opensABrowserWindow = true
        }
    }

    /// The browser window for the Quick window's tab was opened (101).
    func browserWindowOpened() {
        opensABrowserWindow = false
    }

    /// The core named Quick windows (101): each is to be opened, once.
    func askForQuickWindows(_ windows: [UInt64]) {
        for window in windows where !quickWindowsAsked.contains(window) {
            quickWindowsAsked.insert(window)
            quickWindowsToOpen.append(window)
        }
    }

    /// The Quick windows this window was to open were opened.
    func quickWindowsOpened() {
        quickWindowsToOpen = []
    }

    /// What fake mode hands the app (101), handed over by the first browser window that is not
    /// private as the system hands it a link from another app, so many seconds apart.
    func handOver() {
        guard let handing = session.takeHanding() else { return }
        Task { [weak self] in
            for address in handing.addresses {
                try? await Task.sleep(for: handing.every)
                self?.openFromOutside(address)
            }
        }
    }
}

/// A window opens the Quick windows its model names (101), and the browser window that a Quick
/// window moved in asks for where none was open. On a Mac: no other system draws one.
struct OpensQuickWindows: ViewModifier {
    let model: BrowserModel
    #if os(macOS)
        @Environment(\.openWindow) private var openWindow
    #endif

    func body(content: Content) -> some View {
        #if os(macOS)
            content
                .onChange(of: model.quickWindowsToOpen, initial: true) { _, windows in
                    guard !windows.isEmpty else { return }
                    model.quickWindowsOpened()
                    for window in windows {
                        openWindow(id: BrowserWindowView.quickWindows, value: window)
                    }
                }
                .onChange(of: model.opensABrowserWindow) { _, opens in
                    guard opens else { return }
                    model.browserWindowOpened()
                    openWindow(id: BrowserWindowView.browserWindows)
                }
        #else
            content
        #endif
    }
}

#if os(macOS)
    /// A browser window says how it is brought forward once it is drawn (101): by AppKit's own
    /// `makeKeyAndOrderFront`, which is what a click on it does.
    struct BringsItselfForward: ViewModifier {
        let model: BrowserModel
        @State private var host = HostWindow()

        func body(content: Content) -> some View {
            content
                .background {
                    WindowReader { window in
                        host.window = window
                        sayHow()
                    }
                }
                .onChange(of: model.windowID, initial: true) {
                    sayHow()
                }
        }

        private func sayHow() {
            guard let windowID = model.windowID, let window = host.window else { return }
            model.session.drawn(windowID) { [weak window] in
                window?.makeKeyAndOrderFront(nil)
            }
        }
    }

    /// The window of AppKit's a view is in, held weakly: it outlives no view of it.
    @MainActor
    final class HostWindow {
        weak var window: NSWindow?
    }

    /// Says which window of AppKit's its view is put in, and again when it moves.
    struct WindowReader: NSViewRepresentable {
        let found: @MainActor (NSWindow?) -> Void

        func makeNSView(context _: Context) -> Reader {
            Reader(found: found)
        }

        func updateNSView(_ reader: Reader, context _: Context) {
            reader.found = found
        }

        final class Reader: NSView {
            var found: @MainActor (NSWindow?) -> Void

            init(found: @escaping @MainActor (NSWindow?) -> Void) {
                self.found = found
                super.init(frame: .zero)
            }

            @available(*, unavailable)
            required init?(coder _: NSCoder) {
                nil
            }

            override func viewDidMoveToWindow() {
                super.viewDidMoveToWindow()
                found(window)
            }
        }
    }
#endif
