// WebKit with Guard's rules in parts, measured (081 §3.4): several lists on one web view.
// A list of the public lists' size is more than one message of the contract carries, and
// nearer WebKit's ceiling of rules to a list; so the core's list is to come in parts. What
// that is built on is here: each list refuses what it names, whichever it is; a rule that
// undoes reaches no rule of another list, so every part must carry every exception and the
// rule for a page's own document; and what one list hides, another's rules do not undo.
import WebKit
import XCTest

@MainActor
final class WebKitListPartsTests: RuleListTestCase {
    private let everything: Set = ["/kinds/style", "/kinds/face", "/kinds/picture", "/kinds/frame", "/kinds/script", "/kinds/data"]

    /// What the page of kinds asks for, in a web view under these lists.
    private func asked(under lists: [WKContentRuleList], expecting expected: Set<String>) async -> Set<String> {
        let webView = webView(under: lists)
        let mark = site.requests.count
        await show(webView, site.url("/kinds"), titled: "Kinds")
        return await asked(under: "/kinds/", since: mark, expecting: expected)
    }

    /// A rule that hides what a selector names, on every page.
    private func hides(_ selector: String) -> String {
        "{\"action\":{\"type\":\"css-display-none\",\"selector\":\"\(selector)\"},\"trigger\":{\"url-filter\":\".*\"}}"
    }

    /// Loads the page with a box in it and gives what it says of how its box is drawn.
    private func boxed(under lists: [WKContentRuleList]) async -> String {
        let webView = webView(under: lists)
        guard let url = URL(string: site.url("/boxed")) else { return "no address" }
        webView.load(URLRequest(url: url))
        for _ in 0 ..< 500 {
            if let title = webView.title, title.hasPrefix("box "), !webView.isLoading {
                return title
            }
            try? await Task.sleep(for: .milliseconds(20))
        }
        return "never: \(webView.title ?? "-")"
    }

    func testEachOfSeveralListsRefusesWhatItNames() async {
        let picture = await list([rule("/kinds/picture"), forAPagesOwnDocument])
        let script = await list([rule("/kinds/script"), forAPagesOwnDocument])
        let butBoth = everything.subtracting(["/kinds/picture", "/kinds/script"])
        // In either order of putting them on.
        var found = await asked(under: picture + script, expecting: butBoth)
        XCTAssertEqual(found, butBoth)
        found = await asked(under: script + picture, expecting: butBoth)
        XCTAssertEqual(found, butBoth)
    }

    func testARuleThatUndoesReachesNoRuleOfAnotherList() async {
        let butThePicture = everything.subtracting(["/kinds/picture"])
        // Within one list, the rule after undoes the rule before: the picture is asked for.
        let within = await list([rule("/kinds/picture"), rule("/kinds/picture", undoes: true)])
        var found = await asked(under: within, expecting: everything)
        XCTAssertEqual(found, everything, "within a list an exception holds")
        // In another list it undoes nothing, whichever is put on first.
        let refuses = await list([rule("/kinds/picture")])
        let undoes = await list([rule("/kinds/script"), rule("/kinds/picture", undoes: true)])
        let butBoth = butThePicture.subtracting(["/kinds/script"])
        found = await asked(under: refuses + undoes, expecting: butBoth)
        XCTAssertEqual(found, butBoth, "an exception in a list put on after")
        found = await asked(under: undoes + refuses, expecting: butBoth)
        XCTAssertEqual(found, butBoth, "an exception in a list put on before")
        // So every part carries every exception: then the picture is asked for, and what
        // the other part refuses is not.
        let first = await list([rule("/kinds/picture"), rule("/kinds/picture", undoes: true)])
        let second = await list([rule("/kinds/script"), rule("/kinds/picture", undoes: true)])
        let butTheScript = everything.subtracting(["/kinds/script"])
        found = await asked(under: first + second, expecting: butTheScript)
        XCTAssertEqual(found, butTheScript, "each part with the exception")
    }

    func testAPagesOwnDocumentIsLetByOnlyByAListThatSaysSoItself() async {
        // A rule that would refuse the page itself, with the rule that lets a page's own
        // document by in the same list: the page loads.
        let together = await list([rule("/kinds"), forAPagesOwnDocument])
        var webView = webView(under: together)
        var loaded = await show(webView, site.url("/kinds"), titled: "Kinds", seconds: 20)
        XCTAssertTrue(loaded, "let by, by its own list")
        // With that rule in another list only: the page is refused.
        let refuses = await list([rule("/kinds")])
        let letsBy = await list([rule("/no-such-thing"), forAPagesOwnDocument])
        webView = self.webView(under: refuses + letsBy)
        loaded = await show(webView, site.url("/kinds"), titled: "Kinds", seconds: 4)
        XCTAssertFalse(loaded, "not let by, by another list")
    }

    func testWhatOneListHidesAnothersRulesDoNotUndo() async {
        let hidden = "box none then none, kept block"
        // What hides, in a list of its own; and beside it lists that let a page's own
        // document by, and that refuse something: put on before it and after it.
        let hiding = await list([hides(".box")])
        let letsBy = await list([rule("/kinds/picture"), forAPagesOwnDocument])
        var said = await boxed(under: hiding + letsBy)
        XCTAssertEqual(said, hidden, "with a list put on after that lets a page's own document by")
        said = await boxed(under: letsBy + hiding)
        XCTAssertEqual(said, hidden, "with one put on before")
        // And within one list, after that rule: as 080 has it.
        let one = await list([rule("/kinds/picture"), forAPagesOwnDocument, hides(".box")])
        said = await boxed(under: one + letsBy)
        XCTAssertEqual(said, hidden)
        // Two lists that each hide a thing: both are hidden.
        let kept = await list([hides(".kept")])
        said = await boxed(under: hiding + kept)
        XCTAssertEqual(said, "box none then none, kept none")
    }
}
