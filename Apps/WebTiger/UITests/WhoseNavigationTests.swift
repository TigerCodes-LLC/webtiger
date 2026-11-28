// Whose navigation it is (072), in the app, in fake mode, with the real core and the real
// engine: a link of another site's page, opened in a tab of its own, arrives at its site
// without the cookie that site keeps for visits begun at itself, as it does when it is
// clicked; and the same address typed arrives with it. What the engine does, and what the
// adapter does with a load the core says is a page's, is the adapter's suite's; this is the
// app as it is put together.
import XCTest

@MainActor
final class WhoseNavigationTests: AppTestCase {
    /// Opens a link of the page in a tab of its own, behind, as a person asks for it (018):
    /// on a Mac with ⌘ held, on an iPhone from the link's menu. Then brings that tab forward.
    private func openInANewTab(_ link: XCUIElement, in app: XCUIApplication) {
        let tabs = app.buttons.matching(identifier: "tab")
        let before = tabs.count
        #if os(macOS)
            XCUIElement.perform(withKeyModifiers: .command) { link.click() }
        #else
            link.press(forDuration: 1.2)
            let item = app.buttons["Open in New Tab"]
            XCTAssertTrue(item.waitForExistence(timeout: 30), "the link's menu")
            item.tap()
        #endif
        let opened = NSPredicate(format: "count == %d", before + 1)
        XCTAssertEqual(
            XCTWaiter().wait(for: [XCTNSPredicateExpectation(predicate: opened, object: tabs)], timeout: 30),
            .completed,
            "a tab for the link"
        )
        // The tab opens after the one that has the link, which is the last: the new one is
        // last now.
        press(tabs.element(boundBy: before))
    }

    func testALinkOpenedInANewTabArrivesWithoutTheCookieItsSiteKeepsForItself() {
        let other = "http://localhost:\(site.port)"
        // The site, by its other name, keeps a cookie of each kind.
        let app = launch(start: "\(other)/keep-kinds?v=ada")
        XCTAssertTrue(pageShows("Kept kinds", in: app), "the site kept its cookies")

        // A page of another site has a link to it. Opened in a tab of its own, the link
        // arrives as a visit another site sent: without the cookie the site keeps for visits
        // begun at itself, with the others, and saying it came from another site.
        let field = app.textFields["address-field"]
        openLocation(field, in: app)
        field.typeText("127.0.0.1:\(site.port)/sends-elsewhere\n")
        XCTAssertTrue(pageShows("Sends elsewhere", in: app), "the page with the link loaded")
        let link = app.webViews.links["a link to another site"]
        XCTAssertTrue(link.waitForExistence(timeout: 30), "the page's link is there to press")
        openInANewTab(link, in: app)
        XCTAssertTrue(pageShows("strict=none lax=ada plain=ada", in: app), "the link's page, as a visit another site sent")
        XCTAssertEqual(site.headers(of: "/arrived").map { $0["sec-fetch-site"] }, ["cross-site"])

        // The same address typed is the person's own, and goes with the cookie: it was
        // there to send.
        openLocation(field, in: app)
        field.typeText("\(other)/arrived\n")
        XCTAssertTrue(pageShows("strict=ada lax=ada plain=ada", in: app), "typed, the site has its cookie")
        XCTAssertEqual(site.headers(of: "/arrived").map { $0["sec-fetch-site"] }, ["cross-site", "none"])

        #if os(macOS)
            // And a link within the site, opened in a tab of its own, arrives as the site's
            // own. (On a Mac only: an iPhone's menu keeps a test waiting minutes (018 §8),
            // and the rule is the core's, which its own tests hold.)
            openLocation(field, in: app)
            field.typeText("\(other)/sends-elsewhere\n")
            XCTAssertTrue(pageShows("Sends elsewhere", in: app), "the page with the link, at the site itself")
            let within = app.webViews.links["a link within this site"]
            XCTAssertTrue(within.waitForExistence(timeout: 30), "the page's link is there to press")
            openInANewTab(within, in: app)
            XCTAssertTrue(pageShows("strict=ada lax=ada plain=ada", in: app), "the link's page, as the site's own visit")
            XCTAssertEqual(app.buttons.matching(identifier: "tab").count, 3)
            XCTAssertEqual(
                site.headers(of: "/arrived").map { $0["sec-fetch-site"] }, ["cross-site", "none", "none"],
                "the link within the site was loaded as the site's own"
            )
            XCTAssertEqual(site.headers(of: "/arrived").last?["cookie"]?.contains("strict=ada"), true)
        #endif
    }
}
