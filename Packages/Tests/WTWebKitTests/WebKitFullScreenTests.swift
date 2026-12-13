// A page full screen (112), through the adapter, against real WebKit and the test site: that
// WebKit offers it to a page, that the adapter says when the page is full screen and when it
// has left, and that the page leaves when the core asks. What the adapter knows of it is tested
// without WebKit too. A page goes full screen here only on an iPhone or an iPad: on a Mac,
// WebKit shows it in a Space of its own, over everything on the screen, which only the Mac's UI
// suite puts there, in the app.
import WebKit
import WTContract
@testable import WTWebKit
import XCTest

@MainActor
final class WebKitFullScreenTests: AdapterTestCase {
    /// What the adapter has said of whether the page is full screen, in order: one for each
    /// word of what the page does.
    private func fullScreens(_ id: UInt64) -> [Bool] {
        reports(id).compactMap { report in
            guard case let .pageActivityChanged(doing) = report else { return nil }
            return doing.fullScreen
        }
    }

    /// A web view on the page with the orange box.
    private func page(_ id: UInt64 = 1) async {
        await create(id)
        await load(id, site.url("/full-screen"))
        await wait(id, "the page") { self.finished($0) && self.hasTitle("Full screen")($0) }
    }

    /// What the page says of itself: what its engine offers, and every event it heard.
    private func said(_ id: UInt64 = 1) async -> String {
        let offered = await run("document.getElementById('offered').textContent", in: id) as? String ?? ""
        let events = await run("document.getElementById('events').textContent", in: id) as? String ?? ""
        return offered + " | " + events
    }

    private func leave(_ id: UInt64) async -> WTHostResponse.OneOf_Kind {
        var leave = WTWebViewLeaveFullScreen()
        leave.webViewID = id
        return await engine.answer(.webViewLeaveFullScreen(leave))
    }

    // MARK: What the adapter knows

    func testAFrameWithSomethingFullScreenMakesThePageFullScreenUntilNoneHas() {
        var doing = PageDoing()
        doing.heard(frame: "a", saying: FrameDoing(full: true))
        XCTAssertEqual(doing.news(camera: .none, microphone: .none)?.fullScreen, true)
        // A frame within it says so too, as WebKit has both documents say it.
        doing.heard(frame: "b", saying: FrameDoing(full: true))
        XCTAssertNil(doing.news(camera: .none, microphone: .none), "nothing new")
        XCTAssertEqual(doing.fullScreenFrames, ["a", "b"])
        doing.heard(frame: "a", saying: FrameDoing(sound: true))
        XCTAssertEqual(doing.news(camera: .none, microphone: .none)?.fullScreen, true, "b has something full screen still")
        XCTAssertEqual(doing.fullScreenFrames, ["b"])
        doing.heard(frame: "b", saying: FrameDoing())
        let news = doing.news(camera: .none, microphone: .none)
        XCTAssertEqual(news?.fullScreen, false)
        XCTAssertEqual(news?.playsSound, true, "all that is known, as it now is")
        XCTAssertEqual(doing.fullScreenFrames, [])
    }

    func testACommitForgetsTheFramesThatWereFullScreen() {
        var doing = PageDoing()
        doing.heard(frame: "a", saying: FrameDoing(full: true))
        XCTAssertEqual(doing.news(camera: .none, microphone: .none)?.fullScreen, true)
        doing.committed()
        XCTAssertEqual(doing.fullScreenFrames, [])
        XCTAssertNil(doing.news(camera: .none, microphone: .none), "a page that has just committed is doing none of it")
    }

    // MARK: Against WebKit

    func testWebKitOffersAPageFullScreen() async {
        await page()
        let offered = await said()
        XCTAssertEqual(offered, "Offered true function function none | Events:")
        XCTAssertEqual(fullScreens(1), [], "nothing is said of a page that is not")
    }

    func testToLeaveFullScreenAWebViewThatIsNotThereIsRefusedAndAPageThatIsNotIsLeftAsItIs() async {
        await page()
        guard case let .error(error) = await leave(2) else { return XCTFail("not refused") }
        XCTAssertEqual(error.code, "webview.unknown")
        guard case .ack = await leave(1) else { return XCTFail("not answered") }
        try? await Task.sleep(for: .milliseconds(400))
        XCTAssertEqual(fullScreens(1), [])
        let left = await said()
        XCTAssertEqual(left, "Offered true function function none | Events:", "nothing happened")
    }

