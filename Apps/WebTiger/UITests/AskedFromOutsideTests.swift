// Asks from outside the app (103) in the app, in fake mode, with the real core and the real
// engine: what the app's intents ask, asked by fake mode as they ask it, so many seconds after
// the app starts, which no test can have the system do. On a Mac: a private window opened, and
// a new tab in the browser window, which comes forward from behind it; a Space shown; with every
// window closed, a window opened, which has the ask; a Site shown in its Space, in front (113).
// On a phone: a private window shown in the first window's place; then a new tab, which shows
// the first window again with the new tab, and keeps the private window behind it. Which window
// an ask is made of is the app's; what each asks is the core's.
import XCTest

@MainActor
final class AskedFromOutsideTests: AppTestCase {
    #if os(macOS)
        /// Waits until the app has `count` windows.
        private func expectWindows(_ count: Int, in app: XCUIApplication, line: UInt = #line) {
            let windows = NSPredicate(format: "count == \(count)")
            let waited = XCTWaiter().wait(for: [XCTNSPredicateExpectation(predicate: windows, object: app.windows)], timeout: 30)
            XCTAssertEqual(waited, .completed, "windows: \(app.windows.count), not \(count)", line: line)
        }

        /// How many tabs each window has, fewest first.
        private func tabsByWindow(_ app: XCUIApplication) -> [Int] {
            app.windows.allElementsBoundByIndex.map { $0.buttons.matching(identifier: "tab").count }.sorted()
        }

        /// Waits, half a minute at most, until the windows have so many tabs, fewest first.
        private func expectTabsByWindow(_ counts: [Int], in app: XCUIApplication, _ what: String, line: UInt = #line) {
            let deadline = Date().addingTimeInterval(30)
            var seen = tabsByWindow(app)
            while seen != counts, Date() < deadline {
                usleep(300_000)
                seen = tabsByWindow(app)
            }
            XCTAssertEqual(seen, counts, "\(what): tabs by window", line: line)
        }

        /// Whether the chip says, within `seconds`, that the window shows the Space `name`.
        private func chipSays(_ name: String, in app: XCUIApplication, within seconds: TimeInterval = 30) -> Bool {
            let says = NSPredicate(format: "label == %@", "Space: \(name)")
            let chip = app.buttons["space-chip"]
            return XCTWaiter().wait(for: [XCTNSPredicateExpectation(predicate: says, object: chip)], timeout: seconds) == .completed
        }

        /// A private window asked for opens, as New Private Window opens one, in front; a new tab
        /// asked for then opens in the browser window, not in the private one, and that window
        /// comes forward: ⌘T, which a person asks of the window in front, opens a tab there too.
        func testAPrivateWindowAskedForOpensAndANewTabOpensInTheBrowserWindowWhichComesForwardFromBehindIt() {
            let app = launch(start: site.url("/"), ask: ["private-window", "new-tab"], askEvery: 8)
            XCTAssertTrue(app.windows["Home"].waitForExistence(timeout: 30), "the window the app opened with")

            expectWindows(2, in: app)
            XCTAssertTrue(app.buttons["private-chip"].waitForExistence(timeout: 30), "the window opened is a private one")
            expectTabsByWindow([1, 2], in: app, "the new tab, in the browser window")
            expectWindows(2, in: app)

            app.typeKey("t", modifierFlags: .command)
            expectTabsByWindow([1, 3], in: app, "the browser window came forward")
        }

        /// Of two browser windows, the one last in front takes an ask: a second window opened, with
        /// a second tab, and the first brought in front again by its item in the Window menu, as a
        /// person would; the new tab asked for opens in the first.
        func testOfTwoBrowserWindowsTheOneLastInFrontTakesAnAsk() {
            let app = launch(start: site.url("/"), ask: ["new-tab"], askEvery: 20)
            XCTAssertTrue(app.windows["Home"].waitForExistence(timeout: 30), "the window the app opened with")
            app.typeKey("n", modifierFlags: .command)
            expectWindows(2, in: app)
            app.typeKey("t", modifierFlags: .command)
            expectTabsByWindow([1, 2], in: app, "a second tab, in the second window")
            XCTAssertTrue(app.windows["WebTiger"].waitForExistence(timeout: 30), "the second window, its empty tab in front")
            let menu = app.menuBars.menuBarItems["Window"]
            menu.click()
            let item = menu.menuItems["Home"]
            XCTAssertTrue(item.waitForExistence(timeout: 30), "the Window menu lists the first window")
            press(item)

            expectTabsByWindow([2, 2], in: app, "the new tab, in the first window")
        }

        /// A Space asked for is shown in the window: made a second Space, the window shows it;
        /// asked for the first, it shows that.
        func testASpaceAskedForIsShownInTheWindow() {
            let app = launch(start: site.url("/"), ask: ["space:1"], askEvery: 25)
            XCTAssertTrue(chipSays("Home", in: app), "the Space the app made")
            press(app.buttons["space-chip"])
            XCTAssertTrue(app.buttons["spaces-new"].waitForExistence(timeout: 30), "the list of Spaces")
            press(app.buttons["spaces-new"])
            let field = app.textFields["space-name"]
            XCTAssertTrue(field.waitForExistence(timeout: 30), "the page that makes a Space")
            press(field)
            field.typeText("Work")
            press(app.buttons["space-make"])
            XCTAssertTrue(chipSays("Work", in: app), "the Space made, shown")

            XCTAssertTrue(chipSays("Home", in: app, within: 45), "the Space asked for, shown")
        }

