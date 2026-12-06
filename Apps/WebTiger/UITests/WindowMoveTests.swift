// A tab moved to another window (097) in the app, in fake mode, with the real core and the real
// engine: "Move Tab to New Window" from the File menu leaves the tab's window for a window of its
// own, with its page as it was, and nothing is loaded for it; a window's only tab is not moved so.
//
// On a Mac, where the app has several windows.
import XCTest

#if os(macOS)
    @MainActor
    final class WindowMoveTests: AppTestCase {
        /// Waits for the app to have so many windows.
        private func expect(windows count: Int, in app: XCUIApplication, _ what: String, line: UInt = #line) {
            let deadline = Date().addingTimeInterval(30)
            while app.windows.count != count, Date() < deadline {
                usleep(200_000)
            }
            XCTAssertEqual(app.windows.count, count, what, line: line)
        }

        /// A window with two tabs: "Landed", and "Home" in front.
        private func twoTabs() -> XCUIApplication {
            let app = launch(start: site.url("/landed"))
            XCTAssertTrue(pageShows("Landed", in: app), "the first tab's page loaded")
            press(app.buttons["new-tab"])
            XCTAssertTrue(app.staticTexts["empty-tab"].waitForExistence(timeout: 30), "a second, empty tab")
            app.typeKey("l", modifierFlags: .command)
            app.typeText("127.0.0.1:\(site.port)/\n")
            XCTAssertTrue(pageShows("Home", in: app), "the second tab's page loaded")
            return app
        }

        func testTheTabInFrontIsMovedToAWindowOfItsOwnWithItsPage() {
            let app = twoTabs()
            let asked = site.requests.count
            choose("Move Tab to New Window", for: app.buttons.matching(identifier: "tab").firstMatch, in: app, menu: "File")
            expect(windows: 2, in: app, "a window of its own")
            let home = app.windows["Home"]
            XCTAssertTrue(home.waitForExistence(timeout: 30), "the tab moved, with its page")
            XCTAssertEqual(home.buttons.matching(identifier: "tab").count, 1, "its only tab")
            let first = app.windows["Landed"]
            XCTAssertTrue(first.waitForExistence(timeout: 30), "the window it left shows the other tab")
            XCTAssertEqual(first.buttons.matching(identifier: "tab").count, 1, "and has that one tab")
            XCTAssertEqual(site.requests.count, asked, "nothing was loaded for it")

            // The window it went to has one tab: there it is not offered.
            home.click()
            app.menuBars.menuBarItems["File"].click()
            let item = app.menuBars.menuItems["Move Tab to New Window"]
            XCTAssertTrue(item.waitForExistence(timeout: 30))
            XCTAssertFalse(item.isEnabled, "a window's only tab is not moved to a window of its own")
            app.typeKey(.escape, modifierFlags: [])
        }
    }
#endif
