// What Guard refused for a page, as far as WebKit lets anybody hear of it (083), against the
// real engine and the test site. WebKit holds a page against the rules by itself and tells
// nobody what it refused; the adapter's script hears of loads that failed, and the adapter
// asks the core whether the rules refuse each, which is where the core counts. Held here:
// the adapter asks about a page's own document as the page commits, and about each picture,
// script and style sheet that was not fetched, with the address of the page the tab shows; a
// refused frame, font and fetch are not heard of; a load that failed by itself is asked
// about like any other (the core says no of it); a failure a page's script made up is not;
// nor is anything but an address of the web that an element itself names, of an address's
// length; and a film and a sound are, where the engine fetches them.
//
// The core's part is played by the test, which sees what it is asked. What the core counts
// is the core's suite's.
import WebKit
import WTContract
import WTCoreClient
@testable import WTWebKit
import XCTest

@MainActor
final class WebKitRefusedTests: RuleListTestCase {
    /// Has the engine hold its web views against a list that refuses what these patterns
    /// find, and lets a page's own document by.
    private func refuse(_ patterns: [String]) async {
        var list = WTGuardRuleList()
        list.rules = "[" + (patterns.map { rule($0) } + [forAPagesOwnDocument]).joined(separator: ",") + "]"
        list.name = "guard-test-\(UUID().uuidString.lowercased())"
        list.kept = UInt32(patterns.count)
        list.part = 1
        list.parts = 1
        _ = await engine.answer(.guardRuleList(list))
    }

    /// What the core was asked about a web view's things, but for pages' own documents: each
    /// as its kind and the path it was asked at, once `count` have been asked about and half
    /// a second more has gone by.
    private func askedOfThings(in id: UInt64, expecting count: Int) async -> [String] {
        let things = {
            self.core.askedRefusal
                .filter { $0.webViewID == id && $0.kind != .document }
                .map { "\($0.kind) \(URL(string: $0.url)?.path ?? $0.url)" }
        }
        // (Not `for … where`: that goes on to the last step, asking each time.)
        for _ in 0 ..< Patience.steps {
            if things().count >= count {
                break
            }
            try? await Task.sleep(for: .milliseconds(10))
        }
        try? await Task.sleep(for: .milliseconds(500))
        return things()
    }

    /// The pages whose own documents the core was asked about, in a web view, in order.
    private func documentsAsked(in id: UInt64) -> [RefusalAsked] {
        core.askedRefusal.filter { $0.webViewID == id && $0.kind == .document }
    }

    func testTheAdapterAsksAboutAPagesOwnDocumentAndAboutEachPictureScriptAndStyleSheetThatWasNotFetched() async {
        await refuse(["/kinds/."])
        await create(1)
        let page = site.url("/kinds")
        _ = await load(1, page)
        let asked = await askedOfThings(in: 1, expecting: 3)
        // Three of the six kinds can be heard of: the frame, the font and what the script
        // fetched say nothing to anybody.
        XCTAssertEqual(Set(asked), ["image /kinds/picture", "script /kinds/script", "stylesheet /kinds/style"])
        XCTAssertEqual(asked.count, 3, "each once")
        // Each with the address of the page the tab shows.
        XCTAssertTrue(core.askedRefusal.filter { $0.webViewID == 1 }.allSatisfy { $0.page == page })
        // And the page's own document, as it committed: before anything of the page.
        XCTAssertEqual(documentsAsked(in: 1), [RefusalAsked(url: page, page: page, webViewID: 1, kind: .document)])
        XCTAssertEqual(core.askedRefusal.first { $0.webViewID == 1 }?.kind, .document)
        // The site was asked for the page alone.
        XCTAssertEqual(site.requests.filter { $0.hasPrefix("/kinds/") }, [])

        // Loaded again: its document is asked about again, and its things.
        await command(1, .reload)
        let again = await askedOfThings(in: 1, expecting: 6)
        XCTAssertEqual(again.count, 6)
        XCTAssertEqual(documentsAsked(in: 1).count, 2)
    }

