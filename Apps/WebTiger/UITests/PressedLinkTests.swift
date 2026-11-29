// A pressed link, cleaned (074), in the app, in fake mode, with the real core and the real
// engine: a link of a page that leads to another site, with a tail that follows the click,
// is pressed, and the page arrives at the address without it, as the visit the click would
// have been; Back goes to the page that had the link; and a link within the site arrives
// as the page wrote it. What the engine and the adapter do is the adapter's suite's; this
// is the app as it is put together.
import XCTest

@MainActor
final class PressedLinkTests: AppTestCase {
    func testAPressedLinkToAnotherSiteArrivesWithoutItsTailAndOneWithinTheSiteAsWritten() {
        let other = "http://localhost:\(site.port)"
        // The site, by its other name, keeps a cookie of each kind.
        let app = launch(start: "\(other)/keep-kinds?v=ada")
        XCTAssertTrue(pageShows("Kept kinds", in: app), "the site kept its cookies")

        // A page of another site has a link to it, with a tail that follows the click.
        // Pressed, the link arrives without the tail, as the visit the click would have
        // been: with the cookies a visit from another site may carry, and saying it came
        // from another site. The site is never asked for the address with its tail.
        let field = app.textFields["address-field"]
        openLocation(field, in: app)
        field.typeText("127.0.0.1:\(site.port)/tailed-links\n")
        XCTAssertTrue(pageShows("Links with tails", in: app), "the page with the links loaded")
        let away = app.webViews.links["a link to another site, with a tail"]
        XCTAssertTrue(away.waitForExistence(timeout: 30), "the page's link is there to press")
        press(away)
        XCTAssertTrue(pageShows("tail=none id=7 strict=none lax=ada plain=ada", in: app), "the link's page, without its tail")
        XCTAssertEqual(site.headers(of: "/reached").map { $0["sec-fetch-site"] }, ["cross-site"])
        expect(field, toShow: "\(other)/reached?id=7")

        // Back goes to the page that had the link.
        let back = app.buttons["back"]
        XCTAssertTrue(back.waitForExistence(timeout: 30))
        press(back)
        XCTAssertTrue(pageShows("Links with tails", in: app), "the page that had the link")

        // A link within the site is the site's own business: it arrives as the page wrote it.
        let near = app.webViews.links["a link within this site, with a tail"]
        XCTAssertTrue(near.waitForExistence(timeout: 30), "the page's link is there to press")
        press(near)
        XCTAssertTrue(pageShows("tail=news id=7 strict=none lax=none plain=none", in: app), "the link within the site, as written")
        XCTAssertEqual(site.headers(of: "/reached").map { $0["sec-fetch-site"] }, ["cross-site", "same-origin"])
    }
}
