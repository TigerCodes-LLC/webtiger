// Several Spaces (024) in the app, in fake mode, with the real core and the real engine: a
// Space is made from the chip in the strip of tabs, the window shows it, and its tabs and its
// logins are its own.
import XCTest

@MainActor
final class SpaceTests: AppTestCase {
    /// What the chip says: "Space: " and the name of the Space the window shows.
    private func chipSays(_ name: String, in app: XCUIApplication) -> Bool {
        let chip = app.buttons["space-chip"]
        let says = NSPredicate(format: "label == %@", "Space: \(name)")
        return XCTWaiter().wait(for: [XCTNSPredicateExpectation(predicate: says, object: chip)], timeout: 30) == .completed
    }

    /// Sends the tab in front to a page of the test site by typing its address.
    private func go(to path: String, in app: XCUIApplication) {
        let field = app.textFields["address-field"]
        openLocation(field, in: app)
        field.typeText("127.0.0.1:\(site.port)\(path)\n")
    }

    /// Opens the list of Spaces and the page that makes one, types a name, chooses whose
    /// logins, and makes it.
    private func makeSpace(_ name: String, sharing: Bool, in app: XCUIApplication) {
        press(app.buttons["space-chip"])
        XCTAssertTrue(app.buttons["spaces-new"].waitForExistence(timeout: 30), "the list of Spaces")
        press(app.buttons["spaces-new"])
        let field = app.textFields["space-name"]
        XCTAssertTrue(field.waitForExistence(timeout: 30), "the page that makes a Space")
        press(field)
        field.typeText(name)
        if sharing {
            press(app.buttons["space-logins-shared"])
        }
        press(app.buttons["space-make"])
    }

    /// A Space is made with logins of its own: the window shows it, with one empty tab, and a
    /// site that knows who is signed in in the first Space does not know them here. Back in
    /// the first Space its tab is as it was left. A Space made to share the first one's logins
    /// is signed in as the first is.
    ///
    /// The cookie is one for the session only, which an engine keeps in memory: nothing of it
    /// is there for the next run, in any Space.
    func testASpaceIsMadeAndKeepsItsTabsAndItsLoginsApart() {
        let app = launch(start: site.url("/session?v=ada"))
        XCTAssertTrue(pageShows("Session", in: app), "the first Space's page signed in")
        XCTAssertTrue(chipSays("Home", in: app), "the Space the app made has the shell's word for a name")
        let tabs = app.buttons.matching(identifier: "tab")

        // The list: the one Space there is, which the window shows.
        press(app.buttons["space-chip"])
        let home = app.buttons["space-1"]
        XCTAssertTrue(home.waitForExistence(timeout: 30), "the list of Spaces")
        XCTAssertTrue(home.label.contains("Home"), home.label)
        XCTAssertTrue(home.label.contains("Shown"), home.label)
        audit(app, "the list of Spaces")

        // The page that makes one: nothing is made of no name.
        press(app.buttons["spaces-new"])
        let name = app.textFields["space-name"]
        XCTAssertTrue(name.waitForExistence(timeout: 30), "the page that makes a Space")
        XCTAssertFalse(app.buttons["space-make"].isEnabled, "no name yet")
        press(name)
        name.typeText("Work")
        XCTAssertTrue(app.buttons["space-make"].isEnabled)
        audit(app, "making a Space")
        press(app.buttons["space-make"])

        // The window shows it: one empty tab, and logins of its own.
        XCTAssertTrue(chipSays("Work", in: app), "the window shows the Space that was made")
        XCTAssertTrue(app.staticTexts["empty-tab"].waitForExistence(timeout: 30), "a new Space has one empty tab")
        XCTAssertEqual(tabs.count, 1)
        XCTAssertFalse(name.exists, "the page that made it is gone")
        go(to: "/whoami", in: app)
        XCTAssertTrue(pageShows("who=none", in: app), "nobody is signed in in a Space with logins of its own")

        // Back in the first Space, its tab is as it was left, and its login is its own still.
        press(app.buttons["space-chip"])
        XCTAssertTrue(home.waitForExistence(timeout: 30))
        XCTAssertTrue(app.buttons["space-2"].label.contains("Work"), app.buttons["space-2"].label)
        XCTAssertTrue(app.buttons["space-2"].label.contains("Shown"), app.buttons["space-2"].label)
        press(home)
        XCTAssertTrue(chipSays("Home", in: app))
        XCTAssertTrue(pageShows("Session", in: app), "the tab that was left is as it was")
        XCTAssertEqual(tabs.count, 1)
        go(to: "/whoami", in: app)
        XCTAssertTrue(pageShows("who=ada", in: app), "the first Space is signed in as it was")

        // A Space that shares the first one's logins is signed in as the first is.
        makeSpace("Project", sharing: true, in: app)
        XCTAssertTrue(chipSays("Project", in: app))
        XCTAssertTrue(app.staticTexts["empty-tab"].waitForExistence(timeout: 30))
        go(to: "/whoami", in: app)
        XCTAssertTrue(pageShows("who=ada", in: app), "a Space that shares logins is signed in where the other is")

        // The list says who shares; and Work is as it was left, signed in as nobody.
        press(app.buttons["space-chip"])
        let work = app.buttons["space-2"]
        XCTAssertTrue(work.waitForExistence(timeout: 30))
        XCTAssertTrue(app.buttons["space-3"].label.contains("Shares logins with Home"), app.buttons["space-3"].label)
        XCTAssertTrue(home.label.contains("Shares logins with Project"), home.label)
        XCTAssertFalse(work.label.contains("Shares"), work.label)
        press(work)
        XCTAssertTrue(chipSays("Work", in: app))
        XCTAssertTrue(pageShows("who=none", in: app), "Work's tab is as it was left")
    }

