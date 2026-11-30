// What WebKit does with a rule of a list that hides what a selector names (080). These tests
// are of WebKit itself, with web views of their own: they say what the core's making of such
// rules, and the count it gives a person of them, are built on.
//
// Measured before anything was built on it (080 §3.3), on the Mac and on the iPhone simulator,
// which agree: what such a rule names is hidden from a page's first script on, in the page and
// in the frames within it; a rule for some sites is for the page a tab shows, never for a
// frame's own site; a selector WebKit will not take is left out alone, and the rest of the
// list stands; and a list taken off a web view shows what was hidden from the next load.
import WebKit
import XCTest

@MainActor
final class WebKitHidingListTests: RuleListTestCase {
    /// A rule that hides what a selector names: on every page, or with what else the trigger
    /// says (JSON, beginning with a comma).
    private func hides(_ selector: String, _ more: String = "") -> String {
        let escaped = selector.replacingOccurrences(of: "\\", with: "\\\\").replacingOccurrences(of: "\"", with: "\\\"")
        return "{\"action\":{\"type\":\"css-display-none\",\"selector\":\"\(escaped)\"},\"trigger\":{\"url-filter\":\".*\"\(more)}}"
    }

    /// Loads an address and waits for its page to say how its box is drawn: a title that
    /// begins `prefix`. What it says; or that it never did.
    private func said(_ webView: WKWebView, _ address: String, _ prefix: String = "box ") async -> String {
        guard let url = URL(string: address) else { return "no address" }
        webView.load(URLRequest(url: url))
        for _ in 0 ..< 1500 {
            if let title = webView.title, title.hasPrefix(prefix), !webView.isLoading {
                return title
            }
            try? await Task.sleep(for: .milliseconds(20))
        }
        return "never: \(webView.title ?? "-")"
    }

    /// The page with a box in it, at this device's usual name; the same page at its other
    /// name, which is another site; and a page of the usual name with that one in a frame.
    private var page: String {
        site.url("/boxed")
    }

    private var otherSite: String {
        "http://localhost:\(site.port)/boxed"
    }

    private var holdsOtherSite: String {
        site.url("/holds-another-site?frame=boxed")
    }

    private static let shown = "box block then block, kept block"
    private static let hidden = "box none then none, kept block"

    func testWhatARuleNamesIsHiddenFromThePagesFirstScriptOnInThePageAndInTheFramesWithinIt() async {
        // With no list, the box is drawn, in the page and in a frame.
        let plain = webView(under: [])
        let drawn = await said(plain, page)
        XCTAssertEqual(drawn, Self.shown)
        let drawnInAFrame = await said(plain, holdsOtherSite, "frame: ")
        XCTAssertEqual(drawnInAFrame, "frame: " + Self.shown)

        // Under a list that names it: never drawn, not even for the page's first script; and
        // what the rule does not name is drawn as it was.
        let webView = await webView(under: list([hides(".box")]))
        let inThePage = await said(webView, page)
        XCTAssertEqual(inThePage, Self.hidden)
        // In a frame of another site within the page, and in one of the page's own site.
        let inAnothersFrame = await said(webView, holdsOtherSite, "frame: ")
        XCTAssertEqual(inAnothersFrame, "frame: " + Self.hidden)
        let inItsOwnFrame = await said(webView, site.url("/holds-another-site?frame=boxed&at=127.0.0.1"), "frame: ")
        XCTAssertEqual(inItsOwnFrame, "frame: " + Self.hidden)
    }

