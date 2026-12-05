// Split view (084) in the app, in fake mode, with the real core and the real engine: two pages
// side by side in one window, each a tab of its own; a press in a page makes it the one the
// window's bars act on, and is the page's all the same; and the split is ended, and brought
// back, with both tabs kept. On a Mac, the line between two pages is dragged (092), a split of
// two is given a third page (093), and the keys for split view are pressed (094). A phone's
// window is offered no split.
#if !os(macOS)
    import UIKit
#endif
import XCTest

@MainActor
final class SplitTests: AppTestCase {
    /// Types in the address field and waits for a row of the list that is a command with
    /// these words.
    private func command(_ words: String, afterTyping text: String, in app: XCUIApplication, line: UInt = #line) -> XCUIElement {
        let field = app.textFields["address-field"]
        openLocation(field, in: app)
        field.typeText(text)
        let found = NSPredicate(format: "label CONTAINS %@ AND label CONTAINS %@", words, "Command")
        let row = app.buttons.matching(identifier: "suggestion").matching(found).firstMatch
        XCTAssertTrue(row.waitForExistence(timeout: 30), "\"\(text)\" offers \(words)", line: line)
        return row
    }

    /// Words of a page, by a part of them.
    private func words(_ part: String, in app: XCUIApplication) -> XCUIElement {
        let has = NSPredicate(format: "label CONTAINS %@ OR value CONTAINS %@", part, part)
        return app.webViews.staticTexts.matching(has).firstMatch
    }

    /// The window has room for two pages: a Mac's, and an iPad's. A phone's has not.
    private var hasRoomForTwoPages: Bool {
        #if os(macOS)
            true
        #else
            UIDevice.current.userInterfaceIdiom == .pad
        #endif
    }

    /// Waits for the window to have this many pages in it. (On a touch screen a web view
    /// is three elements to a test, one inside the next.)
    private func expect(pages count: Int, in app: XCUIApplication, _ what: String, line: UInt = #line) {
        #if os(macOS)
            expect(app.webViews, toCount: count, what, line: line)
        #else
            expect(app.webViews, toCount: count * 3, what, line: line)
        #endif
    }

    /// What the address field says it holds when it holds nothing: on a touch screen, the
    /// words that stand in it.
    private static var nothingInTheField: String {
        #if os(macOS)
            ""
        #else
            "Search or enter address"
        #endif
    }

    /// A phone's window: "split" finds no command there.
    private func expectNoSplitIsOffered(in app: XCUIApplication) {
        let field = app.textFields["address-field"]
        openLocation(field, in: app)
        field.typeText("split")
        // The list is given the time it takes to offer what it has.
        usleep(1_500_000)
        let split = app.buttons.matching(identifier: "suggestion").matching(NSPredicate(format: "label CONTAINS %@", "Split"))
        XCTAssertEqual(split.count, 0, "no split is offered on a phone")
        // What it does offer for a command's words is there: the list was not empty for
        // being slow.
        field.typeText(String(repeating: XCUIKeyboardKey.delete.rawValue, count: 5) + "new t")
        let other = app.buttons.matching(identifier: "suggestion").matching(NSPredicate(format: "label CONTAINS %@", "New Tab"))
        XCTAssertTrue(other.firstMatch.waitForExistence(timeout: 30), "another command is offered")
    }

