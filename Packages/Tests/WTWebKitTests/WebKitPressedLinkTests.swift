// A pressed link, cleaned (074), against real WebKit and the suite's own pages. A link
// somebody presses, which takes the page to another site with a tail that follows the
// click, arrives without it: the adapter asks the core where the link is to lead instead,
// sends the page there as a page sends it, and refuses the link's own navigation.
//
// The first test says what WebKit does by itself, so that a WebKit that changed would be
// noticed: it is what the design stands on. The rest hold the adapter to it, with a core
// whose answers the test scripts. The test site answers by two names, 127.0.0.1 and
// localhost: two sites, to an engine.
import WebKit
import WTContract
@testable import WTWebKit
import XCTest

/// What WebKit says of each navigation it asks about, written down; and, told to, a link's
/// navigation refused. In place of the adapter's own delegate, for the test of WebKit as it is.
@MainActor
private final class Watching: NSObject, WKNavigationDelegate {
    /// What WebKit said of one navigation: what kind it is, where to, what it was to say of
    /// where it came from, and whether it is a download.
    struct Said {
        let type: WKNavigationType
        let path: String
        let referer: String?
        let download: Bool
    }

    private(set) var seen: [Said] = []
    var refusesLinks = false

    func webView(_: WKWebView, decidePolicyFor action: WKNavigationAction) async -> WKNavigationActionPolicy {
        seen.append(Said(
            type: action.navigationType, path: action.request.url?.path ?? "", referer: action.request.value(forHTTPHeaderField: "Referer"),
            download: action.shouldPerformDownload
        ))
        return refusesLinks && action.navigationType == .linkActivated ? .cancel : .allow
    }
}

@MainActor
final class WebKitPressedLinkTests: AdapterTestCase {
    /// What `/reached` says of a visit another site sent, to the address without its tail:
    /// with the cookies such a visit may carry, and not the one a site keeps for itself.
    private static let cleanAsSent = "tail=none id=7 strict=none lax=ada plain=ada"
    /// And of the same visit to the address as the page wrote it.
    private static let tailedAsSent = "tail=news id=7 strict=none lax=ada plain=ada"

    /// The site by its other name: another site, to an engine.
    private var other: String {
        "http://localhost:\(site.port)"
    }

    /// Where the page's links to another site lead, as the page wrote them; and without
    /// what follows a click.
    private var tailed: String {
        "\(other)/reached?utm_source=news&id=7"
    }

    private var clean: String {
        "\(other)/reached?id=7"
    }

    /// What the last request for `/reached` said of itself.
    private var arrival: [String: String] {
        site.headers(of: "/reached").last ?? [:]
    }

    private var arrivals: Int {
        site.headers(of: "/reached").count
    }

    /// The links the core was asked about, in order.
    private var asked: [String] {
        core.askedClean.map(\.url)
    }

    /// The addresses a web view's pages have committed at, in order.
    private func committed(_ id: UInt64) -> [String] {
        reports(id).compactMap {
            if case let .navigationCommitted(page) = $0 {
                page.url
            } else {
                nil
            }
        }
    }

    /// A login set whose other site has kept a cookie of each kind.
    private func aSiteThatKnowsAda() async -> UUID {
        let set = newLoginSet()
        await create(1, loginSet: set)
        await load(1, "\(other)/keep-kinds?v=ada")
        await wait(1, "the site to keep its cookies") { self.finished($0) && self.hasTitle("Kept kinds")($0) }
        return set
    }

    /// A web view at the page of links with tails (or another page), loaded as the
    /// person's own.
    private func show(_ id: UInt64, in set: UUID, _ path: String = "/tailed-links", titled title: String = "Links with tails") async {
        await create(id, loginSet: set)
        await load(id, site.url(path))
        await wait(id, "the page to load") { self.finished($0) && self.hasTitle(title)($0) }
    }

    /// Presses an element of a web view's page, as somebody does: on a Mac with the mouse's
    /// own events; on an iPhone by a click WebKit makes with a person's gesture.
    private func press(_ element: String, in id: UInt64) async throws {
        #if os(macOS)
            let webView = try XCTUnwrap(engine.webView(for: id))
            let window = try webView.window ?? window(for: id)
            try await click(element, in: id, of: window, holding: [])
        #else
            await run("document.getElementById('\(element)').click()", in: id)
        #endif
    }

    /// Waits for a web view to be at a page of `/reached`, and for the page's title, which
    /// says what it was asked for with.
    private func reached(_ id: UInt64, after before: Int) async -> String {
        await wait(id, "the link's page") { _ in self.arrivals > before && self.lastTitle(id).hasPrefix("tail=") }
        return lastTitle(id)
    }

