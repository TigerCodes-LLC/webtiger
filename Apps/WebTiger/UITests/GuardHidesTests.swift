// What a rule hides (080), in the app, in fake mode with no rules at the start, with the real
// core and the real engine: a rule that names a box of the page, written on the page of rules
// and saved, is counted as in force; the page that is open is as it was; loaded again, the
// box is not drawn, and the rest of the page is; and Guard turned off for the site shows the
// box again in the one load the switch brings. What a rule that hides is, is the core's
// suite's; what WebKit does with one, the adapter's. This is the app as it is put together,
// and what is looked at is the page itself: what a person would find there.
import XCTest

@MainActor
final class GuardHidesTests: AppTestCase {
    /// How often the site was asked for a path.
    private func asked(_ path: String) -> Int {
        site.requests.count(where: { $0 == path })
    }

    /// A piece of the page's own text, by its words: there where it is drawn, and not where
    /// a rule hides it. (A Mac says a page's words as a value, a phone as a label.)
    private func drawn(_ words: String, in app: XCUIApplication) -> XCUIElement {
        app.webViews.staticTexts.matching(NSPredicate(format: "label == %@ OR value == %@", words, words)).firstMatch
    }

    /// A text's words: a Mac says them as its value, a phone as its label.
    private func words(of text: XCUIElement) -> String {
        text.label.isEmpty ? value(of: text) : text.label
    }

    /// Waits for a text of the app's to say `words`.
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

    /// Waits until the page with a box in it has been asked for `times` times and is drawn
    /// with its box as `boxIsDrawn` says, and looks again a moment later: by then it is the
    /// page of that load that is looked at, and not the one before it on its way out. The
    /// paragraph, which no rule of this test names, is drawn every time.
    private func page(
        loaded times: Int, boxIsDrawn: Bool, in app: XCUIApplication, _ what: String,
        file: StaticString = #filePath, line: UInt = #line
    ) {
        let box = drawn("A box", in: app)
        let kept = drawn("Kept", in: app)
        let deadline = Date().addingTimeInterval(30)
        while asked("/boxed") < times || box.exists != boxIsDrawn || !kept.exists, Date() < deadline {
            RunLoop.current.run(until: Date().addingTimeInterval(0.1))
        }
        RunLoop.current.run(until: Date().addingTimeInterval(1))
        XCTAssertEqual(asked("/boxed"), times, "the page was loaded \(times) times", file: file, line: line)
        XCTAssertEqual(box.exists, boxIsDrawn, what, file: file, line: line)
        XCTAssertTrue(kept.exists, "what no rule names is drawn", file: file, line: line)
        #if os(macOS)
            // The window takes the page's title, in which the page says how its box was
            // drawn: as its first script found it, and once it had loaded.
            let says = boxIsDrawn ? "box block then block, kept block" : "box none then none, kept block"
            XCTAssertTrue(app.windows[says].waitForExistence(timeout: 30), "the page says: \(says)", file: file, line: line)
        #endif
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

    func testARuleThatHidesIsInForceFromTheNextLoadAndGuardOffForTheSiteShowsThePageAsItWasWritten() {
        // No rules at the start: the suite's page has a box in it, and a paragraph.
        let app = launch(start: site.url("/boxed"))
        page(loaded: 1, boxIsDrawn: true, in: app, "with no rules, the box is drawn")
        let mark = app.buttons["guard-on"]
        XCTAssertTrue(mark.waitForExistence(timeout: 30))

        // The page of rules, from Guard's panel: a rule that names the box, on every site.
        press(mark)
        XCTAssertTrue(app.buttons["guard-more"].waitForExistence(timeout: 30), "the panel is open")
        press(app.buttons["guard-more"])
        XCTAssertTrue(app.buttons["guard-rules"].waitForExistence(timeout: 30), "the way to the rules is behind More")
        press(app.buttons["guard-rules"])
        let field = app.textViews["rules-text"]
        XCTAssertTrue(field.waitForExistence(timeout: 30), "the page of rules is open")
        type("##.box\n", atTheEndOf: field)
        XCTAssertEqual(value(of: field), "##.box\n")
        press(app.buttons["rules-save"])

        // Saved: a line that hides is a rule in force, and none is a line Guard cannot use.
        expect(app.staticTexts["rules-in-force"], toSay: "Rules in force: 1")
        XCTAssertFalse(app.staticTexts["rules-unused"].exists, "a line that hides is a rule Guard can use")
        press(app.buttons["rules-done"])
        expectGone(field, "the page of rules is put away")
        let says = app.staticTexts["guard-says"]
        XCTAssertTrue(app.buttons["guard-done"].waitForExistence(timeout: 30), "back at the panel")
        press(app.buttons["guard-done"])
        expectGone(says, "the panel is put away")

        // The page that is open is not reached into: nothing was loaded again, and its box
        // is drawn still.
        page(loaded: 1, boxIsDrawn: true, in: app, "a page that is open is as it was")

        // Loaded again: the box is not drawn, and the paragraph is.
        press(app.buttons["reload"])
        page(loaded: 2, boxIsDrawn: false, in: app, "the rule hides the box from the next load")

        // Guard off for the site, by one press in the panel: the one load the switch brings
        // is the page as it was written.
        press(mark)
        let one = app.buttons["guard-site"]
        XCTAssertTrue(one.waitForExistence(timeout: 30), "the panel is open")
        XCTAssertEqual(one.label, "Turn Off for This Site")
        press(one)
        expect(says, toSay: "Guard is off for 127.0.0.1 because you turned it off for this site.")
        press(app.buttons["guard-done"])
        expectGone(says, "the panel is put away")
        page(loaded: 3, boxIsDrawn: true, in: app, "with Guard off for the site, the box is drawn")

        // And on again, by the way back: hidden from the one load that brings.
        let struck = app.buttons["guard-off"]
        XCTAssertTrue(struck.waitForExistence(timeout: 30), "the mark says Guard is off")
        press(struck)
        let follow = app.buttons["guard-site-follow"]
        XCTAssertTrue(follow.waitForExistence(timeout: 30), "the way back is offered")
        press(follow)
        expect(says, toSay: "Guard is on for 127.0.0.1.")
        press(app.buttons["guard-done"])
        expectGone(says, "the panel is put away")
        page(loaded: 4, boxIsDrawn: false, in: app, "under the rule again, the box is hidden")
    }
}