    func testTwoPagesSideBySideEachUsedByAPressInItAndEndedWithBothTabsKept() {
        let app = launch(start: site.url("/links"))
        let link = app.webViews.links["a link in words"]
        XCTAssertTrue(link.waitForExistence(timeout: 30), "the page loaded")
        guard hasRoomForTwoPages else {
            expectNoSplitIsOffered(in: app)
            return
        }
        let field = app.textFields["address-field"]
        let tabs = app.windows.element(boundBy: 0).buttons.matching(identifier: "tab")
        expect(tabs.element(boundBy: 0), toSay: "", "a tab of no split says nothing of one")

        // "Split View", found by its words: an empty tab opens beside the page, and is the
        // one in use. The page there was is still on the screen, and both tabs say they
        // are of a split.
        press(command("Split View", afterTyping: "split v", in: app))
        let empty = app.staticTexts["empty-tab"]
        XCTAssertTrue(empty.waitForExistence(timeout: 30), "an empty tab is beside the page")
        expect(tabs, toCount: 2, "two tabs")
        expect(tabs.element(boundBy: 0), toSay: "In Split View", "the page's tab is of the split")
        expect(tabs.element(boundBy: 1), toSay: "In Split View", "and so is the empty tab")
        XCTAssertTrue(link.exists, "the page there was is still shown")
        XCTAssertLessThan(link.frame.maxX, empty.frame.minX, "the page first, the empty tab beside it")

        // A press in the page there was, on words that are no link, makes it the one in use:
        // the address field is its own, and the empty tab's place says what it is. Pressed,
        // the empty tab is the one in use again.
        press(words("that are no link", in: app))
        expect(field, toShow: "http://127.0.0.1:\(site.port)/links")
        let place = app.buttons["page-place"]
        XCTAssertTrue(place.waitForExistence(timeout: 30), "the empty tab's place, with the tab out of use")
        XCTAssertEqual(place.label, "New Tab")
        XCTAssertFalse(empty.exists, "the empty tab's words are for the tab in use")
        press(place)
        XCTAssertTrue(empty.waitForExistence(timeout: 30), "pressed, the empty tab is the one in use")
        expect(field, toShow: Self.nothingInTheField)

        // The keyboard is in the address field, as in any empty tab: an address typed there
        // loads beside the first page, and the bars are that page's.
        field.typeText(site.url("/find") + "\n")
        let found = words("haystack", in: app)
        XCTAssertTrue(found.waitForExistence(timeout: 30), "the second page loaded")
        expect(field, toShow: "http://127.0.0.1:\(site.port)/find")
        expect(pages: 2, in: app, "two pages in the window")
        XCTAssertTrue(link.exists, "the first page is still shown")
        XCTAssertLessThan(link.frame.maxX, found.frame.minX, "side by side, in the order they were made")
        audit(app, "two pages side by side")

        // One press on the link in the page that is not in use: the link is followed, and
        // that page is the one in use (the address field is its own). The other page is as
        // it was.
        let asked = site.requests.count
        press(link)
        expect(field, toShow: "http://127.0.0.1:\(site.port)/landed")
        XCTAssertTrue(found.exists, "the other page is still shown")
        XCTAssertEqual(site.requests.count(where: { $0 == "/find" }), 1, "and was not loaded again")
        XCTAssertEqual(site.requests.count, asked + 1, "one press, one page asked for")
        expect(pages: 2, in: app, "still two pages")

        endTheSplitAndBringItBack(in: app, loaded: asked + 1)
    }

    #if os(macOS)
        /// The first page's share of the width, as the line between the pages says it to a
        /// screen reader: a slider's fraction.
        private func share(of divider: XCUIElement) -> Double? {
            (divider.value as? NSNumber)?.doubleValue ?? (divider.value as? String).flatMap(Double.init)
        }

        /// Waits for the line between the pages to say this share of the width for the first.
        private func expect(_ divider: XCUIElement, toShare wanted: Double, _ what: String, line: UInt = #line) {
            let deadline = Date().addingTimeInterval(30)
            while share(of: divider).map({ abs($0 - wanted) > 0.001 }) ?? true, Date() < deadline {
                RunLoop.current.run(until: Date().addingTimeInterval(0.1))
            }
            XCTAssertEqual(share(of: divider) ?? -1, wanted, accuracy: 0.001, "\(what): \(String(describing: divider.value))", line: line)
        }

        /// The line between two pages (092): dragged to the right, the first page is wider and
        /// the second narrower, and the line says so, as the core then says it; double-clicked,
        /// half and half again. Nothing is loaded for any of it.
        func testTheLineBetweenTwoPagesIsDraggedAndDoubleClickedBackToTheMiddle() {
            let app = launch(start: site.url("/links"))
            XCTAssertTrue(app.webViews.links["a link in words"].waitForExistence(timeout: 30), "the page loaded")
            let field = app.textFields["address-field"]
            press(command("Split View", afterTyping: "split v", in: app))
            XCTAssertTrue(app.staticTexts["empty-tab"].waitForExistence(timeout: 30), "an empty tab is beside the page")
            field.typeText(site.url("/find") + "\n")
            XCTAssertTrue(words("haystack", in: app).waitForExistence(timeout: 30), "the second page loaded")
            expect(pages: 2, in: app, "two pages in the window")

            // To a screen reader the line is a slider, named, at half the width.
            let divider = app.sliders["split-divider"]
            XCTAssertTrue(divider.waitForExistence(timeout: 30), "the line between the pages, a slider")
            XCTAssertEqual(divider.label, "Divider between the pages")
            expect(divider, toShare: 0.5, "half and half")
            let pages = app.webViews
            let wide = app.windows.firstMatch.frame.width
            let before = pages.element(boundBy: 0).frame.width
            XCTAssertEqual(before, pages.element(boundBy: 1).frame.width, accuracy: 2, "half and half, in a window \(wide) wide")
            audit(app, "two pages and the line between them")
            let asked = site.requests.count

            // Dragged to the right: the first page is wider, the second narrower, and the line
            // says so, as the core says it now.
            // (On a Mac the pointer drags with a click held; a press held is a touch screen's.)
            let start = divider.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
            let end = start.withOffset(CGVector(dx: 60, dy: 0))
            start.click(forDuration: 0.5, thenDragTo: end, withVelocity: .slow, thenHoldForDuration: 0.5)
            let deadline = Date().addingTimeInterval(30)
            while (share(of: divider) ?? 0.5) <= 0.501, Date() < deadline {
                RunLoop.current.run(until: Date().addingTimeInterval(0.1))
            }
            XCTAssertGreaterThan(share(of: divider) ?? 0, 0.5, "the first page has the larger share: \(String(describing: divider.value))")
            XCTAssertGreaterThan(pages.element(boundBy: 0).frame.width, before + 20, "the first page is wider, in a window \(wide) wide")
            XCTAssertLessThan(pages.element(boundBy: 1).frame.width, before - 20, "and the second narrower")

            // Double-clicked: half and half again.
            divider.doubleClick()
            expect(divider, toShare: 0.5, "double-clicked, half and half")
            XCTAssertEqual(pages.element(boundBy: 0).frame.width, pages.element(boundBy: 1).frame.width, accuracy: 2)
            XCTAssertEqual(site.requests.count, asked, "moving the line loads nothing")
        }