    /// The Space the window shows is named (024 §6.3): the page's field holds the name it has;
    /// saved, the chip and the list say the new one, and its tab is as it was. Apple's
    /// accessibility audit passes over the page.
    func testTheSpaceTheWindowShowsIsNamed() {
        let app = launch(start: site.url("/"))
        XCTAssertTrue(pageShows("Home", in: app))
        makeSpace("Work", sharing: false, in: app)
        XCTAssertTrue(chipSays("Work", in: app))
        go(to: "/landed", in: app)
        XCTAssertTrue(pageShows("Landed", in: app))

        press(app.buttons["space-chip"])
        XCTAssertTrue(app.buttons["spaces-rename"].waitForExistence(timeout: 30))
        press(app.buttons["spaces-rename"])
        let name = app.textFields["space-name"]
        XCTAssertTrue(name.waitForExistence(timeout: 30), "the page that names a Space")
        XCTAssertEqual(value(of: name), "Work")
        // It was given a colour nobody had when it was made (025): the first there is.
        let colour = app.staticTexts["space-colour"]
        XCTAssertEqual(said(by: colour), "Colour: Red")
        audit(app, "editing a Space")
        clear(name, in: app)
        name.typeText("Office")
        press(app.buttons["space-colour-green"])
        XCTAssertEqual(said(by: colour), "Colour: Green", "said in words, not by the colour alone")
        press(app.buttons["space-save"])

        XCTAssertTrue(chipSays("Office", in: app), "the window says the new name")
        XCTAssertFalse(name.exists, "the page that named it is gone")
        XCTAssertTrue(pageShows("Landed", in: app), "its tab is as it was")
        press(app.buttons["space-chip"])
        let named = app.buttons["space-2"]
        XCTAssertTrue(named.waitForExistence(timeout: 30))
        XCTAssertTrue(named.label.contains("Office"), named.label)
        XCTAssertFalse(named.label.contains("Work"), named.label)
        XCTAssertTrue(app.buttons["space-1"].label.contains("Home"), "the other Space is called what it was")

        // And the colour it was given is the one it has.
        press(app.buttons["spaces-rename"])
        XCTAssertTrue(colour.waitForExistence(timeout: 30))
        XCTAssertEqual(said(by: colour), "Colour: Green")
    }

