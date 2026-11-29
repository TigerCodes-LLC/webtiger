// The adapter suite's WebKit run for Guard (076): the list of rules the core hands over is
// the one WebKit holds a page's requests against, in every web view, where the core says
// Guard is on for the page and nowhere else. What is tested is the adapter: the lists here
// are written by hand, as WebKit reads them, and what the core makes of Guard's rules is
// tested in the core (and held against WebKit in WebKitRuleListTests).
import WebKit
import WTContract
import WTCoreClient
import WTWebKit
import XCTest

@MainActor
final class WebKitGuardTests: RuleListTestCase {
    /// What the page of kinds fetches (a film apart, which WebKit fetches for nobody who
    /// cannot see it).
    private let everything: Set = ["/kinds/style", "/kinds/face", "/kinds/picture", "/kinds/frame", "/kinds/script", "/kinds/data"]
    private let butThePicture: Set = ["/kinds/style", "/kinds/face", "/kinds/frame", "/kinds/script", "/kinds/data"]
    private let here = "127.0.0.1"
    private let there = "localhost"

    /// The site by its other name: another site's pages, to WebKit and to the core.
    private var elsewhere: String {
        "http://localhost:\(site.port)"
    }

    /// A list as the core hands one over: rules that refuse what these patterns find, and
    /// then the list's last rule, for a page's own document.
    private func handed(refusing patterns: [String], named name: String? = nil) -> WTGuardRuleList {
        var list = WTGuardRuleList()
        list.rules = "[" + (patterns.map { rule($0) } + [forAPagesOwnDocument]).joined(separator: ",") + "]"
        list.name = name ?? "guard-test-\(UUID().uuidString.lowercased())"
        list.kept = UInt32(patterns.count)
        return list
    }

    /// Hands an engine a list, as the core does: "ack", or the code it was refused with.
    @discardableResult
    private func hand(_ list: WTGuardRuleList, to engine: WebKitEngine? = nil) async -> String {
        switch await (engine ?? self.engine).answer(.guardRuleList(list)) {
        case .ack: "ack"
        case let .error(error): error.code
        default: "another answer"
        }
    }

    /// How many times each thing the page of kinds fetches has been asked for, of the site
    /// by the name `host`.
    private func counts(_ host: String) -> [String: Int] {
        Dictionary(uniqueKeysWithValues: everything.map { path in
            (path, site.headers(of: path).count { $0["host"]?.hasPrefix(host + ":") == true })
        })
    }

    /// What the site was asked for by the name `host` since `before`, of what the page of
    /// kinds fetches, once all of `expected` has been asked for and half a second more has
    /// gone by: what is not there then was not asked for.
    private func asked(of host: String, since before: [String: Int], expecting expected: Set<String>) async -> Set<String> {
        let now = {
            let counts = self.counts(host)
            return Set(self.everything.filter { (counts[$0] ?? 0) > (before[$0] ?? 0) })
        }
        // (Not `for … where`: that goes on to the last step, asking each time.)
        for _ in 0 ..< Patience.steps {
            if expected.isSubset(of: now()) {
                break
            }
            try? await Task.sleep(for: .milliseconds(10))
        }
        try? await Task.sleep(for: .milliseconds(500))
        return now()
    }

    /// Sends a web view to an address, or with none has it load its page again; and says
    /// what the page of kinds then asked the site for, by the name `host`.
    private func fetched(by id: UInt64, at address: String?, of host: String, expecting expected: Set<String>) async -> Set<String> {
        let before = counts(host)
        if let address {
            await load(id, address)
        } else {
            await command(id, .reload)
        }
        return await asked(of: host, since: before, expecting: expected)
    }

    /// Whether the page in a web view fetches `/kinds/data` when its script asks for it now.
    private func fetchesData(_ id: UInt64) async -> Bool {
        let before = site.headers(of: "/kinds/data").count
        await run("fetch('/kinds/data').catch(function () {})", in: id)
        for _ in 0 ..< 100 {
            if site.headers(of: "/kinds/data").count > before {
                break
            }
            try? await Task.sleep(for: .milliseconds(10))
        }
        return site.headers(of: "/kinds/data").count > before
    }