        /// Three pages (093): "Split View" asked again of a split of two, from the command bar,
        /// gives it a third page after the page in use. Each line says which pages it is between
        /// and moves only those two; a double-click on either gives each page a third again;
        /// and the middle page closed leaves two, sharing the width as they shared it.
        /// A split of the page at `/links` and the one at `/find`; then "Split View" asked again,
        /// from the command bar: an empty tab after the page in use, in use, with the keyboard
        /// in its address field, and its tab of the split (093). `/landed` is loaded in it. The
        /// words of the page at `/find`.
        private func threePages(in app: XCUIApplication) -> XCUIElement {
            XCTAssertTrue(app.webViews.links["a link in words"].waitForExistence(timeout: 30), "the page loaded")
            let field = app.textFields["address-field"]
            press(command("Split View", afterTyping: "split v", in: app))
            XCTAssertTrue(app.staticTexts["empty-tab"].waitForExistence(timeout: 30), "an empty tab is beside the page")
            field.typeText(site.url("/find") + "\n")
            let found = words("haystack", in: app)
            XCTAssertTrue(found.waitForExistence(timeout: 30), "the second page loaded")
            expect(pages: 2, in: app, "two pages in the window")

            press(command("Split View", afterTyping: "split v", in: app))
            let empty = app.staticTexts["empty-tab"]
            XCTAssertTrue(empty.waitForExistence(timeout: 30), "an empty third page")
            let tabs = app.windows.element(boundBy: 0).buttons.matching(identifier: "tab")
            expect(tabs, toCount: 3, "three tabs")
            expect(tabs.element(boundBy: 2), toSay: "In Split View", "the third tab is of the split")
            XCTAssertLessThan(found.frame.maxX, empty.frame.minX, "after the page that was in use")
            field.typeText(site.url("/landed") + "\n")
            expect(field, toShow: "http://127.0.0.1:\(site.port)/landed")
            expect(pages: 3, in: app, "three pages in the window")
            return found
        }

