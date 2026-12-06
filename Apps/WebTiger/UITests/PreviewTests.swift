// Preview (100) in the app, in fake mode, with the real core and the real engine: a link pressed
// in a Site's page that leads to another site opens over the Site, and says the page's title and
// its address, and the Site stays where it was. On a Mac it is a panel: Esc closes it, and so
// does a press on the Site behind it, which does nothing else (D8); opened again, ⌘O keeps it as
// a tab in front, with its page, which is not loaded again, and so, from the Site again, does
// the panel's button. On a phone it is a sheet: its button closes it, and so does a swipe down;
// its other button keeps it as a tab. (An iPad's wide window has the panel, as a Mac's does, and
// is pressed behind instead of swiped.) What a Preview's page says is asked over it, in the
// window's bar, which on a phone is in the sheet, and answered for that page (D9). What the
// adapter does is the adapter's suite's, and when a Preview closes by itself is the core's; this
// is the app as it is put together.
#if !os(macOS)
    import UIKit
#endif
import XCTest

@MainActor
final class PreviewTests: AppTestCase {
    /// What the page of `/reached` is titled when the link arrives clean, with no cookie.
    private static let arrived = "tail=none id=7 strict=none lax=none plain=none"

    /// The words of a line of text: an iPhone says them as its label, a Mac as its value.
    private func words(of text: XCUIElement) -> String {
        text.label.isEmpty ? text.value as? String ?? "" : text.label
    }

    /// Waits for a line of text to say `words`.
    private func expect(_ text: XCUIElement, toRead words: String, line: UInt = #line) {
        let deadline = Date().addingTimeInterval(30)
        while self.words(of: text) != words, Date() < deadline {
            RunLoop.current.run(until: Date().addingTimeInterval(0.1))
        }
        XCTAssertEqual(self.words(of: text), words, line: line)
    }

    func testWhatAPreviewsPageSaysIsAskedOverItAndAnsweredForIt() {
        let app = launch(start: site.url("/a-link-that-says"))
        XCTAssertTrue(pageShows("A link to a page that says something", in: app), "the page with the link loaded")
        let first = app.buttons.matching(identifier: "tab").element(boundBy: 0)
        choose("Keep as Site", for: first, in: app)
        expect(first, toSay: "Site", "kept as a Site")

        // The link's page says something as it loads: the bar asks it, over the Preview.
        let says = app.webViews.links["a link to another site whose page says something"]
        XCTAssertTrue(says.waitForExistence(timeout: 30), "the page's link is there to press")
        press(says)
        let title = app.staticTexts["preview-title"]
        XCTAssertTrue(title.waitForExistence(timeout: 30), "a Preview opened")
        let ok = app.buttons["prompt-ok"]
        XCTAssertTrue(ok.waitForExistence(timeout: 30), "what its page says is asked")
        XCTAssertEqual(words(of: app.staticTexts["prompt-words"]), "Your basket is empty.")
        // Not at once: a prompt is not answered in the moment it appears.
        usleep(700_000)
        press(ok)
        expect(title, toRead: "alert returned")
        XCTAssertTrue(ok.waitForNonExistence(timeout: 30), "nothing more is asked: the Site behind said nothing")
    }