    func testWhereNothingFailsNothingIsAskedAboutButThePagesOwnDocument() async {
        // No list: everything is fetched.
        await create(1)
        let page = site.url("/kinds")
        _ = await load(1, page)
        // The page is let finish first. A load is answered at once, and the page commits when
        // the engine gets to it: on the iPhone's simulator that has been three seconds later,
        // and until then nothing at all has been asked about, its own document included.
        await wait(1, "the page to finish") { self.finished($0) }
        let asked = await askedOfThings(in: 1, expecting: 0)
        XCTAssertEqual(asked, [])
        XCTAssertEqual(documentsAsked(in: 1).map(\.url), [page])
    }

    func testALoadThatFailedByItselfIsAskedAboutAndOneAScriptMadeUpIsNot() async {
        await create(1)
        _ = await load(1, site.url("/"))
        await wait(1, "the page to finish") { self.finished($0) }
        // A picture that is not there: the engine says its load failed, as it says of one
        // that was refused. Whether Guard refused it is the core's to say.
        // (What is run is a script and no function: its last line is what it gives.)
        _ = await run("var gone = new Image(); gone.src = '/no-such-picture'; document.body.appendChild(gone); true", in: 1)
        var asked = await askedOfThings(in: 1, expecting: 1)
        XCTAssertEqual(asked, ["image /no-such-picture"])
        XCTAssertTrue(site.requests.contains("/no-such-picture"), "it was asked for, and was not there")
        // A failure the page's own script made up, on that picture and on the document: not
        // the engine's word, and not asked about. And a picture a script asks for and never
        // puts in the page: the engine tells that picture its load failed, and nothing in the
        // page hears it. (So a picture fetched so, which is how a page is most often
        // followed about, is not heard of when it is refused either.)
        let madeUp = "gone.dispatchEvent(new Event('error')); document.dispatchEvent(new Event('error')); "
        _ = await run(madeUp + "var loose = new Image(); loose.src = '/made-up'; true", in: 1)
        for _ in 0 ..< Patience.steps {
            if site.requests.contains("/made-up") {
                break
            }
            try? await Task.sleep(for: .milliseconds(10))
        }
        XCTAssertTrue(site.requests.contains("/made-up"), "the loose picture was asked for, and was not there")
        asked = await askedOfThings(in: 1, expecting: 1)
        XCTAssertEqual(asked, ["image /no-such-picture"])
    }

    func testOnlyAnAddressOfTheWebThatAnElementItselfNamesIsAskedAbout() async {
        await create(1)
        _ = await load(1, site.url("/"))
        await wait(1, "the page to finish") { self.finished($0) }
        // A picture the page carries within itself, which is no picture and which no rule
        // refuses; a picture that names nothing, which reads as the page's own address; and
        // then a link that asks ahead for what is not there, which is asked about (as a thing
        // of no kind the adapter knows) and shows the others were heard first and passed over.
        _ = await run("""
        var within = new Image(); within.src = 'data:image/png;base64,AAAA'; document.body.appendChild(within);
        var nothing = document.createElement('img'); nothing.setAttribute('src', ''); document.body.appendChild(nothing);
        var ahead = document.createElement('link'); ahead.rel = 'preload'; ahead.as = 'script'; ahead.href = '/no-such-script';
        document.head.appendChild(ahead);
        true
        """, in: 1)
        var asked = await askedOfThings(in: 1, expecting: 1)
        XCTAssertEqual(asked, ["other /no-such-script"])

        // A picture within a part of the page that is closed off from it (a shadow tree): the
        // engine tells the picture, and what it says does not leave that part.
        _ = await run("""
        var host = document.createElement('div'); document.body.appendChild(host);
        var inner = new Image(); inner.src = '/no-such-shadowed'; host.attachShadow({ mode: 'open' }).appendChild(inner);
        true
        """, in: 1)
        for _ in 0 ..< Patience.steps {
            if site.requests.contains("/no-such-shadowed") {
                break
            }
            try? await Task.sleep(for: .milliseconds(10))
        }
        XCTAssertTrue(site.requests.contains("/no-such-shadowed"), "it was asked for, and was not there")
        asked = await askedOfThings(in: 1, expecting: 1)
        XCTAssertEqual(asked, ["other /no-such-script"])

        // An address as long as one may be is asked about, and one a letter longer is not.
        let start = site.url("/no-such-long-")
        let fits = start + String(repeating: "a", count: RefusedReports.longestAddress - start.count)
        _ = await run("""
        var over = new Image(); over.src = '\(fits)a'; document.body.appendChild(over);
        var fits = new Image(); fits.src = '\(fits)'; document.body.appendChild(fits);
        true
        """, in: 1)
        _ = await askedOfThings(in: 1, expecting: 2)
        let lengths = core.askedRefusal.filter { $0.kind == .image }.map(\.url.count)
        XCTAssertEqual(lengths, [RefusedReports.longestAddress])
    }

