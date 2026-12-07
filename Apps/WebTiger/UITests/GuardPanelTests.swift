// Guard's mark and its panel (078), in the app, in fake mode with a rule of the suite's own,
// with the real core and the real engine: the mark says Guard is on for the page; one press
// in the panel turns it off for the site, the page loads again, and what the rule named is
// asked for; the mark says off; and the way back puts the site under the rule again. What
// each switch means is the core's suite's, and what WebKit does with a rule list the
// adapter's; this is the app as it is put together, from the press to the page.
import XCTest

@MainActor
final class GuardPanelTests: AppTestCase {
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

    /// Waits for the panel's sentence to say `words`.
    private func expect(_ text: XCUIElement, toSay words: String, file: StaticString = #filePath, line: UInt = #line) {
        let deadline = Date().addingTimeInterval(30)
        while self.words(of: text) != words, Date() < deadline {
            RunLoop.current.run(until: Date().addingTimeInterval(0.1))
        }
        XCTAssertEqual(self.words(of: text), words, file: file, line: line)
    }

    /// Puts the panel away by its button, and waits until it has gone: the window's own mark
    /// is there underneath an open panel too, and says nothing of whether the panel closed.
    private func putAway(_ says: XCUIElement, in app: XCUIApplication, file: StaticString = #filePath, line: UInt = #line) {
        press(app.buttons["guard-done"])
        let deadline = Date().addingTimeInterval(30)
        while says.exists, Date() < deadline {
            RunLoop.current.run(until: Date().addingTimeInterval(0.1))
        }
        XCTAssertFalse(says.exists, "the panel is put away", file: file, line: line)
    }

    func testOnePressTurnsGuardOffForTheSiteAndThePageLoadsAgainAsItWasWritten() {
        // The suite's page fetches one thing of each kind; the suite's rule names its picture.
        let app = launch(start: site.url("/kinds"), guardRules: "! The suite's.\n/kinds/picture\n")
        XCTAssertTrue(pageShows("Kinds", in: app), "the page itself is shown")
        pageHasLoaded(times: 1)
        XCTAssertEqual(asked("/kinds/picture"), 0, "the picture the rule names was asked for")

        // The mark says Guard is on for the page, and opens the panel, which says so of the
        // site by its name: this device's, which nobody registered, is its host.
        let on = app.buttons["guard-on"]
        XCTAssertTrue(on.waitForExistence(timeout: 30), "the mark says Guard is on")
        XCTAssertEqual(on.label, "Guard is on for this site")
        // What can be pressed reaches back over the mark before it, which is no control, and
        // not over the address after it, which takes the presses there (078).
        let field = app.textFields["address-field"]
        XCTAssertLessThanOrEqual(
            on.frame.maxX,
            field.frame.minX + 0.5,
            "the mark is pressed over the address: \(on.frame) and \(field.frame)"
        )
        audit(app, "a page with Guard's mark")
        press(on)
        let says = app.staticTexts["guard-says"]
        XCTAssertTrue(says.waitForExistence(timeout: 30), "the panel is open")
        expect(says, toSay: "Guard is on for 127.0.0.1.")
        let one = app.buttons["guard-site"]
        XCTAssertEqual(one.label, "Turn Off for This Site")
        XCTAssertFalse(app.buttons["guard-site-follow"].exists, "the site says nothing yet: there is no way back to offer")
        audit(app, "Guard's panel")

        press(one)

        // Off for the site: the page is loaded again, and its picture is asked for with the
        // rest. The panel, still open, says what is in force now, and why, and offers the
        // way back.
        pageHasLoaded(times: 2)
        XCTAssertEqual(asked("/kinds/picture"), 1, "with Guard off for the site, the page is loaded as it was written")
        expect(says, toSay: "Guard is off for 127.0.0.1 because you turned it off for this site.")
        XCTAssertEqual(one.label, "Turn On for This Site")
        let follow = app.buttons["guard-site-follow"]
        XCTAssertTrue(follow.exists, "the way back is offered")
        XCTAssertEqual(follow.label, "Use This Space’s Setting")
        audit(app, "Guard's panel, off for the site")

        // The panel put away: the mark says off.
        putAway(says, in: app)
        let struck = app.buttons["guard-off"]
        XCTAssertTrue(struck.waitForExistence(timeout: 30), "the mark says Guard is off")
        XCTAssertEqual(struck.label, "Guard is off for this site")
        XCTAssertFalse(on.exists)
        audit(app, "a page with Guard off")

        // The way back: the site says nothing again, Guard is on for it as everywhere, the
        // page is loaded once more, and its picture is not asked for again.
        press(struck)
        XCTAssertTrue(follow.waitForExistence(timeout: 30), "the panel is open again")
        press(follow)
        pageHasLoaded(times: 3)
        XCTAssertEqual(asked("/kinds/picture"), 1, "under the rule again, the picture is not asked for")
        expect(says, toSay: "Guard is on for 127.0.0.1.")
        XCTAssertFalse(follow.exists, "nothing is said for the site any more")
        putAway(says, in: app)
        XCTAssertTrue(on.waitForExistence(timeout: 30), "the mark says Guard is on again")
    }

