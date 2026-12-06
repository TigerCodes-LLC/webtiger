// A link from a Site opens over it (100), as far as the adapter goes: against real WebKit and
// the suite's own pages, with a core whose answers the test scripts. Where the shell draws a
// Preview, the adapter asks the core about each navigation of the whole page that the core has
// allowed: a link a person pressed as a link, anything else as none. What the core says goes
// to a Preview, or back out of one, is refused there and said; the page stays where it is, and
// nothing is said to have ended. Where the shell draws none, nothing is asked. Which page is a
// Site's and which a Preview's is the core's to know (its own suite's, and the fast path's).
//
// The test site answers by two names, 127.0.0.1 and localhost: two sites, to an engine.
import WebKit
import WTContract
import WTCoreClient
@testable import WTWebKit
import XCTest

@MainActor
final class WebKitPreviewTests: AdapterTestCase {
    /// The site by its other name: another site, to an engine.
    private var other: String {
        "http://localhost:\(site.port)"
    }

    /// Where the page's link to another site leads, as the page wrote it.
    private var away: String {
        "\(other)/reached?utm_source=news&id=7"
    }

    override func setUp() async throws {
        try await super.setUp()
        engine.drawsPreviews = true
    }

    /// A web view at the page of links with tails.
    private func show(_ id: UInt64) async {
        await create(id)
        await load(id, site.url("/tailed-links"))
        await wait(id, "the page to load") { self.finished($0) && self.hasTitle("Links with tails")($0) }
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

    /// What the adapter said of a web view's Previews, in order.
    private func said(_ id: UInt64) -> [String] {
        reports(id).compactMap {
            switch $0 {
            case let .previewRequested(asked): "preview \(asked.url) from \(asked.from)"
            case let .previewCameBack(back): "back \(back.url)"
            default: nil
            }
        }
    }

    func testALinkPressedToAnotherSiteThatTheCoreSaysGoesToAPreviewIsRefusedAndSaid() async throws {
        await show(1)
        core.setPreview(.open, for: away)
        let before = reports(1).count
        // The page's own load was asked about too, as anything else.
        let askedBefore = core.askedPreview.count
        try await press("away", in: 1)
        await wait(1, "the Preview to be asked for") { _ in !self.said(1).isEmpty }

        XCTAssertEqual(said(1), ["preview \(away) from http://127.0.0.1:\(site.port)"])
        let page = site.url("/tailed-links")
        XCTAssertEqual(
            core.askedPreview.dropFirst(askedBefore).filter { $0.webViewID == 1 },
            [PreviewAsked(url: away, page: page, webViewID: 1, userGesture: true, link: true)],
            "the press, as a link a person pressed, from the page it was pressed in"
        )
        // The page stays where it is: nothing of its own was begun, and nothing ended.
        try? await Task.sleep(for: .milliseconds(500))
        XCTAssertFalse(site.requests.contains("/reached"), "the link's site was not asked")
        XCTAssertEqual(engine.webView(for: 1)?.url?.absoluteString, page)
        let since = names(Array(reports(1).dropFirst(before)))
        XCTAssertEqual(since.filter { ["started", "committed", "finished"].contains($0) || $0.hasPrefix("failed") }, [], "\(since)")
    }

    func testALinkWithinTheSiteThatTheCoreSaysNothingOfGoesWhereItLeads() async throws {
        await show(1)
        try await press("near", in: 1)
        let near = site.url("/reached?utm_source=news&id=7")
        await wait(1, "the link's page") { _ in self.committed(1).last == near }

        XCTAssertEqual(
            core.askedPreview.filter { $0.webViewID == 1 && $0.url == near }.map(\.link),
            [true],
            "asked once, as a link a person pressed"
        )
        XCTAssertEqual(said(1), [])
    }

    func testAFormAndAScriptsNavigationAreAskedAboutAsNoLink() async throws {
        await show(1)
        try await press("submit", in: 1)
        await wait(1, "the form's page") { _ in self.committed(1).count == 2 }
        await show(2)
        try await press("sent", in: 2)
        await wait(2, "the script's page") { _ in self.committed(2).count == 2 }

        let form = core.askedPreview.filter { $0.webViewID == 1 && $0.url != self.site.url("/tailed-links") }
        XCTAssertEqual(form.map(\.userGesture), [true], "a form sent by a press")
        XCTAssertEqual(form.map(\.link), [false])
        let script = core.askedPreview.filter { $0.webViewID == 2 && $0.url != self.site.url("/tailed-links") }
        XCTAssertEqual(script.map(\.userGesture), [false], "a script's own doing")
        XCTAssertEqual(script.map(\.link), [false])
        XCTAssertEqual(said(1) + said(2), [])
    }

    func testAnAddressAServerSendsAPreviewsPageOnToThatTheCoreSaysGoesBackIsRefusedAndSaid() async {
        let back = "\(other)/kinds"
        core.setPreview(.back, for: back)
        await create(1)
        await load(1, site.url("/to-kinds-elsewhere?port=\(site.port)"))
        await wait(1, "the way back to be said") { _ in !self.said(1).isEmpty }

        XCTAssertEqual(said(1), ["back \(back)"])
        XCTAssertEqual(
            core.askedPreview.filter { $0.webViewID == 1 && $0.url == back }.map { [$0.userGesture, $0.link] },
            [[false, false]],
            "a server's doing: no press, and no link"
        )
        try? await Task.sleep(for: .milliseconds(500))
        XCTAssertFalse(site.requests.contains("/kinds"), "where it was sent was not asked for")
        XCTAssertEqual(committed(1), [])
    }

    func testALinkThatOpensAWindowOfItsOwnAndAFramesNavigationAreNotAskedAbout() async throws {
        // A link that opens a window of its own: a window is asked for, and nothing else.
        core.setPreview(.open, for: away)
        await show(1)
        try await press("apart", in: 1)
        _ = await awaitWindow(askedBy: 1)
        // A page whose frame loads a page of another site, whose link sends the frame on.
        let page = site.url("/holds-a-link?target=_self")
        await create(2)
        await load(2, page)
        await wait(2, "the page and its frame to load") { self.finished($0) && self.hasTitle("Holds a link, ready")($0) }
        #if os(macOS)
            let before = site.requests.count(where: { $0 == "/arrived" })
            try await press("frame", in: 2)
            await wait(2, "the frame's link to be followed") { _ in self.site.requests.count(where: { $0 == "/arrived" }) > before }
        #endif

        XCTAssertEqual(core.askedPreview.filter { $0.webViewID == 1 }.map(\.url), [site.url("/tailed-links")], "the page alone")
        XCTAssertEqual(core.askedPreview.filter { $0.webViewID == 2 }.map(\.url), [page], "nothing of the frame's")
        XCTAssertEqual(said(1) + said(2), [])
    }

    func testWhereTheShellDrawsNoPreviewNothingIsAskedAndALinkGoesWhereItLeads() async throws {
        engine.drawsPreviews = false
        core.setPreview(.open, for: away)
        await show(1)
        try await press("away", in: 1)
        await wait(1, "the link's page") { _ in self.committed(1).last == self.away }

        XCTAssertEqual(core.askedPreview, [])
        XCTAssertEqual(said(1), [])
    }
}
