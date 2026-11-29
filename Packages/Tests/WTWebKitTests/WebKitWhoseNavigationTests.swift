// Whose navigation it is (072), against real WebKit and the suite's own pages. A site can
// keep a cookie for visits begun at itself (`SameSite=Strict`): it must not go with a visit
// another site's page sends. WebKit sees to it for a link that is clicked. An address the
// shell hands to WebKit is, to WebKit, the person's own, and goes with that cookie; so a
// link the browser loads for a page (one opened in a tab of its own) is sent as a page
// sends it, where the core says so.
//
// The first tests say what WebKit does by itself, so that a WebKit that changed would be
// noticed: they are what the design stands on. The rest hold the adapter to it. The test
// site answers by two names, 127.0.0.1 and localhost: two sites, to an engine.
import WebKit
import WTContract
@testable import WTWebKit
import XCTest

@MainActor
final class WebKitWhoseNavigationTests: AdapterTestCase {
    /// What `/arrived` says of a visit that came with every cookie `/keep-kinds?v=ada` set.
    private static let asItself = "strict=ada lax=ada plain=ada"
    /// What it says of a visit another site sent: without the cookie the site keeps for
    /// visits begun at itself, and with the others.
    private static let asSent = "strict=none lax=ada plain=ada"

    /// The address of a path of the site by its other name: another site, to an engine.
    private func other(_ path: String) -> String {
        "http://localhost:\(site.port)\(path)"
    }

    /// What the last request for `/arrived` said of itself.
    private var arrival: [String: String] {
        site.headers(of: "/arrived").last ?? [:]
    }

    /// A login set whose site (by its other name) has kept a cookie of each kind.
    private func aSiteThatKnowsAda() async -> UUID {
        let set = newLoginSet()
        await create(1, loginSet: set)
        await load(1, other("/keep-kinds?v=ada"))
        await wait(1, "the site to keep its cookies") { self.finished($0) && self.hasTitle("Kept kinds")($0) }
        return set
    }

    /// A web view at a page, loaded as the person's own: finished, and named. (WebKit says a
    /// page's title in its own time, on the iPhone sometimes after it says the load has
    /// finished: a title read the moment the load finishes may not be there yet.)
    private func show(_ id: UInt64, in set: UUID, _ url: String) async {
        await create(id, loginSet: set)
        await load(id, url)
        await wait(id, "the page to load and say its title") { reports in
            self.finished(reports) && reports.contains {
                if case let .titleChanged(changed) = $0 {
                    !changed.title.isEmpty
                } else {
                    false
                }
            }
        }
    }

    /// How many pages a web view has behind the one it shows.
    private func behind(_ id: UInt64) -> Int {
        engine.webView(for: id)?.backForwardList.backList.count ?? -1
    }

    /// Whether the adapter last said a web view can go back.
    private func saidCanGoBack(_ id: UInt64) -> Bool? {
        reports(id).reversed().compactMap {
            if case let .historyChanged(history) = $0 {
                history.canGoBack
            } else {
                nil
            }
        }.first
    }

    // MARK: WebKit as it is

    /// Why 072 is: an address handed to WebKit is asked for as the person's own, with the
    /// cookie its site keeps for visits begun at itself, and says it came from nowhere.
    func testAnAddressHandedToWebKitGoesWithTheCookieASiteKeepsForItself() async {
        let set = await aSiteThatKnowsAda()
        await show(2, in: set, other("/arrived"))
        XCTAssertEqual(lastTitle(2), Self.asItself)
        XCTAssertEqual(arrival["sec-fetch-site"], "none")
        XCTAssertNil(arrival["referer"])
    }

    /// A link of another site's page goes without that cookie, and says where it came
    /// from; a link within the site goes with it.
    func testALinkToAnotherSiteGoesWithoutThatCookieAndOneWithinTheSiteWithIt() async {
        let set = await aSiteThatKnowsAda()

        await show(2, in: set, site.url("/sends-elsewhere"))
        await run("document.getElementById('go').click()", in: 2)
        await wait(2, "the link's page") { self.finished($0, times: 2) && self.hasTitle(Self.asSent)($0) }
        XCTAssertEqual(lastTitle(2), Self.asSent)
        XCTAssertEqual(arrival["sec-fetch-site"], "cross-site")
        XCTAssertEqual(arrival["referer"], site.url("/"), "the page's site, and no more of its address")

        await show(3, in: set, other("/sends-elsewhere"))
        await run("document.getElementById('stay').click()", in: 3)
        await wait(3, "the link's page") { self.finished($0, times: 2) && self.hasTitle(Self.asItself)($0) }
        XCTAssertEqual(lastTitle(3), Self.asItself)
        XCTAssertEqual(arrival["sec-fetch-site"], "same-origin")
        XCTAssertEqual(site.requests.count(where: { $0 == "/arrived" }), 2)
    }

    // MARK: The adapter

