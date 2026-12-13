// Picture in picture (111), in the app, in fake mode: the real core and the real engine, with the
// adapter's stand-in for the system's window, which no test puts on the screen. A page of the
// suite's own plays a film and a sound (silence, as a sound file) when its button is pressed.
// Another tab in front puts its film there, and its tab says so in the row; in front again, the
// film comes back. The command bar puts it there and brings it back too, on every device.
import XCTest

@MainActor
final class PictureInPictureTests: AppTestCase {
    /// Sends the tab in front to a page of the test's site.
    private func go(to path: String, titled title: String, in app: XCUIApplication) {
        let field = app.textFields["address-field"]
        openLocation(field, in: app)
        field.typeText("127.0.0.1:\(site.port)\(path)\n")
        XCTAssertTrue(pageShows(title, in: app), "the page at \(path) loaded")
    }

    /// The command bar's rows whose words have these in them.
    private func rows(_ words: String, in app: XCUIApplication) -> XCUIElementQuery {
        let found = NSPredicate(format: "label CONTAINS %@", words)
        return app.buttons.matching(identifier: "suggestion").matching(found)
    }

    /// Types in the address field, in the place of what it shows, and waits for the command
    /// bar's row of a command by its words. Nothing typed here is sent anywhere.
    private func command(_ words: String, afterTyping text: String, in app: XCUIApplication, line: UInt = #line) -> XCUIElement {
        let field = app.textFields["address-field"]
        openLocation(field, in: app)
        field.typeText(text)
        let row = rows(words, in: app).matching(NSPredicate(format: "label CONTAINS %@", "Command")).firstMatch
        XCTAssertTrue(row.waitForExistence(timeout: 30), "\"\(text)\" offers \(words)", line: line)
        return row
    }

    /// The app on the page whose film plays, heard, once its button is pressed; and its tab.
    private func playing() -> (XCUIApplication, XCUIElement) {
        let app = launch(start: site.url("/film-heard"))
        XCTAssertTrue(pageShows("Ready", in: app), "the page loaded")
        let play = app.webViews.buttons["play"]
        XCTAssertTrue(play.waitForExistence(timeout: 30), "the page has its button")
        press(play)
        XCTAssertTrue(pageShows("Playing", in: app), "the page plays its film, heard")
        let tab = app.windows.element(boundBy: 0).buttons.matching(identifier: "tab").element(boundBy: 0)
        expect(tab, toSay: "Playing sound", "a tab whose page plays says so")
        return (app, tab)
    }

    func testAFilmGoesThereAsItsTabIsLeftAndComesBackAsItIsShownAgain() {
        let (app, first) = playing()
        press(app.buttons["new-tab"])
        XCTAssertTrue(app.staticTexts["empty-tab"].waitForExistence(timeout: 30), "an empty tab")
        expect(first, toSay: "In picture in picture", "its film went there as the tab was left")
        // Audited here, with a page in front that has nothing of its own: Apple's audit looks at
        // the page too.
        go(to: "/landed", titled: "Landed", in: app)
        expect(first, toSay: "In picture in picture", "and it is there still")
        audit(app, "a tab whose film is in picture in picture, behind another")
        press(first)
        XCTAssertTrue(pageShows("Playing", in: app), "the tab in front again")
        expect(first, toSay: "Playing sound", "its film came back as the tab was shown again")
    }

    func testTheCommandBarPutsTheFilmThereAndBringsItBack() {
        let (app, first) = playing()
        let there = command("Picture in Picture", afterTyping: "picture", in: app)
        XCTAssertFalse(rows("Leave Picture in Picture", in: app).firstMatch.exists, "nothing is there yet")
        press(there)
        expect(first, toSay: "In picture in picture", "the command put it there")
        let back = command("Leave Picture in Picture", afterTyping: "picture", in: app)
        press(back)
        expect(first, toSay: "Playing sound", "and brought it back")
    }
}