        func testASplitOfTwoIsGivenAThirdPageAndEachLineMovesItsTwoPagesOnly() {
            let app = launch(start: site.url("/links"))
            let found = threePages(in: app)

            // Two lines, each named by the pages it is between, a third of the width apart.
            let dividers = app.sliders.matching(identifier: "split-divider")
            expect(dividers, toCount: 2, "a line between each two pages")
            let first = dividers.element(boundBy: 0)
            let second = dividers.element(boundBy: 1)
            XCTAssertEqual(first.label, "Divider between pages 1 and 2")
            XCTAssertEqual(second.label, "Divider between pages 2 and 3")
            expect(first, toShare: 0.333, "a third each")
            expect(second, toShare: 0.666, "a third each")
            let pages = app.webViews
            let wide = app.windows.firstMatch.frame.width
            let before = (0 ..< 3).map { pages.element(boundBy: $0).frame.width }
            XCTAssertEqual(before[0], before[1], accuracy: 2, "a third each, in a window \(wide) wide")
            XCTAssertEqual(before[1], before[2], accuracy: 2, "a third each, in a window \(wide) wide")
            // Each line is where its two pages meet.
            for (line, divider) in [first, second].enumerated() {
                let meet = (pages.element(boundBy: line).frame.maxX + pages.element(boundBy: line + 1).frame.minX) / 2
                XCTAssertEqual(divider.frame.midX, meet, accuracy: 2, "line \(line + 1) between its pages")
            }
            audit(app, "three pages and the lines between them")
            let asked = site.requests.count

            // The second line dragged to the left: the second page is narrower and the third
            // wider, as the core says it now; the first page and its line are as they were.
            let start = second.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
            let end = start.withOffset(CGVector(dx: -30, dy: 0))
            start.click(forDuration: 0.5, thenDragTo: end, withVelocity: .slow, thenHoldForDuration: 0.5)
            let deadline = Date().addingTimeInterval(30)
            while (share(of: second) ?? 0.666) >= 0.665, Date() < deadline {
                RunLoop.current.run(until: Date().addingTimeInterval(0.1))
            }
            XCTAssertLessThan(share(of: second) ?? 1, 0.665, "the second line moved: \(String(describing: second.value))")
            XCTAssertEqual(share(of: first) ?? -1, 0.333, accuracy: 0.001, "the first line is where it was")
            XCTAssertEqual(pages.element(boundBy: 0).frame.width, before[0], accuracy: 2, "the first page is as it was")
            XCTAssertLessThan(pages.element(boundBy: 1).frame.width, before[1] - 15, "the second page is narrower")
            XCTAssertGreaterThan(pages.element(boundBy: 2).frame.width, before[2] + 15, "the third page is wider")

            // The first line double-clicked: a third each again.
            first.doubleClick()
            expect(second, toShare: 0.666, "double-clicked, a third each")
            expect(first, toShare: 0.333, "double-clicked, a third each")
            XCTAssertEqual(site.requests.count, asked, "moving the lines loads nothing")

            // The middle page closed: two are left, sharing the width as they shared it, with
            // the one line between them.
            let tabs = app.windows.element(boundBy: 0).buttons.matching(identifier: "tab")
            press(app.windows.element(boundBy: 0).buttons.matching(identifier: "close-tab").element(boundBy: 1))
            expect(tabs, toCount: 2, "two tabs are left")
            expect(pages: 2, in: app, "two pages in the window")
            expect(dividers, toCount: 1, "one line")
            XCTAssertEqual(dividers.element(boundBy: 0).label, "Divider between the pages")
            expect(dividers.element(boundBy: 0), toShare: 0.499, "333 to 334 of a thousand, made a thousand")
            expect(app.textFields["address-field"], toShow: "http://127.0.0.1:\(site.port)/landed")
            XCTAssertFalse(found.exists, "the closed page is gone")
        }

        /// Whether an item of the app's menu bar can be chosen now. The menu is closed again.
        private func canChoose(_ words: String, in menu: String, of app: XCUIApplication, line: UInt = #line) -> Bool {
            let title = app.menuBars.menuBarItems[menu]
            title.click()
            let item = title.menuItems[words]
            XCTAssertTrue(item.waitForExistence(timeout: 30), "\(menu) has \(words)", line: line)
            let enabled = item.isEnabled
            app.typeKey(.escape, modifierFlags: [])
            return enabled
        }

