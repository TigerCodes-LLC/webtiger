// What is playing among a window's tabs (110), in the app, in fake mode: the real core and the
// real engine. A page of the suite's own plays a sound (silence, as a sound file) when its
// button is pressed, and says in its title and its heading whether it plays or is paused. The
// command bar pauses it and plays it again, on every device; with the tabs at the side, the row
// at the sidebar's foot does, and its name, from another Space, shows the tab's Space again
// with the tab in front. A phone has no sidebar: the command bar is its test.
import XCTest

@MainActor
final class PlayingTests: AppTestCase {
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

    /// Whether the chip comes to say, within half a minute, that the window shows the Space `name`.
    private func chipSays(_ name: String, in app: XCUIApplication) -> Bool {
        let says = NSPredicate(format: "label == %@", "Space: \(name)")
        let chip = app.buttons["space-chip"]
        return XCTWaiter().wait(for: [XCTNSPredicateExpectation(predicate: says, object: chip)], timeout: 30) == .completed
    }

    /// Makes a Space from the list of Spaces; the window then shows it.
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

    func testWhatPlaysIsPausedAndPlayedAgainFromTheWindow() {
        let app = launch(start: site.url("/playing"))
        XCTAssertTrue(pageShows("Ready", in: app), "the page loaded")
        let play = app.webViews.buttons["play"]
        XCTAssertTrue(play.waitForExistence(timeout: 30), "the page has its button")
        press(play)
        XCTAssertTrue(pageShows("Playing", in: app), "the page plays")

        // The command bar: Pause Playback while it plays, and not Resume Playback; chosen, the
        // page sees its player paused. Then the other way round.
        let pause = command("Pause Playback", afterTyping: "playback", in: app)
        XCTAssertFalse(rows("Resume Playback", in: app).firstMatch.exists, "nothing is paused yet")
        press(pause)
        XCTAssertTrue(pageShows("Paused", in: app), "paused from the window")
        let resume = command("Resume Playback", afterTyping: "playback", in: app)
        XCTAssertFalse(rows("Pause Playback", in: app).firstMatch.exists, "nothing plays now")
        press(resume)
        XCTAssertTrue(pageShows("Playing", in: app), "and played again")

        #if !os(macOS)
            // A phone's window has no room for a sidebar beside a page: no row, as it has no
            // switch. (An iPad's has, and the rest of this is its test.)
            guard app.buttons["layout"].exists else { return }
        #endif
        // At the side, the row at the sidebar's foot: its button pauses what plays, and plays
        // it again.
        switchLayout("Tabs at the Side", in: app)
        let row = app.descendants(matching: .any).matching(identifier: "playing")
        expect(row, toCount: 1, "what is playing is at the sidebar's foot")
        let button = app.buttons["playing-button"]
        XCTAssertEqual(button.label, "Pause")
        press(button)
        XCTAssertTrue(pageShows("Paused", in: app), "its button paused what plays")
        XCTAssertEqual(button.label, "Play")
        press(button)
        XCTAssertTrue(pageShows("Playing", in: app), "and played it again")

        // Another Space shown: the row stays, as what plays is the window's in any of its
        // Spaces, and its name shows the playing tab's Space again, with the tab in front.
        makeSpace("Work", in: app)
        expect(row, toCount: 1, "the row is there for a tab of another Space")
        audit(app, "what is playing at the sidebar's foot, its tab in another Space")
        press(app.buttons["playing-go"])
        XCTAssertTrue(chipSays("Home", in: app), "its name showed the playing tab's Space")
        XCTAssertTrue(pageShows("Playing", in: app), "and brought the playing tab in front")

        // The page stops its own sound: the row goes, and so do the commands.
        press(app.webViews.buttons["stop"])
        XCTAssertTrue(pageShows("Paused", in: app), "the page stopped its sound itself")
        expect(row, toCount: 0, "nothing plays: the row has gone")
        // Back along the top: a new window starts with the tabs as the last one had them.
        switchLayout("Tabs at the Top", in: app)
        // "new t" offers New Tab, so the list is there; "playback" then offers nothing.
        let newTab = command("New Tab", afterTyping: "new t", in: app)
        let field = app.textFields["address-field"]
        openLocation(field, in: app)
        field.typeText("playback")
        let gone = XCTNSPredicateExpectation(predicate: NSPredicate(format: "exists == false"), object: newTab)
        XCTAssertEqual(XCTWaiter().wait(for: [gone], timeout: 30), .completed, "the list has what \"playback\" finds")
        XCTAssertFalse(rows("Playback", in: app).firstMatch.exists, "neither command is offered")
    }
}
