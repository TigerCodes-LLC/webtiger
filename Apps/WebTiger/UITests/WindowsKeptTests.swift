// Every window kept across a quit (096) in the app itself, on a profile of the suite's own, with
// the real core and the real engine: two windows, each with its page, come back as two windows
// when the app is ended and started again; and a window closed while the other is open does not
// come back.
//
// On a Mac, where the app has several windows. A phone, the iPad and Android show one window at
// a time.
import XCTest

#if os(macOS)
    @MainActor
    final class WindowsKeptTests: AppTestCase {
        /// Waits for the app to have so many windows.
        private func expect(windows count: Int, in app: XCUIApplication, _ what: String, line: UInt = #line) {
            let deadline = Date().addingTimeInterval(30)
            while app.windows.count != count, Date() < deadline {
                usleep(200_000)
            }
            XCTAssertEqual(app.windows.count, count, what, line: line)
        }

        /// Sends the window in front to a page of the test site, and waits for its title.
        private func load(_ path: String, titled title: String, in app: XCUIApplication, line: UInt = #line) {
            app.typeKey("l", modifierFlags: .command)
            app.typeText("127.0.0.1:\(site.port)\(path)\n")
            XCTAssertTrue(pageShows(title, in: app), "the window in front shows \(title)", line: line)
        }

        /// A fresh profile with two windows, the first at `/landed` and the second, in front, at
        /// `/`.
        private func twoWindows(onProfile profile: String) -> XCUIApplication {
            let app = launch(onProfile: profile, fresh: true)
            let question = app.buttons["search-engine-ecosia"]
            XCTAssertTrue(question.waitForExistence(timeout: 30), "a fresh profile is asked where searches go")
            press(question)
            XCTAssertTrue(app.staticTexts["empty-tab"].waitForExistence(timeout: 30), "a fresh profile opens one empty tab")
            load("/landed", titled: "Landed", in: app)

            // A second window, from the system's own item, with a page of its own.
            app.typeKey("n", modifierFlags: .command)
            expect(windows: 2, in: app, "⌘N opened a window")
            load("/", titled: "Home", in: app)
            return app
        }

        func testEveryWindowComesBackAndOneClosedBesideAnotherDoesNot() {
            var app = twoWindows(onProfile: "ui-test-windows")

            // Ended, and started again: both windows, each with its page.
            app.terminate()
            app = launch(onProfile: "ui-test-windows", fresh: false)
            XCTAssertTrue(app.windows["Landed"].waitForExistence(timeout: 30), "the first window came back")
            XCTAssertTrue(app.windows["Home"].waitForExistence(timeout: 30), "and the second")
            expect(windows: 2, in: app, "two windows, and no more")
            XCTAssertFalse(app.buttons["search-engine-ecosia"].exists, "nobody is asked twice where searches go")

            // The window in front closed while the other is open: it is kept no longer.
            app.windows["Home"].click()
            app.typeKey("w", modifierFlags: [.command, .shift])
            expect(windows: 1, in: app, "⇧⌘W closed the window in front")
            app.terminate()
            app = launch(onProfile: "ui-test-windows", fresh: false)
            XCTAssertTrue(app.windows["Landed"].waitForExistence(timeout: 30), "the window left open came back")
            // The app is given its time to open any window that waits.
            usleep(2_000_000)
            expect(windows: 1, in: app, "and the one closed did not")
        }
    }
#endif