    // MARK: The list

    func testAPageIsHeldAgainstTheListTheCoreHandedOverInAWebViewMadeBeforeItAndInOneMadeAfter() async {
        // Before any list: everything the page fetches is asked for, and the core is asked
        // nothing, there being nothing to put the web view under.
        await create(1)
        var found = await fetched(by: 1, at: site.url("/kinds"), of: here, expecting: everything)
        XCTAssertEqual(found, everything)
        XCTAssertEqual(core.askedGuard, [])

        // The core hands a list over: it is in force when the adapter has answered, in the
        // web view there was. Its page, loaded again, does not ask for its picture.
        let answer = await hand(handed(refusing: ["/kinds/picture"]))
        XCTAssertEqual(answer, "ack")
        XCTAssertEqual(core.askedGuard, [GuardAsked(page: site.url("/kinds"), webViewID: 1)], "asked about the page that web view shows")
        found = await fetched(by: 1, at: nil, of: here, expecting: butThePicture)
        XCTAssertEqual(found, butThePicture)
        XCTAssertEqual(lastTitle(1), "Kinds", "the page itself is shown: a page's own document is held against nothing")

        // And in a web view made after.
        await create(2)
        found = await fetched(by: 2, at: site.url("/kinds"), of: here, expecting: butThePicture)
        XCTAssertEqual(found, butThePicture)
        XCTAssertTrue(core.askedGuard.contains(GuardAsked(page: site.url("/kinds"), webViewID: 2)), "asked as the web view was sent there")
    }

    func testAnotherListTakesTheOldOnesPlaceAtOnceAndNoListTakesItAway() async {
        let first = handed(refusing: ["/kinds/picture"])
        await hand(first)
        await create(1)
        var found = await fetched(by: 1, at: site.url("/kinds"), of: here, expecting: butThePicture)
        XCTAssertEqual(found, butThePicture)

        // The same rules, handed over again (the core hands them over each time they are
        // set): the list stays where it is.
        let again = await hand(first)
        XCTAssertEqual(again, "ack")
        found = await fetched(by: 1, at: nil, of: here, expecting: butThePicture)
        XCTAssertEqual(found, butThePicture, "the same rules again")

        // Other rules: the picture is asked for again, and the style sheet is not.
        let butTheStyle = everything.subtracting(["/kinds/style"])
        await hand(handed(refusing: ["/kinds/style"]))
        found = await fetched(by: 1, at: nil, of: here, expecting: butTheStyle)
        XCTAssertEqual(found, butTheStyle)

        // Under the page as it stands, with nothing loaded again: what it asks for next is
        // held against the list there is now.
        var fetches = await fetchesData(1)
        XCTAssertTrue(fetches, "nothing refuses it yet")
        await hand(handed(refusing: ["/kinds/data"]))
        fetches = await fetchesData(1)
        XCTAssertFalse(fetches, "refused, by the list handed over since the page loaded")

        // No rules: said with no name and no list. Nothing is held against anything.
        let answer = await hand(WTGuardRuleList())
        XCTAssertEqual(answer, "ack")
        fetches = await fetchesData(1)
        XCTAssertTrue(fetches)
        found = await fetched(by: 1, at: nil, of: here, expecting: everything)
        XCTAssertEqual(found, everything)
    }

    func testAListWebKitWillNotTakeIsAnsweredWithItsCodeAndLeavesNoListInForce() async {
        await hand(handed(refusing: ["/kinds/picture"]))
        await create(1)
        var found = await fetched(by: 1, at: site.url("/kinds"), of: here, expecting: butThePicture)
        XCTAssertEqual(found, butThePicture)

        // A pattern WebKit does not take (the core lets none such into a list): the list is
        // none, the answer says so with a code, and the rules there were are not kept on.
        var bad = handed(refusing: ["a|b"])
        var answer = await hand(bad)
        XCTAssertEqual(answer, "guard.rule_list")
        found = await fetched(by: 1, at: nil, of: here, expecting: everything)
        XCTAssertEqual(found, everything, "no list is in force")
        // What is no list at all, the same.
        bad.rules = "not a list"
        answer = await hand(bad)
        XCTAssertEqual(answer, "guard.rule_list")

        // And a list WebKit takes, after one it would not, is taken as ever.
        answer = await hand(handed(refusing: ["/kinds/picture"]))
        XCTAssertEqual(answer, "ack")
        found = await fetched(by: 1, at: nil, of: here, expecting: butThePicture)
        XCTAssertEqual(found, butThePicture)
    }

