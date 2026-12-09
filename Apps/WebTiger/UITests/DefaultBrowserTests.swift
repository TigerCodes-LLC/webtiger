// The default browser (109) in the app, on a Mac, in fake mode, with the real core: a first run
// where the system says that WebTiger is not the default, as fake mode's stand-in says when a
// suite tells it to. The question of where searches go comes first, then this one. Make Default
// closes it, and once the stand-in has said yes the command is not offered. Escape closes it as
// Not Now does, and the command is offered; chosen, the stand-in says yes, and it is offered no
// more. Nothing of the system's is read, asked or shown in fake mode: the system's own dialog is
// not seen here (109 §8). Whether the command is offered is read from the rows "the" offers:
// Tabs at the Side is among them whatever else is, so a list that has it is the one for "the".
#if os(macOS)
    import XCTest

    @MainActor
    final class DefaultBrowserTests: AppTestCase {
        /// The rows the list offers once it is the one for `text`, typed in the address field.
        /// What was typed before stays in a field the keyboard is in already, as its list was
        /// left open: all of it is selected, so that `text` replaces it.
        private func rows(afterTyping text: String, in app: XCUIApplication) -> XCUIElementQuery {
            let field = app.textFields["address-field"]
            openLocation(field, in: app)
            app.typeKey("a", modifierFlags: .command)
            field.typeText(text)
            return app.buttons.matching(identifier: "suggestion")
        }

        /// The row of a command, which may not be there.
        private func command(_ words: String, in rows: XCUIElementQuery) -> XCUIElement {
            rows.matching(NSPredicate(format: "label CONTAINS %@ AND label CONTAINS %@", words, "Command")).firstMatch
        }

        /// Whether "Make WebTiger the Default Browser" is offered now: read from the rows for
        /// "the", once they have Tabs at the Side.
        private func offersTheCommand(in app: XCUIApplication, line: UInt) -> Bool {
            let listed = rows(afterTyping: "the", in: app)
            let control = command("Tabs at the Side", in: listed)
            XCTAssertTrue(control.waitForExistence(timeout: 30), "\"the\" offers Tabs at the Side", line: line)
            return command("Make WebTiger the Default Browser", in: listed).exists
        }

        /// Waits until the command is offered, or not, as it is to be: what the stand-in says
        /// reaches the core a moment after it is asked.
        private func awaitOffered(_ offered: Bool, in app: XCUIApplication, _ what: String, line: UInt = #line) {
            let deadline = Date().addingTimeInterval(30)
            var now = offersTheCommand(in: app, line: line)
            while now != offered, Date() < deadline {
                usleep(300_000)
                now = offersTheCommand(in: app, line: line)
            }
            XCTAssertEqual(now, offered, what, line: line)
        }

        /// A first run as far as this question: the one of where searches go is first, and
        /// alone; kept with one press, this one is over the window.
        private func askedAfterTheSearchQuestion(_ app: XCUIApplication) -> XCUIElement {
            let keep = app.buttons["search-keep"]
            XCTAssertTrue(keep.waitForExistence(timeout: 30), "the first run's question of where searches go")
            let question = app.staticTexts["default-browser-question"]
            XCTAssertFalse(question.exists, "not while where searches go is asked")
            press(keep)
            XCTAssertTrue(question.waitForExistence(timeout: 30), "then the question of the default browser")
            return question
        }

        func testMakeDefaultAnswersTheQuestionAndTheCommandIsNotOfferedOnceTheSystemSaysYes() {
            let app = launch(start: nil, firstRun: true, notTheDefaultBrowser: true)
            let question = askedAfterTheSearchQuestion(app)
            XCTAssertTrue(app.buttons["default-browser-not-now"].exists)
            audit(app, "the first run's question of the default browser")

            press(app.buttons["default-browser-make"])

            XCTAssertTrue(question.waitForNonExistence(timeout: 30), "answered, it is gone")
            awaitOffered(false, in: app, "the stand-in said yes: the command is not offered")
        }

        func testEscapeIsNotNowAndTheCommandIsOfferedUntilItIsChosen() {
            let app = launch(start: nil, firstRun: true, notTheDefaultBrowser: true)
            let question = askedAfterTheSearchQuestion(app)

            // Closed any other way, it is Not Now (D3): the system is asked nothing.
            app.typeKey(.escape, modifierFlags: [])

            XCTAssertTrue(question.waitForNonExistence(timeout: 30), "answered, it is gone")
            awaitOffered(true, in: app, "Not Now leaves the command offered")

            let offered = command("Make WebTiger the Default Browser", in: rows(afterTyping: "default", in: app))
            XCTAssertTrue(offered.waitForExistence(timeout: 30), "\"default\" offers it")
            press(offered)
            XCTAssertFalse(question.exists, "the command asks no question of its own")
            awaitOffered(false, in: app, "chosen, the stand-in said yes: the command is offered no more")
        }
    }
#endif
