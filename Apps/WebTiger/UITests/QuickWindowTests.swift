// The Quick window (101) in the app, on a Mac, in fake mode, with the real core and the real
// engine: a link from another app opens in a small window of its own, in front, with its page's
// title and address and the way into its Space, and the window it was handed to is as it was.
// ⌘O, and the window's own button, move the page into the Space as a tab, in front, in that
// window, not loaded again, and the Quick window goes; ⌘W closes it, and nothing is left of it
// in the Space. Each link has a Quick window of its own. Moved in while another browser window is
// in front, the window the page went to comes forward. What its page opens, by its script or
// by a link with a target, opens in a Quick window of its own. Where the page goes, and when the
// window is closed, are the core's: this is the app as it is put together.
#if os(macOS)
    import AppKit
    import XCTest

    @MainActor
    final class QuickWindowTests: AppTestCase {
        /// The words of a line of text: a Mac says them as its value, or as its label.
        private func words(of text: XCUIElement) -> String {
            text.label.isEmpty ? text.value as? String ?? "" : text.label
        }

        /// Waits until the app has `count` windows.
        private func expectWindows(_ count: Int, in app: XCUIApplication, line: UInt = #line) {
            let windows = NSPredicate(format: "count == \(count)")
            let waited = XCTWaiter().wait(for: [XCTNSPredicateExpectation(predicate: windows, object: app.windows)], timeout: 30)
            XCTAssertEqual(waited, .completed, "windows: \(app.windows.count), not \(count)", line: line)
        }

        /// Waits until `window` has `count` tabs.
        private func expectTabs(_ count: Int, in window: XCUIElement, line: UInt = #line) -> XCUIElementQuery {
            let tabs = window.buttons.matching(identifier: "tab")
            let counted = NSPredicate(format: "count == \(count)")
            let waited = XCTWaiter().wait(for: [XCTNSPredicateExpectation(predicate: counted, object: tabs)], timeout: 30)
            XCTAssertEqual(waited, .completed, "tabs: \(tabs.count), not \(count)", line: line)
            return tabs
        }

        /// A link pressed in another app (031), when WebTiger is not running: the Mac starts it
        /// and hands it the address. The window the app opens with is as it would have been,
        /// with its own tab, and the link opens in a Quick window in front of it, with its
        /// page's title and address, and the way into the Space the window shows. The address
        /// is handed over as the system hands one, to the app under test and to no other: no
        /// other app is started, and the address is the test site's.
        func testStartedByALinkFromAnotherAppTheLinkOpensInAQuickWindowAndTheWindowIsAsItWas() throws {
            let asked = site.requests.count

            let app = try launch(start: site.url("/"), byLink: XCTUnwrap(URL(string: site.url("/landed"))))

            let quick = app.windows["Landed"]
            XCTAssertTrue(quick.waitForExistence(timeout: 30), "the link's page in a window of its own")
            let browser = app.windows["Home"]
            XCTAssertTrue(browser.waitForExistence(timeout: 30), "the window the app opened with")
            expectWindows(2, in: app)
            // The window it was handed to has its own tab, and no other.
            _ = expectTabs(1, in: browser)
            // The Quick window has no tabs, and says its page's title and address, and where ⌘O
            // takes it.
            XCTAssertEqual(quick.buttons.matching(identifier: "tab").count, 0)
            XCTAssertEqual(words(of: quick.staticTexts["quick-title"]), "Landed")
            XCTAssertEqual(words(of: quick.staticTexts["quick-address"]), "http://127.0.0.1:\(site.port)/landed")
            XCTAssertEqual(words(of: quick.buttons["quick-open-in"]), "Open in Home")
            XCTAssertFalse(quick.textFields["address-field"].exists, "its address is words, not a field (D6)")
            // The Mac counts this copy of the app among those that show an address of the web:
            // that is what its list of browsers is made of. (Only this app is looked for: which
            // others there are is nobody's business here.)
            let running = NSRunningApplication.runningApplications(withBundleIdentifier: "com.tigercodes.webtiger").compactMap(\.bundleURL)
            XCTAssertFalse(running.isEmpty)
            let showsTheWeb = try NSWorkspace.shared.urlsForApplications(toOpen: XCTUnwrap(URL(string: "https://example.com/")))
            XCTAssertTrue(
                running.contains { copy in showsTheWeb.contains { $0.standardizedFileURL == copy.standardizedFileURL } },
                "the Mac does not list the app under test for an address of the web"
            )
            // The site was asked for the window's own page and for the link, once each (the two
            // load at once: which reaches the site first is not said).
            XCTAssertEqual(site.requests.dropFirst(asked).filter { $0 != "/favicon.ico" }.sorted(), ["/", "/landed"], "\(site.requests)")

            // The copy of the app this test started is ended here, and seen to be gone: left
            // running, its window is in the way of the tests that come after.
            endEveryCopy()
        }

        /// A link handed to the app while it runs opens in a Quick window, which passes Apple's
        /// audit; ⌘O, with it in front, moves its page into the Space as a tab after the one in
        /// front, in front, in the window it was handed to, which shows it; the page is not
        /// loaded again, and the Quick window has gone.
        func testALinkHandedWhileItRunsOpensInAQuickWindowWhichCommandOMovesIntoTheSpaceAsATab() {
            let asked = site.requests.count
            let app = launch(start: site.url("/"), hand: [site.url("/landed")], handEvery: 3)
            let browser = app.windows["Home"]
            XCTAssertTrue(browser.waitForExistence(timeout: 30))
            let quick = app.windows["Landed"]
            XCTAssertTrue(quick.waitForExistence(timeout: 30), "the link's page in a window of its own")
            expectWindows(2, in: app)
            _ = expectTabs(1, in: browser)
            audit(app, "a Quick window in front of a browser window")

            app.typeKey("o", modifierFlags: .command)

            expectWindows(1, in: app)
            // (The window the page went to is titled as the page is: the Quick window is told by
            // its own button.)
            XCTAssertFalse(app.buttons["quick-open-in"].exists, "the Quick window has gone")
            let window = app.windows.firstMatch
            let tabs = expectTabs(2, in: window)
            XCTAssertTrue(tabs.element(boundBy: 1).isSelected, "the page is in front, after the window's own tab")
            expect(window.textFields["address-field"], toShow: "http://127.0.0.1:\(site.port)/landed")
            XCTAssertTrue(app.windows["Landed"].exists, "the window shows the page")
            XCTAssertEqual(site.requests.dropFirst(asked).filter { $0 == "/landed" }.count, 1, "loaded once: \(site.requests)")
        }

        /// Two links handed one after the other: each a Quick window of its own. ⌘W closes the
        /// one in front, and nothing of it is left in the Space; the other's own button moves it
        /// in.
        func testEachLinkHasAQuickWindowOfItsOwnOneClosedLeavesNothingAndTheButtonMovesTheOtherIn() {
            let app = launch(start: site.url("/"), hand: [site.url("/landed"), site.url("/tall")], handEvery: 3)
            let browser = app.windows["Home"]
            XCTAssertTrue(browser.waitForExistence(timeout: 30))
            let first = app.windows["Landed"]
            let second = app.windows["Tall"]
            XCTAssertTrue(first.waitForExistence(timeout: 30))
            XCTAssertTrue(second.waitForExistence(timeout: 30))
            expectWindows(3, in: app)
            _ = expectTabs(1, in: browser)

            // The last opened is in front: ⌘W closes it.
            app.typeKey("w", modifierFlags: .command)
            expectWindows(2, in: app)
            XCTAssertFalse(second.exists, "the Quick window in front was closed")
            XCTAssertTrue(first.exists)
            _ = expectTabs(1, in: browser)

            press(first.buttons["quick-open-in"])
            expectWindows(1, in: app)
            let tabs = expectTabs(2, in: app.windows.firstMatch)
            XCTAssertTrue(tabs.element(boundBy: 1).isSelected, "the page is in front")
            XCTAssertTrue(app.windows["Landed"].exists, "the window shows the page")
        }

        /// Moved in while another browser window is in front of the one it was handed to: the
        /// page goes to the window it was handed to, which comes forward, so that what is asked
        /// next is asked of it: a new tab opens there.
        func testMovedInTheWindowItWasHandedToComesForwardOverAnotherBrowserWindow() {
            let app = launch(start: site.url("/"), hand: [site.url("/landed")], handEvery: 3)
            let handedTo = app.windows["Home"]
            XCTAssertTrue(handedTo.waitForExistence(timeout: 30))
            let quick = app.windows["Landed"]
            XCTAssertTrue(quick.waitForExistence(timeout: 30))
            expectWindows(2, in: app)

            // Another browser window, in front of the first, and it may be over the Quick window
            // too: where the system puts a new window is the system's. So the Quick window is
            // brought in front as a person would, by its item in the Window menu, before its
            // button is pressed. (A press on a window something covers lands on what covers it.)
            app.typeKey("n", modifierFlags: .command)
            expectWindows(3, in: app)
            let menu = app.menuBars.menuBarItems["Window"]
            menu.click()
            let item = menu.menuItems["Landed"]
            XCTAssertTrue(item.waitForExistence(timeout: 30), "the Window menu lists the Quick window")
            press(item)
            press(quick.buttons["quick-open-in"])

            expectWindows(2, in: app)
            let landed = app.windows["Landed"]
            XCTAssertTrue(landed.waitForExistence(timeout: 30), "the window it was handed to shows the page")
            _ = expectTabs(2, in: landed)
            // A new tab, asked of the window in front, opens in the window the page went to:
            // three tabs there, and the other window's one. (A window is titled as its tab in
            // front is: the new tab's window is told by its tabs.)
            app.typeKey("t", modifierFlags: .command)
            let tabs = app.buttons.matching(identifier: "tab")
            let four = NSPredicate(format: "count == 4")
            XCTAssertEqual(XCTWaiter().wait(for: [XCTNSPredicateExpectation(predicate: four, object: tabs)], timeout: 30), .completed)
            let counts = app.windows.allElementsBoundByIndex.map { $0.buttons.matching(identifier: "tab").count }
            XCTAssertEqual(counts.sorted(), [1, 3], "tabs by window: \(counts)")
        }

        /// What a Quick window's page opens in a window of its own (101, 006), with the real
        /// engine: a window its script opens is a Quick window of its own, whose page can talk
        /// to the page that opened it, and can close itself; a link with a target opens in one
        /// too. Nothing is put in the Space, and the Quick window that opened them stays.
        func testWhatAQuickWindowsPageOpensOpensInAQuickWindowOfItsOwn() {
            let app = launch(start: site.url("/"), hand: [site.url("/opener")], handEvery: 3)
            let browser = app.windows["Home"]
            XCTAssertTrue(browser.waitForExistence(timeout: 30))
            let opener = app.windows["Opener"]
            XCTAssertTrue(opener.waitForExistence(timeout: 30), "the link's page in a Quick window")

            // The window its script opens: a Quick window, whose page has a hold on the page
            // that opened it, and tells it hello.
            let open = opener.webViews.buttons["open"]
            XCTAssertTrue(open.waitForExistence(timeout: 30), "the page's button is there to press")
            press(open)
            let opened = app.windows["Opened by a page"]
            XCTAssertTrue(opened.waitForExistence(timeout: 30), "the window its script opened, a Quick window of its own")
            XCTAssertTrue(opened.buttons["quick-open-in"].exists, "a Quick window")
            let told = app.windows["heard=hello"]
            XCTAssertTrue(told.waitForExistence(timeout: 30), "the page that opened it was told hello")
            expectWindows(3, in: app)

            // Its page closes it: the window goes, and the one that opened it stays.
            press(opened.webViews.buttons["close"])
            expectWindows(2, in: app)
            XCTAssertTrue(told.exists, "the Quick window that opened it is open")

            // A link with a target: a Quick window of its own, with no hold on the page.
            press(told.webViews.links["new window"])
            XCTAssertTrue(app.windows["Opened"].waitForExistence(timeout: 30), "the link's page, in a Quick window of its own")
            expectWindows(3, in: app)
            _ = expectTabs(1, in: browser)
        }
    }
#endif
