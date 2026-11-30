// The page of lists (081), in the app, in fake mode with no lists at the start, with the real
// core and the real engine: a list a person adds by its address is fetched, the page says
// what the core says of it, and its rules are in force from the next load; turned off they
// are not, and taken away it is gone. What a list is, and how the core keeps one, are the
// core's suite's; how a list is fetched and what WebKit does with it the adapter's. This is
// the app as it is put together, from the keys to the page.
//
// The list is the suite's own, served by the test's own process on this device: in fake mode
// the core takes no list that is not this device's, and the app asks nothing else for one.
import XCTest

@MainActor
final class GuardListsTests: AppTestCase {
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

    /// A list's switch: whatever kind of element the system makes of one.
    private func switchOfTheList(in app: XCUIApplication) -> XCUIElement {
        app.descendants(matching: .any).matching(identifier: "list-on").firstMatch
    }

    /// Whether a switch says it is on: "1" on either system.
    private func isOn(_ element: XCUIElement) -> Bool {
        let value = element.value
        return (value as? String) == "1" || (value as? Int) == 1 || (value as? Bool) == true
    }

    /// From a page: the mark, "More", "Filter Lists…". The panel on the way says how many
    /// requests Guard refused for the page (083).
    private func openListsFromThePanel(in app: XCUIApplication, refused: Int? = nil) -> XCUIElement {
        press(app.buttons["guard-on"])
        XCTAssertTrue(app.buttons["guard-more"].waitForExistence(timeout: 30), "the panel is open")
        if let refused {
            expect(app.staticTexts["guard-refused"], toSay: "Refused on this page: \(refused)")
        }
        press(app.buttons["guard-more"])
        XCTAssertTrue(app.buttons["guard-lists"].waitForExistence(timeout: 30), "the way to the lists is behind More")
        press(app.buttons["guard-lists"])
        let field = app.textFields["lists-address"]
        XCTAssertTrue(field.waitForExistence(timeout: 30), "the page of lists is open")
        return field
    }

    /// Back from the page of lists to the panel it was opened from, and the panel put away.
    private func putAway(_ field: XCUIElement, in app: XCUIApplication) {
        press(app.buttons["lists-done"])
        expectGone(field, "the page of lists is put away")
        XCTAssertTrue(app.buttons["guard-done"].waitForExistence(timeout: 30), "back at the panel")
        press(app.buttons["guard-done"])
        expectGone(app.staticTexts["guard-says"], "the panel is put away")
    }

    /// Adds the suite's list by its address, on the page of lists with none: three rules, of
    /// which one names the page's picture. Taken, the field is emptied; fetched, the page
    /// says what the core says. The same address again is said to be there already.
    private func addTheSuitesList(by field: XCUIElement, in app: XCUIApplication) {
        let add = app.buttons["lists-add"]
        let address = site.url("/lists/suite")
        press(field)
        field.typeText(address)
        XCTAssertEqual(value(of: field), address, "kept as it was typed: nothing corrected or completed")
        XCTAssertTrue(add.isEnabled)
        press(add)
        let name = app.staticTexts["list-name"]
        XCTAssertTrue(name.waitForExistence(timeout: 30), "the list is on the page")
        expect(name, toSay: "The suite's list")
        expect(app.staticTexts["list-in-force"], toSay: "Rules in force: 3")
        XCTAssertEqual(words(of: app.staticTexts["list-address"]), address)
        XCTAssertTrue(app.staticTexts["list-fetched"].exists, "it says when it arrived")
        XCTAssertFalse(app.staticTexts["list-error"].exists)
        XCTAssertFalse(app.staticTexts["list-unused"].exists, "every line of it is a rule here")
        XCTAssertFalse(app.staticTexts["lists-none"].exists)
        XCTAssertTrue(isOn(switchOfTheList(in: app)), "added, it is on")
        XCTAssertTrue(app.buttons["lists-update"].isEnabled, "there is a list to fetch again")
        XCTAssertEqual(asked("/lists/suite"), 1, "fetched once")
        audit(app, "the page of lists, with one")
        // Adding it loaded nothing again.
        XCTAssertEqual(asked("/kinds/data"), 1, "a list loads no page again")

        // The same address again: the core says it is there already, in words, and what was
        // typed stays.
        press(field)
        field.typeText(address)
        press(add)
        expect(app.staticTexts["lists-refusal"], toSay: "That list is already here.")
        XCTAssertEqual(value(of: field), address)
        XCTAssertEqual(app.staticTexts.matching(identifier: "list-name").count, 1, "and it is there once")
    }

    /// Presses "Update Now", and waits for the list to have been asked for once more.
    private func updateNow(in app: XCUIApplication) {
        let fetches = asked("/lists/suite")
        press(app.buttons["lists-update"])
        let deadline = Date().addingTimeInterval(30)
        while asked("/lists/suite") == fetches, Date() < deadline {
            RunLoop.current.run(until: Date().addingTimeInterval(0.1))
        }
        XCTAssertEqual(asked("/lists/suite"), fetches + 1, "asked for again, once")
    }

