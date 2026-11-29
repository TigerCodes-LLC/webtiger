// The adapter suite's WebKit run for HTTPS first in a page's own navigations (077): which
// navigations the core is asked about, and what the adapter does where the core says one is
// to be tried at its secure address first. What is tried, and what is offered when it cannot
// be had, are the core's, and tested there; the test site speaks no TLS, so a secure address
// here is always one that cannot be had.
import WebKit
import WTContract
import WTCoreClient
import WTWebKit
import XCTest

@MainActor
final class WebKitSecureFirstTests: AdapterTestCase {
    /// Where the test site's page goes, in the clear: another of the site's names.
    private var plain: String {
        "http://https-first.localhost:\(site.port)/landed"
    }

    private var secure: String {
        "https://https-first.localhost:\(site.port)/landed"
    }

    /// Waits until a web view shows a page of a title and is loading nothing.
    private func arrive(_ id: UInt64, titled title: String, file: StaticString = #filePath, line: UInt = #line) async {
        for _ in 0 ..< Patience.steps {
            if let webView = engine.webView(for: id), webView.title == title, !webView.isLoading {
                return
            }
            try? await Task.sleep(for: .milliseconds(10))
        }
        XCTFail("web view \(id) never showed \(title)", file: file, line: line)
    }

    /// A web view at the page that goes to the clear four ways.
    private func atThePage(_ id: UInt64 = 1) async {
        await load(id, site.url("/goes-in-the-clear"))
        await arrive(id, titled: "Goes in the clear")
    }

    /// The addresses the core was asked about since `mark`, for a web view.
    private func asked(since mark: Int, by id: UInt64 = 1) -> [String] {
        core.askedSecureFirst.dropFirst(mark).filter { $0.webViewID == id }.map(\.page)
    }

    /// What the adapter said of a web view since `mark` (a count of its reports), without
    /// what a page says of itself as it loads.
    private func said(since mark: Int, by id: UInt64 = 1) -> [String] {
        names(Array(reports(id).dropFirst(mark))).filter { !["title", "history", "address"].contains($0) && !$0.hasPrefix("doing") }
    }

    /// What the core was told of navigations it said were to be tried securely, since
    /// `mark` (a count of the web view's reports).
    private func told(since mark: Int, by id: UInt64 = 1) -> [WTSecureFirstRequested] {
        reports(id).dropFirst(mark).compactMap {
            if case let .secureFirstRequested(asked) = $0 {
                asked
            } else {
                nil
            }
        }
    }

    /// The loads that ended with no page since `mark`.
    private func ended(since mark: Int, by id: UInt64 = 1) -> [WTNavigationFailed] {
        reports(id).dropFirst(mark).compactMap {
            if case let .navigationFailed(failed) = $0 {
                failed
            } else {
                nil
            }
        }
    }

    private func press(_ element: String, in id: UInt64 = 1) async {
        await run("document.getElementById('\(element)').click(); 1", in: id)
    }

    // MARK: What is asked about

    func testEachNewNavigationThatAsksForAPageIsAskedAboutAndNoOtherIs() async {
        await create(1)
        // A link, a script that sends the page on, and a form that asks for a page: each
        // asked about, at where it goes.
        for (element, address) in [("link", plain), ("script", plain), ("ask", plain + "?q=a")] {
            await atThePage()
            let mark = core.askedSecureFirst.count
            await press(element)
            await arrive(1, titled: "Landed")
            XCTAssertEqual(asked(since: mark), [address], "\(element)")
        }
        // A form that sends what is in it: not asked about, and it goes.
        await atThePage()
        var mark = core.askedSecureFirst.count
        let sent = site.headers(of: "/landed").count
        await press("send")
        await arrive(1, titled: "Landed")
        XCTAssertEqual(asked(since: mark), [], "a form that sends")
        XCTAssertEqual(site.headers(of: "/landed").count, sent + 1)

        // A step back, the page again, and a step forward: the web view's own list.
        mark = core.askedSecureFirst.count
        await command(1, .back)
        await arrive(1, titled: "Goes in the clear")
        await command(1, .reload)
        try? await Task.sleep(for: .milliseconds(300))
        await arrive(1, titled: "Goes in the clear")
        await command(1, .forward)
        await arrive(1, titled: "Landed")
        XCTAssertEqual(asked(since: mark), [], "back, again, forward")

        // An address a server sends a load on to: asked about there. (And the shell's own
        // load before it, which WebKit says of as it says of a script's.)
        mark = core.askedSecureFirst.count
        let sending = site.url("/to-the-clear?port=\(site.port)")
        await load(1, sending)
        await arrive(1, titled: "Landed")
        XCTAssertEqual(asked(since: mark), [sending, plain], "sent on by a server")

        // A tab that wakes: its state restored in a new web view is a step in a list.
        var save = WTWebViewSaveState()
        save.webViewID = 1
        guard case let .webViewState(kept) = await engine.answer(.webViewSaveState(save)) else {
            return XCTFail("no state")
        }
        await create(2)
        mark = core.askedSecureFirst.count
        var restore = WTWebViewRestore()
        restore.webViewID = 2
        restore.state = kept.state
        restore.url = plain
        _ = await engine.answer(.webViewRestore(restore))
        await arrive(2, titled: "Landed")
        XCTAssertEqual(asked(since: mark, by: 2), [], "a state restored")
    }