    #if os(macOS)
        func testASitesLinkToAnotherSiteOpensOverItClosesByEscOrAPressBehindAndIsKeptAsATab() {
            let app = launch(start: site.url("/tailed-links"))
            XCTAssertTrue(pageShows("Links with tails", in: app), "the page with the links loaded")
            let tabs = app.buttons.matching(identifier: "tab")
            app.typeKey("d", modifierFlags: .command)
            expect(tabs.element(boundBy: 0), toSay: "Site", "kept as a Site")
            func reached() -> Int {
                site.requests.count(where: { $0 == "/reached" })
            }

            // Pressed, the link to another site opens over the Site: its page, by its title and
            // its address, loaded clean (068). The Site is where it was, and the row has one tab.
            let away = app.webViews.links["a link to another site, with a tail"]
            XCTAssertTrue(away.waitForExistence(timeout: 30), "the page's link is there to press")
            press(away)
            let title = app.staticTexts["preview-title"]
            XCTAssertTrue(title.waitForExistence(timeout: 30), "a Preview opened")
            expect(title, toRead: Self.arrived)
            XCTAssertTrue(words(of: app.staticTexts["preview-address"]).contains("localhost"), "its address is the other site's")
            XCTAssertTrue(app.windows["Links with tails"].exists, "the Site is where it was")
            expect(tabs.element(boundBy: 0), toSay: "Site", "the Site has not gone anywhere")
            XCTAssertEqual(tabs.count, 1, "a Preview is no tab of the row")
            audit(app, "a Preview over a Site")

            // Esc closes it, and the Site is as it was.
            app.typeKey(.escape, modifierFlags: [])
            XCTAssertTrue(title.waitForNonExistence(timeout: 30), "the Preview closed")
            XCTAssertTrue(pageShows("Links with tails", in: app), "the Site, as it was")

            // Opened again, and closed by a press on the Site behind it, at its edge, round the
            // panel: the press closes the Preview and is nothing of the Site's.
            press(away)
            XCTAssertTrue(title.waitForExistence(timeout: 30), "a Preview again")
            let behind = app.descendants(matching: .any).matching(identifier: "preview-behind").firstMatch
            XCTAssertTrue(behind.waitForExistence(timeout: 30), "the Site behind it")
            behind.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.02)).click()
            XCTAssertTrue(title.waitForNonExistence(timeout: 30), "the press behind it closed the Preview")
            XCTAssertTrue(app.windows["Links with tails"].exists, "and the Site is where it was")
            expect(tabs.element(boundBy: 0), toSay: "Site", "not sent anywhere")

            // Opened again, and kept as a tab by ⌘O: the tab is in front, after the Site, with the
            // page the Preview had, which is not loaded again.
            press(away)
            XCTAssertTrue(title.waitForExistence(timeout: 30), "a Preview again")
            expect(title, toRead: Self.arrived)
            let loaded = reached()
            app.typeKey("o", modifierFlags: .command)
            XCTAssertTrue(pageShows(Self.arrived, in: app), "kept, a tab in front")
            XCTAssertTrue(title.waitForNonExistence(timeout: 30), "no Preview over it")
            XCTAssertEqual(tabs.count, 2, "the Site and the tab kept")
            XCTAssertEqual(reached(), loaded, "the page was not loaded again")

            // The Site in front again, its link pressed again, and the Preview kept by the
            // panel's button: a third tab, in front, with the page, not loaded again.
            press(tabs.element(boundBy: 0))
            XCTAssertTrue(pageShows("Links with tails", in: app), "the Site in front again")
            press(away)
            XCTAssertTrue(title.waitForExistence(timeout: 30), "a Preview again")
            expect(title, toRead: Self.arrived)
            let loadedOnceMore = reached()
            press(app.buttons["preview-keep"])
            XCTAssertTrue(title.waitForNonExistence(timeout: 30), "kept by the button")
            XCTAssertTrue(pageShows(Self.arrived, in: app), "a tab in front")
            XCTAssertEqual(tabs.count, 3, "the Site and the two tabs kept")
            XCTAssertEqual(reached(), loadedOnceMore, "the page was not loaded again")
        }
    #else
        func testASitesLinkToAnotherSiteOpensOverItClosesByItsButtonOrASwipeAndIsKeptAsATab() {
            let app = launch(start: site.url("/tailed-links"))
            XCTAssertTrue(pageShows("Links with tails", in: app), "the page with the links loaded")
            let tabs = app.buttons.matching(identifier: "tab")
            let first = tabs.element(boundBy: 0)
            choose("Keep as Site", for: first, in: app)
            expect(first, toSay: "Site", "kept as a Site")
            func reached() -> Int {
                site.requests.count(where: { $0 == "/reached" })
            }

            // Pressed, the link to another site opens over the Site: its page, by its title and
            // its address, loaded clean (068).
            let away = app.webViews.links["a link to another site, with a tail"]
            XCTAssertTrue(away.waitForExistence(timeout: 30), "the page's link is there to press")
            press(away)
            let title = app.staticTexts["preview-title"]
            XCTAssertTrue(title.waitForExistence(timeout: 30), "a Preview opened")
            expect(title, toRead: Self.arrived)
            XCTAssertTrue(words(of: app.staticTexts["preview-address"]).contains("localhost"), "its address is the other site's")
            audit(app, "a Preview over a Site")

            // Its button closes it, and the Site is as it was, the row's one tab.
            press(app.buttons["preview-close"])
            XCTAssertTrue(title.waitForNonExistence(timeout: 30), "the Preview closed")
            XCTAssertTrue(pageShows("Links with tails", in: app), "the Site, as it was")
            expect(first, toSay: "Site", "the Site has not gone anywhere")
            XCTAssertEqual(tabs.count, 1, "a Preview is no tab of the row")

            // Opened again, and closed as it was drawn: a phone's sheet swiped down by its top,
            // an iPad's panel by a press on the Site behind it, at its edge.
            press(away)
            XCTAssertTrue(title.waitForExistence(timeout: 30), "a Preview again")
            if UIDevice.current.userInterfaceIdiom == .pad {
                let behind = app.descendants(matching: .any).matching(identifier: "preview-behind").firstMatch
                XCTAssertTrue(behind.waitForExistence(timeout: 30), "the Site behind it")
                behind.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.02)).tap()
            } else {
                let top = title.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
                top.press(forDuration: 0.1, thenDragTo: app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.98)))
            }
            XCTAssertTrue(title.waitForNonExistence(timeout: 30), "the Preview closed")
            XCTAssertTrue(pageShows("Links with tails", in: app), "the Site, as it was")

            // Opened again, and kept by its button: a tab in front, after the Site, with the
            // page the Preview had, which is not loaded again.
            press(away)
            XCTAssertTrue(title.waitForExistence(timeout: 30), "a Preview again")
            expect(title, toRead: Self.arrived)
            let loaded = reached()
            press(app.buttons["preview-keep"])
            XCTAssertTrue(title.waitForNonExistence(timeout: 30), "kept")
            XCTAssertTrue(pageShows(Self.arrived, in: app), "a tab in front")
            XCTAssertEqual(tabs.count, 2, "the Site and the tab kept")
            XCTAssertEqual(reached(), loaded, "the page was not loaded again")
        }
    #endif
}