    func testAListAddedByItsAddressIsInForceFromTheNextLoadUntilItIsTurnedOffOrTakenAway() {
        // No lists at the start: the suite's page fetches one thing of each kind, its
        // picture among them.
        let app = launch(start: site.url("/kinds"))
        XCTAssertTrue(pageShows("Kinds", in: app), "the page itself is shown")
        pageHasLoaded(times: 1)
        XCTAssertEqual(asked("/kinds/picture"), 1, "with no list, the picture is asked for")
        XCTAssertTrue(app.buttons["guard-on"].waitForExistence(timeout: 30))

        // The page of lists, from Guard's panel, which says Guard refused nothing here: none,
        // nothing to add, nothing to update.
        let field = openListsFromThePanel(in: app, refused: 0)
        XCTAssertTrue(app.staticTexts["lists-none"].waitForExistence(timeout: 30), "no lists yet")
        let update = app.buttons["lists-update"]
        XCTAssertFalse(app.buttons["lists-add"].isEnabled, "nothing to add")
        XCTAssertFalse(update.isEnabled, "nothing to update")
        audit(app, "the page of lists, with none")

        addTheSuitesList(by: field, in: app)

        // Done comes back to the panel; the page loaded again is without the picture.
        putAway(field, in: app)
        press(app.buttons["reload"])
        pageHasLoaded(times: 2)
        XCTAssertEqual(asked("/kinds/picture"), 1, "the list holds from the next load")

        // The panel says the one thing Guard was heard to refuse for the page, the picture.
        // Turned off: the list's rules are in force no more.
        var again = openListsFromThePanel(in: app, refused: 1)
        XCTAssertTrue(switchOfTheList(in: app).waitForExistence(timeout: 30))
        press(switchOfTheList(in: app))
        expectGone(app.staticTexts["list-in-force"], "of a list that is off, nothing is said to be in force")
        XCTAssertFalse(isOn(switchOfTheList(in: app)))
        XCTAssertTrue(app.staticTexts["list-fetched"].exists, "it is still there, as it arrived")
        XCTAssertFalse(update.isEnabled, "no list is on")
        putAway(again, in: app)
        press(app.buttons["reload"])
        pageHasLoaded(times: 3)
        XCTAssertEqual(asked("/kinds/picture"), 2, "off: the picture is asked for")

        // The page was loaded with the list off: nothing was refused for it. On again, and
        // "Update Now": asked for again, and the list is as it was.
        again = openListsFromThePanel(in: app, refused: 0)
        XCTAssertTrue(switchOfTheList(in: app).waitForExistence(timeout: 30))
        press(switchOfTheList(in: app))
        expect(app.staticTexts["list-in-force"], toSay: "Rules in force: 3")
        updateNow(in: app)
        expect(app.staticTexts["list-in-force"], toSay: "Rules in force: 3")
        XCTAssertFalse(app.staticTexts["list-error"].exists)

        // Taken away: gone from the page, and from the next load.
        press(app.buttons["list-remove"])
        XCTAssertTrue(app.staticTexts["lists-none"].waitForExistence(timeout: 30), "no lists again")
        XCTAssertFalse(app.staticTexts["list-name"].exists)
        putAway(again, in: app)
        press(app.buttons["reload"])
        pageHasLoaded(times: 4)
        XCTAssertEqual(asked("/kinds/picture"), 3, "taken away: the picture is asked for")
    }

    /// The command bar's way: with no page open, and so no mark and no panel. What the core
    /// will not take as an address is said in words.
    func testThePageIsOpenedFromTheCommandBarWithNoPageOpenAndWhatIsNoAddressIsSaidSo() {
        let app = launch(start: nil)
        XCTAssertTrue(app.staticTexts["empty-tab"].waitForExistence(timeout: 30), "an empty tab")
        XCTAssertFalse(app.buttons["guard-on"].exists, "no page: no mark, and no panel to go through")
        let bar = app.textFields["address-field"]
        openLocation(bar, in: app)
        bar.typeText("filter li")
        let found = NSPredicate(format: "label CONTAINS %@ AND label CONTAINS %@", "Filter Lists", "Command")
        let row = app.buttons.matching(identifier: "suggestion").matching(found).firstMatch
        XCTAssertTrue(row.waitForExistence(timeout: 30), "the command is offered by its words")
        press(row)

        let field = app.textFields["lists-address"]
        XCTAssertTrue(field.waitForExistence(timeout: 30), "chosen, the page of lists opens")
        XCTAssertFalse(app.staticTexts["guard-says"].exists, "by itself: the panel is not under it")
        XCTAssertTrue(app.staticTexts["lists-none"].waitForExistence(timeout: 30))

        press(field)
        field.typeText("nothing like an address")
        press(app.buttons["lists-add"])
        expect(app.staticTexts["lists-refusal"], toSay: "That isn’t a web address.")
        XCTAssertEqual(value(of: field), "nothing like an address", "what was typed stays")
        XCTAssertTrue(app.staticTexts["lists-none"].exists, "and nothing was added")
        XCTAssertTrue(site.requests.allSatisfy { !$0.hasPrefix("/lists/") }, "and nothing was fetched")
        audit(app, "the page of lists, with an address that was not taken")

        press(app.buttons["lists-done"])
        expectGone(field, "the page is put away")
    }
}
