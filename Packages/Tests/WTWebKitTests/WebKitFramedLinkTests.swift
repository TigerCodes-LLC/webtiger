// The frame a link is in (073), against real WebKit and the suite's own pages. A link the
// person asks for in a tab of its own is held, by the core, against the document that has
// it. WebKit says which frame a click came from; to an iPhone's menu it names only the
// link, so there the adapter hears what a touch began on from a script of its own, and
// takes WebKit's word for whose document that script spoke in.
//
// The first test says what WebKit does by itself with a link in a frame that is clicked,
// so that a WebKit that changed would be noticed: it is what the design stands on. The rest
// hold the adapter to it. The test site answers by two names, 127.0.0.1 and localhost: two
// sites, to an engine.
import WebKit
import WTContract
@testable import WTWebKit
import XCTest

/// The test's own ear in every frame of a web view's pages, in a world of its own: which
/// frame is which, as WebKit names them.
@MainActor
private final class FrameEar: NSObject, WKScriptMessageHandler {
    static let world = WKContentWorld.world(name: "WebTigerTests")
    private(set) var heard: [(frame: WKFrameInfo, address: String)] = []

    func listen(in webView: WKWebView) {
        let controller = webView.configuration.userContentController
        controller.addUserScript(WKUserScript(
            source: "window.webkit.messageHandlers.frames.postMessage(location.href)",
            injectionTime: .atDocumentEnd, forMainFrameOnly: false, in: Self.world
        ))
        controller.add(self, contentWorld: Self.world, name: "frames")
    }

    func userContentController(_: WKUserContentController, didReceive message: WKScriptMessage) {
        heard.append((message.frameInfo, message.body as? String ?? ""))
    }

    /// The frame whose page is of a path, the last that said so.
    func frame(at path: String) -> WKFrameInfo? {
        heard.last { URL(string: $0.address)?.path == path }?.frame
    }
}

@MainActor
final class WebKitFramedLinkTests: AdapterTestCase {
    /// What `/arrived` says of a visit that came with every cookie `/keep-kinds?v=ada` set.
    private static let asItself = "strict=ada lax=ada plain=ada"
    /// What it says of a visit another site sent: without the cookie the site keeps for
    /// visits begun at itself, and with the others.
    private static let asSent = "strict=none lax=ada plain=ada"

    /// The site by its other name: another site, to an engine.
    private var other: String {
        "http://localhost:\(site.port)"
    }

    /// The site, as an engine says whose a document is.
    private var own: String {
        "http://127.0.0.1:\(site.port)"
    }

    /// What the last request for `/arrived` said of itself.
    private var arrival: [String: String] {
        site.headers(of: "/arrived").last ?? [:]
    }

    /// The links a web view's page was reported as asked for in a new tab, in order.
    private func asked(_ id: UInt64 = 1) -> [WTLinkOpenRequested] {
        reports(id).compactMap {
            if case let .linkOpenRequested(asked) = $0 {
                asked
            } else {
                nil
            }
        }
    }

    /// A web view at a page that holds a frame, once the frame has said its link is ready.
    /// What the test's ear heard of its frames.
    @discardableResult
    private func holding(_ id: UInt64, in set: UUID? = nil, _ url: String) async -> FrameEar {
        await create(id, loginSet: set)
        let ear = FrameEar()
        if let webView = engine.webView(for: id) {
            ear.listen(in: webView)
        }
        await load(id, url)
        await wait(id, "the page and its frame to load") { self.finished($0) && self.hasTitle("Holds a link, ready")($0) }
        return ear
    }

    /// Clicks the link that fills a web view's frame, as somebody does, and waits for the
    /// page it leads to. Its title.
    private func followFramed(_ id: UInt64, _ ear: FrameEar) async throws -> String {
        let webView = try XCTUnwrap(engine.webView(for: id))
        let frame = try XCTUnwrap(ear.frame(at: "/framed-link"), "the frame's page was heard")
        XCTAssertFalse(frame.isMainFrame)
        let before = site.requests.count(where: { $0 == "/arrived" })
        // WebKit runs what an app asks it to evaluate as with a person's gesture: a frame of
        // another site may then take the whole page somewhere.
        _ = try await webView.evaluateJavaScript("document.getElementById('framed').click(); true", in: frame, contentWorld: .page)
        await wait(id, "the frame's link to be followed") { _ in self.site.requests.count(where: { $0 == "/arrived" }) > before }
        // The page says in its title what it came with. A page that has only just
        // committed has none yet.
        await wait(id, "the link's page") { self.finished($0, times: 2) && self.lastTitle(id).hasPrefix("strict=") }
        return lastTitle(id)
    }