    // MARK: WebKit as it is

    /// What WebKit says of a navigation where the shell is asked: that it is a link that
    /// was pressed, a form, or a script's own doing; and what it was to say of where it
    /// came from. And a link's navigation refused there had not yet asked the page whether
    /// it may be left.
    func testWhatWebKitSaysOfANavigationWhereTheShellIsAsked() async throws {
        let set = await aSiteThatKnowsAda()
        let page = site.url("/tailed-links")
        for (element, type, referer) in [
            ("away", WKNavigationType.linkActivated, "\(site.url("/"))" as String?),
            ("quiet", .linkActivated, nil),
            ("loud", .linkActivated, page),
            ("sent", .other, site.url("/")),
            ("submit", .formSubmitted, site.url("/")),
        ] {
            let id = UInt64(10 + asked.count + site.headers(of: "/reached").count)
            await show(id, in: set)
            let webView = try XCTUnwrap(engine.webView(for: id))
            let watching = Watching()
            webView.navigationDelegate = watching
            let before = arrivals
            try await press(element, in: id)
            for _ in 0 ..< Patience.steps where arrivals == before {
                try? await Task.sleep(for: .milliseconds(10))
            }
            let said = try XCTUnwrap(watching.seen.last { $0.path == "/reached" }, element)
            XCTAssertEqual(said.type, type, element)
            XCTAssertEqual(said.referer, referer, element)
            XCTAssertFalse(said.download, element)
            // And it was sent as it was said: what the site heard of where it came from.
            XCTAssertEqual(arrival["referer"], referer, element)
            XCTAssertEqual(arrival["sec-fetch-site"], "cross-site", element)
            #if os(macOS)
                webView.window?.close()
            #endif
        }

        // Refused where the shell is asked, a link's navigation has asked the page nothing:
        // the page says in its title when it is asked whether it may be left.
        await show(40, in: set)
        let webView = try XCTUnwrap(engine.webView(for: 40))
        let watching = Watching()
        watching.refusesLinks = true
        webView.navigationDelegate = watching
        let before = arrivals
        try await press("away", in: 40)
        for _ in 0 ..< Patience.steps where !watching.seen.contains(where: { $0.path == "/reached" }) {
            try? await Task.sleep(for: .milliseconds(10))
        }
        try? await Task.sleep(for: .milliseconds(300))
        XCTAssertEqual(webView.title, "Links with tails", "not asked whether it may be left")
        XCTAssertEqual(arrivals, before, "and the site was asked for nothing")
    }

    // MARK: The adapter

    /// A pressed link the core says is to lead elsewhere arrives there, as the visit the
    /// click would have been: with the cookies a visit from another site may carry, saying
    /// it came from the page's site, with the page behind it. The site is never asked for
    /// the address with its tail, and nothing is said to have failed.
    func testAPressedLinkTheCoreCleansArrivesAtItsCleanAddressAsTheClickWouldHave() async throws {
        let set = await aSiteThatKnowsAda()
        core.setCleaned(clean, for: tailed)
        await show(2, in: set)

        try await press("away", in: 2)

        let title = await reached(2, after: 0)
        XCTAssertEqual(title, Self.cleanAsSent)
        XCTAssertEqual(arrivals, 1, "asked for once, and never with its tail")
        XCTAssertEqual(arrival["sec-fetch-site"], "cross-site")
        XCTAssertEqual(arrival["referer"], site.url("/"), "the page's site, and no more of its address")
        // The core was asked about the link as the page wrote it, in the page it is in.
        XCTAssertEqual(asked, [tailed])
        XCTAssertEqual(core.askedClean.map(\.page), [site.url("/tailed-links")])
        XCTAssertEqual(core.askedClean.map(\.webViewID), [2])
        // The page is behind it, to go back to; and the address with its tail was never
        // the page's, nor a navigation that failed.
        await wait(2, "the page to have loaded") { self.finished($0, times: 2) }
        XCTAssertEqual(engine.webView(for: 2)?.backForwardList.backList.count, 1)
        XCTAssertEqual(committed(2), [site.url("/tailed-links"), clean])
        XCTAssertFalse(names(reports(2)).contains { $0.hasPrefix("failed") }, "\(names(reports(2)))")
        await command(2, .back)
        await wait(2, "the page that had the link") { _ in self.lastTitle(2) == "Links with tails" }
    }