    /// A load the core says is a page's, in a web view that has just been made: it goes
    /// without the cookie the site keeps for itself, says it came from another site, and
    /// carries no word of where from. Nothing is left behind it in the web view's history,
    /// and it is reported as any load is.
    func testALoadThatIsAPagesGoesWithoutTheCookieASiteKeepsForItself() async {
        let set = await aSiteThatKnowsAda()
        // The person's own load of the same page, to hold the other against.
        await show(2, in: set, other("/arrived"))
        XCTAssertEqual(lastTitle(2), Self.asItself)

        await create(3, loginSet: set, privacySignal: true)
        let answer = await load(3, other("/arrived"), asAPage: true)
        guard case .ack = answer else { return XCTFail("\(answer)") }
        await wait(3, "the page to load") { self.finished($0) && self.hasTitle(Self.asSent)($0) }
        XCTAssertEqual(lastTitle(3), Self.asSent)
        XCTAssertEqual(arrival["sec-fetch-site"], "cross-site")
        XCTAssertEqual(arrival["sec-fetch-mode"], "navigate")
        XCTAssertNil(arrival["referer"], "the empty document has no address to send")
        // What it costs (069): the signal's header goes with the loads the shell hands to
        // WebKit, and so not with this one. The page's scripts read it all the same.
        XCTAssertNil(arrival["sec-gpc"])
        let read = await run("String(navigator.globalPrivacyControl)", in: 3) as? String
        XCTAssertEqual(read, "true")

        // No empty page behind it, to WebKit, to the page, or in what the adapter said.
        XCTAssertEqual(behind(3), 0)
        let length = await run("history.length", in: 3) as? Int
        XCTAssertEqual(length, 1)
        XCTAssertEqual(saidCanGoBack(3), false)
        // And the adapter said of it what it says of any load.
        XCTAssertEqual(names(reports(3)).sorted(), names(reports(2)).sorted())
        XCTAssertEqual(site.requests.count(where: { $0 == "/arrived" }), 2, "asked for once each")
    }

    /// In a web view that has a page, a page's load is that page's: to another site it
    /// goes without the cookie, as from that page's site, and the page is behind it; within
    /// the page's own site it goes with it, as the site's own links do.
    func testInAWebViewThatHasAPageALoadThatIsAPagesIsThatPages() async {
        let set = await aSiteThatKnowsAda()

        await show(2, in: set, site.url("/landed"))
        let answer = await load(2, other("/arrived"), asAPage: true)
        guard case .ack = answer else { return XCTFail("\(answer)") }
        await wait(2, "the page to load") { self.finished($0, times: 2) && self.hasTitle(Self.asSent)($0) }
        XCTAssertEqual(lastTitle(2), Self.asSent)
        XCTAssertEqual(arrival["sec-fetch-site"], "cross-site")
        XCTAssertEqual(arrival["referer"], site.url("/"))
        XCTAssertEqual(behind(2), 1, "the page it came from is behind it")
        XCTAssertEqual(saidCanGoBack(2), true)

        await show(3, in: set, other("/landed"))
        await load(3, other("/arrived"), asAPage: true)
        await wait(3, "the page to load") { self.finished($0, times: 2) && self.hasTitle(Self.asItself)($0) }
        XCTAssertEqual(lastTitle(3), Self.asItself)
        XCTAssertEqual(arrival["sec-fetch-site"], "same-origin")
    }

    /// A page's load that cannot be begun as one is not begun the other way: the shell
    /// answers with an error, and nothing is loaded.
    func testAPagesLoadThatCannotBeBegunIsNotBegunTheOtherWay() async {
        let set = await aSiteThatKnowsAda()
        await create(2, loginSet: set)
        let asked = site.requests.count

        // An address a script would run, or that is none of the web's: never assigned.
        // And one the engine will not take: the script fails.
        let none = [
            ("javascript:document.title='ran'", "webview.bad_address"), ("data:text/html,<title>ran</title>", "webview.bad_address"),
            ("file:///etc/hosts", "webview.bad_address"), ("about:blank", "webview.bad_address"),
            ("http://127.0.0.1:99999/arrived", "net.failed"),
        ]
        for (address, code) in none {
            let answer = await load(2, address, asAPage: true)
            guard case let .error(error) = answer else {
                XCTFail("\(address): \(answer)")
                continue
            }
            XCTAssertEqual(error.code, code, address)
        }
        // What is no address at all, and a web view there is none of.
        if case let .error(error) = await load(2, "", asAPage: true) {
            XCTAssertEqual(error.code, "webview.bad_address")
        } else {
            XCTFail("no address was taken for one")
        }
        if case let .error(error) = await load(77, other("/arrived"), asAPage: true) {
            XCTAssertEqual(error.code, "webview.unknown")
        } else {
            XCTFail("a web view there is none of was loaded")
        }

        try? await Task.sleep(for: .milliseconds(300))
        XCTAssertEqual(site.requests.count, asked, "the site was asked for nothing")
        XCTAssertEqual(names(reports(2)), [], "and the web view went nowhere")
        XCTAssertNil(engine.webView(for: 2)?.url)
        let title = await run("document.title", in: 2) as? String
        XCTAssertEqual(title, "", "no script was run in it")

        // The web view is none the worse: the same load, of an address of the web, goes.
        let answer = await load(2, other("/arrived"), asAPage: true)
        guard case .ack = answer else { return XCTFail("\(answer)") }
        await wait(2, "the page to load") { self.finished($0) && self.hasTitle(Self.asSent)($0) }
        XCTAssertEqual(lastTitle(2), Self.asSent)
    }
}