    // MARK: WebKit as it is

    /// Why 073 is, and why it is no finer: a link in another site's frame, clicked, takes
    /// the page to the page's own site without the cookie that site keeps for visits begun
    /// at itself. And WebKit asks about the page as well as the frame: the site's own
    /// frame, in another site's page, has its link sent without that cookie too. (The
    /// System WebView goes by the frame's document alone, and sends that one with it.)
    func testALinkInAFrameIsSentAsItsFramesAndAsThePagesItIsIn() async throws {
        let set = newLoginSet()
        await create(1, loginSet: set)
        await load(1, site.url("/keep-kinds?v=ada"))
        await wait(1, "the site to keep its cookies") { self.finished($0) && self.hasTitle("Kept kinds")($0) }

        // Another site's frame in the site's own page: its link leads to the page's site.
        var ear = await holding(2, in: set, site.url("/holds-a-link"))
        var title = try await followFramed(2, ear)
        XCTAssertEqual(title, Self.asSent)
        XCTAssertEqual(arrival["sec-fetch-site"], "cross-site")
        XCTAssertEqual(arrival["referer"], "\(other)/", "the frame's site, and no more of its address")

        // The site's own frame in another site's page: the request says it came from its
        // own origin, and goes without the cookie all the same.
        ear = await holding(3, in: set, "\(other)/holds-a-link?at=127.0.0.1")
        title = try await followFramed(3, ear)
        XCTAssertEqual(title, Self.asSent)
        XCTAssertEqual(arrival["sec-fetch-site"], "same-origin")

        // All of one site: with it.
        ear = await holding(4, in: set, site.url("/holds-a-link?at=127.0.0.1"))
        title = try await followFramed(4, ear)
        XCTAssertEqual(title, Self.asItself)
        XCTAssertEqual(arrival["sec-fetch-site"], "same-origin")
    }

    /// WebKit names a frame with whose document it has, and whether it is the page's own:
    /// what the adapter says of a link's document is that. A document of no origin is
    /// nobody's.
    func testAFramesDocumentIsSaidAsWebKitNamesIt() async throws {
        let ear = await holding(1, site.url("/holds-a-link"))
        let page = try XCTUnwrap(ear.frame(at: "/holds-a-link"))
        let frame = try XCTUnwrap(ear.frame(at: "/framed-link"))

        XCTAssertEqual(InDocument(page), InDocument(origin: own, framed: false))
        XCTAssertEqual(InDocument(frame), InDocument(origin: other, framed: true))

        // A page somebody wrote, with no address of the web: of no origin.
        await create(2)
        let webView = try XCTUnwrap(engine.webView(for: 2))
        let written = FrameEar()
        written.listen(in: webView)
        webView.loadHTMLString("<p>nobody's</p>", baseURL: nil)
        for _ in 0 ..< Patience.steps where written.heard.isEmpty {
            try? await Task.sleep(for: .milliseconds(10))
        }
        let nobodys = try XCTUnwrap(written.heard.last?.frame)
        XCTAssertNil(InDocument(nobodys))
    }

    // MARK: The adapter

    /// What counts as said of the touch that is on a page: a word of the very address,
    /// said since the finger came down, by the last document to speak.
    func testOnlyWhatWasSaidOfThisTouchAndThisLinkCounts() throws {
        let link = try XCTUnwrap(URL(string: "https://example.com/pay?to=someone"))
        let another = try XCTUnwrap(URL(string: "https://example.com/pay?to=another"))
        let page = InDocument(origin: "https://example.com", framed: false)
        let frame = InDocument(origin: "https://frames.example.net", framed: true)
        var pressed = PressedIn()
        XCTAssertNil(pressed.document(of: link), "nothing was said yet")

        pressed.touched()
        pressed.heard(link: link.absoluteString, document: page)
        XCTAssertEqual(pressed.document(of: link), page)
        XCTAssertEqual(pressed.document(of: link), page, "asked again of the same touch, the same")
        XCTAssertNil(pressed.document(of: another), "a word of another address is not of this link")

        // A finger comes down, and no document says anything of it. What the page said of
        // its own link a moment ago, of the very same address, does not stand in.
        pressed.touched()
        XCTAssertNil(pressed.document(of: link))

        // The last to speak stands: a frame after the page, and a document of no origin
        // after either.
        pressed.heard(link: link.absoluteString, document: page)
        pressed.heard(link: link.absoluteString, document: frame)
        XCTAssertEqual(pressed.document(of: link), frame)
        pressed.heard(link: link.absoluteString, document: nil)
        XCTAssertNil(pressed.document(of: link))

        // A touch that began on no link says so, and is of no link.
        pressed.heard(link: link.absoluteString, document: page)
        pressed.heard(link: "", document: page)
        XCTAssertNil(pressed.document(of: link))
    }

