// Every window kept across a quit (096), the view's part: the first window of a run opens one
// window for each window kept when the app last ran that waits for one still, a moment after it
// opened. Which windows are kept, and which each window opened has, are the core's.
//
// The system puts back the windows it keeps of any app, where it does, and each has a kept window
// as it opens: the first window waits that moment for them, and opens a window only for each kept
// window none of them took. (A system told to put back no browser window leaves the app with no
// window at all where it kept some, as the app it puts back has none: found by test, 096 §9.)
import SwiftUI

/// The windows kept when the app last ran (096) are opened by the first window of the run, one
/// for each that waits: each has its own as it opens. On a Mac; a system that shows one window
/// at a time opens none.
struct OpensKeptWindows: ViewModifier {
    let model: BrowserModel
    #if os(macOS)
        @Environment(\.openWindow) private var openWindow
    #endif

    func body(content: Content) -> some View {
        #if os(macOS)
            content
                .onChange(of: model.keptToOpen) { _, count in
                    guard count > 0 else { return }
                    model.keptWindowsOpened()
                    for _ in 0 ..< count {
                        openWindow(id: BrowserWindowView.browserWindows)
                    }
                }
        #else
            content
        #endif
    }
}

extension BrowserModel {
    /// The moment after the first window of a run opens: what the system puts back of the
    /// app's windows has opened by then, each with its kept window.
    static let keptWindowsAfter = Duration.seconds(1)

    /// The first window of a run, told that kept windows wait (096): those that wait still a
    /// moment later are this window's to open.
    func openWaitingWindows(_ told: Int) async {
        guard told > 0 else { return }
        try? await Task.sleep(for: Self.keptWindowsAfter)
        keptToOpen = session.keptStillWaiting()
    }

    /// The kept windows this window was to open are opened.
    func keptWindowsOpened() {
        keptToOpen = 0
    }
}

extension BrowserModel {
    /// "Move Tab to New Window" has something to do (097): a window that is not private, with
    /// another tab than the one in front, which would be left an empty window.
    var canMoveTheTabInFrontToANewWindow: Bool {
        windowID != nil && !isPrivate && tabs.count > 1
    }

    /// The tab in front is to leave this window for a window of its own (097): the next window
    /// opened has it. The window asking opens one.
    func moveTheTabInFrontToANewWindow() {
        guard canMoveTheTabInFrontToANewWindow, let frontTabID else { return }
        session.moveToTheNextWindow(frontTabID)
    }
}