    // MARK: Where Guard is on

    func testWhereTheCoreSaysGuardIsOffForAPageNothingIsHeldAndOneLoadIsWhereAChangeTakesHold() async {
        await hand(handed(refusing: ["/kinds/picture"]))
        // Off for this site's pages; on for every other page.
        core.setGuard(false, forPagesAt: site.url("/"))
        await create(1)
        var found = await fetched(by: 1, at: site.url("/kinds"), of: here, expecting: everything)
        XCTAssertEqual(found, everything, "off: nothing is held")

        // The switch is turned on, and the core has the tab load its page again (067): that
        // one load is under the rules. And off again, the same.
        core.setGuard(true, forPagesAt: site.url("/"))
        found = await fetched(by: 1, at: nil, of: here, expecting: butThePicture)
        XCTAssertEqual(found, butThePicture, "on, from the one reload")
        core.setGuard(false, forPagesAt: site.url("/"))
        found = await fetched(by: 1, at: nil, of: here, expecting: everything)
        XCTAssertEqual(found, everything, "off, from the one reload")

        // The same web view, sent to a page Guard is on for: held. And back to one it is
        // off for: not.
        found = await fetched(by: 1, at: elsewhere + "/kinds", of: there, expecting: butThePicture)
        XCTAssertEqual(found, butThePicture, "another site's page, in the same web view")
        found = await fetched(by: 1, at: site.url("/kinds"), of: here, expecting: everything)
        XCTAssertEqual(found, everything)
    }

    func testALoadAServerSendsOnToAnotherSitesPageIsUnderThatPagesSwitch() async {
        await hand(handed(refusing: ["/kinds/picture"]))
        let asking = site.url("/to-kinds-elsewhere?port=\(site.port)")
        await create(1)

        // Off for the address that was asked for, on for the page the server sent the load
        // on to: that page is held against the rules.
        core.setGuard(false, forPagesAt: site.url("/"))
        var found = await fetched(by: 1, at: asking, of: there, expecting: butThePicture)
        XCTAssertEqual(found, butThePicture)
        XCTAssertTrue(core.askedGuard.contains(GuardAsked(page: elsewhere + "/kinds", webViewID: 1)), "asked about the page that came")

        // And the other way about: on for what was asked for, off for the page that came.
        core.setGuard(true, forPagesAt: site.url("/"))
        core.setGuard(false, forPagesAt: elsewhere)
        found = await fetched(by: 1, at: asking, of: there, expecting: everything)
        XCTAssertEqual(found, everything)
    }

    func testAWindowAPageOpenedIsUnderItsOwnPagesSwitchAndNotThatOfThePageThatOpenedIt() async {
        await hand(handed(refusing: ["/kinds/picture"]))
        // Off for the pages at the site's other name; on for the page that opens the window.
        core.setGuard(false, forPagesAt: elsewhere)
        await create(1)
        var found = await fetched(by: 1, at: site.url("/kinds"), of: here, expecting: butThePicture)
        XCTAssertEqual(found, butThePicture)

        // The page opens a window on a page Guard is off for: nothing of it is held.
        var before = counts(there)
        await run("window.open('\(elsewhere)/kinds')", in: 1)
        let new = await awaitWindow(askedBy: 1).newWebViewID
        found = await asked(of: there, since: before, expecting: everything)
        XCTAssertEqual(found, everything, "the window's page, where Guard is off")
        // And the page that opened it is under the rules still.
        found = await fetched(by: 1, at: nil, of: here, expecting: butThePicture)
        XCTAssertEqual(found, butThePicture, "the page that opened it, where Guard is on")

        // The other way about: off for the page that opened the window, on for the window's.
        core.setGuard(true, forPagesAt: elsewhere)
        core.setGuard(false, forPagesAt: site.url("/"))
        found = await fetched(by: 1, at: nil, of: here, expecting: everything)
        XCTAssertEqual(found, everything)
        before = counts(there)
        found = await fetched(by: new, at: nil, of: there, expecting: butThePicture)
        XCTAssertEqual(found, butThePicture, "the window's page, where Guard is on")
        found = await fetched(by: 1, at: nil, of: here, expecting: everything)
        XCTAssertEqual(found, everything, "the page that opened it, where Guard is off: the window's rules are not its")
    }