    /// A link asked for in a tab says whose document has it when the adapter was told, and
    /// nothing when it was not: never the page's in its place.
    func testALinkAskedForInANewTabSaysWhoseDocumentHasIt() async throws {
        await create(1)
        let link = try XCTUnwrap(URL(string: "https://example.com/next?page=2"))

        engine.openLink(webViewID: 1, url: link, background: true)
        engine.openLink(webViewID: 1, url: link, background: true, document: InDocument(origin: "https://example.com", framed: false))
        engine.openLink(
            webViewID: 1,
            url: link,
            background: false,
            document: InDocument(origin: "https://frames.example.net:8443", framed: true)
        )

        XCTAssertEqual(asked().map(\.from), ["", "https://example.com", "https://frames.example.net:8443"])
        XCTAssertEqual(asked().map(\.framed), [false, false, true])
        XCTAssertEqual(asked().map(\.url), Array(repeating: link.absoluteString, count: 3))
        XCTAssertEqual(asked().map(\.background), [true, true, false])
        XCTAssertEqual(asked().map(\.userGesture), [true, true, true])
    }

    #if os(macOS)
        /// A click with ⌘ held is reported with whose document has the link, as WebKit
        /// says which frame the click came from: the page's own, or a frame's.
        func testAClickWithCommandHeldSaysWhoseDocumentHasTheLink() async throws {
            await holding(1, site.url("/holds-a-link"))
            let window = try window(for: 1)

            try await click("own", in: 1, of: window, holding: .command)
            await wait(1, "the click to be reported") { _ in self.asked().count == 1 }
            // The frame is another site's; its link leads to the very address the page's does.
            try await click("frame", in: 1, of: window, holding: .command)
            await wait(1, "the click in the frame to be reported") { _ in self.asked().count == 2 }

            XCTAssertEqual(asked().map(\.url), [site.url("/arrived"), site.url("/arrived")])
            XCTAssertEqual(asked().map(\.from), [own, other])
            XCTAssertEqual(asked().map(\.framed), [false, true])
            XCTAssertEqual(asked().map(\.background), [true, true])
            // The page is where it was, and so is its frame: nothing was followed.
            try? await Task.sleep(for: .milliseconds(500))
            XCTAssertEqual(site.requests.count(where: { $0 == "/arrived" }), 0)
            XCTAssertFalse(names(reports(1)).contains { $0.hasPrefix("failed") }, "\(names(reports(1)))")
            window.close()
        }

        /// A link that would take only its frame somewhere, clicked with ⌘ held, is asked
        /// for in a tab like any other, and the frame stays where it is; with no key held
        /// it is followed in its frame, as it was.
        func testAClickWithCommandHeldOnALinkThatStaysInItsFrameAsksForATab() async throws {
            await holding(1, site.url("/holds-a-link?target=_self"))
            let window = try window(for: 1)

            try await click("frame", in: 1, of: window, holding: [.command, .shift])
            await wait(1, "the click in the frame to be reported") { _ in self.asked().count == 1 }
            XCTAssertEqual(asked().map(\.url), [site.url("/arrived")])
            XCTAssertEqual(asked().map(\.from), [other])
            XCTAssertEqual(asked().map(\.framed), [true])
            XCTAssertEqual(asked().map(\.background), [false], "with ⇧ as well: in front")
            try? await Task.sleep(for: .milliseconds(500))
            XCTAssertEqual(site.requests.count(where: { $0 == "/arrived" }), 0, "the frame went nowhere")

            try await click("frame", in: 1, of: window, holding: [])
            await wait(1, "the link to be followed in its frame") { _ in self.site.requests.count(where: { $0 == "/arrived" }) == 1 }
            XCTAssertEqual(asked().count, 1, "nobody asked for another tab")
            XCTAssertEqual(engine.webView(for: 1)?.url?.absoluteString, site.url("/holds-a-link?target=_self"), "the page is where it was")
            window.close()
        }
    #endif

