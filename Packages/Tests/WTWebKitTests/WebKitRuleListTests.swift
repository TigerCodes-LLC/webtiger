// WebKit's rule lists, measured (076 §5.2): what WebKit compiles, what a rule for each kind of
// request holds for, and in what order rules are acted on. The core's making of a list is
// built on each of these; a WebKit that changes its mind about one fails here.
import WebKit
import XCTest

@MainActor
final class WebKitRuleListTests: RuleListTestCase {
    // MARK: What WebKit compiles

    func testTheListsTheCoreMakesAreListsWebKitCompiles() async {
        // The corpus's rules, and rules of every shape the core takes, as the core made them.
        for name in ["rules.list.json", "shapes.list.json"] {
            let json = coresList(name)
            XCTAssertFalse(json.isEmpty, "\(name) is in Fixtures/guard")
            let list = await compiled(json: json)
            XCTAssertNotNil(list, "WebKit compiles the core's \(name)")
        }
        // A list of nothing is none WebKit takes: the core makes no list of no rules.
        let nothing = await compiled(json: "[]")
        XCTAssertNil(nothing)
    }

    func testWebKitTakesThePatternsTheCoreMakesAndRefusesWhatItsGateRefuses() async {
        let taken = [
            // A host alone, a host that may go on, a separator, an end, and both.
            "^[^:]+:(//)?([^/]+\\.)?t\\.co[:/]",
            "^[^:]+:(//)?([^/]+\\.)?t\\.co[.:/]",
            "/ads[^a-zA-Z0-9_.%-]",
            "/ads$",
            "/ads[^a-zA-Z0-9_.%-]$",
            // Every mark said as itself.
            "/a\\+b\\(c\\)\\[d\\]\\{e\\}\\.f\\?g\\$h\\|i\\^j\\\\k",
            "^https?://",
            "^wss?://",
            "example\\.com/ad\\?x=1&y=2",
            "-ad-unit-",
            "a b",
            ".*",
        ]
        for pattern in taken {
            let list = await compiled([rule(pattern)])
            XCTAssertNotNil(list, "WebKit takes \(pattern)")
        }
        // An "or", a count, a class by letter, a word's edge, a beginning or an end in the
        // middle, what is not ASCII, and nothing: one of these in a list, and the list is none.
        for pattern in ["a|b", "a{2}", "\\d", "\\b", "a^b", "a$b", "bücher", ""] {
            let list = await compiled([rule("/fine"), rule(pattern)])
            XCTAssertNil(list, "WebKit refuses a list with \(pattern)")
        }
    }

    func testWebKitTakesSitesThatAreHostsInSmallAsciiLettersAndOneKindOfThemToARule() async {
        for site in ["*localhost", "*127.0.0.1", "*xn--bcher-kva.de", "*a-b.example.co.uk", "*a_b.example.com", "example.com"] {
            let wanted = await compiled([rule("/x", ",\"if-domain\":[\"\(site)\"]")])
            XCTAssertNotNil(wanted, "WebKit takes the site \(site)")
            let unwanted = await compiled([rule("/x", ",\"unless-domain\":[\"\(site)\"]")])
            XCTAssertNotNil(unwanted, "WebKit takes the site \(site), for where a rule is not")
        }
        for site in ["*Example.com", "*bücher.de", ""] {
            let list = await compiled([rule("/x", ",\"if-domain\":[\"\(site)\"]")])
            XCTAssertNil(list, "WebKit refuses the site \(site)")
        }
        // Sites a rule is for and sites it is not, at once: refused.
        let both = await compiled([rule("/x", ",\"if-domain\":[\"*a.example.com\"],\"unless-domain\":[\"*b.example.com\"]")])
        XCTAssertNil(both)
    }

    func testWebKitKnowsEachKindTheCoreNamesAndRefusesAListThatNamesAnother() async {
        let kinds = [
            "top-document", "child-document", "document", "image", "style-sheet", "script", "font", "media",
            "fetch", "websocket", "ping", "other", "raw",
        ]
        for kind in kinds {
            let list = await compiled([rule("/x", kinds: [kind])])
            XCTAssertNotNil(list, "WebKit knows the kind \(kind)")
        }
        let unknown = await compiled([rule("/x", kinds: ["script", "object"])])
        XCTAssertNil(unknown, "a kind WebKit does not know, and the list is none")
        // An action it does not know, the same.
        let action = await compiled(json: "[{\"action\":{\"type\":\"redirect\"},\"trigger\":{\"url-filter\":\"/x\"}}]")
        XCTAssertNil(action)
    }

