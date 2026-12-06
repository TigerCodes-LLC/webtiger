// A tab moved to another window (097), against a scripted core: "Move Tab to New Window" where
// the window has another tab and is not private, and the window opened next asking for that tab;
// and the command bar's command.
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class WindowMoveTests: XCTestCase {
    /// A core that opens window 1 with tab 2 (a private window: 9) and says Ack to the rest.
    private func session() -> (BrowserSession, ScriptedCore) {
        let core = ScriptedCore { request in
            switch request {
            case let .openWindow(open):
                var opened = WTWindowOpened()
                opened.windowID = open.privateWindow ? 9 : 1
                opened.tabID = open.movedTabID != 0 ? open.movedTabID : 2
                return .windowOpened(opened)
            case .subscribe:
                var subscribed = WTSubscribed()
                subscribed.subscriptionID = 3
                return .subscribed(subscribed)
            default:
                return .ack(WTAck())
            }
        }
        return (BrowserSession(core: core, engine: WebKitEngine()), core)
    }

    /// The window as the core says it is: these tabs in its row, the first in front.
    private func snapshot(tabs: [UInt64], privateWindow: Bool = false) -> WTWindowSnapshot {
        var said = WTWindowSnapshot()
        said.windowID = privateWindow ? 9 : 1
        said.privateWindow = privateWindow
        said.tab.tabID = tabs.first ?? 0
        said.tabs = tabs.map { id in
            var tab = WTTabSummary()
            tab.tabID = id
            return tab
        }
        return said
    }

    /// Tells the model what the core says, and waits until it has it.
    private func tell(_ model: BrowserModel, _ core: ScriptedCore, _ said: WTWindowSnapshot) async {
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

    /// The tabs the core was asked to open windows with, in order: nought for none.
    private func openedWith(_ core: ScriptedCore) -> [UInt64] {
        core.requests.compactMap { request -> UInt64? in
            if case let .openWindow(open) = request, !open.privateWindow {
                return open.movedTabID
            }
            return nil
        }
    }

    func testTheTabInFrontIsMovedToANewWindowWhereTheWindowHasAnother() async {
        let (session, core) = session()
        let model = BrowserModel(session: session)
        await model.open()
        await tell(model, core, snapshot(tabs: [2]))
        XCTAssertFalse(model.canMoveTheTabInFrontToANewWindow, "a window's only tab")
        await tell(model, core, snapshot(tabs: [2, 5]))
        XCTAssertTrue(model.canMoveTheTabInFrontToANewWindow)

        // Moved: the next window opened that is not private asks for it, and the one after
        // that for none. A private window opened between takes nothing of it.
        model.moveTheTabInFrontToANewWindow()
        let between = BrowserModel(session: session)
        between.opensPrivate = true
        await between.open()
        let next = BrowserModel(session: session)
        await next.open()
        let after = BrowserModel(session: session)
        await after.open()
        XCTAssertEqual(openedWith(core), [0, 2, 0], "the window opened next has the tab in front")
        let privateAsked = core.requests.compactMap { request -> UInt64? in
            if case let .openWindow(open) = request, open.privateWindow {
                return open.movedTabID
            }
            return nil
        }
        XCTAssertEqual(privateAsked, [0], "and the private window none")

        // A private window's tab is never moved so.
        let secret = BrowserModel(session: session)
        secret.opensPrivate = true
        await secret.open()
        await tell(secret, core, snapshot(tabs: [2, 5], privateWindow: true))
        XCTAssertFalse(secret.canMoveTheTabInFrontToANewWindow, "a private window's")
    }

    func testTheCommandBarOffersToMoveTheTabInFrontToANewWindowWhereTheWindowOpensOne() async {
        let english = Locale(identifier: "en")
        XCTAssertEqual(Words.tabsMoveToNewWindow.string(english), "Move Tab to New Window")
        let (session, core) = session()
        let model = BrowserModel(session: session)
        await model.open()
        await tell(model, core, snapshot(tabs: [2, 5]))
        func offered() -> Bool {
            model.barCommands().contains { $0.name == "tab.move_to_new_window" }
        }
        XCTAssertFalse(offered(), "not where the window opens no window itself")
        var opened = 0
        model.windowDoes.openWindow = { opened += 1 }
        XCTAssertTrue(offered())
        await tell(model, core, snapshot(tabs: [2]))
        XCTAssertFalse(offered(), "a window's only tab")

        // Chosen: a window opens, and the window opened has the tab in front.
        await tell(model, core, snapshot(tabs: [2, 5]))
        model.barCommands().first { $0.name == "tab.move_to_new_window" }?.action()
        XCTAssertEqual(opened, 1, "the command opens a window")
        let next = BrowserModel(session: session)
        await next.open()
        XCTAssertEqual(openedWith(core).last, 2, "which has the tab in front")
    }
}