        /// A Site asked for, as the system's search picks one (113): the first tab kept as a Site,
        /// an empty tab opened in front of it, and the window shown a Space made, the window shows
        /// the Site's Space again, with the Site in front.
        func testASiteAskedForIsShownInItsSpaceInFront() {
            let app = launch(start: site.url("/landed"), ask: ["site:1"], askEvery: 30)
            XCTAssertTrue(pageShows("Landed", in: app), "the first tab's page loaded")
            let first = app.buttons.matching(identifier: "tab").element(boundBy: 0)
            choose("Keep as Site", for: first, in: app)
            app.typeKey("t", modifierFlags: .command)
            expectTabsByWindow([2], in: app, "an empty tab, in front of the Site")
            press(app.buttons["space-chip"])
            XCTAssertTrue(app.buttons["spaces-new"].waitForExistence(timeout: 30), "the list of Spaces")
            press(app.buttons["spaces-new"])
            let field = app.textFields["space-name"]
            XCTAssertTrue(field.waitForExistence(timeout: 30), "the page that makes a Space")
            press(field)
            field.typeText("Work")
            press(app.buttons["space-make"])
            XCTAssertTrue(chipSays("Work", in: app), "the Space made, shown")

            XCTAssertTrue(chipSays("Home", in: app, within: 60), "the Site's Space, shown")
            XCTAssertTrue(pageShows("Landed", in: app), "the Site, in front")
            expectTabsByWindow([2], in: app, "its row as it was")
        }

        /// With every window closed, a window is opened for an ask, as New Window opens one, and
        /// the ask is made of it: its own tab, and the new one.
        func testWithEveryWindowClosedAWindowIsOpenedForAnAskAndHasIt() {
            let app = launch(start: site.url("/"), ask: ["new-tab"], askEvery: 12)
            XCTAssertTrue(app.windows["Home"].waitForExistence(timeout: 30), "the window the app opened with")
            app.typeKey("w", modifierFlags: [.command, .shift])
            expectWindows(0, in: app)

            expectWindows(1, in: app)
            expectTabsByWindow([2], in: app, "the window opened, with the new tab")
        }

        /// Text shared by "Open in WebTiger" in another app's Services menu (108), handed to the
        /// app's services by fake mode as AppKit hands it: the test site's page, among words and
        /// with a stop after it, opens in a Quick window, as a link from another app does, and
        /// the browser window is as it was. The services were given to AppKit as the app
        /// finished launching: with none, nothing would be asked.
        func testTextSharedByTheServicesMenuOpensItsAddressInAQuickWindow() {
            let shared = "A%20page%20worth%20reading:%20\(site.url("/landed"))."
            let app = launch(start: site.url("/"), ask: ["shared:\(shared)"], askEvery: 8)
            XCTAssertTrue(app.windows["Home"].waitForExistence(timeout: 30), "the window the app opened with")

            let quick = app.windows["Landed"]
            XCTAssertTrue(quick.waitForExistence(timeout: 30), "the page, in a window of its own")
            expectWindows(2, in: app)
            expectTabsByWindow([0, 1], in: app, "a Quick window has no tabs, and the browser window is as it was")
        }
    #else
        /// A private window asked for is shown in the first window's place; a new tab asked for
        /// while it is shown shows the first window again, with the new tab, and the private
        /// window is kept behind it, as the list of Spaces says.
        func testAPrivateWindowAskedForIsShownAndANewTabShowsTheFirstWindowAgainWithIt() {
            let app = launch(start: site.url("/"), ask: ["private-window", "new-tab"], askEvery: 10)
            XCTAssertTrue(pageShows("Home", in: app), "the window's page loaded")
            XCTAssertTrue(app.buttons["private-chip"].waitForExistence(timeout: 30), "a private window, shown")
            XCTAssertFalse(app.buttons["space-chip"].exists, "in the first window's place")

            XCTAssertTrue(app.buttons["space-chip"].waitForExistence(timeout: 30), "the first window, shown again")
            let switcher = app.buttons["switcher"]
            if switcher.exists {
                let says = NSPredicate(format: "label == %@", "Tabs: 2")
                let waited = XCTWaiter().wait(for: [XCTNSPredicateExpectation(predicate: says, object: switcher)], timeout: 30)
                XCTAssertEqual(waited, .completed, "the new tab: the button says '\(switcher.label)'")
            } else {
                let tabs = app.windows.element(boundBy: 0).buttons.matching(identifier: "tab")
                let two = NSPredicate(format: "count == 2")
                let waited = XCTWaiter().wait(for: [XCTNSPredicateExpectation(predicate: two, object: tabs)], timeout: 30)
                XCTAssertEqual(waited, .completed, "the new tab: \(tabs.count) tabs")
            }

            press(app.buttons["space-chip"])
            XCTAssertTrue(app.staticTexts["space-private-open"].waitForExistence(timeout: 30), "the private window, kept")
        }
    #endif
}
