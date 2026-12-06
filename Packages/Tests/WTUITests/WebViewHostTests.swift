// The place a window gives its tab's web view. The core tells a window the number of the web
// view as soon as it has asked the shell for one, and the shell makes it a moment later: when
// the shell is busy with something else (a picture being drawn, 059), seconds later. A
// window that looked for it in between found none, and must look again when it is made.
import SwiftUI
import WebKit
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class WebViewHostTests: XCTestCase {
    /// A window's page area, as the window draws it: with how many web views the engine has
    /// made, which is what makes it look again.
    private struct Hosted: View {
        let engine: WebKitEngine
        let webViewID: UInt64
        var looksAgain = true

        var body: some View {
            WebViewHost(engine: engine, webViewID: webViewID, made: looksAgain ? engine.made.count : 0)
        }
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

    /// Lets the window draw itself, a few times over: what it would do by itself on a screen.
    private func settle(_ stage: Snapshot.Stage, until done: () -> Bool) async {
        for _ in 0 ..< 100 where !done() {
            _ = stage.picture()
            await Task.yield()
            try? await Task.sleep(for: .milliseconds(5))
        }
    }

    func testAWebViewMadeAfterTheWindowWasToldItsNumberIsShown() async {
        let engine = WebKitEngine()
        // The window is told of web view 7, which the engine has not made yet: there is
        // nothing to show.
        let stage = Snapshot.Stage(Hosted(engine: engine, webViewID: 7), size: CGSize(width: 300, height: 200), dark: false)
        _ = stage.picture()
        XCTAssertNil(engine.webView(for: 7))

        // It is made, a moment later: the window looks again, and it is in the window.
        await make(7, in: engine)
        await settle(stage) { engine.webView(for: 7)?.superview != nil }
        let webView = engine.webView(for: 7)
        XCTAssertNotNil(webView?.superview, "the web view is given its place when it is made")
        XCTAssertNotNil(webView?.window)
        XCTAssertEqual(webView?.frame.size, CGSize(width: 300, height: 200), "and is as large as its place")

        // Another web view made for another tab changes nothing here.
        await make(8, in: engine)
        await settle(stage) { false }
        XCTAssertNotNil(engine.webView(for: 7)?.superview)
        XCTAssertNil(engine.webView(for: 8)?.superview, "a web view the window was not told of is not shown")
        await destroy(7, in: engine)
        await destroy(8, in: engine)
    }

    /// Lets a scripted core's script reach the core it is the script of.
    private final class Told: @unchecked Sendable {
        var core: ScriptedCore?
    }

    func testTheWindowShowsItsTabsWebViewThoughItWasMadeAfterTheWindowWasTold() async {
        // The window itself, over a core that tells it of a tab with web view 7 at once, as
        // the core does: the engine has not made it.
        var said = WTWindowSnapshot()
        said.windowID = 1
        said.tab.tabID = 2
        said.tab.webViewID = 7
        said.tab.loadState = .loading
        said.tab.address.url = "https://example.com/"
        said.tab.address.display = "example.com"
        var tab = WTTabSummary()
        tab.tabID = 2
        tab.host = "example.com"
        tab.loading = true
        said.tabs = [tab]
        let published = said
        let told = Told()
        let core = ScriptedCore { request in
            switch request {
            case .openWindow:
                var opened = WTWindowOpened()
                opened.windowID = 1
                opened.tabID = 2
                return .windowOpened(opened)
            case .subscribe:
                told.core?.emit(published, subscription: 3)
                var subscribed = WTSubscribed()
                subscribed.subscriptionID = 3
                return .subscribed(subscribed)
            default:
                return .ack(WTAck())
            }
        }
        told.core = core
        let engine = WebKitEngine()
        let session = BrowserSession(core: core, engine: engine)
        let stage = Snapshot.Stage(BrowserWindowView(session: session, finding: nil), size: CGSize(width: 480, height: 400), dark: false)
        _ = await stage.settledPicture()
        XCTAssertNil(engine.webView(for: 7), "the window was told of a web view that is not made")

        // The shell makes it when it comes to that request: the window gives it its place.
        await make(7, in: engine)
        await settle(stage) { engine.webView(for: 7)?.superview != nil }
        XCTAssertNotNil(engine.webView(for: 7)?.superview, "the window shows the web view that was made after it was told")
        await destroy(7, in: engine)
    }

    /// A window that shows two pages (084) has two places, and a web view goes from one to
    /// the other: the place it left must not take it out of the place it went to.
    func testAPlaceTakesAwayOnlyTheWebViewThatIsStillInIt() async throws {
        let engine = WebKitEngine()
        await make(7, in: engine)
        let webView = try XCTUnwrap(engine.webView(for: 7))
        let (first, second) = (WebViewContainer(), WebViewContainer())
        first.show(webView)
        XCTAssertTrue(webView.superview === first)
        // The other place is given the web view, and then the first is told it has none.
        second.show(webView)
        XCTAssertTrue(webView.superview === second)
        first.show(nil)
        XCTAssertTrue(webView.superview === second, "the web view stays where it was put last")
        XCTAssertNil(first.shown)
        // A place told it has none while it has one lets it go.
        second.show(nil)
        XCTAssertNil(webView.superview)
        await destroy(7, in: engine)
    }

    #if os(macOS)
        /// A view of the window's that has the keyboard and is no page: as a field has it.
        private final class KeyboardTaker: NSView {
            override var acceptsFirstResponder: Bool {
                true
            }
        }

        /// A window that is never shown, and places in it for an engine's web views.
        @MainActor
        private struct Places {
            let engine = WebKitEngine()
            let window = NSWindow(
                contentRect: CGRect(x: 0, y: 0, width: 600, height: 300), styleMask: [.borderless], backing: .buffered, defer: false
            )

            /// A place, told its web view (when it has one) and whether it is in use.
            func place(_ id: UInt64?, inUse: Bool) throws -> (WebViewContainer, WKWebView?) {
                let place = WebViewContainer(frame: CGRect(x: 0, y: 0, width: 200, height: 300))
                let webView = try id.map { try XCTUnwrap(engine.webView(for: $0)) }
                place.show(webView)
                place.use(inUse)
                return (place, webView)
            }

            /// The same, in the window.
            func placed(_ id: UInt64?, inUse: Bool) throws -> (WebViewContainer, WKWebView?) {
                let made = try place(id, inUse: inUse)
                window.contentView?.addSubview(made.0)
                return made
            }
        }

        /// On a Mac the keyboard follows the page in use (084): when a page comes into use
        /// while another page of the window has the keyboard, the keyboard is its own. It
        /// is taken from nothing else, and at no other time.
        func testTheKeyboardFollowsThePageInUseWhenAPageHasIt() async throws {
            let places = Places()
            let window = places.window
            await make(7, in: places.engine)
            await make(8, in: places.engine)
            let (first, firstPage) = try places.placed(7, inUse: true)
            let (second, secondPage) = try places.placed(8, inUse: false)
            // The page in use has the keyboard, as it has when it was pressed in.
            XCTAssertTrue(window.makeFirstResponder(firstPage))
            XCTAssertTrue(window.firstResponder === firstPage)

            // The other comes into use, as when its tab is chosen in the row: the keyboard
            // is its own.
            first.use(false)
            second.use(true)
            XCTAssertTrue(window.firstResponder === secondPage, "the keyboard follows the page in use")
            // The first is pressed in: it has the keyboard a moment before the core says it
            // is in use, and the window is drawn again meanwhile. It keeps the keyboard.
            XCTAssertTrue(window.makeFirstResponder(firstPage))
            second.use(true)
            second.show(secondPage)
            XCTAssertTrue(window.firstResponder === firstPage, "a page that was pressed in keeps the keyboard")
            first.use(true)
            second.use(false)
            XCTAssertTrue(window.firstResponder === firstPage)

            // With the keyboard in no page (nothing; a field of the window's), it stays there.
            XCTAssertTrue(window.makeFirstResponder(nil))
            first.use(false)
            second.use(true)
            XCTAssertTrue(window.firstResponder === window, "the keyboard is taken from nothing that is no page")
            let field = KeyboardTaker(frame: CGRect(x: 400, y: 0, width: 100, height: 20))
            window.contentView?.addSubview(field)
            XCTAssertTrue(window.makeFirstResponder(field))
            second.use(false)
            first.use(true)
            XCTAssertTrue(window.firstResponder === field, "nor from a field of the window's")
            await destroy(7, in: places.engine)
            await destroy(8, in: places.engine)
        }

        /// The keyboard is the page in use's from another page when its web view comes, and
        /// when its place comes into the window: a tab of a split that was asleep is in use
        /// before it has either. A page that is not in use takes the keyboard from nobody.
        func testAPlaceInUseHasTheKeyboardWhenItsWebViewComesAndAPlaceOutOfUseNever() async throws {
            let places = Places()
            let window = places.window
            for id: UInt64 in [7, 8, 9, 10] {
                await make(id, in: places.engine)
            }
            let (_, firstPage) = try places.placed(7, inUse: true)
            let (second, secondPage) = try places.placed(8, inUse: false)
            // A page that is not in use: given its web view, and brought into the window,
            // while another page has the keyboard.
            XCTAssertTrue(window.makeFirstResponder(firstPage))
            second.show(nil)
            second.show(secondPage)
            XCTAssertTrue(window.firstResponder === firstPage, "a page out of use is given its web view and takes nothing")
            second.removeFromSuperview()
            window.contentView?.addSubview(second)
            XCTAssertTrue(window.firstResponder === firstPage, "and comes into the window and takes nothing")

            // A place that is in use and has no web view yet: the web view that comes has
            // the keyboard.
            let (third, _) = try places.placed(nil, inUse: true)
            XCTAssertTrue(window.firstResponder === firstPage, "a place with no web view has nothing to give the keyboard to")
            let thirdPage = try XCTUnwrap(places.engine.webView(for: 9))
            third.show(thirdPage)
            XCTAssertTrue(window.firstResponder === thirdPage, "the web view that came has the keyboard")
            third.use(false)
            // A place that is in use and in no window yet: it has the keyboard when it
            // comes into the window.
            let (fourth, fourthPage) = try places.place(10, inUse: true)
            XCTAssertTrue(window.firstResponder === thirdPage, "a place that is in no window takes nothing")
            window.contentView?.addSubview(fourth)
            XCTAssertTrue(window.firstResponder === fourthPage, "and has the keyboard when it comes into the window")
            for id: UInt64 in [7, 8, 9, 10] {
                await destroy(id, in: places.engine)
            }
        }

        /// A place that goes with the keyboard in its page leaves it to the page in use that the
        /// window still has (a Preview closed, 100), and never to a page that is not in use; one
        /// that goes while a field of the window's has the keyboard leaves it there.
        func testAPlaceThatGoesWithTheKeyboardLeavesItToThePageInUse() async throws {
            let places = Places()
            let window = places.window
            for id: UInt64 in [7, 8, 9] {
                await make(id, in: places.engine)
            }
            // A page out of use comes first in the window: the keyboard is never its.
            _ = try places.placed(8, inUse: false)
            let (_, sitePage) = try places.placed(7, inUse: true)
            XCTAssertTrue(window.makeFirstResponder(sitePage))
            // A Preview over the Site: its page is in use as it comes, and has the keyboard.
            let (preview, previewPage) = try places.placed(9, inUse: true)
            XCTAssertTrue(window.firstResponder === previewPage, "the Preview's page has the keyboard")
            preview.removeFromSuperview()
            XCTAssertTrue(window.firstResponder === sitePage, "closed, it leaves the keyboard to the page in use")

            // Again, with a field of the window's given the keyboard meanwhile.
            window.contentView?.addSubview(preview)
            XCTAssertTrue(window.firstResponder === previewPage)
            let field = KeyboardTaker(frame: CGRect(x: 400, y: 0, width: 100, height: 20))
            window.contentView?.addSubview(field)
            XCTAssertTrue(window.makeFirstResponder(field))
            preview.removeFromSuperview()
            XCTAssertTrue(window.firstResponder === field, "the field has the keyboard still")
            for id: UInt64 in [7, 8, 9] {
                await destroy(id, in: places.engine)
            }
        }

        /// The keyboard in a page that another takes the place of is the page's that comes
        /// (another tab chosen), and only then: a Preview kept as a tab (100) has it, whether
        /// its own place goes before its page is shown in the Site's or after.
        func testThePageThatComesInAPlaceHasTheKeyboardThePageThatWentHad() async throws {
            for placeGoesFirst in [true, false] {
                let places = Places()
                let window = places.window
                for id: UInt64 in [7, 8] {
                    await make(id, in: places.engine)
                }
                let (site, sitePage) = try places.placed(7, inUse: true)
                XCTAssertTrue(window.makeFirstResponder(sitePage))
                let (preview, previewPage) = try places.placed(8, inUse: true)
                XCTAssertTrue(window.firstResponder === previewPage)
                // Kept: its page is shown where the Site's was, and its own place goes.
                if placeGoesFirst {
                    preview.removeFromSuperview()
                    site.show(previewPage)
                } else {
                    site.show(previewPage)
                    preview.removeFromSuperview()
                }
                XCTAssertTrue(
                    window.firstResponder === previewPage,
                    "kept, its page has the keyboard (its place went first: \(placeGoesFirst))"
                )

                // Another tab chosen while a field has the keyboard: it is the field's still.
                let field = KeyboardTaker(frame: CGRect(x: 400, y: 0, width: 100, height: 20))
                window.contentView?.addSubview(field)
                XCTAssertTrue(window.makeFirstResponder(field))
                site.show(sitePage)
                XCTAssertTrue(window.firstResponder === field, "a field's keyboard is not taken")
                // And while no view has it: it is nobody's still.
                XCTAssertTrue(window.makeFirstResponder(nil))
                site.show(previewPage)
                XCTAssertTrue(window.firstResponder === window, "the keyboard is taken from nobody")
                for id: UInt64 in [7, 8] {
                    await destroy(id, in: places.engine)
                }
            }
        }
    #endif

    func testAWindowThatDidNotLookAgainShowedNothing() async {
        // What was so before: the window told of a web view that is made afterwards, with
        // nothing to say that it was. It is the case the test above is about, and is here so
        // that the test above is known to be able to fail.
        let engine = WebKitEngine()
        let stage = Snapshot.Stage(
            Hosted(engine: engine, webViewID: 7, looksAgain: false),
            size: CGSize(width: 300, height: 200),
            dark: false
        )
        _ = stage.picture()
        await make(7, in: engine)
        await settle(stage) { false }
        XCTAssertNil(engine.webView(for: 7)?.superview, "nothing told the window to look again")
        await destroy(7, in: engine)
    }
}
