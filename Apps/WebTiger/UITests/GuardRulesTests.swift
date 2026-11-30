// The page of your rules (079), in the app, in fake mode with no rules at the start, with the
// real core and the real engine: a rule a person writes and saves is in force from the next
// load, and the page says how many of their lines are; what is typed is kept as it was typed;
// and a rule that lets the thing by again is in force as soon. What a rule is, and how the
// core counts, are the core's suite's; what WebKit does with the list the adapter's. This is
// the app as it is put together, from the keys to the page.
import XCTest

@MainActor
final class GuardRulesTests: AppTestCase {
    /// How often the site was asked for a path.
    private func asked(_ path: String) -> Int {
        site.requests.count(where: { $0 == path })
    }

    /// Waits until the page's script has fetched its data `times` times: the last thing the
    /// page asks for, so that by then its picture, which stands before the script, would
    /// have been asked for; and a moment more.
    private func pageHasLoaded(times: Int, file: StaticString = #filePath, line: UInt = #line) {
        let deadline = Date().addingTimeInterval(30)
        while asked("/kinds/data") < times, Date() < deadline {
            RunLoop.current.run(until: Date().addingTimeInterval(0.1))
        }
        XCTAssertEqual(asked("/kinds/data"), times, "the page was loaded \(times) times", file: file, line: line)
        RunLoop.current.run(until: Date().addingTimeInterval(1))
    }

    /// A text's words: a Mac says them as its value, a phone as its label.
    private func words(of text: XCUIElement) -> String {
        text.label.isEmpty ? value(of: text) : text.label
    }

    /// Waits for a text of the page to say `words`.
    private func expect(_ text: XCUIElement, toSay words: String, file: StaticString = #filePath, line: UInt = #line) {
        let deadline = Date().addingTimeInterval(30)
        while self.words(of: text) != words, Date() < deadline {
            RunLoop.current.run(until: Date().addingTimeInterval(0.1))
        }
        XCTAssertEqual(self.words(of: text), words, file: file, line: line)
    }

    /// Waits until an element has gone.
    private func expectGone(_ element: XCUIElement, _ what: String, file: StaticString = #filePath, line: UInt = #line) {
        let deadline = Date().addingTimeInterval(30)
        while element.exists, Date() < deadline {
            RunLoop.current.run(until: Date().addingTimeInterval(0.1))
        }
        XCTAssertFalse(element.exists, what, file: file, line: line)
    }

    /// Puts the caret at the end of the rules and types: a press below the last line puts it
    /// there on either system.
    private func type(_ text: String, atTheEndOf field: XCUIElement) {
        let below = field.coordinate(withNormalizedOffset: CGVector(dx: 0.8, dy: 0.9))
        #if os(macOS)
            below.click()
        #else
            below.tap()
        #endif
        field.typeText(text)
    }

    /// From a page: the mark, "More", "Your Rules…".
    private func openRulesFromThePanel(in app: XCUIApplication) -> XCUIElement {
        press(app.buttons["guard-on"])
        XCTAssertTrue(app.buttons["guard-more"].waitForExistence(timeout: 30), "the panel is open")
        press(app.buttons["guard-more"])
        XCTAssertTrue(app.buttons["guard-rules"].waitForExistence(timeout: 30), "the way to the rules is behind More")
        press(app.buttons["guard-rules"])
        let field = app.textViews["rules-text"]
        XCTAssertTrue(field.waitForExistence(timeout: 30), "the page of rules is open")
        return field
    }