    func testATabThatWakesIsHeldAgainstTheRulesFromItsFirstLoadAndAgainstNoneWhereGuardIsOff() async {
        await hand(handed(refusing: ["/kinds/picture"]))
        let loginSet = newLoginSet()
        await create(1, loginSet: loginSet)
        var found = await fetched(by: 1, at: site.url("/kinds"), of: here, expecting: butThePicture)
        XCTAssertEqual(found, butThePicture)

        // The tab is put to sleep (051): its web view's state is kept, and the web view let
        // go. It wakes in a new one, made what the state says: the page is fetched again,
        // and held against the rules as it was.
        var kept = await state(of: 1)
        await destroy(1)
        await create(2, loginSet: loginSet)
        var before = counts(here)
        await restore(kept, in: 2)
        found = await asked(of: here, since: before, expecting: butThePicture)
        XCTAssertEqual(found, butThePicture, "the woken tab's page, where Guard is on")

        // Where Guard is off for the page by the time the tab wakes, it wakes held against
        // nothing.
        core.setGuard(false, forPagesAt: site.url("/"))
        kept = await state(of: 2)
        await destroy(2)
        await create(3, loginSet: loginSet)
        before = counts(here)
        await restore(kept, in: 3)
        found = await asked(of: here, since: before, expecting: everything)
        XCTAssertEqual(found, everything, "the woken tab's page, where Guard is off")
    }

    /// A web view's state, as the core asks for it when its tab is put to sleep.
    private func state(of id: UInt64) async -> Data {
        var save = WTWebViewSaveState()
        save.webViewID = id
        guard case let .webViewState(kept) = await engine.answer(.webViewSaveState(save)) else {
            XCTFail("no state of web view \(id)")
            return Data()
        }
        return kept.state
    }

    /// Makes a web view what a state says, as the core asks when a tab wakes.
    private func restore(_ state: Data, in id: UInt64) async {
        var restore = WTWebViewRestore()
        restore.webViewID = id
        restore.state = state
        restore.url = site.url("/kinds")
        _ = await engine.answer(.webViewRestore(restore))
    }

    /// Waits until a web view shows a page of the site by the name `host`, and is loading
    /// nothing.
    private func arrive(_ id: UInt64, at host: String, file: StaticString = #filePath, line: UInt = #line) async {
        for _ in 0 ..< Patience.steps {
            if let webView = engine.webView(for: id), webView.url?.host() == host, !webView.isLoading {
                let shown = try? await webView.evaluateJavaScript("document.readyState + ' ' + location.hostname") as? String
                if shown == "complete \(host)" {
                    return
                }
            }
            try? await Task.sleep(for: .milliseconds(10))
        }
        XCTFail("web view \(id) never showed a page at \(host)", file: file, line: line)
    }

    func testGoingBackAndForwardEachPageIsUnderItsOwnSwitch() async {
        await hand(handed(refusing: ["/kinds/data"]))
        // Off for the pages at the site's other name; on for the rest.
        core.setGuard(false, forPagesAt: elsewhere)
        await create(1)
        await load(1, site.url("/kinds"))
        await arrive(1, at: here)
        var fetches = await fetchesData(1)
        XCTAssertFalse(fetches, "on, for the first page")
        await load(1, elsewhere + "/kinds")
        await arrive(1, at: there)
        fetches = await fetchesData(1)
        XCTAssertTrue(fetches, "off, for the second")

        // Back, to the page Guard is on for, which WebKit may show from what it kept of it
        // and fetch nothing: what that page asks for now is held against the rules.
        await command(1, .back)
        await arrive(1, at: here)
        fetches = await fetchesData(1)
        XCTAssertFalse(fetches, "back, where Guard is on")
        // And forward, to the one it is off for.
        await command(1, .forward)
        await arrive(1, at: there)
        fetches = await fetchesData(1)
        XCTAssertTrue(fetches, "forward, where Guard is off")
    }

