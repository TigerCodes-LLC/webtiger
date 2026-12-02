// A tab moved to another Space (090) in the app, in fake mode, with the real core and the real
// engine: "Move to Space…" opens the page that lists the other Spaces and says which have other
// logins; a Space pressed is where the tab goes, and the window stays. With other logins the
// tab's page is loaded anew there, as whoever is signed in there; with the same logins the page
// goes with the tab, and nothing is loaded again.
import XCTest

@MainActor
final class SpaceMoveTests: AppTestCase {
    /// What the chip says: "Space: " and the name of the Space the window shows.
    private func chipSays(_ name: String, in app: XCUIApplication) -> Bool {
        let chip = app.buttons["space-chip"]
        let says = NSPredicate(format: "label == %@", "Space: \(name)")
        return XCTWaiter().wait(for: [XCTNSPredicateExpectation(predicate: says, object: chip)], timeout: 30) == .completed
    }

    /// Makes a Space from the list of Spaces, with logins of its own or those of the Space
    /// the window shows; the window then shows it.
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
        XCTAssertTrue(chipSays(name, in: app), "the window shows the Space that was made")
    }

    /// Has the window show a Space, from the list of Spaces.
    private func show(_ space: Int, named name: String, in app: XCUIApplication) {
        press(app.buttons["space-chip"])
        let row = app.buttons["space-\(space)"]
        XCTAssertTrue(row.waitForExistence(timeout: 30), "the list of Spaces")
        press(row)
        XCTAssertTrue(chipSays(name, in: app), "the window shows \(name)")
    }

    /// How often the test's site was asked for a page, whatever was asked of it after a "?".
    private func asked(_ path: String) -> Int {
        site.requests.count(where: { $0 == path || $0.hasPrefix(path + "?") })
    }

    private func waitUntilGone(_ element: XCUIElement) -> Bool {
        let gone = NSPredicate(format: "exists == false")
        return XCTWaiter().wait(for: [XCTNSPredicateExpectation(predicate: gone, object: element)], timeout: 30) == .completed
    }

    /// Opens "Move to Space…" for a tab, which is in front, and waits for its page.
    private func askToMove(_ tab: XCUIElement, in app: XCUIApplication) -> XCUIElement {
        choose("Move to Space…", for: tab, in: app)
        let title = app.staticTexts["space-move-title"]
        XCTAssertTrue(title.waitForExistence(timeout: 30), "the page that asks which Space")
        return title
    }

    /// Home is signed in, and Work has logins of its own. A tab of Home's that says who is
    /// signed in is moved to Work: the page says Work has other logins; the tab leaves Home's
    /// row and the window stays on Home; nothing is loaded behind; and in Work the tab loads
    /// when it is pressed, and says nobody is signed in.
    func testATabMovedToASpaceWithOtherLoginsLoadsThereUnderThoseLogins() {
        let app = launch(start: site.url("/session?v=ada"))
        XCTAssertTrue(pageShows("Session", in: app), "the first Space's page signed in")
        let tabs = app.buttons.matching(identifier: "tab")
        makeSpace("Work", sharing: false, in: app)
        show(1, named: "Home", in: app)
        // A second tab in Home, which says who is signed in there.
        press(app.buttons["new-tab"])
        XCTAssertTrue(app.staticTexts["empty-tab"].waitForExistence(timeout: 30), "a second, empty tab")
        let field = app.textFields["address-field"]
        openLocation(field, in: app)
        field.typeText("127.0.0.1:\(site.port)/whoami\n")
        XCTAssertTrue(pageShows("who=ada", in: app), "Home is signed in")
        expect(tabs, toCount: 2, "Home's two tabs")

        // The page: Work, and what its other logins mean; the Space the tab is in is no choice.
        let title = askToMove(tabs.element(boundBy: 1), in: app)
        let work = app.buttons["space-move-2"]
        XCTAssertTrue(work.waitForExistence(timeout: 30), "the Spaces to move to")
        XCTAssertTrue(work.label.contains("Work"), work.label)
        XCTAssertTrue(work.label.contains("Other logins: its page loads again there."), work.label)
        XCTAssertFalse(app.buttons["space-move-1"].exists, "the Space the tab is in is not one to move it to")
        audit(app, "the page that moves a tab to another Space")
        press(work)

        // The tab has left Home's row; the window shows Home still, with the tab that is left.
        XCTAssertTrue(waitUntilGone(title), "the page closes")
        expect(tabs, toCount: 1, "the tab left Home's row")
        XCTAssertTrue(chipSays("Home", in: app), "the window stays on the Space it shows")
        XCTAssertTrue(pageShows("Session", in: app), "the tab that is left is in front")

        // In Work it is the last, after the empty tab Work had; and nothing was loaded behind.
        show(2, named: "Work", in: app)
        expect(tabs, toCount: 2, "Work's empty tab, and the one that came")
        XCTAssertEqual(asked("/whoami"), 1, "its page is not loaded until it is looked at")
        press(tabs.element(boundBy: 1))
        XCTAssertTrue(pageShows("who=none", in: app), "it loads under Work's logins: nobody is signed in there")
        XCTAssertEqual(asked("/whoami"), 2, "loaded anew, once")
    }

    /// Project shares Home's logins. Home's only tab is moved to it: the page says nothing of
    /// other logins; Home is left with an empty tab; and in Project the tab shows the page it
    /// had, which was not loaded again.
    func testATabMovedToASpaceWithTheSameLoginsKeepsItsPage() {
        let app = launch(start: site.url("/session?v=ada"))
        XCTAssertTrue(pageShows("Session", in: app), "the first Space's page")
        let tabs = app.buttons.matching(identifier: "tab")
        makeSpace("Project", sharing: true, in: app)
        show(1, named: "Home", in: app)
        XCTAssertTrue(pageShows("Session", in: app), "Home's tab is as it was left")
        XCTAssertEqual(asked("/session"), 1)

        let title = askToMove(tabs.element(boundBy: 0), in: app)
        let project = app.buttons["space-move-2"]
        XCTAssertTrue(project.waitForExistence(timeout: 30), "the Spaces to move to")
        XCTAssertTrue(project.label.contains("Project"), project.label)
        XCTAssertFalse(project.label.contains("Other logins"), "a Space with the same logins says nothing of them: \(project.label)")
        press(project)

        // Home had no other tab: an empty one stands where it was.
        XCTAssertTrue(waitUntilGone(title), "the page closes")
        XCTAssertTrue(app.staticTexts["empty-tab"].waitForExistence(timeout: 30), "Home is left with an empty tab")
        XCTAssertTrue(chipSays("Home", in: app), "the window stays on the Space it shows")
        expect(tabs, toCount: 1, "Home's one tab")

        // In Project it is the last; pressed, it shows the page it had, alive.
        show(2, named: "Project", in: app)
        expect(tabs, toCount: 2, "Project's empty tab, and the one that came")
        press(tabs.element(boundBy: 1))
        XCTAssertTrue(pageShows("Session", in: app), "its page came with it")
        XCTAssertEqual(asked("/session"), 1, "and was not loaded again")
    }
}