    func testARuleWrittenAndSavedIsInForceFromTheNextLoadAndOneThatLetsItByAsSoon() {
        // No rules at the start: the suite's page fetches one thing of each kind, its
        // picture among them.
        let app = launch(start: site.url("/kinds"))
        XCTAssertTrue(pageShows("Kinds", in: app), "the page itself is shown")
        pageHasLoaded(times: 1)
        XCTAssertEqual(asked("/kinds/picture"), 1, "with no rules, the picture is asked for")
        XCTAssertTrue(app.buttons["guard-on"].waitForExistence(timeout: 30))

        // The page of rules, from Guard's panel: empty, nothing to save, nothing said of any.
        let field = openRulesFromThePanel(in: app)
        XCTAssertEqual(value(of: field), "")
        let save = app.buttons["rules-save"]
        let done = app.buttons["rules-done"]
        XCTAssertFalse(save.isEnabled, "nothing to save")
        XCTAssertEqual(done.label, "Done")
        XCTAssertFalse(app.staticTexts["rules-in-force"].exists)
        audit(app, "the page of your rules, with none")

        // A comment with what a system would make prettier, a rule that names the page's
        // picture, and a line that would put a script in a page, which Guard cannot use.
        // (A line that hides part of a page was the example here until Guard took those,
        // 080: `GuardHidesTests` has one.)
        let typed = "! \"mine\" -- as typed\n/kinds/picture\nshop.example.org##+js(nowebrtc)\n"
        type(typed, atTheEndOf: field)
        XCTAssertEqual(value(of: field), typed, "kept as it was typed: nothing corrected, substituted or completed")
        XCTAssertTrue(save.isEnabled)
        XCTAssertEqual(done.label, "Cancel", "what is not saved would be thrown away")

        press(save)

        // Saved: the core says how many lines are in force and how many it cannot use.
        expect(app.staticTexts["rules-in-force"], toSay: "Rules in force: 1")
        expect(app.staticTexts["rules-unused"], toSay: "Lines that are not rules Guard can use: 1")
        XCTAssertFalse(save.isEnabled, "saved: nothing more to save")
        XCTAssertEqual(done.label, "Done")
        XCTAssertEqual(value(of: field), typed)
        audit(app, "the page of your rules, saved")
        // Saving loaded nothing again.
        XCTAssertEqual(asked("/kinds/data"), 1, "saving loads nothing again")

        // Done comes back to the panel it was opened from, and the panel is put away.
        press(done)
        expectGone(field, "the page of rules is put away")
        XCTAssertTrue(app.buttons["guard-done"].waitForExistence(timeout: 30), "back at the panel")
        press(app.buttons["guard-done"])
        expectGone(app.staticTexts["guard-says"], "the panel is put away")

        // The page loaded again: the picture the rule names is not asked for.
        press(app.buttons["reload"])
        pageHasLoaded(times: 2)
        XCTAssertEqual(asked("/kinds/picture"), 1, "the rule holds from the next load")

        // The rules are there as they were saved; a rule that lets the picture by is added.
        let again = openRulesFromThePanel(in: app)
        XCTAssertEqual(value(of: again), typed)
        expect(app.staticTexts["rules-in-force"], toSay: "Rules in force: 1")
        type("@@/kinds/picture\n", atTheEndOf: again)
        XCTAssertEqual(value(of: again), typed + "@@/kinds/picture\n")
        press(save)
        expect(app.staticTexts["rules-in-force"], toSay: "Rules in force: 2")
        press(done)
        expectGone(again, "the page of rules is put away")
        press(app.buttons["guard-done"])
        expectGone(app.staticTexts["guard-says"], "the panel is put away")

        press(app.buttons["reload"])
        pageHasLoaded(times: 3)
        XCTAssertEqual(asked("/kinds/picture"), 2, "let by again, from the next load")
    }

    /// The command bar's way: with no page open, and so no mark and no panel. What is typed
    /// and not saved is thrown away by "Cancel", and nothing was sent.
    func testThePageIsOpenedFromTheCommandBarWithNoPageOpenAndCancelThrowsAway() {
        let app = launch(start: nil)
        XCTAssertTrue(app.staticTexts["empty-tab"].waitForExistence(timeout: 30), "an empty tab")
        XCTAssertFalse(app.buttons["guard-on"].exists, "no page: no mark, and no panel to go through")
        let field = app.textFields["address-field"]
        openLocation(field, in: app)
        field.typeText("guard ru")
        let found = NSPredicate(format: "label CONTAINS %@ AND label CONTAINS %@", "Guard Rules", "Command")
        let row = app.buttons.matching(identifier: "suggestion").matching(found).firstMatch
        XCTAssertTrue(row.waitForExistence(timeout: 30), "the command is offered by its words")
        press(row)

        let rules = app.textViews["rules-text"]
        XCTAssertTrue(rules.waitForExistence(timeout: 30), "chosen, the page of rules opens")
        XCTAssertFalse(app.staticTexts["guard-says"].exists, "by itself: the panel is not under it")
        type("||ads.example.com^\n", atTheEndOf: rules)
        let done = app.buttons["rules-done"]
        XCTAssertEqual(done.label, "Cancel")
        press(done)
        expectGone(rules, "the page is put away")

        // Opened again: nothing was saved.
        openLocation(field, in: app)
        field.typeText("guard ru")
        XCTAssertTrue(row.waitForExistence(timeout: 30))
        press(row)
        XCTAssertTrue(rules.waitForExistence(timeout: 30))
        XCTAssertEqual(value(of: rules), "", "what was not saved is gone")
        XCTAssertFalse(app.staticTexts["rules-in-force"].exists)
        press(app.buttons["rules-done"])
        expectGone(rules, "the page is put away")
    }
}
