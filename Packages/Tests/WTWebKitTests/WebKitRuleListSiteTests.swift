// WebKit's rule lists, measured (076 §5.2): whose site a request goes to, the sites a rule is
// for, a list attached or taken away as a navigation is decided, a list found again by its
// name, and the most rules a list may have.
import WebKit
import XCTest

@MainActor
final class WebKitRuleListSiteTests: RuleListTestCase {
    // MARK: Whose site

    /// Whether a page at one of this device's names is refused the picture it shows from
    /// another, under `lists`.
    private func refusedThePicture(of other: String, shownAt page: String, under lists: [WKContentRuleList]) async -> Bool {
        let before = site.headers(of: "/pixel").count
        let view = webView(under: lists)
        guard let url = URL(string: "http://\(page):\(site.port)/holds-another-site?at=\(other)") else { return false }
        view.load(URLRequest(url: url))
        // The page says in its title what its frame said, once its picture has been answered
        // or refused.
        for _ in 0 ..< Patience.steps where view.title?.hasPrefix("frame:") != true {
            try? await Task.sleep(for: .milliseconds(10))
        }
        XCTAssertEqual(view.title?.hasPrefix("frame:"), true, "the page at \(page) that holds \(other)")
        try? await Task.sleep(for: .milliseconds(300))
        return site.headers(of: "/pixel").count == before
    }

    func testThisDevicesTwoNamesAreEachOthersOtherSite() async {
        let others = await list([rule("/pixel", ",\"load-type\":[\"third-party\"]")])
        let own = await list([rule("/pixel", ",\"load-type\":[\"first-party\"]")])
        // 127.0.0.1 and localhost are two sites, either way round; each is its own.
        for (page, other, another) in [
            ("127.0.0.1", "localhost", true),
            ("localhost", "127.0.0.1", true),
            ("127.0.0.1", "127.0.0.1", false),
            ("localhost", "localhost", false),
        ] {
            var refused = await refusedThePicture(of: other, shownAt: page, under: others)
            XCTAssertEqual(refused, another, "another site's alone: \(page) shows \(other)")
            refused = await refusedThePicture(of: other, shownAt: page, under: own)
            XCTAssertEqual(refused, !another, "its own site's alone: \(page) shows \(other)")
        }
    }

    func testUnderNoKnownSuffixAHostsOwnSiteIsItselfAndWhatIsUnderIt() async {
        // WebKit's own way for names under no suffix it knows, which is not the core's (to
        // which what is registered is the last two labels, for both of a pair): to a page, a
        // host under its own is its own site's; the host above it is another's.
        let others = await list([rule("/pixel", ",\"load-type\":[\"third-party\"]")])
        for (page, other, another) in [
            ("localhost", "a.localhost", false),
            ("a.localhost", "localhost", true),
            ("a.localhost", "b.a.localhost", false),
            ("b.a.localhost", "a.localhost", true),
            ("a.localhost", "b.localhost", true),
        ] {
            let refused = await refusedThePicture(of: other, shownAt: page, under: others)
            XCTAssertEqual(refused, another, "\(page) shows \(other)")
        }
    }

    func testARulesSitesAreThePagesHostAndWithAStarThoseUnderIt() async {
        let hosts = ["127.0.0.1", "localhost", "a.localhost", "b.a.localhost"]
        let cases: [(String, Set<String>)] = [
            // With a star: the host and every host under it.
            (",\"if-domain\":[\"*localhost\"]", ["localhost", "a.localhost", "b.a.localhost"]),
            (",\"if-domain\":[\"*a.localhost\"]", ["a.localhost", "b.a.localhost"]),
            (",\"if-domain\":[\"*127.0.0.1\"]", ["127.0.0.1"]),
            // Without: that host alone.
            (",\"if-domain\":[\"localhost\"]", ["localhost"]),
            // And where a rule is not.
            (",\"unless-domain\":[\"*localhost\"]", ["127.0.0.1"]),
        ]
        for (sites, expected) in cases {
            let lists = await list([rule("/kinds/picture", sites)])
            var refusedAt: Set<String> = []
            for host in hosts {
                let before = site.headers(of: "/kinds/picture").count
                let since = site.requests.count
                let view = webView(under: lists)
                await show(view, "http://\(host):\(site.port)/kinds", titled: "Kinds")
                _ = await asked(under: "/kinds/", since: since, expecting: ["/kinds/script"])
                if site.headers(of: "/kinds/picture").count == before {
                    refusedAt.insert(host)
                }
            }
            XCTAssertEqual(refusedAt, expected, "a rule with \(sites)")
        }
    }

    // MARK: Attached and taken away

    /// Does something to a web view as each navigation of its page is decided.
    private final class AtTheDecision: NSObject, WKNavigationDelegate {
        var act: (@MainActor (WKWebView) -> Void)?

        func webView(_ webView: WKWebView, decidePolicyFor navigationAction: WKNavigationAction) async -> WKNavigationActionPolicy {
            if navigationAction.targetFrame?.isMainFrame == true {
                act?(webView)
            }
            return .allow
        }
    }

