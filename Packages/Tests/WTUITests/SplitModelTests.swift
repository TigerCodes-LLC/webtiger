// Split view (084), against a scripted core: which pages a window draws of what the core says
// it shows, when it has room for two, what it asks of the core to make a split and to end
// one, and what it says of them in the command bar, in an undo and in the row.
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class SplitModelTests: XCTestCase {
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

    private func pane(_ tab: UInt64, webView: UInt64, title: String = "", host: String = "", state: WTLoadState = .idle) -> WTPane {
        var pane = WTPane()
        pane.tabID = tab
        pane.webViewID = webView
        pane.title = title
        pane.address.host = host
        pane.loadState = state
        return pane
    }

    /// The window as the core says it is: tab 2 in front with web view 4, and the pages it
    /// shows together.
    private func snapshot(_ panes: [WTPane] = [], undoes kind: String = "") -> WTWindowSnapshot {
        var said = WTWindowSnapshot()
        said.windowID = 1
        said.tab.tabID = 2
        said.tab.webViewID = 4
        said.tab.loadState = .idle
        said.panes = panes
        said.undoArrangement = kind
        return said
    }

    /// What the core was asked of splits, in order.
    private func asked(_ core: ScriptedCore) -> [String] {
        core.requests.compactMap { request -> String? in
            switch request {
            case let .splitTab(split): "split \(split.tabID) beside \(split.besideTabID)"
            case let .endSplit(end): "end \(end.tabID)"
            case let .activateTab(activate): "front \(activate.tabID)"
            default: nil
            }
        }
    }

    /// Lets the session's event task run.
    private func settle(until done: () -> Bool) async {
        for _ in 0 ..< 200 {
            if done() {
                break
            }
            await Task.yield()
            try? await Task.sleep(for: .milliseconds(2))
        }
    }

    /// Tells the model what the core says, and waits until it has it.
    private func tell(_ model: BrowserModel, _ core: ScriptedCore, _ said: WTWindowSnapshot) async {
        // A snapshot that says something else first: the wait is for one that has arrived.
        var marker = said
        marker.rowTabs = UInt32(model.rowTabs) + 1
        core.emit(marker, subscription: 3)
        let expected = Int(marker.rowTabs)
        await settle { model.rowTabs == expected }
        XCTAssertEqual(model.rowTabs, expected, "the model was told")
    }

    private func drawn(_ model: BrowserModel) -> [String] {
        model.pagesShown.map { page in
            "\(page.id): tab \(page.tabID) view \(page.webViewID) \(page.inUse ? "in use" : "beside") \(page.drawn)"
                + (page.name.isEmpty ? "" : " \"\(page.name)\"")
        }
    }

    func testAWindowDrawsTheSplitTheCoreSaysWhereItHasRoomAndThePageInUseAloneWhereItHasNone() async {
        let (model, core) = model()
        await model.open()
        await tell(model, core, snapshot())
        // No split: the page of the tab in front, alone, however wide the window is.
        model.widthForPages = 2000
        XCTAssertFalse(model.isSplit)
        XCTAssertFalse(model.showsSplit)
        XCTAssertEqual(drawn(model), ["0: tab 2 view 4 in use page"])

        // The core says two pages: they are drawn in the order it says them, the one in
        // front marked as in use, where each has 320 points and the line between has one.
        await tell(model, core, snapshot([pane(2, webView: 4, title: "Notes"), pane(7, webView: 9, title: "Other", host: "example.com")]))
        XCTAssertTrue(model.isSplit)
        model.widthForPages = 641
        XCTAssertTrue(model.showsSplit)
        XCTAssertEqual(drawn(model), ["0: tab 2 view 4 in use page", "1: tab 7 view 9 beside page \"Other\""])
        // A point narrower, the page in use is drawn alone. The split is as it was.
        model.widthForPages = 640
        XCTAssertFalse(model.showsSplit)
        XCTAssertTrue(model.isSplit)
        XCTAssertEqual(drawn(model), ["0: tab 2 view 4 in use page"])
        // A short window (a phone on its side) has no room, however wide.
        model.widthForPages = 2000
        XCTAssertTrue(model.showsSplit)
        model.isShort = true
        XCTAssertFalse(model.showsSplit)
        XCTAssertFalse(model.hasRoom(forPages: 1), "a short window is asked for no pages side by side")
        model.isShort = false
        // Room is by how many pages there are: three need three times the width, and two lines.
        model.widthForPages = 961
        XCTAssertFalse(model.hasRoom(forPages: 3))
        model.widthForPages = 962
        XCTAssertTrue(model.hasRoom(forPages: 3))
        XCTAssertFalse(model.hasRoom(forPages: 0))

        // Three pages, were a core to say three, are drawn where three have room, and the
        // one in use alone where two would have.
        await tell(model, core, snapshot([pane(2, webView: 4), pane(7, webView: 9), pane(8, webView: 10)]))
        model.widthForPages = 961
        XCTAssertFalse(model.showsSplit)
        XCTAssertEqual(drawn(model).count, 1)
        model.widthForPages = 962
        XCTAssertTrue(model.showsSplit)
        XCTAssertEqual(drawn(model).map { $0.prefix(8) }, ["0: tab 2", "1: tab 7", "2: tab 8"])

        // The other page in front, as the core says when it is pressed: the same places,
        // and the other is the one in use.
        var other = snapshot([pane(2, webView: 4, title: "Notes"), pane(7, webView: 9, title: "Other")])
        other.tab.tabID = 7
        other.tab.webViewID = 9
        await tell(model, core, other)
        XCTAssertEqual(drawn(model), ["0: tab 2 view 4 beside page \"Notes\"", "1: tab 7 view 9 in use page"])
    }

    func testWhatIsNoSplitIsDrawnAsOnePage() async {
        let (model, core) = model()
        await model.open()
        model.widthForPages = 2000
        // Pages that do not have the tab in front among them are no split of this tab's;
        // nor is one page.
        await tell(model, core, snapshot([pane(7, webView: 9), pane(8, webView: 10)]))
        XCTAssertFalse(model.isSplit)
        XCTAssertEqual(drawn(model), ["0: tab 2 view 4 in use page"])
        await tell(model, core, snapshot([pane(2, webView: 4)]))
        XCTAssertFalse(model.isSplit)
        XCTAssertFalse(model.showsSplit)
        XCTAssertEqual(drawn(model), ["0: tab 2 view 4 in use page"])
    }

    func testAPageWithNothingToDrawSaysWhatItIsAndTheOneInUseIsDrawnAsATabInUseIs() async {
        let (model, core) = model()
        await model.open()
        model.widthForPages = 2000
        // Beside the page in use: a tab with no web view yet is named by its title; with no
        // title, by its site; with neither, by nothing (the window has the words for it).
        // One whose load failed has no page of its own to draw, web view or none.
        await tell(model, core, snapshot([pane(2, webView: 4), pane(7, webView: 0, title: "Other", host: "example.com", state: .loading)]))
        XCTAssertEqual(drawn(model).last, "1: tab 7 view 0 beside named \"Other\"")
        await tell(model, core, snapshot([pane(2, webView: 4), pane(7, webView: 0, host: "example.com")]))
        XCTAssertEqual(drawn(model).last, "1: tab 7 view 0 beside named \"example.com\"")
        await tell(model, core, snapshot([pane(2, webView: 4), pane(7, webView: 0)]))
        XCTAssertEqual(drawn(model).last, "1: tab 7 view 0 beside named")
        await tell(model, core, snapshot([pane(2, webView: 4), pane(7, webView: 9, title: "Gone", state: .failed)]))
        XCTAssertEqual(drawn(model).last, "1: tab 7 view 9 beside named \"Gone\"")
        // A page that is loading with a web view is drawn: the web view has what there is.
        await tell(model, core, snapshot([pane(2, webView: 4), pane(7, webView: 9, title: "Coming", state: .loading)]))
        XCTAssertEqual(drawn(model).last, "1: tab 7 view 9 beside page \"Coming\"")

        // The one in use is drawn from what the core says of the tab in front, as it is
        // when it is alone: the failed page, the empty tab's words, or its web view.
        var failed = snapshot([pane(2, webView: 0), pane(7, webView: 9)])
        failed.tab.loadState = .failed
        await tell(model, core, failed)
        XCTAssertEqual(drawn(model).first, "0: tab 2 view 4 in use failed")
        var empty = snapshot([pane(7, webView: 9), pane(2, webView: 0)])
        empty.tab.webViewID = 0
        await tell(model, core, empty)
        XCTAssertEqual(drawn(model), ["0: tab 7 view 9 beside page", "1: tab 2 view 0 in use empty"])
        // Alone, the same.
        model.widthForPages = 100
        XCTAssertEqual(drawn(model), ["0: tab 2 view 0 in use empty"])
        failed.panes = []
        await tell(model, core, failed)
        XCTAssertEqual(drawn(model), ["0: tab 2 view 4 in use failed"])
    }

    func testSplitViewAsksTheCoreForAnEmptyTabBesideTheTabInFrontAndCloseSplitToEndIt() async {
        let (model, core) = model()
        // Before the window is open there is nothing to split.
        model.widthForPages = 2000
        XCTAssertFalse(model.canOpenSplit)
        model.openSplit()
        model.closeSplit()
        await model.open()
        await tell(model, core, snapshot())
        XCTAssertEqual(asked(core), [])

        // With room for two pages and no split, the command asks for one of the tab in
        // front, with no other tab named: the core opens an empty one.
        XCTAssertTrue(model.canOpenSplit)
        model.openSplit()
        XCTAssertEqual(asked(core), ["split 2 beside 0"])
        // There is no split to end.
        model.closeSplit()
        XCTAssertEqual(asked(core), ["split 2 beside 0"])
        // With no room, nothing is asked: a point too narrow, and a short window.
        model.widthForPages = 640
        XCTAssertFalse(model.canOpenSplit)
        model.openSplit()
        model.widthForPages = 641
        XCTAssertTrue(model.canOpenSplit)
        model.isShort = true
        XCTAssertFalse(model.canOpenSplit)
        model.openSplit()
        model.openOrCloseSplit()
        XCTAssertEqual(asked(core), ["split 2 beside 0"])
        model.isShort = false

        // The tab in front is of a split of two, in a window with no room for three: there is
        // no page to give it (093), and the split there is can be ended, room or no room. The
        // one command with two names does the one there is.
        await tell(model, core, snapshot([pane(2, webView: 4), pane(7, webView: 9)]))
        XCTAssertFalse(model.canOpenSplit)
        model.openSplit()
        XCTAssertEqual(asked(core), ["split 2 beside 0"])
        model.closeSplit()
        XCTAssertEqual(asked(core), ["split 2 beside 0", "end 2"])
        model.widthForPages = 100
        model.openOrCloseSplit()
        XCTAssertEqual(asked(core), ["split 2 beside 0", "end 2", "end 2"])
        model.widthForPages = 2000
        await tell(model, core, snapshot())
        model.openOrCloseSplit()
        XCTAssertEqual(asked(core), ["split 2 beside 0", "end 2", "end 2", "split 2 beside 0"])
    }

    func testSplitViewGivesASplitOfTwoAThirdPageWhereThereIsRoomForThreeAndAskedOfThreeDoesNothing() async {
        let (model, core) = model()
        await model.open()
        await tell(model, core, snapshot([pane(2, webView: 4), pane(7, webView: 9)]))
        // Room for three pages of 320 points and the two lines between them: "Split View"
        // asks the core for a third page beside the tab in front, as it asks for a second.
        model.widthForPages = 961
        XCTAssertFalse(model.canOpenSplit, "no room for three")
        model.openSplit()
        model.widthForPages = 962
        XCTAssertTrue(model.canOpenSplit, "room for three")
        model.openSplit()
        XCTAssertEqual(asked(core), ["split 2 beside 0"])
        // The menu's one item ends the split all the same (093 D9).
        model.openOrCloseSplit()
        XCTAssertEqual(asked(core), ["split 2 beside 0", "end 2"])

        // Three are the most: a split of three is given no fourth, however wide the window.
        await tell(model, core, snapshot([pane(2, webView: 4), pane(7, webView: 9), pane(8, webView: 10)]))
        model.widthForPages = 4000
        XCTAssertFalse(model.canOpenSplit, "three are the most")
        model.openSplit()
        XCTAssertEqual(asked(core), ["split 2 beside 0", "end 2"])
        XCTAssertEqual(BrowserModel.mostPages, 3)
    }

    func testTheCommandBarOffersSplitViewWhereThereIsRoomAndCloseSplitWhereThereIsASplit() async {
        let (model, core) = model()
        await model.open()
        await tell(model, core, snapshot())
        // (The pages beside the one in use have commands of their own: 094.)
        func offered() -> [String] {
            model.barCommands().map(\.name).filter { $0 == "split.open" || $0 == "split.close" }
        }
        // A narrow window (a phone's) is offered neither.
        model.widthForPages = 400
        XCTAssertEqual(offered(), [])
        model.widthForPages = 1000
        XCTAssertEqual(offered(), ["split.open"])
        let open = model.barCommands().first { $0.name == "split.open" }
        XCTAssertEqual(open?.words, Words.splitOpen)
        open?.action()
        XCTAssertEqual(asked(core), ["split 2 beside 0"])

        // A split of two, in a window with room for three: a third page (093), and the end.
        await tell(model, core, snapshot([pane(2, webView: 4), pane(7, webView: 9)]))
        XCTAssertEqual(offered(), ["split.open", "split.close"])
        let close = model.barCommands().first { $0.name == "split.close" }
        XCTAssertEqual(close?.words, Words.splitClose)
        close?.action()
        XCTAssertEqual(asked(core), ["split 2 beside 0", "end 2"])
        // With room for two and not three, the end only.
        model.widthForPages = 961
        XCTAssertEqual(offered(), ["split.close"])
        // Made narrow, the window draws one page, and the split can still be ended.
        model.widthForPages = 400
        XCTAssertEqual(offered(), ["split.close"])
        // A split of three is offered its end, and no fourth page.
        await tell(model, core, snapshot([pane(2, webView: 4), pane(7, webView: 9), pane(8, webView: 10)]))
        model.widthForPages = 4000
        XCTAssertEqual(offered(), ["split.close"])
    }

    func testAnUndoNamesASplitMadeAndOneEndedAndTheRowSaysWhichTabsAreOfOne() async {
        let english = Locale(identifier: "en")
        XCTAssertEqual(BrowserModel.undoWords(for: "split.made"), Words.undoSplitMade)
        XCTAssertEqual(BrowserModel.undoWords(for: "split.ended"), Words.undoSplitEnded)
        XCTAssertEqual(Words.undoSplitMade.string(english), "Undo Split View")
        XCTAssertEqual(Words.undoSplitEnded.string(english), "Undo Close Split")
        XCTAssertEqual(Words.splitOpen.string(english), "Split View")
        XCTAssertEqual(Words.splitClose.string(english), "Close Split")
        let (model, core) = model()
        await model.open()
        await tell(model, core, snapshot(undoes: "split.made"))
        XCTAssertEqual(model.treeUndo?.words, Words.undoSplitMade)

        // What is said of a tab beside its name: that it is of a split, after what it is
        // and before what it is doing.
        var tab = WTTabSummary()
        tab.tabID = 2
        XCTAssertEqual(TabStrip.said(of: tab, locale: english), "")
        tab.splitID = 1
        XCTAssertEqual(TabStrip.said(of: tab, locale: english), "In Split View")
        tab.kept = true
        tab.keepsAwake = [.sound]
        XCTAssertEqual(TabStrip.said(of: tab, locale: english), "Site, In Split View, Playing sound")
    }
}