    /// The page is sent on saying of where it came from what the click would have: nothing
    /// for a link that says nothing is to be said, and the page's whole address for one
    /// that says so.
    func testItSaysOfWhereItCameFromWhatTheClickWouldHave() async throws {
        let set = await aSiteThatKnowsAda()
        core.setCleaned(clean, for: tailed)

        await show(2, in: set)
        try await press("quiet", in: 2)
        var title = await reached(2, after: 0)
        XCTAssertEqual(title, Self.cleanAsSent)
        XCTAssertNil(arrival["referer"], "the link said nothing was to be said")

        await show(3, in: set)
        try await press("loud", in: 3)
        title = await reached(3, after: 1)
        XCTAssertEqual(title, Self.cleanAsSent)
        XCTAssertEqual(arrival["referer"], site.url("/tailed-links"), "the link said the whole address was to be")
        XCTAssertEqual(arrivals, 2)
        XCTAssertEqual(asked, [tailed, tailed])
    }

    /// Only a link that somebody pressed in the page itself, and that takes the page
    /// somewhere, is asked about: a link within the site is (it is the core's to say that
    /// it is the site's own), and a script's doing, a form, a link that opens a window, a
    /// link that says download and a link in a frame are not. What the core has nothing to
    /// say of goes as it is written.
    func testOnlyAPressedLinkOfThePageIsAskedAbout() async throws {
        let set = await aSiteThatKnowsAda()
        let near = site.url("/reached?utm_source=news&id=7")

        await show(2, in: set)
        try await press("near", in: 2)
        var title = await reached(2, after: 0)
        XCTAssertEqual(title, "tail=news id=7 strict=none lax=none plain=none", "as the page wrote it")
        XCTAssertEqual(asked, [near])

        for (id, element) in [(UInt64(3), "sent"), (4, "submit")] {
            await show(id, in: set)
            let before = arrivals
            try await press(element, in: id)
            title = await reached(id, after: before)
            XCTAssertEqual(title, Self.tailedAsSent, element)
        }
        // A link that opens a window of its own: a window is asked for, and nothing else.
        await show(5, in: set)
        try await press("apart", in: 5)
        _ = await awaitWindow(askedBy: 5)
        // A link that says download, and a link in a frame.
        await show(6, in: set, "/downloads", titled: "Downloads")
        try await press("says", in: 6)
        await wait(6, "the download to be offered") { $0.contains {
            if case .downloadRequested = $0 {
                true
            } else {
                false
            }
        } }
        #if os(macOS)
            await show(7, in: set, "/holds-a-link", titled: "Holds a link, ready")
            let before = site.requests.count(where: { $0 == "/arrived" })
            try await press("frame", in: 7)
            await wait(7, "the frame's link to be followed") { _ in self.site.requests.count(where: { $0 == "/arrived" }) > before }
        #endif
        XCTAssertEqual(asked, [near], "none of them was asked about")
    }

    /// When the page cannot be sent on, the link goes as it was written: a core that
    /// answers with what the engine does not take for an address, with a script, or with
    /// what is no address at all, breaks nothing, and nothing of its answer is run.
    func testWhenThePageCannotBeSentOnTheLinkGoesAsItWasWritten() async throws {
        let set = await aSiteThatKnowsAda()
        var id: UInt64 = 2
        for answer in [
            "http://127.0.0.1:99999/reached?id=7",
            "javascript:document.title='ran'",
            "data:text/html,<title>ran</title>",
            "not an address",
            "",
        ] {
            core.setCleaned(answer, for: tailed)
            await show(id, in: set)
            let before = arrivals
            try await press("away", in: id)
            let title = await reached(id, after: before)
            XCTAssertEqual(title, Self.tailedAsSent, answer)
            XCTAssertEqual(arrivals, before + 1, answer)
            XCTAssertFalse(names(reports(id)).contains { $0.hasPrefix("failed") }, "\(answer): \(names(reports(id)))")
            id += 1
        }
        XCTAssertEqual(asked.count, 5)
    }

    /// The navigation the adapter itself begins is not asked about: a core that would
    /// send the clean address on again is asked once, and the page arrives.
    func testWhereThePageWasSentOnToIsNotAskedAboutAgain() async throws {
        let set = await aSiteThatKnowsAda()
        core.setCleaned(clean, for: tailed)
        core.setCleaned(clean, for: clean)
        await show(2, in: set)

        try await press("away", in: 2)

        let title = await reached(2, after: 0)
        XCTAssertEqual(title, Self.cleanAsSent)
        try? await Task.sleep(for: .milliseconds(300))
        XCTAssertEqual(asked, [tailed])
        XCTAssertEqual(arrivals, 1)
    }
}
