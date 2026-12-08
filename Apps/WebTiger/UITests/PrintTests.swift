// Printing a page and saving it as a PDF (105) in the app, in fake mode, with the real core and
// the real engine. Both are commands of the command bar, on every system: Save as PDF puts the
// page in Downloads under its title, a download like any other, and Print shows nothing of the
// system's in fake mode, where the core is told at once that the panel was closed. On a Mac they
// are at the foot of the File menu too, where they can be chosen for a page and are grey for an
// empty tab. Only the app's own menus are asked about.
import XCTest

@MainActor
final class PrintTests: AppTestCase {
    /// Types in the address field and waits for the command bar's row with these words.
    private func command(_ words: String, afterTyping text: String, in app: XCUIApplication, line: UInt = #line) -> XCUIElement {
        let field = app.textFields["address-field"]
        openLocation(field, in: app)
        field.typeText(text)
        let found = NSPredicate(format: "label CONTAINS %@ AND label CONTAINS %@", words, "Command")
        let row = app.buttons.matching(identifier: "suggestion").matching(found).firstMatch
        XCTAssertTrue(row.waitForExistence(timeout: 30), "\"\(text)\" offers \(words)", line: line)
        return row
    }

    /// Opens Downloads, beside History, and says what its one row says once the download in it
    /// has finished; then closes it. (A finished one is not opened here: that would start
    /// another app.)
    private func theFinishedDownload(in app: XCUIApplication, line: UInt = #line) -> String {
        press(app.buttons["history"])
        let downloads = app.buttons["library-downloads"]
        XCTAssertTrue(downloads.waitForExistence(timeout: 30), "the sheet opened, with its switch", line: line)
        press(downloads)
        let rows = app.descendants(matching: .any).matching(identifier: "download-entry")
        XCTAssertTrue(rows.firstMatch.waitForExistence(timeout: 60), "the PDF is listed", line: line)
        XCTAssertTrue(app.buttons["download-open"].waitForExistence(timeout: 60), "and it finished: it can be opened", line: line)
        XCTAssertFalse(app.buttons["download-stop"].exists, "nothing is still coming", line: line)
        XCTAssertEqual(rows.count, 1, line: line)
        // A row's words are its value on a Mac, and its label on an iPhone.
        let row = rows.firstMatch
        let said = row.label.isEmpty ? value(of: row) : row.label
        audit(app, "the Downloads list with a PDF")
        press(app.buttons["downloads-done"])
        return said
    }

    func testSaveAsPDFAndPrintAreCommandsOfTheBarForAPage() {
        let app = launch(start: site.url("/long"))
        XCTAssertTrue(pageShows("A long page", in: app), "the window's page loaded")

        press(command("Save as PDF", afterTyping: "pdf", in: app))
        let said = theFinishedDownload(in: app)
        XCTAssertTrue(said.hasPrefix("A long page.pdf"), "the row says \(said)")
        XCTAssertTrue(pageShows("A long page", in: app), "and the page is still the page")

        // Print: in fake mode nothing of the system's is shown, and the page is still the page.
        press(command("Print…", afterTyping: "print", in: app))
        XCTAssertTrue(pageShows("A long page", in: app))
        #if os(macOS)
            XCTAssertEqual(app.sheets.count, 0, "no panel came down over the window")
        #endif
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

        /// Chooses an item of the File menu.
        private func choose(_ words: String, of app: XCUIApplication, line: UInt = #line) {
            let title = app.menuBars.menuBarItems["File"]
            title.click()
            let found = title.menuItems[words]
            XCTAssertTrue(found.waitForExistence(timeout: 30), "File has \(words)", line: line)
            XCTAssertTrue(found.isEnabled, "\(words) can be chosen", line: line)
            found.click()
        }

        func testSaveAsPDFInTheFileMenuPutsThePageInDownloadsUnderItsTitle() {
            let app = launch(start: site.url("/long"))
            XCTAssertTrue(pageShows("A long page", in: app), "the window's page loaded")
            choose("Save as PDF", of: app)
            let said = theFinishedDownload(in: app)
            XCTAssertTrue(said.hasPrefix("A long page.pdf"), "the row says \(said)")
            XCTAssertTrue(pageShows("A long page", in: app), "and the page is still the page")
        }

        func testPrintShowsNothingInFakeModeAndBothAreGreyForAnEmptyTab() {
            let app = launch(start: site.url("/landed"))
            XCTAssertTrue(pageShows("Landed", in: app), "the window's page loaded")
            XCTAssertTrue(canChoose("Save as PDF", of: app))

            // ⌘P: in fake mode nothing of the system's is shown, and the core is told at once
            // that the panel was closed. The window may print again.
            app.typeKey("p", modifierFlags: .command)
            awaitChoosable("Print…", true, of: app, "the print ended: Print… can be chosen again")
            XCTAssertEqual(app.sheets.count, 0, "no panel came down over the window")
            XCTAssertTrue(pageShows("Landed", in: app))

            // A new tab has no page: there is nothing to print or to save.
            app.typeKey("t", modifierFlags: .command)
            XCTAssertTrue(app.staticTexts["empty-tab"].waitForExistence(timeout: 30))
            awaitChoosable("Print…", false, of: app, "an empty tab has nothing to print")
            XCTAssertFalse(canChoose("Save as PDF", of: app))
        }
    #endif
}
