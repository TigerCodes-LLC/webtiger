// The Mac's Services menu (108): what the app's object reads of the text AppKit hands it, on a
// pasteboard of the test's own (never the person's); what it asks; that a long text is cut where
// a word ends; and that it answers the messages the app's Info.plist names. No other app is
// asked: the object is handed its pasteboard as AppKit hands it one.
#if os(macOS)
    import AppKit
    @testable import WTUI
    import XCTest

    @MainActor
    final class ServicesOfferedTests: XCTestCase {
        /// The asks a services' object has asked, in order.
        @MainActor
        final class Asked {
            var all: [OutsideAsk] = []
        }

        /// The services' object, and the asks it has asked.
        private func offered() -> (ServicesOffered, Asked) {
            let asked = Asked()
            return (ServicesOffered { asked.all.append($0) }, asked)
        }

        /// A service performed as AppKit performs it: with a pasteboard of the test's own, with
        /// the text on it or nothing, let go once the service has read it.
        private func perform(_ service: (NSPasteboard, String?, AutoreleasingUnsafeMutablePointer<NSString?>) -> Void, with text: String?) {
            let pasteboard = NSPasteboard.withUniqueName()
            defer { pasteboard.releaseGlobally() }
            pasteboard.clearContents()
            if let text {
                pasteboard.setString(text, forType: .string)
            }
            var error: NSString?
            service(pasteboard, nil, &error)
            XCTAssertNil(error, "nothing is said back to the app the text was selected in")
        }

        func testEachServiceAsksItsAskWithTheTextAsItWasSelected() {
            let (offered, asked) = offered()
            let line = "A story worth reading:\nhttps://news.example.com/story?id=7."

            perform(offered.openShared, with: line)
            perform(offered.searchWords, with: "  tigers in\tthe wild ")
            // What looks like an address is asked as it was selected: what it is, is the core's.
            perform(offered.searchWords, with: "example.com")
            perform(offered.openShared, with: "tigers in the wild")

            XCTAssertEqual(asked.all, [
                .shared(line), .words("  tigers in\tthe wild "), .words("example.com"), .shared("tigers in the wild"),
            ])
        }

        func testNoTextOrNothingButWhiteSpaceAsksNothing() {
            let (offered, asked) = offered()
            for nothing in [nil, "", " ", " \n\t\r "] {
                perform(offered.openShared, with: nothing)
                perform(offered.searchWords, with: nothing)
            }
            XCTAssertEqual(asked.all, [])
        }

        /// AppKit asks for a service on the main thread; asked on another, the ask is made on
        /// the main actor all the same.
        func testAServicePerformedOffTheMainThreadIsAskedOnTheMainActor() async {
            let (offered, asked) = offered()
            await Task.detached {
                let pasteboard = NSPasteboard.withUniqueName()
                defer { pasteboard.releaseGlobally() }
                pasteboard.clearContents()
                pasteboard.setString("tigers", forType: .string)
                var error: NSString?
                offered.searchWords(pasteboard, userData: nil, error: &error)
            }.value
            for _ in 0 ..< 100 {
                if !asked.all.isEmpty {
                    break
                }
                try? await Task.sleep(for: .milliseconds(10))
            }
            XCTAssertEqual(asked.all, [.words("tigers")])
        }

        func testALongTextIsCutWhereAWordEndsAndNeverInAWord() {
            let most = SharedText.mostCarried
            XCTAssertEqual(most, 8000, "as Android carries")
            // As long as may be carried: whole.
            let longest = "https://example.com/" + String(repeating: "a", count: most - 20)
            XCTAssertEqual(SharedText.carried(longest), longest)
            // Longer, with an address across the most that is carried: cut before the address,
            // so that no part of it is taken for another address. At a line's end too.
            let words = String(repeating: "w", count: most - 30)
            let tail = "https://example.com/" + String(repeating: "a", count: 40)
            XCTAssertEqual(SharedText.carried(words + " " + tail), words)
            XCTAssertEqual(SharedText.carried(words + "\n" + tail), words)
            // A word that ends just where the most that is carried does is kept whole.
            let whole = String(repeating: "w", count: most - 1) + "x"
            XCTAssertEqual(SharedText.carried(whole + " https://example.com/"), whole)
            // Counted as Android counts: a character outside the first plane is two.
            let tigers = String(repeating: "🐯", count: most / 2 - 10)
            XCTAssertEqual(SharedText.carried(tigers + " " + tail), tigers)
            // One word longer than is carried: nothing is carried. Nor white space alone.
            XCTAssertNil(SharedText.carried("https://example.com/" + String(repeating: "a", count: most)))
            XCTAssertNil(SharedText.carried(String(repeating: " ", count: most + 5) + "tigers"))
            // The services hand on what is carried.
            let (offered, asked) = offered()
            perform(offered.openShared, with: words + " " + tail)
            XCTAssertEqual(asked.all, [.shared(words)])
        }

        /// The messages the Info.plist names for the services (written in project.yml, which
        /// the strings tool checks for their titles), each answered by the object.
        func testTheObjectAnswersEveryMessageTheInfoPlistNames() throws {
            let repository = URL(filePath: #filePath)
                .deletingLastPathComponent() // WTUITests
                .deletingLastPathComponent() // Tests
                .deletingLastPathComponent() // Packages
                .deletingLastPathComponent() // the repository
            let yaml = try String(contentsOf: repository.appending(path: "project.yml"), encoding: .utf8)
            let messages = yaml.split(separator: "\n").compactMap { line -> String? in
                let line = line.trimmingCharacters(in: .whitespaces)
                guard line.hasPrefix("NSMessage:") else { return nil }
                return line.dropFirst("NSMessage:".count).trimmingCharacters(in: .whitespaces)
            }
            XCTAssertEqual(messages, ["openShared", "searchWords"])
            let (offered, _) = offered()
            for message in messages {
                XCTAssertTrue(offered.responds(to: NSSelectorFromString("\(message):userData:error:")), message)
            }
        }
    }
#endif