    /// What a page's own script makes up is not taken for the engine's word: neither that
    /// something of it went full screen, nor that a film of it did, though the adapter's script
    /// hears both.
    func testWhatAPagesOwnScriptMakesUpIsNotTakenForFullScreen() async {
        await create(1)
        await load(1, site.url("/film"))
        await wait(1, "the page") { self.finished($0) && self.hasTitle("Film")($0) }
        await run(
            "document.dispatchEvent(new Event('fullscreenchange')); film.dispatchEvent(new Event('webkitbeginfullscreen')); 0",
            in: 1
        )
        try? await Task.sleep(for: .milliseconds(400))
        XCTAssertEqual(fullScreens(1), [])
        let events = await run("document.getElementById('events').textContent", in: 1) as? String ?? ""
        XCTAssertTrue(events.contains("Event webkitbeginfullscreen"), "the page heard what it made up: \(events)")
    }

    #if os(iOS)
        /// Puts a web view in a window, as the app's are: WebKit shows nothing full screen of a
        /// web view in none.
        private func shown(_ id: UInt64) throws -> UIWindow {
            let webView = try XCTUnwrap(engine.webView(for: id))
            // The test's process has no scene to give a window, and UIWindow's own ways to make
            // one without a scene are deprecated: it is made as any object is.
            let kind: NSObject.Type = UIWindow.self
            let window = try XCTUnwrap(kind.init() as? UIWindow)
            window.frame = CGRect(x: 0, y: 0, width: 400, height: 600)
            let holder = UIViewController()
            window.rootViewController = holder
            webView.frame = holder.view.bounds
            holder.view.addSubview(webView)
            window.isHidden = false
            return window
        }

        func testAPageFullScreenIsSaidAndLeavesWhenTheCoreAsks() async throws {
            await page()
            let window = try shown(1)
            defer { window.isHidden = true }
            // A press of the page's button.
            await run("full()", in: 1)
            await wait(1, "the page said to be full screen") { _ in self.fullScreens(1) == [true] }
            let full = await said()
            XCTAssertTrue(full.contains("Event fullscreenchange box;"), full)
            XCTAssertTrue(full.hasPrefix("Offered true function function box |"), full)

            guard case .ack = await leave(1) else { return XCTFail("not answered") }
            await wait(1, "the page said to have left") { _ in self.fullScreens(1) == [true, false] }
            let left = await said()
            XCTAssertTrue(left.hasSuffix("Event fullscreenchange none;"), left)
            XCTAssertTrue(left.hasPrefix("Offered true function function none |"), left)
        }

        func testAPageThatLeavesFullScreenByItselfIsSaidToHaveLeft() async throws {
            await page()
            let window = try shown(1)
            defer { window.isHidden = true }
            await run("full()", in: 1)
            await wait(1, "the page said to be full screen") { _ in self.fullScreens(1) == [true] }
            // A press of the page's other button.
            await run("leave()", in: 1)
            await wait(1, "the page said to have left") { _ in self.fullScreens(1) == [true, false] }
            let left = await said()
            XCTAssertTrue(left.contains("Event fullscreenchange none;"), left)
            XCTAssertTrue(left.hasPrefix("Offered true function function none |"), left)
        }

        /// A film full screen in the way of its own, as an iPhone shows one in the system's
        /// player, is the page's full screen as an element's is. Its leaving is not seen here:
        /// in this process, which is no app, WebKit takes a film out of its full screen neither
        /// when the adapter asks nor when the page does. The app's suite sees it leave.
        func testAFilmsOwnFullScreenIsSaid() async throws {
            await create(1)
            await load(1, site.url("/film"))
            await wait(1, "the page") { self.finished($0) && self.hasTitle("Film")($0) }
            let window = try shown(1)
            defer { window.isHidden = true }
            // An iPhone loads nothing of a film until it is played, and shows none full screen
            // before.
            await run("document.getElementById('play').click()", in: 1)
            await wait(1, "the film playing") { self.hasTitle("Played")($0) }
            await run("film.webkitEnterFullscreen()", in: 1)
            await wait(1, "the page said to be full screen") { _ in self.fullScreens(1) == [true] }
            // Nor can the page make it seem to have left.
            await run("film.dispatchEvent(new Event('webkitendfullscreen')); 0", in: 1)
            try? await Task.sleep(for: .milliseconds(400))
            XCTAssertEqual(fullScreens(1), [true], "a made-up end is not the engine's")
            let events = await run("document.getElementById('events').textContent", in: 1) as? String ?? ""
            XCTAssertTrue(events.contains("Event webkitbeginfullscreen fullscreen;"), events)
            XCTAssertTrue(events.contains("Event webkitendfullscreen"), "the page heard what it made up: \(events)")
        }
    #endif
}
