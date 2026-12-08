// The commands a window offers the menu bar (034 §9): which are the same. A window's view makes
// them anew each time it is drawn, closures and all, and the menu bar is made again from them
// only where they are not the same as before: so a menu that is open is not made again under the
// pointer whenever the window is drawn.
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class WindowCommandsTests: XCTestCase {
    /// A model over a core that says Ack to everything: nothing here asks it anything.
    private func model() -> BrowserModel {
        BrowserModel(session: BrowserSession(core: ScriptedCore { _ in .ack(WTAck()) }, engine: WebKitEngine()))
    }

    /// A model open on a core that opens window 1 with tab 2, and says Ack to the rest.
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

    private func commands(of model: BrowserModel, by drawing: WindowDrawing) -> WindowCommands {
        WindowCommands(model: model, drawing: drawing, openLocation: {}, find: {}, showHistory: {}, closeWindow: {})
    }

    /// Made again by the same drawing of the same window, with closures of their own, they are
    /// the same: each does what the other does.
    func testTheSameDrawingsCommandsMadeAgainAreTheSame() {
        let model = model()
        let drawing = WindowDrawing()
        XCTAssertEqual(commands(of: model, by: drawing), commands(of: model, by: drawing))
        XCTAssertEqual(
            QuickWindowCommands(model: model, drawing: drawing, find: {}),
            QuickWindowCommands(model: model, drawing: drawing, find: {})
        )
    }

    /// Another drawing over the same model (a view drawn again over a model that outlives it,
    /// 037 §5.3) is another's: what its closures do goes to its own state. Another window's are
    /// another's too.
    func testAnotherDrawingsOrAnotherWindowsAreNotTheSame() {
        let model = model()
        let drawing = WindowDrawing()
        XCTAssertNotEqual(commands(of: model, by: drawing), commands(of: model, by: WindowDrawing()))
        XCTAssertNotEqual(commands(of: model, by: drawing), commands(of: self.model(), by: drawing))
        XCTAssertNotEqual(
            QuickWindowCommands(model: model, drawing: drawing, find: {}),
            QuickWindowCommands(model: model, drawing: WindowDrawing(), find: {})
        )
        XCTAssertNotEqual(
            QuickWindowCommands(model: model, drawing: drawing, find: {}),
            QuickWindowCommands(model: self.model(), drawing: drawing, find: {})
        )
    }

    #if os(macOS)
        /// The same drawing's are not the same where the menus would show something else of the
        /// window: the menu bar is made again then.
        func testTheSameDrawingsAreNotTheSameWhereTheMenusWouldShowAnother() {
            let model = model()
            let drawing = WindowDrawing()
            var printable = commands(of: model, by: drawing)
            printable.state.canPrint = true
            XCTAssertNotEqual(commands(of: model, by: drawing), printable)
            var quick = QuickWindowCommands(model: model, drawing: drawing, find: {})
            quick.state.canPrint = true
            XCTAssertNotEqual(QuickWindowCommands(model: model, drawing: drawing, find: {}), quick)
        }

        /// What the menus show of a window changes with what they show, and with nothing else: a
        /// page that says another title, or a load that goes on, leaves it as it was, and the menu
        /// bar is not made again for it. Whether the page may be printed changes it.
        func testWhatTheMenusShowChangesOnlyWithWhatTheyShow() async {
            let (model, core) = await opened()
            var said = WTWindowSnapshot()
            said.windowID = 1
            said.tab.tabID = 2
            said.tab.title = "Waiting"
            said.tab.progress = 0.25
            var tab = WTTabSummary()
            tab.tabID = 2
            tab.title = "Waiting"
            said.tabs = [tab]
            said.printable = true
            await tell(model, core, said)
            let before = MenuState(of: model, rightToLeft: false)
            XCTAssertTrue(before.canPrint)

            said.tab.title = "Retitled"
            said.tabs[0].title = "Retitled"
            said.tab.progress = 0.75
            await tell(model, core, said)
            XCTAssertEqual(MenuState(of: model, rightToLeft: false), before, "a title and a load's progress show in no menu")

            said.printable = false
            await tell(model, core, said)
            XCTAssertNotEqual(MenuState(of: model, rightToLeft: false), before, "whether the page may be printed does")
        }
    #endif
}