    // MARK: What a rule for each kind holds for

    private let kindsLoads: Set = ["/kinds/style", "/kinds/face", "/kinds/picture", "/kinds/frame", "/kinds/script", "/kinds/data"]
    private let otherLoads: Set = ["/loads/fetched", "/loads/asked", "/loads/socket", "/loads/beacon"]

    /// What two pages that between them make a load of each kind were not asked for, under a
    /// rule for `kinds` (every kind, for none) that matches everything they load. `refused` is
    /// what is expected: the rest is waited for.
    private func notAsked(under kinds: [String], expecting refused: Set<String>) async -> Set<String> {
        let rules = kinds.isEmpty ? [rule("/kinds/"), rule("/loads/")] : [rule("/kinds/", kinds: kinds), rule("/loads/", kinds: kinds)]
        let view = await webView(under: list(rules))
        var mark = site.requests.count
        let kindsShown = await show(view, site.url("/kinds"), titled: "Kinds")
        XCTAssertTrue(kindsShown, "the page itself, under a rule for \(kinds)")
        let kindsAsked = await asked(under: "/kinds/", since: mark, expecting: kindsLoads.subtracting(refused))
        mark = site.requests.count
        let loadsShown = await show(view, site.url("/loads"), titled: "Loads made")
        XCTAssertTrue(loadsShown, "the page of loads, under a rule for \(kinds)")
        let loadsAsked = await asked(under: "/loads/", since: mark, expecting: otherLoads.subtracting(refused))
        // (A film is not in this: WebKit fetches none for a web view nobody sees.)
        return kindsLoads.union(otherLoads).subtracting(kindsAsked).subtracting(loadsAsked)
    }

    func testARuleForAKindOfDocumentOrOfWhatAPageShowsHoldsForThatKindAlone() async {
        let cases: [([String], Set<String>)] = [
            (["child-document"], ["/kinds/frame"]),
            // "A document" is a frame too. A page's own is not one of these loads.
            (["document"], ["/kinds/frame"]),
            (["top-document"], []),
            (["image"], ["/kinds/picture"]),
            (["style-sheet"], ["/kinds/style"]),
            (["script"], ["/kinds/script"]),
            (["font"], ["/kinds/face"]),
        ]
        for (kinds, refused) in cases {
            let found = await notAsked(under: kinds, expecting: refused)
            XCTAssertEqual(found, refused, "a rule for \(kinds)")
        }
        // A rule that names no kind is for every kind.
        let every = kindsLoads.union(otherLoads)
        let found = await notAsked(under: [], expecting: every)
        XCTAssertEqual(found, every, "a rule that names no kind")
    }

    func testARuleForAKindOfLoadWithNoKindOfItsOwnHoldsForThatKindAlone() async {
        let cases: [([String], Set<String>)] = [
            // What a script fetches, in both ways there are.
            (["fetch"], ["/kinds/data", "/loads/fetched", "/loads/asked"]),
            (["websocket"], ["/loads/socket"]),
            // A beacon has no kind to WebKit: it is "other", and no ping.
            (["other"], ["/loads/beacon"]),
            (["ping"], []),
            (["ping", "other"], ["/loads/beacon"]),
            // "Raw" is all of them: what the blocker library writes for what a script fetches,
            // and why the core names the kinds itself.
            (["raw"], ["/kinds/data", "/loads/fetched", "/loads/asked", "/loads/socket", "/loads/beacon"]),
        ]
        for (kinds, refused) in cases {
            let found = await notAsked(under: kinds, expecting: refused)
            XCTAssertEqual(found, refused, "a rule for \(kinds)")
        }
    }

    // MARK: A page's own document, and the order

