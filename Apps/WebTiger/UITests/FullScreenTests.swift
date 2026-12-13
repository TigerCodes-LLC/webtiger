// A page full screen (112), in the app, in fake mode: the real core and the real engine. The test
// site's page asks its orange box full screen at a press of its button, and WebKit shows it by
// itself: in a Space of its own on a Mac, over the app on an iPhone and an iPad. On a Mac the
// shell says whose page it is and how to leave, at the top of the screen, and Escape leaves; a
// tab that is no longer shown leaves too (D3). On an iPhone WebKit draws its own notice, and its
// own button leaves.
import XCTest

@MainActor
final class FullScreenTests: AppTestCase {
    /// Presses the page's button that asks its box full screen.
    private func goFullScreen(_ app: XCUIApplication) {
        XCTAssertTrue(pageShows("Full screen", in: app), "the page loaded")
        let full = app.webViews.buttons["full"]
        XCTAssertTrue(full.waitForExistence(timeout: 30), "the page has its button")
        press(full)
    }

    #if os(macOS)
        /// The notice, over WebKit's window: the app's windows, as the suite lists them, are
        /// none while WebKit's Space is shown.
        private func notice(in app: XCUIApplication) -> XCUIElement {
            app.descendants(matching: .any).matching(identifier: "full-screen-notice").firstMatch
        }

        func testAPageFullScreenHasANoticeOfItsSiteAndEscapeLeaves() {
            let app = launch(start: site.url("/full-screen"))
            goFullScreen(app)
            let notice = notice(in: app)
            XCTAssertTrue(notice.waitForExistence(timeout: 10), "the notice, as the page went full screen")
            // A Mac's words of a text are its value.
            let words = "\(notice.label) \(notice.value as? String ?? "")"
            XCTAssertTrue(words.contains("127.0.0.1 is full screen"), words)
            XCTAssertTrue(words.contains("Press Esc to leave"), words)
            // It goes by itself, while the page is full screen still: the page's title changes
            // only as it leaves.
            XCTAssertTrue(notice.waitForNonExistence(timeout: 10), "the notice went by itself")
            app.typeKey(.escape, modifierFlags: [])
            XCTAssertTrue(pageShows("Event fullscreenchange none", in: app), "Escape left full screen")
        }

        func testAPageFullScreenLeavesWhenAnotherTabComesInFront() {
            let app = launch(start: site.url("/full-screen"))
            goFullScreen(app)
            let notice = notice(in: app)
            XCTAssertTrue(notice.waitForExistence(timeout: 10), "the page went full screen")
            // A new tab, from the app's menu, while WebKit's window has the keyboard: the page's
            // tab is no longer shown, and the window is back, with the new tab in front, and no
            // notice over it.
            app.typeKey("t", modifierFlags: .command)
            XCTAssertTrue(pageShows("WebTiger", in: app), "the window, with an empty tab in front")
            XCTAssertTrue(notice.waitForNonExistence(timeout: 1), "no notice once the page has left")
            // The page's tab again: its page left full screen as it went out of sight.
            app.typeKey("w", modifierFlags: .command)
            XCTAssertTrue(pageShows("Event fullscreenchange none", in: app), "the page left full screen")
        }
    #else
        func testAPageFullScreenLeavesByWebKitsOwnButton() {
            let app = launch(start: site.url("/full-screen"))
            goFullScreen(app)
            let done = app.buttons["Done"]
            XCTAssertTrue(done.waitForExistence(timeout: 30), "WebKit's own button, as the page went full screen")
            press(done)
            XCTAssertTrue(pageShows("Event fullscreenchange none", in: app), "WebKit's button left full screen")
        }
    #endif
}
