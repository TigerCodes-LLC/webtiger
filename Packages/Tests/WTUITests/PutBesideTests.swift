// A tab dragged to a side of the window (095), against a scripted core: which tabs are offered
// the bands, and where the window has room; which band a point of the place for pages is in;
// and what the core is asked for a tab let go in each, from the left and from the right.
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class PutBesideTests: XCTestCase {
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

    /// The window as the core says it is: tabs 2, 5, 6, 7, 8 and 11 in the row, this one in
    /// front; these shown together with it, in the order they are drawn, of split 9; and 8 and
    /// 11 of split 10, which is not shown.
    private func snapshot(front: UInt64, shown: [UInt64] = []) -> WTWindowSnapshot {
        var said = WTWindowSnapshot()
        said.windowID = 1
        said.tab.tabID = front
        said.tab.webViewID = front + 100
        said.tab.loadState = .idle
        let row: [UInt64] = [2, 5, 6, 7, 8, 11]
        said.tabs = row.map { id in
            var tab = WTTabSummary()
            tab.tabID = id
            tab.splitID = shown.contains(id) ? 9 : [8, 11].contains(id) ? 10 : 0
            return tab
        }
        said.panes = shown.map { tab in
            var pane = WTPane()
            pane.tabID = tab
            pane.webViewID = tab + 100
            return pane
        }
        return said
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

    /// What the core was asked to put beside, in order: "tab front first" or "tab front last".
    private func asked(_ core: ScriptedCore) -> [String] {
        core.requests.compactMap { request -> String? in
            if case let .putBeside(put) = request {
                return "\(put.tabID) \(put.frontTabID) \(put.first ? "first" : "last")"
            }
            return nil
        }
    }

    func testATabIsOfferedTheBandsOnlyWhereItWouldBeTaken() async {
        let (model, core) = model()
        model.widthForPages = 2000
        XCTAssertFalse(model.canPutBeside(5), "nothing before the window is open")
        await model.open()
        await tell(model, core, snapshot(front: 2))
        // A tab of no split, beside the tab in front, of no split.
        XCTAssertTrue(model.canPutBeside(5))
        XCTAssertTrue(model.canPutBeside(6))
        // Not the tab in front itself, a tab of a split, nor a tab the row has not (D4).
        XCTAssertFalse(model.canPutBeside(2), "the tab in front")
        XCTAssertFalse(model.canPutBeside(8), "a tab of a split")
        XCTAssertFalse(model.canPutBeside(99), "a tab the row has not")

        // Room for two pages, each 320 points with a line between: 641 points, and no fewer.
        model.widthForPages = 641
        XCTAssertTrue(model.canPutBeside(5))
        model.widthForPages = 640
        XCTAssertFalse(model.canPutBeside(5), "no room for two")

        // The tab in front of a split of two: a third page, where there is room for three.
        await tell(model, core, snapshot(front: 2, shown: [2, 7]))
        model.widthForPages = 962
        XCTAssertTrue(model.canPutBeside(5))
        XCTAssertFalse(model.canPutBeside(7), "a page of the split")
        model.widthForPages = 961
        XCTAssertFalse(model.canPutBeside(5), "no room for three")

        // Of a split of three: none, as three are the most (093 D1).
        model.widthForPages = 2000
        await tell(model, core, snapshot(front: 2, shown: [2, 6, 7]))
        XCTAssertFalse(model.canPutBeside(5), "three are the most")

        // A short window has no room, however wide: a phone on its side.
        await tell(model, core, snapshot(front: 2))
        XCTAssertTrue(model.canPutBeside(5))
        model.isShort = true
        XCTAssertFalse(model.canPutBeside(5), "a short window")
    }

    func testTheBandsAreAQuarterOfThePlaceForPagesAlongEitherSide() {
        let (model, _) = model()
        model.widthForPages = 1000
        let bands = [0, 100, 249, 250, 500, 750, 751, 999].map { x in
            model.band(at: CGFloat(x)).map { "\($0)" } ?? "-"
        }
        XCTAssertEqual(bands, ["left", "left", "left", "-", "-", "-", "right", "right"])
        model.widthForPages = 0
        XCTAssertNil(model.band(at: 0), "no place, no band")
    }

    func testWhatIsAskedIsTheTabTheTabInFrontAndTheEndAsThePagesAreDrawn() async {
        let (model, core) = model()
        await model.open()
        model.widthForPages = 2000
        await tell(model, core, snapshot(front: 2))
        model.putBeside(5, at: .right, rightToLeft: false)
        model.putBeside(5, at: .left, rightToLeft: false)
        XCTAssertEqual(asked(core), ["5 2 last", "5 2 first"], "the right is the end, the left the start")
        // Drawn from the right, the first page is the rightmost (D6).
        model.putBeside(6, at: .right, rightToLeft: true)
        model.putBeside(6, at: .left, rightToLeft: true)
        XCTAssertEqual(asked(core).suffix(2), ["6 2 first", "6 2 last"], "from the right, the other way round")

        // Nothing is asked for a tab that would not be taken: the tab in front, a tab of a split,
        // and any tab beside a split of three.
        model.putBeside(2, at: .left, rightToLeft: false)
        model.putBeside(8, at: .right, rightToLeft: false)
        await tell(model, core, snapshot(front: 7, shown: [2, 6, 7]))
        model.putBeside(5, at: .left, rightToLeft: false)
        XCTAssertEqual(asked(core).count, 4, "nothing more")

        // Beside a split of two, the tab in front is named, whichever page it is.
        await tell(model, core, snapshot(front: 7, shown: [2, 7]))
        model.putBeside(5, at: .left, rightToLeft: false)
        XCTAssertEqual(asked(core).last, "5 7 first")
    }
}
