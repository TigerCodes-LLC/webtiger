// What Guard refused for a page (083), the window's model against a scripted core: it asks
// of the tab in front, holds what the core says where the core says it is known, and forgets
// it when the panel is shut; and the panel says a count only under a sentence that says
// Guard is on.
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class GuardRefusedModelTests: XCTestCase {
    /// What the core says Guard refused: nothing where it says that is not known.
    private final class Says: @unchecked Sendable {
        var refused: UInt32?
    }

    /// A model over a core that opens window 1 with tab 2, and says of what Guard refused
    /// what a test tells it to.
    private func opened(_ says: Says) async -> (BrowserModel, ScriptedCore) {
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
            case .queryGuardRefused:
                var refused = WTGuardRefused()
                refused.known = says.refused != nil
                refused.count = says.refused ?? 0
                return .guardRefused(refused)
            default:
                return .ack(WTAck())
            }
        }
        let model = BrowserModel(session: BrowserSession(core: core, engine: WebKitEngine()))
        await model.open()
        return (model, core)
    }

    /// The tabs the core was asked about, in order.
    private func asked(_ core: ScriptedCore) -> [UInt64] {
        core.requests.compactMap { request in
            if case let .queryGuardRefused(query) = request {
                query.tabID
            } else {
                nil
            }
        }
    }

    /// Lets the model's tasks run until `done`, and a moment more.
    private func settle(until done: () -> Bool) async {
        for _ in 0 ..< 500 {
            if done() {
                break
            }
            try? await Task.sleep(for: .milliseconds(2))
        }
        try? await Task.sleep(for: .milliseconds(20))
    }

    func testTheModelAsksOfTheTabInFrontAndHoldsWhatTheCoreSaysWhereThatIsKnown() async {
        let says = Says()
        let (model, core) = await opened(says)
        XCTAssertNil(model.guardRefused, "nothing until the core has said")
        XCTAssertEqual(asked(core), [], "and nothing is asked until somebody asks")

        says.refused = 12
        model.askGuardRefused()
        await settle { model.guardRefused == 12 }
        XCTAssertEqual(model.guardRefused, 12)
        XCTAssertEqual(asked(core), [2], "of the tab in front")
        // Nought is a count like any other: the page was left alone.
        says.refused = 0
        model.askGuardRefused()
        await settle { model.guardRefused == 0 }
        XCTAssertEqual(model.guardRefused, 0)
        // Not known: nothing is held, whatever was before.
        says.refused = nil
        model.askGuardRefused()
        await settle { model.guardRefused == nil }
        XCTAssertNil(model.guardRefused)

        // The panel shut: what was said is forgotten, to be asked for again.
        says.refused = 5
        model.askGuardRefused()
        await settle { model.guardRefused == 5 }
        model.closeGuard()
        XCTAssertNil(model.guardRefused)
        XCTAssertEqual(asked(core).count, 4)
    }

    func testWhileThePanelIsOpenTheModelAsksAgainAndAgainAndNoMoreOnceItIsShut() async {
        let says = Says()
        let (model, core) = await opened(says)
        says.refused = 3
        let watching = Task { await model.watchGuardRefused(every: .milliseconds(5)) }
        await settle { model.guardRefused == 3 }
        XCTAssertEqual(model.guardRefused, 3)
        // The page fetches on: nobody asks, and the model has it all the same.
        says.refused = 4
        await settle { model.guardRefused == 4 }
        XCTAssertEqual(model.guardRefused, 4)
        XCTAssertGreaterThan(asked(core).count, 2)
        XCTAssertTrue(asked(core).allSatisfy { $0 == 2 }, "of the tab in front, each time")

        // The panel shut: its task is over, and nothing more is asked.
        watching.cancel()
        await watching.value
        let count = asked(core).count
        try? await Task.sleep(for: .milliseconds(60))
        XCTAssertEqual(asked(core).count, count)
    }

    func testThePanelSaysACountOnlyUnderASentenceThatSaysGuardIsOn() {
        let on = CatalogueGuard.on.panel
        let off = CatalogueGuard.offSite.panel
        XCTAssertTrue(on.isOn)
        XCTAssertFalse(off.isOn)
        XCTAssertEqual(GuardPage.counted(7, under: on), 7)
        XCTAssertEqual(GuardPage.counted(0, under: on), 0)
        XCTAssertNil(GuardPage.counted(nil, under: on))
        // Off: whatever the core said a moment ago is not under it.
        XCTAssertNil(GuardPage.counted(7, under: off))
        // The words are the count's own.
        XCTAssertEqual(Words.guardRefused.filled(12, locale: Locale(identifier: "en")), "Refused on this page: 12")
        XCTAssertEqual(BrowserModel.guardRefusedAsksAgain, .seconds(1))
    }
}
