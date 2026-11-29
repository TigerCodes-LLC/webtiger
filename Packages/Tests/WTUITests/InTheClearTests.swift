// Going on in the clear (075), the model against a scripted core: what the failed page is given
// to offer when the core offers the address in the clear, the request the one press sends, and
// that nothing is offered or asked where the core offers nothing.
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class InTheClearTests: XCTestCase {
    /// A model over a core that opens window 1 with tab 2, and says Ack to the rest.
    private func opened() async -> (BrowserModel, ScriptedCore) {
        let core = ScriptedCore { request in
            switch request {
            case .openWindow:
                var opened = WTWindowOpened()
                opened.windowID = 1
                opened.tabID = 2
                return .windowOpened(opened)
            case .subscribe:
                var subscribed = WTSubscribed()
                subscribed.subscriptionID = 3
                return .subscribed(subscribed)
            default:
                return .ack(WTAck())
            }
        }
        let model = BrowserModel(session: BrowserSession(core: core, engine: WebKitEngine()))
        await model.open()
        return (model, core)
    }

    /// What the core says of the tab in front.
    private struct Said {
        var state = WTLoadState.failed
        var code = "net.https_unavailable"
        /// The host the core offers in the clear; empty when it offers nothing.
        var offers = "old.example.com"
        var tab: UInt64 = 2
    }

    /// The core publishes a snapshot, and the model has taken it.
    private func says(_ said: Said = Said(), by core: ScriptedCore, to model: BrowserModel) async {
        var window = WTWindowSnapshot()
        window.windowID = 1
        window.tab.tabID = said.tab
        window.tab.loadState = said.state
        window.tab.address.url = "https://old.example.com/"
        window.tab.address.display = "old.example.com"
        if said.state == .failed {
            window.tab.errorCode = said.code
        }
        window.tab.plainFallbackHost = said.offers
        // Every snapshot differs from the one before, so that the model's taking it can be seen.
        published += 1
        window.tab.progress = Double(published) / 1000
        core.emit(window, subscription: 3)
        let progress = window.tab.progress
        for _ in 0 ..< 500 where model.tab.progress != progress {
            await Task.yield()
            try? await Task.sleep(for: .milliseconds(2))
        }
        XCTAssertEqual(model.tab.progress, progress, "the model took the snapshot")
    }

    private var published = 0

    /// The tabs the core was asked to go on in the clear in, in order.
    private func goneOn(_ core: ScriptedCore) -> [UInt64] {
        core.requests.compactMap {
            if case let .loadInTheClear(load) = $0 {
                load.tabID
            } else {
                nil
            }
        }
    }

    /// Lets the model's request tasks run.
    private func settle(until done: () -> Bool = { false }) async {
        for _ in 0 ..< 200 where !done() {
            await Task.yield()
            try? await Task.sleep(for: .milliseconds(2))
        }
    }

    func testThePageOffersTheHostTheCoreNamesAndOnePressAsksTheCore() async throws {
        let (model, core) = await opened()
        await says(by: core, to: model)

        // The failed page is given the host and the one press; nothing was asked by offering.
        XCTAssertTrue(model.canGoOnInTheClear)
        let offered = try XCTUnwrap(model.inTheClear)
        XCTAssertEqual(offered.host, "old.example.com")
        // It is no certificate's warning.
        XCTAssertNil(model.goingOn)
        await settle()
        XCTAssertEqual(goneOn(core), [])

        offered.goOn()
        await settle { !self.goneOn(core).isEmpty }

        // The core is asked, for the tab in front, once; what comes of it is the core's.
        XCTAssertEqual(goneOn(core), [2])

        // Another tab in front that offers: the core is asked for that one.
        await says(Said(offers: "shop.example.org", tab: 7), by: core, to: model)
        XCTAssertEqual(model.inTheClear?.host, "shop.example.org")
        model.goOnInTheClear()
        await settle { self.goneOn(core).count == 2 }
        XCTAssertEqual(goneOn(core), [2, 7])
    }

    func testWhereTheCoreOffersNothingNothingIsOfferedAndNothingAsked() async {
        let (model, core) = await opened()
        // A failure with nothing offered, of the same code and of another; a certificate's
        // trouble; and a page that is there, whatever host a core were to name with it.
        let nothing = [
            Said(offers: ""),
            Said(code: "net.connect", offers: ""),
            Said(code: "net.tls.untrusted", offers: ""),
            Said(state: .idle, offers: ""),
            Said(state: .idle),
            Said(state: .loading),
        ]
        for said in nothing {
            await says(said, by: core, to: model)
            XCTAssertFalse(model.canGoOnInTheClear)
            XCTAssertNil(model.inTheClear)
            // And the model asks the core nothing, whoever calls it.
            model.goOnInTheClear()
        }
        await settle()
        XCTAssertEqual(goneOn(core), [])
    }

    /// The failure has words of its own; what going on means names the site, and the button
    /// that goes on says what it does.
    func testTheWordsNameTheSiteAndTheButtonSaysItIsNotSecure() {
        let words = { (key: String) in String(
            format: Bundle.module.localizedString(forKey: key, value: nil, table: nil),
            "old.example.com"
        ) }
        XCTAssertEqual(FailedPageView.words(for: "net.https_unavailable"), "This site doesn’t offer a secure connection.")
        XCTAssertEqual(words("in_the_clear.proceed"), "Go On to old.example.com (Not Secure)")
        XCTAssertEqual(
            words("in_the_clear.warning"),
            "If you go on, what you send to old.example.com and what it shows you can be read or changed by others on the network."
        )
    }
}