    /// The Space's switch and everywhere's, behind "More": each is turned, the panel says
    /// what is in force and why, and neither loads the page again.
    func testTheSpacesSwitchAndEverywheresAreBehindMoreAndLoadNothingAgain() {
        let app = launch(start: site.url("/kinds"), guardRules: "! The suite's.\n/kinds/picture\n")
        XCTAssertTrue(pageShows("Kinds", in: app))
        pageHasLoaded(times: 1)
        let on = app.buttons["guard-on"]
        XCTAssertTrue(on.waitForExistence(timeout: 30))
        press(on)
        let says = app.staticTexts["guard-says"]
        XCTAssertTrue(says.waitForExistence(timeout: 30))
        XCTAssertFalse(app.buttons["guard-space-off"].exists, "the other switches are a step further in")

        press(app.buttons["guard-more"])
        let spaceOff = app.buttons["guard-space-off"]
        XCTAssertTrue(spaceOff.waitForExistence(timeout: 30))
        XCTAssertTrue(app.buttons["guard-space-follow"].isSelected, "the Space says nothing until it is turned")
        XCTAssertTrue(app.buttons["guard-everywhere-on"].isSelected)
        audit(app, "Guard's panel with every switch")

        // Off for the Space: said, with why; the site's press is now the one that turns it on.
        press(spaceOff)
        expect(says, toSay: "Guard is off for 127.0.0.1 because it is off in this Space.")
        XCTAssertTrue(spaceOff.isSelected)
        XCTAssertEqual(app.buttons["guard-site"].label, "Turn On for This Site")
        // Off for long enough that the panel is told nothing is counted (it asks every second,
        // 083). What Guard refused is then said again a moment after Guard is on again: and
        // the panel must not move when it is, or the press that follows lands where its
        // button was (078 §7). Without this wait the test passed or failed by the clock.
        RunLoop.current.run(until: Date().addingTimeInterval(1.6))

        // The Space saying nothing again: on, as at first.
        press(app.buttons["guard-space-follow"])
        expect(says, toSay: "Guard is on for 127.0.0.1.")
        XCTAssertTrue(app.buttons["guard-space-follow"].isSelected)

        // Everywhere off, pressed at once: off, by everywhere's switch.
        press(app.buttons["guard-everywhere-off"])
        expect(says, toSay: "Guard is off for 127.0.0.1 because it is off everywhere.")
        XCTAssertTrue(app.buttons["guard-everywhere-off"].isSelected)
        XCTAssertTrue(app.buttons["guard-space-follow"].isSelected)

        // Neither loaded the page again: it was asked for once.
        RunLoop.current.run(until: Date().addingTimeInterval(1))
        XCTAssertEqual(asked("/kinds/data"), 1, "a Space's switch and everywhere's load nothing again")
        XCTAssertEqual(asked("/kinds/picture"), 0)

        // On again everywhere, as the app is started.
        press(app.buttons["guard-everywhere-on"])
        expect(says, toSay: "Guard is on for 127.0.0.1.")
        putAway(says, in: app)
        XCTAssertTrue(on.waitForExistence(timeout: 30))
    }
}