        /// Keys for split view (094): ⌘\ makes a split of the tab in front; ⌥⌘← makes the page
        /// on the left the one in use, and ⌥⌘→ the page on the right, as the View menu's items
        /// do, each grey where there is no such page, and neither going round at an end; ⌘\
        /// ends the split, and makes one again.
        func testThePagesBesideAreUsedByKeyAndASplitIsMadeAndEndedByKey() {
            let app = launch(start: site.url("/links"))
            XCTAssertTrue(app.webViews.links["a link in words"].waitForExistence(timeout: 30), "the page loaded")
            let field = app.textFields["address-field"]
            let tabs = app.windows.element(boundBy: 0).buttons.matching(identifier: "tab")
            let (left, right) = ("Page on the Left", "Page on the Right")
            XCTAssertFalse(canChoose(left, in: "View", of: app), "no split, no page on the left")
            XCTAssertFalse(canChoose(right, in: "View", of: app), "nor on the right")

            // ⌘\: an empty tab beside the page, in use, with the keyboard in its address field.
            app.typeKey("\\", modifierFlags: .command)
            XCTAssertTrue(app.staticTexts["empty-tab"].waitForExistence(timeout: 30), "an empty tab is beside the page")
            expect(tabs, toCount: 2, "two tabs")
            field.typeText(site.url("/find") + "\n")
            XCTAssertTrue(words("haystack", in: app).waitForExistence(timeout: 30), "the second page loaded")
            expect(pages: 2, in: app, "two pages in the window")
            expect(field, toShow: "http://127.0.0.1:\(site.port)/find")
            XCTAssertTrue(canChoose(left, in: "View", of: app), "the first page is on the left of the second")
            XCTAssertFalse(canChoose(right, in: "View", of: app), "and nothing is on its right")
            let asked = site.requests.count

            // ⌥⌘←: the page on the left is the one in use, the address field its own. Again, at
            // the left end: nothing, and it does not go round to the right.
            app.typeKey(.leftArrow, modifierFlags: [.option, .command])
            expect(field, toShow: "http://127.0.0.1:\(site.port)/links")
            XCTAssertFalse(canChoose(left, in: "View", of: app), "nothing is on the left of the first page")
            XCTAssertTrue(canChoose(right, in: "View", of: app), "the second page is on its right")
            app.typeKey(.leftArrow, modifierFlags: [.option, .command])
            usleep(1_000_000)
            expect(field, toShow: "http://127.0.0.1:\(site.port)/links")
            // ⌥⌘→: the page on the right again.
            app.typeKey(.rightArrow, modifierFlags: [.option, .command])
            expect(field, toShow: "http://127.0.0.1:\(site.port)/find")
            expect(pages: 2, in: app, "still two pages")
            XCTAssertEqual(site.requests.count, asked, "going from page to page loads nothing")

            // ⌘\ ends the split: the page in use alone, both tabs kept, neither of a split.
            app.typeKey("\\", modifierFlags: .command)
            expect(pages: 1, in: app, "one page in the window")
            expect(tabs, toCount: 2, "both tabs are kept")
            expect(tabs.element(boundBy: 0), toSay: "", "the first is of no split")
            expect(tabs.element(boundBy: 1), toSay: "", "nor is the second")
            expect(field, toShow: "http://127.0.0.1:\(site.port)/find")
            XCTAssertFalse(canChoose(left, in: "View", of: app), "no split, no page on the left")
            // And makes one again, of the tab in front and an empty tab beside it.
            app.typeKey("\\", modifierFlags: .command)
            XCTAssertTrue(app.staticTexts["empty-tab"].waitForExistence(timeout: 30), "an empty tab is beside the page again")
            expect(tabs, toCount: 3, "three tabs")
            XCTAssertTrue(canChoose(left, in: "View", of: app), "the page there was is on the left of the empty tab")
        }
    #endif

    /// The window shows two pages, the one at `/landed` in use and the one at `/find` beside
    /// it: the split is ended, brought back, and ended again by closing a tab.
    private func endTheSplitAndBringItBack(in app: XCUIApplication, loaded: Int) {
        let field = app.textFields["address-field"]
        let tabs = app.windows.element(boundBy: 0).buttons.matching(identifier: "tab")
        let found = words("haystack", in: app)
        // "Close Split" (in the Mac's View menu; by its words on a touch screen): the window
        // shows the page in use alone. Both tabs are there still, and neither says it is
        // of a split.
        #if os(macOS)
            choose("Close Split", for: tabs.element(boundBy: 0), in: app, menu: "View")
        #else
            press(command("Close Split", afterTyping: "close sp", in: app))
        #endif
        expect(pages: 1, in: app, "one page in the window")
        expect(tabs, toCount: 2, "both tabs are kept")
        expect(tabs.element(boundBy: 0), toSay: "", "the first is of no split")
        expect(tabs.element(boundBy: 1), toSay: "", "nor is the second")
        expect(field, toShow: "http://127.0.0.1:\(site.port)/landed")
        XCTAssertFalse(found.exists, "the other page is out of sight")

        // Undone, the split is back: both pages, and nothing loaded for it.
        choose("Undo Close Split", for: tabs.element(boundBy: 0), in: app, menu: "Edit")
        expect(pages: 2, in: app, "two pages again")
        XCTAssertTrue(found.waitForExistence(timeout: 30), "the other page is shown again")
        expect(tabs.element(boundBy: 1), toSay: "In Split View", "its tab is of the split again")
        XCTAssertEqual(site.requests.count, loaded, "ending a split and bringing it back loaded nothing")

        // Closing a tab of the split ends it: the other is the one shown.
        press(app.windows.element(boundBy: 0).buttons.matching(identifier: "close-tab").element(boundBy: 0))
        expect(tabs, toCount: 1, "one tab is left")
        expect(pages: 1, in: app, "and its page alone")
        expect(field, toShow: "http://127.0.0.1:\(site.port)/find")
        XCTAssertTrue(found.exists, "the page that was beside the closed one")
        expect(tabs.element(boundBy: 0), toSay: "", "of no split")
    }
}
