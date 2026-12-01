// Link rules (087) in the app, in fake mode, with the real core and the real engine. A rule
// is made on the page of rules, for a Space; and an address that comes as one from another
// app does (fake mode has the core open one by itself, 063) opens in that Space, which the
// window then shows. The page says the rule as a sentence, refuses the same rule twice in
// words, adds one with the other way of looking and another Space chosen, and takes each away.
import XCTest

@MainActor
final class LinkRulesTests: AppTestCase {
    /// How long after its start the core opens the address, in seconds: long enough for the
    /// Space and the rule to be made first, on a slow simulator too.
    private let comesAfter = 75

    /// Whether the chip comes to say the window shows the Space of this name, within a time.
    private func chipSays(_ name: String, in app: XCUIApplication, within seconds: TimeInterval = 30) -> Bool {
        let chip = app.buttons["space-chip"]
        let says = NSPredicate(format: "label == %@", "Space: \(name)")
        return XCTWaiter().wait(for: [XCTNSPredicateExpectation(predicate: says, object: chip)], timeout: seconds) == .completed
    }

    /// What an element says: its label, or on a Mac, where text says it there, its value.
    private func said(_ element: XCUIElement) -> String {
        element.label.isEmpty ? value(of: element) : element.label
    }

    /// Waits for a text of the page, by its name, and gives what it says.
    private func text(_ identifier: String, in app: XCUIApplication, line: UInt = #line) -> String {
        let found = app.staticTexts[identifier].firstMatch
        XCTAssertTrue(found.waitForExistence(timeout: 30), "the page has \(identifier)", line: line)
        return said(found)
    }

    /// Makes a Space with logins of its own, from the list of Spaces: the window shows it.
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

    /// Opens the page of link rules by its command, found by its words.
    private func openLinkRules(in app: XCUIApplication, line: UInt = #line) {
        let field = app.textFields["address-field"]
        openLocation(field, in: app)
        field.typeText("link rules")
        let found = NSPredicate(format: "label CONTAINS %@ AND label CONTAINS %@", "Link Rules", "Command")
        let row = app.buttons.matching(identifier: "suggestion").matching(found).firstMatch
        XCTAssertTrue(row.waitForExistence(timeout: 30), "\"link rules\" offers the command", line: line)
        press(row)
        XCTAssertTrue(app.buttons["links-done"].waitForExistence(timeout: 30), "the page of link rules", line: line)
    }

    /// Types what a rule is to look for, and presses "Add Rule".
    private func addRule(_ pattern: String, in app: XCUIApplication) {
        let field = app.textFields["links-pattern"]
        press(field)
        field.typeText(pattern)
        XCTAssertTrue(app.buttons["links-add"].isEnabled, "with something typed a rule can be added")
        press(app.buttons["links-add"])
    }

    func testARuleIsMadeAndALinkFromAnotherAppOpensInItsSpace() {
        let app = launch(start: site.url("/"), open: [site.url("/landed")], openEvery: comesAfter)
        XCTAssertTrue(pageShows("Home", in: app), "the page loaded")

        // A Space, which the window shows; and on the page of rules, a rule for it: the
        // Space the window shows is the one a new rule names.
        makeSpace("Work", in: app)
        openLinkRules(in: app)
        XCTAssertEqual(text("links-none", in: app), "No rules yet.")
        XCTAssertFalse(app.buttons["links-add"].isEnabled, "with nothing typed there is nothing to add")
        addRule("/landed", in: app)
        XCTAssertEqual(text("link-rule", in: app), "Addresses that contain “/landed” open in Work")
        XCTAssertFalse(app.staticTexts["links-none"].exists)
        press(app.buttons["links-done"])
        XCTAssertTrue(app.buttons["links-done"].waitForNonExistence(timeout: 30), "the page is put away")

        // The window is shown the first Space again, where its page is.
        press(app.buttons["space-chip"])
        XCTAssertTrue(app.buttons["space-1"].waitForExistence(timeout: 30), "the list of Spaces")
        press(app.buttons["space-1"])
        XCTAssertTrue(chipSays("Home", in: app), "the first Space again")
        XCTAssertEqual(site.requests.count(where: { $0 == "/landed" }), 0, "the address has not come yet")

        // The address comes, as a link pressed in another app does. Its rule names Work:
        // the window shows Work, with the page in front.
        XCTAssertTrue(chipSays("Work", in: app, within: TimeInterval(comesAfter + 30)), "the window shows the rule's Space")
        XCTAssertTrue(pageShows("Landed", in: app), "the link's page")
        XCTAssertEqual(site.requests.count(where: { $0 == "/landed" }), 1)

        // The page of rules again: the rule is there; the same rule is not added twice, and
        // the page says why in words; taken away, there are none.
        openLinkRules(in: app)
        XCTAssertEqual(text("link-rule", in: app), "Addresses that contain “/landed” open in Work")
        addRule("/landed", in: app)
        XCTAssertEqual(text("links-refusal", in: app), "There is such a rule already.")
        audit(app, "the page of link rules, with a rule and a refusal")
        // What was typed is still in the field. With the other way of looking and the other
        // Space chosen it is another rule, and is added after the first.
        press(app.buttons["links-how-is"])
        press(app.buttons["links-space-1"])
        press(app.buttons["links-add"])
        let rules = app.staticTexts.matching(identifier: "link-rule")
        expect(rules, toCount: 2, "the two rules")
        XCTAssertEqual(said(rules.element(boundBy: 1)), "The address “/landed” opens in Home")
        XCTAssertFalse(app.staticTexts["links-refusal"].exists, "why the last was not taken is said no more")
        // Each is taken away, the first first; and then there are none.
        press(app.buttons.matching(identifier: "link-remove").firstMatch)
        expect(rules, toCount: 1, "one rule left")
        XCTAssertEqual(said(rules.firstMatch), "The address “/landed” opens in Home")
        press(app.buttons.matching(identifier: "link-remove").firstMatch)
        XCTAssertEqual(text("links-none", in: app), "No rules yet.")
        press(app.buttons["links-done"])
        XCTAssertTrue(app.buttons["links-done"].waitForNonExistence(timeout: 30), "the page is put away")
    }
}
