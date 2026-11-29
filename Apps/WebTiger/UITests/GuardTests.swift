// Guard on WebKit (076), in the app, in fake mode with rules of the suite's own, with the
// real core and the real engine: what a rule names is never asked for, and the rest of the
// page is. What the list is, and what the adapter does with it, are their own suites'; this
// is the app as it is put together, from the rules it is started with to the page.
import XCTest

@MainActor
final class GuardTests: AppTestCase {
    func testWhatASuitesRuleNamesIsNeverAskedForAndTheRestOfThePageIs() {
        // The suite's page fetches one thing of each kind; the suite's rule names its picture.
        let app = launch(start: site.url("/kinds"), guardRules: "! The suite's.\n/kinds/picture\n")
        XCTAssertTrue(pageShows("Kinds", in: app), "the page itself is shown")

        // What the page's script fetches is the last thing it asks for: by then the picture,
        // which stands before the script in the page, would have been asked for.
        let deadline = Date().addingTimeInterval(30)
        while !site.requests.contains("/kinds/data"), Date() < deadline {
            RunLoop.current.run(until: Date().addingTimeInterval(0.1))
        }
        RunLoop.current.run(until: Date().addingTimeInterval(1))
        let asked = Set(site.requests.filter { $0.hasPrefix("/kinds/") })
        let rest: Set = ["/kinds/style", "/kinds/script", "/kinds/data", "/kinds/frame"]
        XCTAssertTrue(asked.isSuperset(of: rest), "the rest of the page: \(asked)")
        XCTAssertFalse(asked.contains("/kinds/picture"), "the picture the rule names was asked for")
    }
}
