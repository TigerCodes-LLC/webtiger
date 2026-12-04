// The Spaces in another order (091) in the app, in fake mode, with the real core and the real
// engine: the page that edits the Space the window shows says the Space's place in the list and
// has two presses that move it; each is grey where the Space has nowhere to go; a press moves
// it a place, the page says so, and the list of Spaces has the new order. Nothing is loaded for
// any of it, and the window shows the Space it showed.
import XCTest

@MainActor
final class SpaceOrderTests: AppTestCase {
    /// What the chip says: "Space: " and the name of the Space the window shows.
    private func chipSays(_ name: String, in app: XCUIApplication) -> Bool {
        let chip = app.buttons["space-chip"]
        let says = NSPredicate(format: "label == %@", "Space: \(name)")
        return XCTWaiter().wait(for: [XCTNSPredicateExpectation(predicate: says, object: chip)], timeout: 30) == .completed
    }

    /// Makes a Space with logins of its own from the list of Spaces; the window then shows it.
    private func makeSpace(_ name: String, in app: XCUIApplication) {
        press(app.buttons["space-chip"])
        XCTAssertTrue(app.buttons["spaces-new"].waitForExistence(timeout: 30), "the list of Spaces")
        press(app.buttons["spaces-new"])
        let field = app.textFields["space-name"]
        XCTAssertTrue(field.waitForExistence(timeout: 30), "the page that makes a Space")
        press(field)
        field.typeText(name)
        press(app.buttons["space-make"])
        XCTAssertTrue(chipSays(name, in: app), "the window shows the Space that was made")
    }

    /// The words of a text: a Mac says them as its value, a phone as its label.
    private func said(by text: XCUIElement) -> String {
        text.label.isEmpty ? value(of: text) : text.label
    }

    /// Waits for the page to say the Space's place in these words.
    private func expect(_ place: XCUIElement, toSay words: String, line: UInt = #line) {
        let deadline = Date().addingTimeInterval(30)
        while said(by: place) != words, Date() < deadline {
            RunLoop.current.run(until: Date().addingTimeInterval(0.1))
        }
        XCTAssertEqual(said(by: place), words, line: line)
    }

    /// The Spaces of the list by their numbers, from the top of the list down.
    private func order(in app: XCUIApplication) -> [Int] {
        [1, 2, 3]
            .filter { app.buttons["space-\($0)"].exists }
            .sorted { app.buttons["space-\($0)"].frame.minY < app.buttons["space-\($1)"].frame.minY }
    }

    func testASpaceIsMovedUpAndDownTheListFromThePageThatEditsIt() {
        let app = launch(start: site.url("/landed"))
        XCTAssertTrue(pageShows("Landed", in: app), "the first Space's page loaded")
        makeSpace("Work", in: app)
        makeSpace("Play", in: app)
        let asked = site.requests.count

        // The list has them as they were made; and the page that edits the one the window
        // shows says it is the last, which has nowhere down to go.
        press(app.buttons["space-chip"])
        XCTAssertTrue(app.buttons["space-3"].waitForExistence(timeout: 30), "the list of Spaces")
        XCTAssertEqual(order(in: app), [1, 2, 3])
        press(app.buttons["spaces-rename"])
        let place = app.staticTexts["space-order-place"]
        XCTAssertTrue(place.waitForExistence(timeout: 30), "the page that edits a Space says its place")
        expect(place, toSay: "Place in the list: 3 of 3")
        let up = app.buttons["space-order-up"]
        let down = app.buttons["space-order-down"]
        XCTAssertEqual(up.label, "Move Up")
        XCTAssertEqual(down.label, "Move Down")
        XCTAssertTrue(up.isEnabled)
        XCTAssertFalse(down.isEnabled, "the last has nowhere down to go")
        audit(app, "editing a Space, with its place in the list")

        // Up a place, and another: the page stays, and says where the Space now is; the
        // first has nowhere up to go.
        press(up)
        expect(place, toSay: "Place in the list: 2 of 3")
        XCTAssertTrue(up.isEnabled)
        XCTAssertTrue(down.isEnabled)
        press(up)
        expect(place, toSay: "Place in the list: 1 of 3")
        XCTAssertFalse(up.isEnabled, "the first has nowhere up to go")
        // And down one.
        press(down)
        expect(place, toSay: "Place in the list: 2 of 3")

        // The list has the new order; the window shows the Space it showed, and nothing was
        // loaded for any of it.
        press(app.buttons["space-back"])
        XCTAssertTrue(app.buttons["spaces-done"].waitForExistence(timeout: 30), "the list again")
        XCTAssertEqual(order(in: app), [1, 3, 2], "Play is before Work now")
        press(app.buttons["spaces-done"])
        XCTAssertTrue(chipSays("Play", in: app), "the window shows the Space it showed")
        XCTAssertEqual(site.requests.count, asked, "moving a Space in the list loads nothing")
    }
}