    /// The words of a text: its label, or on a Mac sometimes its value.
    /// A Space is deleted (088): from the page that edits it, after a question that says what
    /// goes. Answered no, nothing goes. Answered yes, the list closes and the window shows the
    /// Space before it, as that one was left; the list has the Space no more; and the only
    /// Space that is left is not offered to be deleted. Apple's accessibility audit passes
    /// over the page that offers it.
    func testASpaceIsDeletedAfterAQuestionAndTheWindowShowsTheOneBeforeIt() {
        let app = launch(start: site.url("/"))
        XCTAssertTrue(pageShows("Home", in: app))
        makeSpace("Work", sharing: false, in: app)
        XCTAssertTrue(chipSays("Work", in: app))
        go(to: "/landed", in: app)
        XCTAssertTrue(pageShows("Landed", in: app))

        press(app.buttons["space-chip"])
        XCTAssertTrue(app.buttons["spaces-rename"].waitForExistence(timeout: 30))
        press(app.buttons["spaces-rename"])
        let delete = app.buttons["space-delete"]
        XCTAssertTrue(delete.waitForExistence(timeout: 30), "the page that edits a Space offers to delete it")
        audit(app, "editing a Space that can be deleted")

        // Asked, and answered no: the page is as it was, and so is the Space.
        press(delete)
        let yes = app.buttons["space-delete-confirm"].firstMatch
        XCTAssertTrue(yes.waitForExistence(timeout: 30), "it asks first")
        let no = app.buttons["space-delete-cancel"].firstMatch
        if no.exists {
            press(no)
        } else {
            // A phone's question has no "Cancel": it is put away by a press beside it.
            app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.08)).tap()
        }
        XCTAssertTrue(waitUntilGone(yes), "the question is put away")
        XCTAssertTrue(delete.waitForExistence(timeout: 30))
        XCTAssertTrue(chipSays("Work", in: app), "answered no, nothing has gone")

        // Asked again, and answered yes: the window shows the Space before it, as it was left.
        press(delete)
        XCTAssertTrue(yes.waitForExistence(timeout: 30))
        press(yes)
        XCTAssertTrue(chipSays("Home", in: app), "the window shows the Space before the one that went")
        XCTAssertTrue(pageShows("Home", in: app))

        // The list has it no more; and the only Space there is, is not offered to be deleted.
        press(app.buttons["space-chip"])
        XCTAssertTrue(app.buttons["space-1"].waitForExistence(timeout: 30), "the list of Spaces")
        XCTAssertFalse(app.buttons["space-2"].exists, "the Space that went is in no list")
        press(app.buttons["spaces-rename"])
        XCTAssertTrue(app.textFields["space-name"].waitForExistence(timeout: 30), "the page that edits the only Space")
        XCTAssertFalse(app.buttons["space-delete"].exists, "the only Space is not to be deleted")
    }

    /// A Space's data is cleared (089): from the page that edits it, after a question. The site
    /// that knew who was signed in knows nobody once its page has been loaded again, which the
    /// core does by itself; and the Space, with its tab, is where it was. It is offered for
    /// the only Space too, which is not offered to be deleted.
    func testASpacesDataIsClearedAfterAQuestionAndItsPageIsLoadedAgainSignedOut() {
        let app = launch(start: site.url("/set?v=ada"))
        XCTAssertTrue(pageShows("Set", in: app), "signed in")
        go(to: "/whoami", in: app)
        XCTAssertTrue(pageShows("who=ada", in: app), "the site knows who is signed in")

        press(app.buttons["space-chip"])
        XCTAssertTrue(app.buttons["spaces-rename"].waitForExistence(timeout: 30))
        press(app.buttons["spaces-rename"])
        let clear = app.buttons["space-clear"]
        XCTAssertTrue(clear.waitForExistence(timeout: 30), "the page that edits a Space offers to clear its data")
        XCTAssertFalse(app.buttons["space-delete"].exists, "the only Space is not to be deleted")
        audit(app, "editing the only Space")

        press(clear)
        let yes = app.buttons["space-clear-confirm"].firstMatch
        XCTAssertTrue(yes.waitForExistence(timeout: 30), "it asks first")
        press(yes)

        // The list closes. The page is loaded again, and the site knows nobody.
        XCTAssertTrue(waitUntilGone(clear), "the list closes")
        XCTAssertTrue(pageShows("who=none", in: app), "the page was loaded again, signed out")
        XCTAssertTrue(chipSays("Home", in: app), "the Space is where it was")
        XCTAssertEqual(app.buttons.matching(identifier: "tab").count, 1, "with its tab")
    }

    /// Waits for something to be on the screen no more.
    private func waitUntilGone(_ element: XCUIElement) -> Bool {
        let gone = NSPredicate(format: "exists == false")
        return XCTWaiter().wait(for: [XCTNSPredicateExpectation(predicate: gone, object: element)], timeout: 30) == .completed
    }

    private func said(by text: XCUIElement) -> String {
        text.label.isEmpty ? value(of: text) : text.label
    }

    /// Empties a field that has the keyboard: every character it holds is deleted from its end.
    private func clear(_ field: XCUIElement, in app: XCUIApplication) {
        press(field)
        #if os(macOS)
            app.typeKey("a", modifierFlags: .command)
            field.typeText(XCUIKeyboardKey.delete.rawValue)
        #else
            field.typeText(String(repeating: XCUIKeyboardKey.delete.rawValue, count: value(of: field).count))
        #endif
    }
}