    func testAPagesOwnDocumentIsRefusedByARuleForEveryKindUnlessTheListsLastRuleUndoesIt() async {
        // A rule that names no kind is for a page's own document too: the site is not asked.
        var mark = site.headers(of: "/landed").count
        var view = await webView(under: list([rule("/landed")]))
        var shown = await show(view, site.url("/landed"), titled: "Landed", seconds: 3)
        XCTAssertFalse(shown, "the page is refused")
        XCTAssertEqual(site.headers(of: "/landed").count, mark)

        // With the list's last rule, as the core writes it, it is not.
        view = await webView(under: list([rule("/landed"), forAPagesOwnDocument]))
        shown = await show(view, site.url("/landed"), titled: "Landed")
        XCTAssertTrue(shown, "the page, with the list's last rule")
        XCTAssertEqual(site.headers(of: "/landed").count, mark + 1)

        // And that rule is for the page's own document alone: a frame of the page's own site
        // is refused all the same, while the page that holds it, which a rule matches too, is
        // shown.
        mark = site.headers(of: "/kinds/frame").count
        var since = site.requests.count
        view = await webView(under: list([rule("/kinds/frame", kinds: ["child-document"]), rule("/kinds$"), forAPagesOwnDocument]))
        shown = await show(view, site.url("/kinds"), titled: "Kinds")
        XCTAssertTrue(shown)
        _ = await asked(under: "/kinds/", since: since, expecting: ["/kinds/script"])
        XCTAssertEqual(site.headers(of: "/kinds/frame").count, mark, "the frame is refused")

        // The last rule as the blocker library writes it (a document of the page's own site)
        // lets that frame through: why the core writes its own.
        let librarys = rule(".*", ",\"resource-type\":[\"document\"],\"load-type\":[\"first-party\"]", undoes: true)
        since = site.requests.count
        view = await webView(under: list([rule("/kinds/frame", kinds: ["document"]), librarys]))
        await show(view, site.url("/kinds"), titled: "Kinds")
        _ = await asked(under: "/kinds/", since: since, expecting: ["/kinds/frame"])
        XCTAssertEqual(site.headers(of: "/kinds/frame").count, mark + 1, "the library's last rule lets it through")
    }

    /// How many times the picture of the page of kinds was asked for by a page under `lists`.
    private func pictureAsked(under lists: [WKContentRuleList]) async -> Int {
        let before = site.headers(of: "/kinds/picture").count
        let since = site.requests.count
        let view = webView(under: lists)
        await show(view, site.url("/kinds"), titled: "Kinds")
        _ = await asked(under: "/kinds/", since: since, expecting: ["/kinds/script"])
        return site.headers(of: "/kinds/picture").count - before
    }

    func testRulesAreActedOnFromTheLastAndOneThatUndoesEndsThat() async {
        let refuses = rule("/kinds/picture")
        let undoes = rule("/kinds/picture", undoes: true)
        // An exception after a rule undoes it; before it, it undoes nothing.
        var count = await pictureAsked(under: list([refuses, undoes]))
        XCTAssertEqual(count, 1, "a rule, then its exception: allowed")
        count = await pictureAsked(under: list([undoes, refuses]))
        XCTAssertEqual(count, 0, "an exception, then a rule: refused")
        // So a rule nothing undoes goes after the exceptions.
        count = await pictureAsked(under: list([refuses, undoes, refuses, forAPagesOwnDocument]))
        XCTAssertEqual(count, 0)

        // A pattern is found whatever the case of the address, unless the rule says otherwise.
        count = await pictureAsked(under: list([rule("/KINDS/Picture")]))
        XCTAssertEqual(count, 0, "whatever the case")
        count = await pictureAsked(under: list([rule("/KINDS/Picture", ",\"url-filter-is-case-sensitive\":true")]))
        XCTAssertEqual(count, 1, "letter for letter, where the rule says so")
    }

    func testAnExceptionOfOneListUndoesNoRuleOfAnother() async {
        // Two lists on one web view do not know of each other: in whichever order they were
        // attached, the rule of the one holds whatever the other excepts. (076 D4's cost.)
        let rules = await list([rule("/kinds/picture")])
        let exceptions = await list([rule("/kinds/picture", undoes: true)])
        var count = await pictureAsked(under: rules + exceptions)
        XCTAssertEqual(count, 0, "the rule's list first")
        count = await pictureAsked(under: exceptions + rules)
        XCTAssertEqual(count, 0, "the exception's list first")
    }
}
