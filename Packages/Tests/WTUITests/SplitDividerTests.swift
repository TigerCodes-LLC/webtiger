// A divider that moves (092), against a scripted core: how wide the pages of a split are drawn
// from the shares the core says, within their bounds and while a line is dragged; what a line
// asks of the core when it is let go, double-clicked or stepped; and what a screen reader is told
// of it. Of two pages, and of three (093), with a line between each two.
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

    /// The window as the core says it is: tab 2 in front, and beside it tab 7, and tab 8
    /// where there are three shares, the pages sharing the width as said; or no split, with
    /// no shares.
    private func snapshot(shares: [UInt32]?) -> WTWindowSnapshot {
        var said = WTWindowSnapshot()
        said.windowID = 1
        said.tab.tabID = 2
        said.tab.webViewID = 4
        said.tab.loadState = .idle
        if let shares {
            said.panes = zip([(2, 4), (7, 9), (8, 10)], shares).map { tab, share in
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

    /// The widths the pages are drawn at, to a thousandth of a point: what is drawn is no
    /// nearer than that.
    private func expect(_ widths: [CGFloat], _ wanted: [CGFloat], _ what: String = "", line: UInt = #line) {
        let near = widths.count == wanted.count && zip(widths, wanted).allSatisfy { abs($0 - $1) < 0.001 }
        XCTAssertTrue(near, "\(widths), not \(wanted) \(what)", line: line)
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
        expect(model.pageWidths(in: 1401), [980, 420])
        // In a thousand, the second would be narrower than a page is drawn: it is 320.
        expect(model.pageWidths(in: 1001), [680, 320])
        // A core before 1.82 says no shares: half and half.
        await tell(model, core, snapshot(shares: [0, 0]))
        expect(model.pageWidths(in: 1401), [700, 700])

        // In a window too narrow for the shares, no page narrower than 320 points: the line
        // is as near to its place as that lets it be.
        await tell(model, core, snapshot(shares: [800, 200]))
        expect(model.pageWidths(in: 700), [379, 320])
        await tell(model, core, snapshot(shares: [200, 800]))
        expect(model.pageWidths(in: 700), [320, 379])
        // And in a very wide one, no page narrower than a fifth of it, as the core keeps it.
        await tell(model, core, snapshot(shares: [950, 50]))
        expect(model.pageWidths(in: 2001), [1600, 400])

        // While the line is dragged, where the pointer puts it (the middle of the line, half a
        // point after the first page), within the same bounds.
        await tell(model, core, snapshot(shares: [500, 500]))
        expect(model.pageWidths(in: 1001, dragged: SplitDrag(line: 0, x: 610.5)), [610, 390])
        expect(model.pageWidths(in: 1001, dragged: SplitDrag(line: 0, x: 100)), [320, 680])
        expect(model.pageWidths(in: 1001, dragged: SplitDrag(line: 0, x: 990)), [680, 320])
        // There is no line after the second page.
        expect(model.pageWidths(in: 1001, dragged: SplitDrag(line: 1, x: 610.5)), [500, 500])
        expect([BrowserModel.splitLine(0, in: [500, 500])], [500.5])
    }

    func testThreePagesAreAsWideAsTheirSharesAndALineDraggedMovesOnlyThePagesEitherSideOfIt() async {
        let (model, core) = model()
        await model.open()

        // As the core says, in a place 1,400 points wide and the two lines' points.
        await tell(model, core, snapshot(shares: [450, 300, 250]))
        expect(model.pageWidths(in: 1402), [630, 420, 350])
        // The lines are drawn after the pages before them, and the lines between those.
        expect([0, 1].map { BrowserModel.splitLine($0, in: [630, 420, 350]) }, [630.5, 1051.5])
        // In a thousand, the second and third would be narrower than a page is drawn: each is
        // 320, and the first gives up the width.
        expect(model.pageWidths(in: 1000), [358, 320, 320])
        // Where the first and the last would be narrower than a page is drawn, each is 320,
        // and the page in the middle gives up the width.
        await tell(model, core, snapshot(shares: [200, 600, 200]))
        expect(model.pageWidths(in: 1402), [320, 760, 320])
        // The width is given up from the last page that has some to give: the second, then the
        // first.
        await tell(model, core, snapshot(shares: [500, 300, 200]))
        expect(model.pageWidths(in: 1100), [458, 320, 320])
        // A core before 1.82 says no shares: an even share each.
        await tell(model, core, snapshot(shares: [0, 0, 0]))
        expect(model.pageWidths(in: 1402), [1400 / 3, 1400 / 3, 1400 / 3])

        // A line dragged moves the two pages either side of it, within their bounds, and the
        // third is as it was.
        await tell(model, core, snapshot(shares: [450, 300, 250]))
        expect(model.pageWidths(in: 1402, dragged: SplitDrag(line: 1, x: 1031.5)), [630, 400, 370], "the second line")
        expect(model.pageWidths(in: 1402, dragged: SplitDrag(line: 1, x: 1400)), [630, 450, 320], "as far right as it goes")
        expect(model.pageWidths(in: 1402, dragged: SplitDrag(line: 0, x: 700.5)), [700, 350, 350], "the first line")
        expect(model.pageWidths(in: 1402, dragged: SplitDrag(line: 0, x: 0)), [320, 730, 350], "as far left as it goes")
        // There is no third line, and none before the first.
        expect(model.pageWidths(in: 1402, dragged: SplitDrag(line: 2, x: 700.5)), [630, 420, 350])
        expect(model.pageWidths(in: 1402, dragged: SplitDrag(line: -1, x: 700.5)), [630, 420, 350])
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
        XCTAssertEqual(model.splitLinePlace(0), 0.8, accuracy: 0.0001)
        model.moveSplitLine(0, to: 0.85)

        XCTAssertEqual(asked(core), ["2: 650 350", "2: 1 1", "2: 850 150"])
    }

    func testALineOfThreePagesMovedByAScreenReaderAsksForItsTwoPagesOnlyAndADoubleClickForAll() async {
        let (model, core) = model()
        await model.open()
        await tell(model, core, snapshot(shares: [450, 300, 250]))

        // Each line is where the pages before it end.
        XCTAssertEqual(model.splitLinePlace(0), 0.45, accuracy: 0.0001)
        XCTAssertEqual(model.splitLinePlace(1), 0.75, accuracy: 0.0001)
        // Stepped, a line asks for the two pages either side of it to share what they had
        // between them as it says, and for the other as it was; past the next line, it
        // asks for all of the two to the one before it, past the line before, all of the two
        // to the one after it, and the core keeps the bounds.
        model.moveSplitLine(1, to: 0.8)
        model.moveSplitLine(0, to: 0.4)
        model.moveSplitLine(1, to: 1)
        model.moveSplitLine(0, to: 0.9)
        model.moveSplitLine(1, to: 0.3)
        // There is no line after the third page, and none before the first.
        model.moveSplitLine(2, to: 0.5)
        model.moveSplitLine(-1, to: 0.5)
        // Double-clicked, either line: an even share for each of the three.
        model.evenSplit()

        XCTAssertEqual(asked(core), ["2: 450 350 200", "2: 400 350 250", "2: 450 550 0", "2: 750 0 250", "2: 450 0 550", "2: 1 1 1"])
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
        // The one line of two pages is the line between them, and says the two shares.
        await tell(model, core, snapshot(shares: [650, 350]))
        XCTAssertEqual(model.splitLineName(0, locale: english), "Divider between the pages")
        XCTAssertEqual(model.splitLineValue(0, locale: english), "65 to 35")
        XCTAssertEqual(model.splitLineValue(1, locale: english), "", "there is no second line")
    }

    func testEachLineOfThreePagesIsNamedByThePagesItIsBetweenAndSaysTheirShares() async {
        let (model, core) = model()
        await model.open()
        let english = Locale(identifier: "en")

        await tell(model, core, snapshot(shares: [450, 300, 250]))
        XCTAssertEqual(model.splitSaid, [45, 30, 25])
        XCTAssertEqual(model.splitLineName(0, locale: english), "Divider between pages 1 and 2")
        XCTAssertEqual(model.splitLineName(1, locale: english), "Divider between pages 2 and 3")
        XCTAssertEqual(model.splitLineValue(0, locale: english), "45 to 30")
        XCTAssertEqual(model.splitLineValue(1, locale: english), "30 to 25")
        XCTAssertEqual(model.splitLineValue(2, locale: english), "", "there is no third line")
        XCTAssertEqual(model.splitLineValue(-1, locale: english), "", "nor one before the first")
        // Each rounded alone, a third each would be said as 33, 33 and 33: the last is what is
        // left of a hundred.
        await tell(model, core, snapshot(shares: [333, 333, 334]))
        XCTAssertEqual(model.splitLineValue(1, locale: english), "33 to 34")
        await tell(model, core, snapshot(shares: [0, 0, 0]))
        XCTAssertEqual(model.splitSaid, [33, 33, 34], "a core before 1.82: an even share each")
    }
}