    #if os(macOS)
        /// A web view in a window fetches a page's films as the page is loaded. One in none
        /// does not, and an iPhone's does not until a film is played: so this is the Mac's.
        func testAFilmAndASoundThatWereNotFetchedAreAskedAboutWhereTheEngineFetchesThem() async throws {
            await refuse(["/kinds/film"])
            await create(1)
            let window = try window(for: 1)
            defer { window.close() }
            _ = await load(1, site.url("/kinds"))
            var asked = await askedOfThings(in: 1, expecting: 1)
            XCTAssertEqual(asked, ["media /kinds/film"])
            XCTAssertFalse(site.requests.contains("/kinds/film"), "refused: the site was not asked for it")

            // A film that names where it is from in a part of its own, and a sound: neither
            // is there, and each is asked about.
            _ = await run("""
            var film = document.createElement('video'); var from = document.createElement('source'); from.src = '/no-such-film';
            film.appendChild(from); film.preload = 'auto'; film.muted = true; document.body.appendChild(film);
            var sound = document.createElement('audio'); sound.src = '/no-such-sound'; sound.preload = 'auto';
            document.body.appendChild(sound);
            true
            """, in: 1)
            asked = await askedOfThings(in: 1, expecting: 3)
            XCTAssertEqual(Set(asked), ["media /kinds/film", "media /no-such-film", "media /no-such-sound"])
            XCTAssertEqual(asked.count, 3, "each once")
        }
    #endif

    func testWhatAFrameWasKeptFromFetchingIsAskedAboutForThePageTheTabShows() async {
        await refuse(["/kinds/picture", "/kinds/script"])
        await create(1)
        let page = site.url("/holds-another-site?frame=kinds")
        _ = await load(1, page)
        let asked = await askedOfThings(in: 1, expecting: 2)
        XCTAssertEqual(Set(asked), ["image /kinds/picture", "script /kinds/script"])
        // The frame is another site's; what is asked is asked for the page that holds it.
        let things = core.askedRefusal.filter { $0.webViewID == 1 && $0.kind != .document }
        XCTAssertTrue(things.allSatisfy { $0.page == page }, "\(things)")
        XCTAssertTrue(things.allSatisfy { $0.url.hasPrefix("http://localhost:") }, "the frame's own addresses")
        // Only the page's own document begins a count: the frame's does not.
        XCTAssertEqual(documentsAsked(in: 1).map(\.url), [page])
    }

    func testWhatAThingIsForIsSaidAsTheFastPathHasIt() {
        XCTAssertEqual(RefusedReports.kind(named: "image"), .image)
        XCTAssertEqual(RefusedReports.kind(named: "script"), .script)
        XCTAssertEqual(RefusedReports.kind(named: "style"), .stylesheet)
        XCTAssertEqual(RefusedReports.kind(named: "media"), .media)
        XCTAssertEqual(RefusedReports.kind(named: "other"), .other)
        XCTAssertEqual(RefusedReports.kind(named: "anything else"), .other)
        XCTAssertEqual(RefusedReports.kind(named: nil), .other)
    }
}