    #if os(iOS)
        /// What the adapter's script says of a touch is held against the frame WebKit says
        /// it spoke in: the page's own document, or a frame's with its own origin. The menu
        /// that is then asked for hands that to the core with a link opened in a tab.
        func testWhatIsSaidOfATouchIsHeldAgainstTheFrameWebKitSaysItCameFrom() async throws {
            let ear = await holding(1, site.url("/holds-a-link"))
            let webView = try XCTUnwrap(engine.webView(for: 1))
            let page = try XCTUnwrap(ear.frame(at: "/holds-a-link"))
            let frame = try XCTUnwrap(ear.frame(at: "/framed-link"))
            let link = try XCTUnwrap(URL(string: site.url("/arrived")))
            // Says, as the adapter's script does in a frame, that a touch began on a link.
            func say(_ address: String, in frame: WKFrameInfo) async throws {
                _ = try await webView.evaluateJavaScript(
                    "window.webkit.messageHandlers.\(TouchReports.name).postMessage('\(address)'); true", in: frame,
                    contentWorld: TouchReports.world
                )
                // The word arrives after the answer to the script may have.
                try? await Task.sleep(for: .milliseconds(100))
            }
            XCTAssertNil(engine.touches.document(of: link, in: webView), "nothing was said yet")

            // The page's own link.
            engine.touches.touched(webView)
            try await say(link.absoluteString, in: page)
            XCTAssertEqual(engine.touches.document(of: link, in: webView), InDocument(origin: own, framed: false))

            // The frame's link, to the very same address: the frame's document, which is
            // another site's.
            engine.touches.touched(webView)
            try await say(link.absoluteString, in: frame)
            let framed = engine.touches.document(of: link, in: webView)
            XCTAssertEqual(framed, InDocument(origin: other, framed: true))

            // The menu's first item asks for the tab, with what was said.
            engine.linkMenu = LinkMenu(
                openInNewTab: "Open in New Tab", openImageInNewTab: "Open Image in New Tab",
                downloadLinkedFile: "Download Linked File", copyLink: "Copy Link"
            ) { _ in }
            let menu = try XCTUnwrap(engine.linkMenu)
            Page.items(of: menu, for: link, in: 1, engine: engine, document: framed)[0].performWithSender(nil, target: nil)
            Page.items(of: menu, for: link, in: 1, engine: engine)[0].performWithSender(nil, target: nil)
            XCTAssertEqual(asked().map(\.from), [other, ""])
            XCTAssertEqual(asked().map(\.framed), [true, false])

            // A finger comes down, and nothing is said of it: what the page said before of
            // its own link, to the same address, does not stand in.
            engine.touches.touched(webView)
            try await say(link.absoluteString, in: page)
            engine.touches.touched(webView)
            XCTAssertNil(engine.touches.document(of: link, in: webView))
            // And a word of another address is not of this link.
            try await say(site.url("/landed"), in: page)
            XCTAssertNil(engine.touches.document(of: link, in: webView))
        }

        /// The adapter sees a finger come down on every web view it makes, by a recogniser
        /// that recognises nothing and keeps no touch from WebKit; and the ear is the
        /// adapter's script's alone: a page's own scripts find nothing by its name.
        func testTheAdapterSeesAFingerComeDownAndAPageCannotSpeakInItsName() async throws {
            let ear = await holding(1, site.url("/holds-a-link"))
            let webView = try XCTUnwrap(engine.webView(for: 1))
            let page = try XCTUnwrap(ear.frame(at: "/holds-a-link"))
            let link = try XCTUnwrap(URL(string: site.url("/arrived")))

            let downs = (webView.gestureRecognizers ?? []).compactMap { $0 as? TouchDown }
            XCTAssertEqual(downs.count, 1)
            let down = try XCTUnwrap(downs.first)
            XCTAssertFalse(down.cancelsTouchesInView)
            XCTAssertFalse(down.delaysTouchesBegan)
            XCTAssertFalse(down.delaysTouchesEnded)

            _ = try await webView.evaluateJavaScript(
                "window.webkit.messageHandlers.\(TouchReports.name).postMessage('\(link.absoluteString)'); true", in: page,
                contentWorld: TouchReports.world
            )
            try? await Task.sleep(for: .milliseconds(100))
            XCTAssertNotNil(engine.touches.document(of: link, in: webView))
            // A finger comes down: what was said is of another touch.
            down.touchesBegan([], with: UIEvent())
            XCTAssertNil(engine.touches.document(of: link, in: webView))
            XCTAssertNotEqual(down.state, .began, "it recognises nothing")
            XCTAssertNotEqual(down.state, .ended)

            // In the page's own world there is no such ear.
            let found = await run(
                "typeof (window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.\(TouchReports.name))", in: 1
            ) as? String
            XCTAssertEqual(found, "undefined")
        }
    #endif
}