    // MARK: Where a compiled list is kept

    /// A web view of an engine of the test's own, in a login set that is in memory.
    private func webView(_ id: UInt64, of engine: WebKitEngine) async {
        var create = WTWebViewCreate()
        create.webViewID = id
        create.engine = .webkit
        create.loginSet.id = UUID().uuidString.lowercased()
        create.loginSet.ephemeral = true
        _ = await engine.answer(.webViewCreate(create))
    }

    private func gone(_ id: UInt64, of engine: WebKitEngine) async {
        var destroy = WTWebViewDestroy()
        destroy.webViewID = id
        _ = await engine.answer(.webViewDestroy(destroy))
    }

    func testAListCompiledBeforeIsFoundAgainByItsNameAndTheListsOfOtherRulesAreLetGo() async {
        // An engine that keeps what WebKit compiles in a folder, as the app does.
        let first = WebKitEngine(ruleLists: folder)
        first.attach(core)
        let list = handed(refusing: ["/kinds/picture"], named: "guard-test-kept")
        var answer = await hand(list, to: first)
        XCTAssertEqual(answer, "ack")
        var kept = await store?.availableIdentifiers()
        XCTAssertEqual(kept, ["guard-test-kept"])

        // The app, started again: another engine on that folder. The name is the list:
        // handed that name with what WebKit would never compile, it has the list all the
        // same, and holds a page against it.
        let second = WebKitEngine(ruleLists: folder)
        second.attach(core)
        var same = list
        same.rules = "what WebKit would never compile"
        answer = await hand(same, to: second)
        XCTAssertEqual(answer, "ack", "found, and not compiled")
        await webView(7, of: second)
        let before = counts(here)
        var load = WTWebViewLoad()
        load.webViewID = 7
        load.url = site.url("/kinds")
        _ = await second.answer(.webViewLoad(load))
        let found = await asked(of: here, since: before, expecting: butThePicture)
        XCTAssertEqual(found, butThePicture)
        await gone(7, of: second)

        // Other rules: their list is kept, and the one of the rules that are nobody's any
        // more is let go. No rules: none is kept.
        answer = await hand(handed(refusing: ["/kinds/style"], named: "guard-test-other"), to: second)
        XCTAssertEqual(answer, "ack")
        kept = await store?.availableIdentifiers()
        XCTAssertEqual(kept, ["guard-test-other"])
        // A list WebKit will not take leaves none either.
        answer = await hand(handed(refusing: ["a|b"], named: "guard-test-bad"), to: second)
        XCTAssertEqual(answer, "guard.rule_list")
        kept = await store?.availableIdentifiers()
        XCTAssertEqual(kept, [])
        answer = await hand(handed(refusing: ["/kinds/style"], named: "guard-test-other"), to: second)
        answer = await hand(WTGuardRuleList(), to: second)
        XCTAssertEqual(answer, "ack")
        kept = await store?.availableIdentifiers()
        XCTAssertEqual(kept, [])
    }

    func testAnEngineGivenNoFolderKeepsItsListsAmongTheTemporaryFilesAndTakesThemWithIt() async {
        let temporary = FileManager.default.temporaryDirectory
        let folders = {
            Set(((try? FileManager.default.contentsOfDirectory(atPath: temporary.path(percentEncoded: false))) ?? [])
                .filter { $0.hasPrefix("webtiger-rule-lists-") })
        }
        let before = folders()
        var own: WebKitEngine? = WebKitEngine()
        let answer = await hand(handed(refusing: ["/kinds/picture"]), to: own)
        XCTAssertEqual(answer, "ack")
        let made = folders().subtracting(before)
        XCTAssertEqual(made.count, 1, "a folder of the engine's own")
        // The engine goes, and its folder with it: a test leaves nothing.
        own = nil
        XCTAssertTrue(folders().isDisjoint(with: made))
    }
}