    /// What of the page of kinds a web view was not asked for by its next load of it.
    private func notAskedForKinds(by view: WKWebView, _ address: String, expecting refused: Set<String>) async -> Set<String> {
        let all: Set = ["/kinds/style", "/kinds/picture", "/kinds/frame", "/kinds/script", "/kinds/data"]
        let since = site.requests.count
        await show(view, address, titled: "Kinds")
        let found = await asked(under: "/kinds/", since: since, expecting: all.subtracting(refused))
        return all.subtracting(found)
    }

    func testAListAttachedAsANavigationIsDecidedHoldsForThatPageAndOneTakenAwayDoesNot() async {
        let lists = await list([rule("/kinds/picture"), rule("/kinds/data")])
        guard let list = lists.first else { return }
        let refused: Set = ["/kinds/picture", "/kinds/data"]
        let view = webView(under: [])
        let decider = AtTheDecision()
        view.navigationDelegate = decider

        // Attached as the navigation is decided: the page that follows is under it.
        decider.act = { $0.configuration.userContentController.add(list) }
        var found = await notAskedForKinds(by: view, site.url("/kinds"), expecting: refused)
        XCTAssertEqual(found, refused, "attached at the decision")

        // Taken away as the next is decided: that page is under nothing.
        decider.act = { $0.configuration.userContentController.removeAllContentRuleLists() }
        found = await notAskedForKinds(by: view, site.url("/kinds?again"), expecting: [])
        XCTAssertEqual(found, [], "taken away at the decision")

        // Attached under a page that is on the screen: it holds at once for what the page asks
        // for next; and taken away, at once not.
        decider.act = nil
        view.configuration.userContentController.add(list)
        var before = site.headers(of: "/kinds/data").count
        _ = try? await view.evaluateJavaScript("fetch('/kinds/data').catch(function () {}); fetch('/pixel?under'); 1")
        for _ in 0 ..< Patience.steps where !site.requests.contains("/pixel") {
            try? await Task.sleep(for: .milliseconds(10))
        }
        try? await Task.sleep(for: .milliseconds(300))
        XCTAssertEqual(site.headers(of: "/kinds/data").count, before, "attached under a page")
        view.configuration.userContentController.removeAllContentRuleLists()
        before = site.headers(of: "/kinds/data").count
        _ = try? await view.evaluateJavaScript("fetch('/kinds/data').catch(function () {}); 1")
        for _ in 0 ..< Patience.steps where site.headers(of: "/kinds/data").count == before {
            try? await Task.sleep(for: .milliseconds(10))
        }
        XCTAssertEqual(site.headers(of: "/kinds/data").count, before + 1, "taken away under a page")

        // And a reload with it attached is under it: a switch that is turned reloads the tab.
        view.configuration.userContentController.add(list)
        let since = site.requests.count
        view.reload()
        let all: Set = ["/kinds/style", "/kinds/picture", "/kinds/frame", "/kinds/script", "/kinds/data"]
        let asked = await asked(under: "/kinds/", since: since, expecting: all.subtracting(refused))
        XCTAssertEqual(all.subtracting(asked), refused, "reloaded with it attached")
    }

    // MARK: Kept, and how many

    func testACompiledListIsFoundAgainByItsNameAndOneNeverMadeIsNot() async throws {
        let made = await compiled([rule("/kinds/picture")], named: "guard-found-again")
        XCTAssertNotNil(made)
        // Another store on the same folder, as an app that has started again has.
        let later = try XCTUnwrap(WKContentRuleListStore(url: folder))
        let found = try await later.contentRuleList(forIdentifier: "guard-found-again")
        let list = try XCTUnwrap(found)
        XCTAssertEqual(list.identifier, "guard-found-again")
        // It is the list: a page under it is not asked for the picture.
        let view = webView(under: [list])
        let before = site.headers(of: "/kinds/picture").count
        let since = site.requests.count
        await show(view, site.url("/kinds"), titled: "Kinds")
        _ = await asked(under: "/kinds/", since: since, expecting: ["/kinds/script"])
        XCTAssertEqual(site.headers(of: "/kinds/picture").count, before)

        // A name nothing was compiled under is an error that says so, and no list.
        do {
            _ = try await later.contentRuleList(forIdentifier: "guard-never-made")
            XCTFail("a list nobody made was found")
        } catch {
            XCTAssertEqual((error as? WKError)?.code, .contentRuleListStoreLookUpFailed)
        }
        // The store says what it has, and a list removed from it is gone.
        var names = await later.availableIdentifiers() ?? []
        XCTAssertEqual(names, ["guard-found-again"])
        try await later.removeContentRuleList(forIdentifier: "guard-found-again")
        names = await later.availableIdentifiers() ?? []
        XCTAssertEqual(names, [])
    }

    func testAListMayHaveAHundredAndFiftyThousandRulesAndNotOneMore() async {
        // Rules for a host alone, as the core writes them. One over, and the list is none.
        let rules = (0 ..< 150_001).map { rule("^[^:]+:(//)?([^/]+\\.)?host\($0)\\.example\\.net[:/]") }
        let most = await compiled(Array(rules.dropLast()))
        XCTAssertNotNil(most, "150,000 rules")
        let over = await compiled(rules)
        XCTAssertNil(over, "150,001 rules")
    }
}
