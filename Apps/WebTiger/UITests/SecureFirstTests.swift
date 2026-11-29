// HTTPS first (075) in the app, in fake mode, with the real core and the real engine. The test
// site is this device, and speaks plain HTTP: by fake mode's own name for this device, its
// address in the clear is tried at its secure address first, as an address at a name of the
// public web is. What the engine says of a site that answers a secure hello in plain words is
// the adapter's suite's; this is the app as it is put together.
import XCTest

@MainActor
final class SecureFirstTests: AppTestCase {
    /// An address typed in the clear is tried securely first: the site, which has no secure
    /// address, is not asked for its page. The page says so, names the site over the one
    /// button that goes on, and has no way past a certificate; Apple's accessibility audit
    /// passes over it. Trying again asks securely again, and the offer is there again. Gone
    /// on, the page arrives in the clear, asked for once, and is marked as not secure; and
    /// another address of the same host is then loaded as it is written, at once.
    func testASiteWithNoSecureAddressIsOfferedInTheClearAndGoneOnToByOnePress() {
        let name = "https-first.localhost"
        let plain = "http://\(name):\(site.port)"
        let app = launch(start: site.url("/"))
        XCTAssertTrue(pageShows("Home", in: app))
        XCTAssertEqual(site.secureHellos, 0, "this device's usual address is loaded as it is written")
        let field = app.textFields["address-field"]
        openLocation(field, in: app)

        field.typeText("\(plain)/landed\n")

        // Tried securely, and not in the clear: the page says the site has no secure
        // connection, and offers to try again or to go on without one.
        let goOn = app.buttons["in-the-clear-go-on"]
        XCTAssertTrue(goOn.waitForExistence(timeout: 30), "the failed page offers the address in the clear")
        XCTAssertTrue(app.staticTexts["This site doesn’t offer a secure connection."].exists, "which trouble it is")
        XCTAssertEqual(goOn.label, "Go On to \(name) (Not Secure)")
        XCTAssertTrue(app.buttons["retry"].exists)
        XCTAssertFalse(app.buttons["certificate-advanced"].exists, "it is no certificate's warning")
        XCTAssertFalse(app.images["security-secure"].exists, "nothing vouches for an address that could not be had")
        let first = site.secureHellos
        XCTAssertGreaterThan(first, 0, "the site was asked securely")
        XCTAssertEqual(site.headers(of: "/landed").count, 0, "and not for its page in the clear")
        audit(app, "a site with no secure connection")

        // Tried again: securely again, and the offer is there again.
        press(app.buttons["retry"])
        let deadline = Date().addingTimeInterval(30)
        while site.secureHellos <= first, Date() < deadline {
            RunLoop.current.run(until: Date().addingTimeInterval(0.1))
        }
        XCTAssertGreaterThan(site.secureHellos, first, "asked securely again")
        XCTAssertTrue(goOn.waitForExistence(timeout: 30), "the offer is there again")
        XCTAssertEqual(site.headers(of: "/landed").count, 0, "trying again went nowhere in the clear")

        press(goOn)

        // Gone on: the site's page, asked for once in the clear, and marked as what it is.
        XCTAssertTrue(pageShows("Landed", in: app), "the site's page")
        XCTAssertEqual(site.headers(of: "/landed").count, 1)
        XCTAssertTrue(app.images["security-insecure"].waitForExistence(timeout: 30), "marked as not secure")
        expect(field, toShow: "\(plain)/landed")
        XCTAssertFalse(app.buttons["retry"].exists)

        // The host was chosen: another of its addresses is loaded as written, at once.
        let hellos = site.secureHellos
        openLocation(field, in: app)
        field.typeText("\(plain)/\n")
        XCTAssertTrue(pageShows("Home", in: app), "the site's other page, with nothing in the way")
        expect(field, toShow: "\(plain)")
        XCTAssertEqual(site.secureHellos, hellos, "not asked securely again")
        XCTAssertFalse(goOn.exists)
    }

    /// A link in a page, to an address in the clear, is tried securely first too (077): the
    /// page the link is in goes nowhere in the clear; the tab says the site has no secure
    /// connection, and offers it in the clear by the one button. Gone on, the site's page
    /// arrives in the clear, asked for once; and the page that had the link is behind it.
    func testALinkInTheClearIsTriedSecurelyAndOfferedAndThePageThatHadItIsBehindIt() {
        let name = "https-first.localhost"
        let app = launch(start: site.url("/goes-in-the-clear"))
        XCTAssertTrue(pageShows("Goes in the clear", in: app))
        XCTAssertEqual(site.secureHellos, 0)

        let link = app.webViews.links["a link"]
        XCTAssertTrue(link.waitForExistence(timeout: 30), "the page's link is there to press")
        press(link)

        let goOn = app.buttons["in-the-clear-go-on"]
        XCTAssertTrue(goOn.waitForExistence(timeout: 30), "the failed page offers the address in the clear")
        XCTAssertTrue(app.staticTexts["This site doesn’t offer a secure connection."].exists, "which trouble it is")
        XCTAssertEqual(goOn.label, "Go On to \(name) (Not Secure)")
        XCTAssertGreaterThan(site.secureHellos, 0, "the site was asked securely")
        XCTAssertEqual(site.headers(of: "/landed").count, 0, "and not for its page in the clear")

        press(goOn)

        XCTAssertTrue(pageShows("Landed", in: app), "the site's page")
        XCTAssertEqual(site.headers(of: "/landed").count, 1, "asked for once, in the clear")
        XCTAssertTrue(app.images["security-insecure"].waitForExistence(timeout: 30), "marked as not secure")

        // Back goes to the page that had the link.
        let back = app.buttons["back"]
        XCTAssertTrue(back.waitForExistence(timeout: 30))
        press(back)
        XCTAssertTrue(pageShows("Goes in the clear", in: app), "the page that had the link")
    }
}