    func testARuleForSomeSitesIsForThePageATabShowsAndNotForAFramesOwnSite() async {
        // For the site of the page a tab shows: hidden in that page, and in another site's
        // frame within it; not in a page of the other site itself.
        for domain in ["127.0.0.1", "*127.0.0.1"] {
            let webView = await webView(under: list([hides(".box", ",\"if-domain\":[\"\(domain)\"]")]))
            let inThePage = await said(webView, page)
            XCTAssertEqual(inThePage, Self.hidden, domain)
            let inAFrame = await said(webView, holdsOtherSite, "frame: ")
            XCTAssertEqual(inAFrame, "frame: " + Self.hidden, "a frame is part of the page it is in: \(domain)")
            let atTheOther = await said(webView, otherSite)
            XCTAssertEqual(atTheOther, Self.shown, domain)
        }
        // For the frame's own site: hidden in a page of that site, and not in its frame
        // within a page of another.
        var webView = await webView(under: list([hides(".box", ",\"if-domain\":[\"localhost\"]")]))
        var atTheOther = await said(webView, otherSite)
        XCTAssertEqual(atTheOther, Self.hidden)
        var inAFrame = await said(webView, holdsOtherSite, "frame: ")
        XCTAssertEqual(inAFrame, "frame: " + Self.shown, "the frame's own site is not asked about")
        var inThePage = await said(webView, page)
        XCTAssertEqual(inThePage, Self.shown)

        // And for every site but one: the same, the other way about.
        webView = await self.webView(under: list([hides(".box", ",\"unless-domain\":[\"127.0.0.1\"]")]))
        inThePage = await said(webView, page)
        XCTAssertEqual(inThePage, Self.shown)
        inAFrame = await said(webView, holdsOtherSite, "frame: ")
        XCTAssertEqual(inAFrame, "frame: " + Self.shown, "the page is the one left out, and its frames with it")
        atTheOther = await said(webView, otherSite)
        XCTAssertEqual(atTheOther, Self.hidden)
    }

    func testASelectorWebKitWillNotTakeIsLeftOutAloneAndTheRestOfTheListStands() async {
        // What is no selector, what a style sheet would read as more than one, and what the
        // lists write that is no CSS.
        let refused = [
            ".box{", ".box}", "<<<", "", " ", ".a..b", "div[", ":nonsense", "@media", ".box; color: red",
            ".box:contains(x)", ".box:has-text(x)", ".box:upward(1)", ".box:matches-css(display: block)",
        ]
        for selector in refused {
            // Alone, it leaves no list at all.
            let alone = await compiled([hides(selector)])
            XCTAssertNil(alone, "<\(selector)> alone is no list")
            // Beside a rule that hides and one that refuses: the list stands, and both hold.
            guard let beside = await compiled([hides(selector), hides(".box"), rule("/kinds/picture")]) else {
                XCTFail("<\(selector)> took the whole list with it")
                continue
            }
            let webView = webView(under: [beside])
            let inThePage = await said(webView, page)
            XCTAssertEqual(inThePage, Self.hidden, "<\(selector)>")
        }
        // The rule that refuses beside them holds too: seen once, for the last of them.
        if let beside = await compiled([hides("<<<"), hides(".box"), rule("/kinds/picture")]) {
            let webView = webView(under: [beside])
            let before = site.requests.count(where: { $0 == "/kinds/picture" })
            let loaded = await show(webView, site.url("/kinds"), titled: "Kinds")
            XCTAssertTrue(loaded)
            let after = site.requests.count(where: { $0 == "/kinds/picture" })
            XCTAssertEqual(after, before, "the rule for requests beside a selector that was left out")
        }
    }

