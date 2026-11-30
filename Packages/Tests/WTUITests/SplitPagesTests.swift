// Split view (084), the window's part, with a real engine's web views: a window told of two
// pages has both in it, side by side, each as wide as the other; a change of the one in use
// takes neither out of its place; a press in a page asks the core to make it the one in use;
// and a window too narrow for two has the page in use alone.
import SwiftUI
import WebKit
import WTContract
import WTCoreClient
import WTDesign
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class SplitPagesTests: XCTestCase {
    /// Lets a scripted core's script reach the core it is the script of.
    private final class Told: @unchecked Sendable {
        var core: ScriptedCore?
    }

    private func make(_ id: UInt64, in engine: WebKitEngine) async {
        var create = WTWebViewCreate()
        create.webViewID = id
        create.engine = .webkit
        create.loginSet.id = UUID().uuidString.lowercased()
        create.loginSet.ephemeral = true
        guard case .ack = await engine.answer(.webViewCreate(create)) else { return XCTFail("a web view is made") }
    }

    private func destroy(_ id: UInt64, in engine: WebKitEngine) async {
        var destroy = WTWebViewDestroy()
        destroy.webViewID = id
        _ = await engine.answer(.webViewDestroy(destroy))
    }

    /// The window as a core says it: tabs 2 and 7 shown together, with web views 4 and 9,
    /// and `front` the one in use.
    private func split(front: UInt64) -> WTWindowSnapshot {
        var said = WTWindowSnapshot()
        said.windowID = 1
        said.tab.tabID = front
        said.tab.webViewID = front == 2 ? 4 : 9
        said.tab.loadState = .idle
        for (tab, webView) in [(UInt64(2), UInt64(4)), (UInt64(7), UInt64(9))] {
            var summary = WTTabSummary()
            summary.tabID = tab
            summary.splitID = 1
            said.tabs.append(summary)
            var pane = WTPane()
            pane.tabID = tab
            pane.webViewID = webView
            said.panes.append(pane)
        }
        return said
    }

    /// A session over a core that tells the window `first` as it opens, and a real engine.
    private func session(saying first: WTWindowSnapshot) -> (BrowserSession, ScriptedCore) {
        let told = Told()
        let core = ScriptedCore { request in
            switch request {
            case .openWindow:
                var opened = WTWindowOpened()
                opened.windowID = 1
                opened.tabID = 2
                return .windowOpened(opened)
            case .subscribe:
                told.core?.emit(first, subscription: 3)
                var subscribed = WTSubscribed()
                subscribed.subscriptionID = 3
                return .subscribed(subscribed)
            default:
                return .ack(WTAck())
            }
        }
        told.core = core
        return (BrowserSession(core: core, engine: WebKitEngine()), core)
    }

    /// Lets the window draw itself, a few times over: what it would do by itself on a screen.
    private func settle(_ stage: Snapshot.Stage, until done: () -> Bool) async {
        for _ in 0 ..< 200 {
            _ = stage.picture()
            if done() {
                break
            }
            await Task.yield()
            try? await Task.sleep(for: .milliseconds(5))
        }
    }

    /// Where a web view is in its window, when it is in one.
    private func place(_ webView: WKWebView?) -> CGRect? {
        guard let webView, webView.window != nil else { return nil }
        return webView.convert(webView.bounds, to: nil)
    }

    /// The tabs the core was asked to bring in front, in order.
    private func broughtInFront(_ core: ScriptedCore) -> [UInt64] {
        core.requests.compactMap { request -> UInt64? in
            if case let .activateTab(activate) = request {
                activate.tabID
            } else {
                nil
            }
        }
    }

    #if os(macOS)
        /// A press at the middle of a web view, or at another point of its window, as the
        /// window's own events say one: the place it is in hears it. `inWindow`: the press
        /// is in another window, at that point of it.
        private func press(in webView: WKWebView, at point: CGPoint? = nil, inWindow other: NSWindow? = nil) throws {
            _ = NSApplication.shared
            let window = try other ?? XCTUnwrap(webView.window)
            let middle = webView.convert(CGPoint(x: webView.bounds.midX, y: webView.bounds.midY), to: nil)
            let event = try XCTUnwrap(NSEvent.mouseEvent(
                with: .leftMouseDown, location: point ?? middle, modifierFlags: [], timestamp: 0, windowNumber: window.windowNumber,
                context: nil, eventNumber: 0, clickCount: 1, pressure: 1
            ))
            XCTAssertTrue(event.window === window, "the press is in the window")
            // Every place of the window hears the window's presses, as each does by itself.
            for webViewID: UInt64 in [4, 9] {
                (engineOfThePress?.webView(for: webViewID)?.superview as? WebViewContainer)?.pressed(event)
            }
        }
    #else
        /// A tap in a web view's place, as its recogniser says one.
        private func press(in webView: WKWebView) throws {
            try XCTUnwrap(webView.superview as? WebViewContainer).onPress?()
        }
    #endif

    private var engineOfThePress: WebKitEngine?

    func testAWindowToldOfTwoPagesHasBothSideBySideAndAPressInOneAsksForItToBeTheOneInUse() async throws {
        let (session, core) = session(saying: split(front: 2))
        let engine = session.engine
        engineOfThePress = engine
        await make(4, in: engine)
        await make(9, in: engine)
        let stage = Snapshot.Stage(BrowserWindowView(session: session, finding: nil), size: CGSize(width: 800, height: 500), dark: false)
        await settle(stage) { self.place(engine.webView(for: 4)) != nil && self.place(engine.webView(for: 9)) != nil }
        let first = try XCTUnwrap(engine.webView(for: 4))
        let second = try XCTUnwrap(engine.webView(for: 9))
        let left = try XCTUnwrap(place(first), "the page in use is in the window")
        let right = try XCTUnwrap(place(second), "and so is the page beside it")

        // Side by side in the order the core says, each as wide as the other (to the point
        // the window's odd width leaves over) and as wide as a page is let be, neither over
        // the other, both as tall; and between them they have all the window's width but
        // the frames' and the line's.
        XCTAssertLessThan(left.maxX, right.minX, "the first is before the second, with the frames and the line between")
        XCTAssertEqual(left.width, right.width, accuracy: 1)
        XCTAssertGreaterThanOrEqual(min(left.width, right.width), BrowserModel.narrowestPage)
        XCTAssertEqual(left.width + right.width + Pages.frame * 4 + BrowserModel.lineBetweenPages, 800, accuracy: 0.5)
        XCTAssertEqual(right.minX - left.maxX, Pages.frame * 2 + BrowserModel.lineBetweenPages, accuracy: 0.5)
        XCTAssertEqual(left.height, right.height, accuracy: 0.5)
        XCTAssertEqual(left.minY, right.minY, accuracy: 0.5)

        // A press in the page in use asks nothing: it is the one in use. A press in the
        // other asks the core to bring its tab in front.
        try press(in: first)
        XCTAssertEqual(broughtInFront(core), [])
        try press(in: second)
        XCTAssertEqual(broughtInFront(core), [7])
        #if os(macOS)
            // A press in the window that is in no page (its bars) is no press in a page; nor
            // is one in another window, at the place the page has in this one.
            try press(in: second, at: CGPoint(x: 400, y: 490))
            let size = CGRect(x: 0, y: 0, width: 800, height: 500)
            let another = NSWindow(contentRect: size, styleMask: [.borderless], backing: .buffered, defer: false)
            try press(in: second, inWindow: another)
            XCTAssertEqual(broughtInFront(core), [7])
            // The page in use has the keyboard, as it has when it was pressed in.
            let window = try XCTUnwrap(first.window)
            XCTAssertTrue(window.makeFirstResponder(first))
        #endif
        // The frame is round the page in use, and round no other.
        var framed = try frame(in: stage, left: left, right: right)
        XCTAssertGreaterThan(framed.left, 4000, "the page in use has the frame")
        XCTAssertEqual(framed.right, 0, "the page beside it has none")

        // The core says the other is in use: each page stays where it is, in the place it
        // had, and nothing of either is taken out of the window. The frame is the other's.
        let (firstPlace, secondPlace) = (first.superview, second.superview)
        core.emit(split(front: 7), subscription: 3)
        await settle(stage) { (try? self.pressAsks(in: first, core)) == true }
        XCTAssertEqual(broughtInFront(core), [7, 2], "a press in the page that was in use now asks for it")
        XCTAssertTrue(first.superview === firstPlace, "the page that was in use keeps its place")
        XCTAssertTrue(second.superview === secondPlace, "and the one that is in use now keeps its own")
        XCTAssertEqual(place(first), left)
        XCTAssertEqual(place(second), right)
        framed = try frame(in: stage, left: left, right: right)
        XCTAssertEqual(framed.left, 0, "the page that was in use has no frame")
        XCTAssertGreaterThan(framed.right, 4000, "the one in use has it")
        #if os(macOS)
            // And on a Mac the keyboard, which a page had, is the page in use's.
            XCTAssertTrue(window.firstResponder === second, "the keyboard follows the page in use")
        #endif
        await destroy(4, in: engine)
        await destroy(9, in: engine)
    }

    /// How many of the picture's pixels have the frame's colour, in the columns of the first
    /// page and its frame and in those of the second, below the window's bars: counted,
    /// because a frame two points wide is less of a picture than the pictures' tolerance.
    private func frame(in stage: Snapshot.Stage, left: CGRect, right: CGRect) throws -> (left: Int, right: Int) {
        let swatch = try XCTUnwrap(Snapshot.Stage(Tokens.Palette.accent, size: CGSize(width: 20, height: 20), dark: false).picture())
        let accent = Array(swatch.pixels[(10 * swatch.width + 10) * 4 ..< (10 * swatch.width + 10) * 4 + 3])
        let picture = try XCTUnwrap(stage.picture())
        // The line between the pages is where the first's columns end and the second's begin.
        let line = Int((left.maxX + right.minX) / 2 * 2)
        var counted = (left: 0, right: 0)
        // The lower half of the window: all of it is pages, in the picture as in the window.
        for row in picture.height / 2 ..< picture.height {
            for column in 0 ..< picture.width {
                let at = (row * picture.width + column) * 4
                let same = (0 ..< 3).allSatisfy { abs(Int(picture.pixels[at + $0]) - Int(accent[$0])) <= 24 }
                if same, column < line {
                    counted.left += 1
                } else if same {
                    counted.right += 1
                }
            }
        }
        return counted
    }

    /// Presses in a page, and says whether the core was asked for anything by it: it is,
    /// once the window has been told that page is not the one in use.
    private func pressAsks(in webView: WKWebView, _ core: ScriptedCore) throws -> Bool {
        let before = broughtInFront(core).count
        try press(in: webView)
        return broughtInFront(core).count > before
    }

    #if os(macOS)
        /// What is offered under the address field (011) is drawn over the pages: a press on
        /// it is no press in the page under it.
        func testAPressOnWhatIsDrawnOverAPageIsNoPressInThePage() async throws {
            let (session, core) = session(saying: split(front: 2))
            let engine = session.engine
            engineOfThePress = engine
            await make(4, in: engine)
            await make(9, in: engine)
            var offered = WTAddressSuggestion()
            offered.title = "Example Domain"
            offered.display = "example.com"
            offered.url = "https://example.com/"
            let window = BrowserWindowView(session: session, finding: nil, typing: "exa", offered: [offered])
            let stage = Snapshot.Stage(window, size: CGSize(width: 800, height: 500), dark: false)
            await settle(stage) { self.place(engine.webView(for: 4)) != nil && self.place(engine.webView(for: 9)) != nil }
            let second = try XCTUnwrap(engine.webView(for: 9))
            let right = try XCTUnwrap(place(second), "the page beside the one in use is in the window")
            // The list is at the top of the pages, across both: a press on it there, over
            // the second page, asks nothing. (A window's points run upwards.)
            try press(in: second, at: CGPoint(x: right.midX, y: right.maxY - 12))
            XCTAssertEqual(broughtInFront(core), [], "a press on the list is the list's")
            // Under the list, the page is pressed.
            try press(in: second, at: CGPoint(x: right.midX, y: right.minY + 12))
            XCTAssertEqual(broughtInFront(core), [7])
            await destroy(4, in: engine)
            await destroy(9, in: engine)
        }
    #endif

    func testAWindowTooNarrowForTwoPagesHasThePageInUseAlone() async throws {
        let (session, _) = session(saying: split(front: 7))
        let engine = session.engine
        await make(4, in: engine)
        await make(9, in: engine)
        // A point narrower than two pages and the line between.
        let narrow = Snapshot.Stage(BrowserWindowView(session: session, finding: nil), size: CGSize(width: 640, height: 500), dark: false)
        await settle(narrow) { self.place(engine.webView(for: 9)) != nil }
        let inUse = try XCTUnwrap(place(engine.webView(for: 9)), "the page in use is in the window")
        XCTAssertEqual(inUse.width, 640, accuracy: 0.5, "and has all its width")
        XCTAssertNil(place(engine.webView(for: 4)), "the page beside it is not drawn")
        // A page that is alone has no frame: there is nothing to tell it from.
        let framed = try frame(in: narrow, left: inUse, right: inUse)
        XCTAssertEqual(framed.left + framed.right, 0, "a page alone has no frame")
        await destroy(4, in: engine)
        await destroy(9, in: engine)
    }
}
