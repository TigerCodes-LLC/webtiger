// Keys for split view (094), against a scripted core: which page is on the left of the one in
// use and which on the right, as the pages are drawn, in a split of two and of three; none at
// either end, none where no split is shown; what is asked of the core for each; and the command
// bar's two commands, each where there is such a page.
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class SplitKeysTests: XCTestCase {
    /// A model over a core that opens window 1 with tab 2 and says Ack to the rest.
    private func model() -> (BrowserModel, ScriptedCore) {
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
        return (BrowserModel(session: BrowserSession(core: core, engine: WebKitEngine())), core)
    }

    /// The window as the core says it is: this tab in front, and these tabs shown together,
    /// in the order they are drawn.
    private func snapshot(front: UInt64, of tabs: [UInt64]) -> WTWindowSnapshot {
        var said = WTWindowSnapshot()
        said.windowID = 1
        said.tab.tabID = front
        said.tab.webViewID = front + 100
        said.tab.loadState = .idle
        said.panes = tabs.map { tab in
            var pane = WTPane()
            pane.tabID = tab
            pane.webViewID = tab + 100
            return pane
        }
        return said
    }

    /// What the core was asked to bring in front, in order.
    private func asked(_ core: ScriptedCore) -> [UInt64] {
        core.requests.compactMap { request -> UInt64? in
            if case let .activateTab(activate) = request {
                return activate.tabID
            }
            return nil
        }
    }

    /// Tells the model what the core says, and waits until it has it.
    private func tell(_ model: BrowserModel, _ core: ScriptedCore, _ said: WTWindowSnapshot) async {
        // A snapshot that says something else first: the wait is for one that has arrived.
        var marker = said
        marker.rowTabs = UInt32(model.rowTabs) + 1
        core.emit(marker, subscription: 3)
        let expected = Int(marker.rowTabs)
        for _ in 0 ..< 200 {
            if model.rowTabs == expected {
                break
            }
            await Task.yield()
            try? await Task.sleep(for: .milliseconds(2))
        }
        XCTAssertEqual(model.rowTabs, expected, "the model was told")
    }

    /// The tabs on the left and on the right of the one in use, as "left right", with "-"
    /// for none.
    private func beside(_ model: BrowserModel, rightToLeft: Bool = false) -> String {
        [PageSide.left, .right].map { side in
            model.tabBeside(side, rightToLeft: rightToLeft).map(String.init) ?? "-"
        }.joined(separator: " ")
    }

    func testThePagesBesideTheOneInUseAreTheOnesDrawnOnItsLeftAndOnItsRight() async {
        let (model, core) = model()
        await model.open()
        model.widthForPages = 2000
        // No split: nothing beside.
        await tell(model, core, snapshot(front: 2, of: []))
        XCTAssertEqual(beside(model), "- -")

        // A split of two: from the first, the second is on the right and nothing on the left;
        // from the second, the other way round. Neither end goes round to the other (094 D4).
        await tell(model, core, snapshot(front: 2, of: [2, 7]))
        XCTAssertEqual(beside(model), "- 7")
        await tell(model, core, snapshot(front: 7, of: [2, 7]))
        XCTAssertEqual(beside(model), "2 -")

        // A split of three: the middle page has one on either side.
        await tell(model, core, snapshot(front: 2, of: [2, 7, 8]))
        XCTAssertEqual(beside(model), "- 7")
        await tell(model, core, snapshot(front: 7, of: [2, 7, 8]))
        XCTAssertEqual(beside(model), "2 8")
        await tell(model, core, snapshot(front: 8, of: [2, 7, 8]))
        XCTAssertEqual(beside(model), "7 -")

        // In a window whose language reads from the right, the pages are drawn from the right:
        // the first is rightmost, and left and right are as they are drawn (D3).
        await tell(model, core, snapshot(front: 2, of: [2, 7, 8]))
        XCTAssertEqual(beside(model, rightToLeft: true), "7 -")
        await tell(model, core, snapshot(front: 7, of: [2, 7, 8]))
        XCTAssertEqual(beside(model, rightToLeft: true), "8 2")
        await tell(model, core, snapshot(front: 8, of: [2, 7, 8]))
        XCTAssertEqual(beside(model, rightToLeft: true), "- 7")

        // A split the window has no room to show is not beside anything (D5): the page in use
        // is drawn alone. With room again, the pages are beside it again.
        model.widthForPages = 961
        XCTAssertEqual(beside(model), "- -")
        model.widthForPages = 962
        XCTAssertEqual(beside(model), "7 -")
        model.isShort = true
        XCTAssertEqual(beside(model), "- -")
        model.isShort = false

        // Pages that do not have the tab in front among them are no split of its.
        await tell(model, core, snapshot(front: 2, of: [7, 8]))
        XCTAssertEqual(beside(model), "- -")
    }

    func testAPageBesideIsAskedToComeInFrontAndNothingIsAskedWhereThereIsNone() async {
        let (model, core) = model()
        await model.open()
        model.widthForPages = 2000
        await tell(model, core, snapshot(front: 7, of: [2, 7, 8]))
        model.usePageBeside(.left, rightToLeft: false)
        model.usePageBeside(.right, rightToLeft: false)
        XCTAssertEqual(asked(core), [2, 8], "the page on the left, then the page on the right")
        model.usePageBeside(.left, rightToLeft: true)
        XCTAssertEqual(asked(core), [2, 8, 8], "on the left where the pages are drawn from the right")

        // At an end, nothing is asked: the key does nothing, and it is no mistake.
        await tell(model, core, snapshot(front: 2, of: [2, 7]))
        model.usePageBeside(.left, rightToLeft: false)
        XCTAssertEqual(asked(core), [2, 8, 8])
        model.usePageBeside(.right, rightToLeft: false)
        XCTAssertEqual(asked(core), [2, 8, 8, 7])
        // Nor where no split is shown.
        model.widthForPages = 400
        model.usePageBeside(.right, rightToLeft: false)
        await tell(model, core, snapshot(front: 2, of: []))
        model.widthForPages = 2000
        model.usePageBeside(.right, rightToLeft: false)
        model.usePageBeside(.left, rightToLeft: false)
        XCTAssertEqual(asked(core), [2, 8, 8, 7])
    }

    func testTheCommandBarOffersThePagesOnTheLeftAndOnTheRightWhereThereAreSuch() async {
        let english = Locale(identifier: "en")
        XCTAssertEqual(Words.splitLeft.string(english), "Page on the Left")
        XCTAssertEqual(Words.splitRight.string(english), "Page on the Right")
        let (model, core) = model()
        await model.open()
        model.widthForPages = 2000
        func offered() -> [String] {
            model.barCommands().map(\.name).filter { $0 == "split.left" || $0 == "split.right" }
        }
        await tell(model, core, snapshot(front: 2, of: []))
        XCTAssertEqual(offered(), [], "no split")

        await tell(model, core, snapshot(front: 7, of: [2, 7, 8]))
        XCTAssertEqual(offered(), ["split.left", "split.right"])
        let commands = model.barCommands()
        let left = commands.first { $0.name == "split.left" }
        let right = commands.first { $0.name == "split.right" }
        XCTAssertEqual(left?.words, Words.splitLeft)
        XCTAssertEqual(right?.words, Words.splitRight)
        left?.action()
        right?.action()
        XCTAssertEqual(asked(core), [2, 8], "each asks for its page")

        // At either end, the one there is; where the window shows no split, neither.
        await tell(model, core, snapshot(front: 2, of: [2, 7, 8]))
        XCTAssertEqual(offered(), ["split.right"])
        await tell(model, core, snapshot(front: 8, of: [2, 7, 8]))
        XCTAssertEqual(offered(), ["split.left"])
        model.widthForPages = 961
        XCTAssertEqual(offered(), [])

        // In a window whose language reads from the right, the last page is drawn leftmost.
        model.widthForPages = 2000
        model.windowDoes.rightToLeft = true
        XCTAssertEqual(offered(), ["split.right"])
        model.barCommands().first { $0.name == "split.right" }?.action()
        XCTAssertEqual(asked(core), [2, 8, 7], "the page drawn on the right of the last is the one before it")
    }
}