    /// The core counts a rule that hides as in force when it keeps it (080 D5). WebKit leaves
    /// out a selector it will not take and says nothing of it, so the count is right only
    /// while WebKit takes every selector the core keeps: each rule of the core's own list of
    /// every kind it takes (`Fixtures/guard/hides.list.json`, made and held fresh by the
    /// core's tests) is given to WebKit alone, where one it would leave out is no list.
    func testEveryRuleThatHidesWhichTheCoreKeepsIsOneWebKitTakes() async throws {
        let json = coresList("hides.list.json")
        XCTAssertFalse(json.isEmpty, "hides.list.json is in Fixtures/guard")
        let whole = await compiled(json: json)
        XCTAssertNotNil(whole, "WebKit compiles the core's list of what hides")

        let rules = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(json.utf8)) as? [[String: Any]])
        XCTAssertGreaterThan(rules.count, 50, "one of every kind")
        for rule in rules {
            let action = rule["action"] as? [String: Any]
            XCTAssertEqual(action?["type"] as? String, "css-display-none")
            let selector = action?["selector"] as? String ?? "?"
            let alone = try String(data: JSONSerialization.data(withJSONObject: [rule]), encoding: .utf8) ?? ""
            let taken = await compiled(json: alone)
            XCTAssertNotNil(taken, "the core keeps <\(selector)>, and WebKit leaves it out")
        }
        // And the whole list hides what its first rule names, in a page.
        if let whole {
            let webView = webView(under: [whole])
            let inThePage = await said(webView, page)
            XCTAssertEqual(inThePage, Self.hidden)
        }
    }

    func testSelectorsOfManyKindsAreTaken() async {
        // What a person or a list might write that is CSS: each is a list by itself.
        let taken = [
            ".box", "#box", "div.box", ".box, .other", "div.box > p", "body .box", "[class=\"box\"]", "[class^='b']", "a[href*=\"ads\" i]",
            ".box:not(.kept)", ".box:has(p)", "div:has(> .box)", ".box:is(div)", ".box:where(div)", ".box:nth-child(1)",
            ".box:nth-of-type(2n+1)", ".box:hover", "html:root .box", "*",
        ]
        for selector in taken {
            let alone = await compiled([hides(selector)])
            XCTAssertNotNil(alone, "<\(selector)>")
        }
        // And many at once, as rules and as one rule's selector.
        let many = (0 ..< 2000).map { ".c\($0)" }
        let rules = await compiled(many.map { hides($0) } + [hides(".box")])
        let one = await compiled([hides((many + [".box"]).joined(separator: ", "))])
        for made in [rules, one] {
            guard let made else {
                XCTFail("two thousand selectors were not taken")
                continue
            }
            let webView = webView(under: [made])
            let inThePage = await said(webView, page)
            XCTAssertEqual(inThePage, Self.hidden)
        }
    }

    /// The core's list ends with a rule that undoes every rule before it for a page's own
    /// document, which Guard never refuses (076). That rule undoes what hides, too, where it
    /// stands after it: so what hides goes after that rule, where it holds for the page and
    /// for its frames alike.
    func testWhatHidesStandsAfterTheRuleThatLetsAPagesOwnDocumentByOrIsUndoneWithTheRest() async {
        // Before it: undone for the page a tab shows. (A frame's document is no page's own,
        // and what hides holds there.)
        let before = await webView(under: list([rule("/kinds/picture"), hides(".box"), forAPagesOwnDocument]))
        let undone = await said(before, page)
        XCTAssertEqual(undone, Self.shown, "undone with the rules before it")
        let inAFrame = await said(before, holdsOtherSite, "frame: ")
        XCTAssertEqual(inAFrame, "frame: " + Self.hidden)

        // After it: hidden in the page, and in a frame; and the rule that refuses holds as
        // it did.
        let after = await webView(under: list([rule("/kinds/picture"), forAPagesOwnDocument, hides(".box")]))
        let held = await said(after, page)
        XCTAssertEqual(held, Self.hidden)
        let heldInAFrame = await said(after, holdsOtherSite, "frame: ")
        XCTAssertEqual(heldInAFrame, "frame: " + Self.hidden)
        let asked = site.requests.count(where: { $0 == "/kinds/picture" })
        let loaded = await show(after, site.url("/kinds"), titled: "Kinds")
        XCTAssertTrue(loaded, "the page's own document is not refused")
        XCTAssertEqual(site.requests.count(where: { $0 == "/kinds/picture" }), asked, "and its picture is")
    }

    func testAListTakenOffAWebViewShowsWhatWasHiddenFromTheNextLoadAndNotBefore() async {
        let lists = await list([hides(".box")])
        let webView = webView(under: lists)
        let under = await said(webView, page)
        XCTAssertEqual(under, Self.hidden)

        // Taken off: the page that is there stays as it was drawn, and the next is as written.
        webView.configuration.userContentController.remove(lists[0])
        let still = try? await webView.evaluateJavaScript("getComputedStyle(document.getElementById('box')).display") as? String
        XCTAssertEqual(still, "none", "a page that is open is not reached into")
        let next = await said(webView, page + "?again=1")
        XCTAssertEqual(next, Self.shown)

        // Put back: the same, the other way.
        webView.configuration.userContentController.add(lists[0])
        let notYet = try? await webView.evaluateJavaScript("getComputedStyle(document.getElementById('box')).display") as? String
        XCTAssertEqual(notYet, "block")
        let after = await said(webView, page + "?again=2")
        XCTAssertEqual(after, Self.hidden)
    }
}
