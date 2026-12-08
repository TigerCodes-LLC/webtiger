// Sharing a page (106) in the app, in fake mode, with the real core and the real engine. Share… is
// a command of the command bar for a page, on every system, and not for an empty tab; on a Mac it
// is in the File menu too, above Save as PDF, where it can be chosen for a page and is grey for an
// empty tab. In fake mode nothing of the system's is shown and no other app is started: what would
// have been shared goes to a clipboard of the app's own, which is not another process's to read.
// That it is the page's address without what follows a click is the core's test; that the window
// hands over what the core said, the package's. Only the app's own menus are asked about.
import XCTest

@MainActor
final class ShareTests: AppTestCase {
    /// Types in the address field: the rows of the list under it.
    private func rows(afterTyping text: String, in app: XCUIApplication) -> XCUIElementQuery {
        let field = app.textFields["address-field"]
        openLocation(field, in: app)
        field.typeText(text)
        return app.buttons.matching(identifier: "suggestion")
    }

    /// The row of the command Share…, which may not be there.
    private func share(in rows: XCUIElementQuery) -> XCUIElement {
        rows.matching(NSPredicate(format: "label CONTAINS %@ AND label CONTAINS %@", "Share…", "Command")).firstMatch
    }

    /// How many tabs the window says it has: by the button of the tabs where they are behind
    /// one (an iPhone's), and otherwise by its tabs.
    private func tabsSaid(in app: XCUIApplication) -> String {
        let switcher = app.buttons["switcher"]
        if switcher.exists {
            return switcher.label
        }
        return "Tabs: \(app.windows.element(boundBy: 0).buttons.matching(identifier: "tab").count)"
    }

    func testShareIsACommandOfTheBarForAPageAndShowsNothingInFakeMode() {
        let app = launch(start: site.url("/to-share?utm_source=news&id=7"))
        XCTAssertTrue(pageShows("A page to share", in: app), "the window's page loaded")

        let offered = share(in: rows(afterTyping: "share", in: app))
        XCTAssertTrue(offered.waitForExistence(timeout: 30), "\"share\" offers Share…")
        press(offered)
        XCTAssertTrue(pageShows("A page to share", in: app), "the page is still the page")
        XCTAssertEqual(tabsSaid(in: app), "Tabs: 1", "no tab opened")
        #if os(macOS)
            XCTAssertEqual(app.sheets.count, 0, "nothing came down over the window")
        #endif

        // A new tab has no page: there is nothing to share.
        press(app.buttons["new-tab"])
        XCTAssertTrue(app.staticTexts["empty-tab"].waitForExistence(timeout: 30))
        // The list is the one for what was typed once it offers the page visited before, whose
        // title has the same word in it.
        let listed = rows(afterTyping: "share", in: app)
        let visited = listed.matching(NSPredicate(format: "label CONTAINS %@", "A page to share")).firstMatch
        XCTAssertTrue(visited.waitForExistence(timeout: 30), "\"share\" offers the page visited before")
        XCTAssertFalse(share(in: listed).exists, "an empty tab has nothing to share")
    }

    #if os(macOS)
        /// Whether an item of the File menu can be chosen now. The menu is closed again.
        private func canChoose(_ words: String, of app: XCUIApplication) -> Bool {
            let title = app.menuBars.menuBarItems["File"]
            title.click()
            let found = title.menuItems[words]
            XCTAssertTrue(found.waitForExistence(timeout: 30), "File has \(words)")
            let enabled = found.isEnabled
            app.typeKey(.escape, modifierFlags: [])
            return enabled
        }

        /// Waits until an item of the File menu can be chosen, or not, as it is to be.
        private func awaitChoosable(_ words: String, _ choosable: Bool, of app: XCUIApplication, _ what: String, line: UInt = #line) {
            let deadline = Date().addingTimeInterval(30)
            var now = canChoose(words, of: app)
            while now != choosable, Date() < deadline {
                usleep(300_000)
                now = canChoose(words, of: app)
            }
            XCTAssertEqual(now, choosable, what, line: line)
        }

        func testShareInTheFileMenuIsThereForAPageAndGreyForAnEmptyTab() {
            let app = launch(start: site.url("/to-share"))
            XCTAssertTrue(pageShows("A page to share", in: app), "the window's page loaded")
            awaitChoosable("Share…", true, of: app, "a page may be shared")

            // Chosen: in fake mode nothing of the system's is shown.
            let title = app.menuBars.menuBarItems["File"]
            title.click()
            title.menuItems["Share…"].click()
            XCTAssertTrue(pageShows("A page to share", in: app), "the page is still the page")
            XCTAssertEqual(app.sheets.count, 0, "nothing came down over the window")

            press(app.buttons["new-tab"])
            XCTAssertTrue(app.staticTexts["empty-tab"].waitForExistence(timeout: 30))
            awaitChoosable("Share…", false, of: app, "an empty tab has nothing to share")
            XCTAssertFalse(canChoose("Save as PDF", of: app), "as it has nothing to print")
        }
    #endif
}