    func testAFramesNavigationIsNotAskedAbout() async {
        await create(1)
        let mark = core.askedSecureFirst.count
        // A page that holds a frame of another of the site's names: only the page's own
        // navigation is asked about.
        let holding = site.url("/holds-another-site")
        await load(1, holding)
        await wait(1, "the page and its frame") { self.finished($0) }
        try? await Task.sleep(for: .milliseconds(500))
        XCTAssertEqual(asked(since: mark), [holding])
    }

    // MARK: Where the core says "securely first"

    func testANavigationToBeTriedSecurelyIsRefusedTheCoreIsToldAndNothingIsAskedForInTheClear() async {
        core.setSecureFirst(true, for: plain)
        core.setSecureFirst(true, for: plain + "?q=a")
        await create(1)
        // A link and a form are a person's doing; a script's own is not.
        for (element, address, pressed) in [("link", plain, true), ("script", plain, false), ("ask", plain + "?q=a", true)] {
            await atThePage()
            let mark = reports(1).count
            let before = site.headers(of: "/landed").count
            await press(element)
            await wait(1, "the core to be told (\(element))") { _ in !self.told(since: mark).isEmpty }
            try? await Task.sleep(for: .milliseconds(500))

            let told = told(since: mark)
            XCTAssertEqual(told.map(\.url), [address], "\(element)")
            XCTAssertEqual(told.map(\.userGesture), [pressed], "\(element)")
            // Nothing else is said: nothing of the web view's own was under way, and
            // nothing ended. The page is where it was, and the site was asked for nothing.
            XCTAssertEqual(said(since: mark), ["secure first"], "\(element)")
            XCTAssertEqual(lastTitle(1), "Goes in the clear")
            XCTAssertEqual(engine.webView(for: 1)?.url?.absoluteString, site.url("/goes-in-the-clear"))
            XCTAssertEqual(site.headers(of: "/landed").count, before, "\(element): nothing in the clear")
        }

        // The core then loads the secure address, as a page's load: asked for securely,
        // and (here) not to be had. The page, and its list, are as they were.
        let mark = reports(1).count
        let hellos = site.secureHellos
        let behind = engine.webView(for: 1)?.backForwardList.backList.count
        await load(1, secure, asAPage: true)
        await wait(1, "the secure load to fail") { _ in !self.ended(since: mark).isEmpty }
        XCTAssertEqual(said(since: mark), ["started", "failed(net.tls)"])
        XCTAssertGreaterThan(site.secureHellos, hellos, "asked securely")
        XCTAssertEqual(engine.webView(for: 1)?.url?.absoluteString, site.url("/goes-in-the-clear"))
        XCTAssertEqual(engine.webView(for: 1)?.backForwardList.backList.count, behind, "its list is as it was")

        // A form that sends what is in it is not asked about, whatever the core would
        // say: it goes as written.
        let before = site.headers(of: "/landed").count
        await press("send")
        await arrive(1, titled: "Landed")
        XCTAssertEqual(site.headers(of: "/landed").count, before + 1)
    }

    func testAnAddressAServerSendsALoadOnToIsRefusedThereAndTheLoadEndsAfterTheCoreIsTold() async {
        core.setSecureFirst(true, for: plain)
        await create(1)
        await load(1, site.url("/"))
        await arrive(1, titled: "Home")
        let mark = reports(1).count
        let before = site.headers(of: "/landed").count
        await load(1, site.url("/to-the-clear?port=\(site.port)"))
        await wait(1, "the load that was under way to end") { _ in !self.ended(since: mark).isEmpty }
        try? await Task.sleep(for: .milliseconds(300))

        // The core is told first; then the load that was under way ends, stopped, at the
        // address in the clear, and not as a refusal. The core has asked for the secure
        // address by then, and takes that end for what it is (075).
        XCTAssertEqual(said(since: mark), ["started", "secure first", "failed(net.cancelled)"])
        let ended = ended(since: mark)
        XCTAssertEqual(ended.map(\.url), [plain])
        XCTAssertEqual(ended.map(\.refused), [false])
        XCTAssertEqual(site.headers(of: "/landed").count, before, "nothing in the clear")
        XCTAssertEqual(lastTitle(1), "Home", "the page is where it was")
    }

    func testAWindowAPageOpensOnAnAddressInTheClearIsAskedAboutAsItselfAndIsThereForTheSecureLoad() async {
        core.setSecureFirst(true, for: plain)
        await create(1)
        await atThePage()
        let before = site.headers(of: "/landed").count
        await run("window.open('\(plain)'); 1", in: 1)
        let new = await awaitWindow(askedBy: 1).newWebViewID
        await wait(new, "the core to be told of the window's navigation") { _ in !self.told(since: 0, by: new).isEmpty }
        try? await Task.sleep(for: .milliseconds(300))

        // Asked about in the window's own name; refused there; and the window's web view
        // is there, for the core to load the secure address in.
        XCTAssertTrue(core.askedSecureFirst.contains(GuardAsked(page: plain, webViewID: new)))
        XCTAssertNotNil(engine.webView(for: new))
        XCTAssertEqual(site.headers(of: "/landed").count, before, "nothing in the clear")
        let hellos = site.secureHellos
        let mark = reports(new).count
        await load(new, secure, asAPage: true)
        await wait(new, "the secure load") { _ in !self.ended(since: mark, by: new).isEmpty }
        XCTAssertGreaterThan(site.secureHellos, hellos)
    }
}
