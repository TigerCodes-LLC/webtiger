// A divider that moves (092), against a scripted core: how wide the pages of a split are drawn
// from the shares the core says, within their bounds and while the line is dragged; what the
// line asks of the core when it is let go, double-clicked or stepped; and what a screen reader
// is told of it.
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class SplitDividerTests: XCTestCase {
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

    /// The window as the core says it is: tab 2 in front, and beside it tab 7, the two
    /// sharing the width as said; or no split, with no shares.
    private func snapshot(shares: [UInt32]?) -> WTWindowSnapshot {
        var said = WTWindowSnapshot()
        said.windowID = 1
        said.tab.tabID = 2
        said.tab.webViewID = 4
        said.tab.loadState = .idle
        if let shares {
            said.panes = zip([(2, 4), (7, 9)], shares).map { tab, share in
                var pane = WTPane()
                pane.tabID = UInt64(tab.0)
                pane.webViewID = UInt64(tab.1)
                pane.share = share
                return pane
            }
        }
        return said
    }

    /// Tells the model what the core says, and waits until it has it.
    private func tell(_ model: BrowserModel, _ core: ScriptedCore, _ said: WTWindowSnapshot) async {
        var marker = said
        marker.rowTabs = UInt32(model.rowTabs) + 1
        core.emit(marker, subscription: 3)
        let expected = Int(marker.rowTabs)
        for _ in 0 ..< 200 where model.rowTabs != expected {
            await Task.yield()
            try? await Task.sleep(for: .milliseconds(2))
        }
        XCTAssertEqual(model.rowTabs, expected, "the model was told")
    }

    /// The shares the core was asked for, in order: each "tab: shares".
    private func asked(_ core: ScriptedCore) -> [String] {
        core.requests.compactMap { request -> String? in
            guard case let .setSplitShares(set) = request else { return nil }
            return "\(set.tabID): \(set.shares.map(String.init).joined(separator: " "))"
        }
    }

    func testThePagesAreAsWideAsTheirSharesAndNoNarrowerThanAPageIsDrawn() async {
        let (model, core) = model()
        await model.open()

        // As the core says, in a place 1,400 points wide and the line's point.
        await tell(model, core, snapshot(shares: [700, 300]))
        XCTAssertEqual(model.pageWidths(in: 1401), [980, 420])
        // In a thousand, the second would be narrower than a page is drawn: it is 320.
        XCTAssertEqual(model.pageWidths(in: 1001), [680, 320])
        // A core before 1.82 says no shares: half and half.
        await tell(model, core, snapshot(shares: [0, 0]))
        XCTAssertEqual(model.pageWidths(in: 1401), [700, 700])

        // In a window too narrow for the shares, no page narrower than 320 points: the line
        // is as near to its place as that lets it be.
        await tell(model, core, snapshot(shares: [800, 200]))
        XCTAssertEqual(model.pageWidths(in: 700), [379, 320])
        await tell(model, core, snapshot(shares: [200, 800]))
        XCTAssertEqual(model.pageWidths(in: 700), [320, 379])
        // And in a very wide one, no page narrower than a fifth of it, as the core keeps it.
        await tell(model, core, snapshot(shares: [950, 50]))
        XCTAssertEqual(model.pageWidths(in: 2001), [1600, 400])

        // While the line is dragged, where the pointer puts it, within the same bounds.
        await tell(model, core, snapshot(shares: [500, 500]))
        XCTAssertEqual(model.pageWidths(in: 1001, dragged: 610), [610, 390])
        XCTAssertEqual(model.pageWidths(in: 1001, dragged: 100), [320, 680])
        XCTAssertEqual(model.pageWidths(in: 1001, dragged: 990), [680, 320])
    }

    func testTheLineAsksTheCoreForTheSharesItWasLeftAtAndForHalfAndHalf() async {
        let (model, core) = model()
        await model.open()
        await tell(model, core, snapshot(shares: [500, 500]))

        // Let go: the widths it was left at, in points, for the tab in front.
        model.shareSplit([649.6, 350.4])
        // Double-clicked: an even share for each.
        model.evenSplit()
        // Moved by a screen reader, a step from where the core says it is: a fraction of the
        // width for the first, and what is left for the other.
        await tell(model, core, snapshot(shares: [800, 200]))
        model.shareSplit([0.85 * 1000, 0.15 * 1000])

        XCTAssertEqual(asked(core), ["2: 650 350", "2: 1 1", "2: 850 150"])
    }

    func testNothingIsAskedWhereThereIsNoSplitOrTheWidthsAreNotThePages() async {
        let (model, core) = model()
        await model.open()
        await tell(model, core, snapshot(shares: nil))

        model.shareSplit([600, 400])
        model.evenSplit()
        await tell(model, core, snapshot(shares: [500, 500]))
        model.shareSplit([600])
        model.shareSplit([300, 300, 400])

        XCTAssertEqual(asked(core), [])
    }

    func testTheLineSaysHowTheWidthIsSharedInHundredths() async {
        let (model, core) = model()
        await model.open()
        let english = Locale(identifier: "en")

        await tell(model, core, snapshot(shares: [650, 350]))
        XCTAssertEqual(model.splitSaid, [65, 35])
        XCTAssertEqual(Words.splitDividerShares.filled(65, 35, locale: english), "65 to 35")
        await tell(model, core, snapshot(shares: [333, 667]))
        XCTAssertEqual(model.splitSaid, [33, 67])
        // Each rounded alone, these would be said as 57 and 44: the last is what is left.
        await tell(model, core, snapshot(shares: [565, 435]))
        XCTAssertEqual(model.splitSaid, [57, 43])
        await tell(model, core, snapshot(shares: [0, 0]))
        XCTAssertEqual(model.splitSaid, [50, 50], "a core before 1.82: half and half")
        XCTAssertEqual(Words.splitDivider.string(english), "Divider between the pages")
    }
}
