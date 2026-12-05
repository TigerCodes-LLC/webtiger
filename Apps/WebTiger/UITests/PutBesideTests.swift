// A tab dragged to a side of the window (095) in the app, in fake mode, with the real core and
// the real engine. Let go in the middle of the page, a tab does nothing; let go along the page's
// right side, it is shown beside the page, on its right, and is the one in use; another let go
// along the left side of the two is the first of three. Undone, the last one put beside leaves
// the split. Nothing is loaded for any of it.
//
// On a Mac, where a tab is dragged with the pointer. On a touch screen nothing is dragged yet
// (045 §9).
import XCTest

#if os(macOS)
    @MainActor
    final class PutBesideTests: AppTestCase {
        /// Picks a tab up and lets it go at a point: slowly, and held a moment where it is let
        /// go, as a hand does it, so that the place it is over has been told where it is.
        private func drag(_ tab: XCUIElement, to point: XCUICoordinate) {
            tab.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
                .click(forDuration: 0.5, thenDragTo: point, withVelocity: .slow, thenHoldForDuration: 0.5)
        }

        /// A point of the first page in the window, by how far across it is, at half its height.
        private func point(_ across: CGFloat, in app: XCUIApplication) -> XCUICoordinate {
            app.webViews.element(boundBy: 0).coordinate(withNormalizedOffset: CGVector(dx: across, dy: 0.5))
        }

        /// The address field's words for a page of the test site: a site's own first page
        /// with nothing after its name.
        private func shown(_ path: String) -> String {
            "http://127.0.0.1:\(site.port)\(path == "/" ? "" : path)"
        }

        /// Opens a tab after the others, and loads a page of the test site in it.
        private func openTab(_ path: String, in app: XCUIApplication) {
            press(app.buttons["new-tab"])
            XCTAssertTrue(app.staticTexts["empty-tab"].waitForExistence(timeout: 30), "an empty tab")
            let field = app.textFields["address-field"]
            openLocation(field, in: app)
            field.typeText(site.url(path) + "\n")
            expect(field, toShow: shown(path))
        }

        func testATabLetGoAlongASideOfThePageIsShownBesideItThereAndInUse() {
            let app = launch(start: site.url("/links"))
            let link = app.webViews.links["a link in words"]
            XCTAssertTrue(link.waitForExistence(timeout: 30), "the first tab's page loaded")
            openTab("/", in: app)
            let next = app.webViews.links["next"]
            XCTAssertTrue(next.waitForExistence(timeout: 30), "the second tab's page loaded")
            openTab("/find", in: app)
            let has = NSPredicate(format: "label CONTAINS %@ OR value CONTAINS %@", "haystack", "haystack")
            let haystack = app.webViews.staticTexts.matching(has).firstMatch
            XCTAssertTrue(haystack.waitForExistence(timeout: 30), "the third tab's page loaded")
            let field = app.textFields["address-field"]
            let tabs = app.windows.element(boundBy: 0).buttons.matching(identifier: "tab")
            expect(tabs, toCount: 3, "three tabs")
            expect(app.webViews, toCount: 1, "one page in the window")
            let asked = site.requests.count

            // Let go in the middle of the page: nothing. A tab moved along the row that strays
            // onto the page is not made a split by it (095 D1).
            drag(tabs.element(boundBy: 0), to: point(0.5, in: app))
            usleep(1_000_000)
            expect(app.webViews, toCount: 1, "still one page")
            expect(tabs.element(boundBy: 0), toSay: "", "the tab let go in the middle is of no split")
            expect(field, toShow: shown("/find"))

            // Let go along the page's right side: the two side by side, the one let go on the
            // right, and the one in use (the address field is its own).
            drag(tabs.element(boundBy: 0), to: point(0.9, in: app))
            expect(app.webViews, toCount: 2, "two pages in the window")
            expect(field, toShow: shown("/links"))
            expect(tabs.element(boundBy: 0), toSay: "In Split View", "the tab let go is of the split")
            expect(tabs.element(boundBy: 2), toSay: "In Split View", "and so is the tab that was in front")
            XCTAssertTrue(link.waitForExistence(timeout: 30), "the page let go is shown")
            XCTAssertLessThan(haystack.frame.maxX, link.frame.minX, "the page that was in front first, the one let go on its right")

            // Another let go along the left side of the two: the first of three, and in use.
            drag(tabs.element(boundBy: 1), to: point(0.2, in: app))
            expect(app.webViews, toCount: 3, "three pages in the window")
            expect(field, toShow: shown("/"))
            expect(tabs.element(boundBy: 1), toSay: "In Split View", "the tab let go is of the split")
            XCTAssertTrue(next.waitForExistence(timeout: 30), "the page let go is shown")
            XCTAssertLessThan(next.frame.maxX, haystack.frame.minX, "the one let go first")
            XCTAssertLessThan(haystack.frame.maxX, link.frame.minX, "the two there were as they were")

            // Undone, the last one put beside leaves the split: it is in front still, by itself,
            // and the two before it are a split still.
            choose("Undo Split View", for: tabs.element(boundBy: 1), in: app, menu: "Edit")
            expect(app.webViews, toCount: 1, "the tab in front, by itself")
            expect(tabs.element(boundBy: 1), toSay: "", "of no split")
            expect(field, toShow: shown("/"))
            expect(tabs.element(boundBy: 0), toSay: "In Split View", "the two there were are a split still")
            expect(tabs.element(boundBy: 2), toSay: "In Split View", "both of them")
            XCTAssertEqual(site.requests.count, asked, "none of it loaded anything")
        }
    }
#endif
