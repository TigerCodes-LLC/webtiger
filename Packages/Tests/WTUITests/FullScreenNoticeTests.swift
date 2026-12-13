// A page full screen (112), the window's part, against a scripted core: the model has the tab the
// core says is full screen, with the host of its page; and the Mac's notice (§3.5) is shown as a
// page goes full screen, again as another does, and is put away as none is.
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class FullScreenNoticeTests: XCTestCase {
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
            case .queryIcons:
                return .iconsPage(WTIconsPage())
            default:
                return .ack(WTAck())
            }
        }
        let model = BrowserModel(session: BrowserSession(core: core, engine: WebKitEngine()))
        await model.open()
        return (model, core)
    }

    /// Tells the model what the core says of the window, tab 2 in front, and waits until it has it.
    private func tell(_ model: BrowserModel, _ core: ScriptedCore, fullScreen: WTFullScreenView?) async {
        var said = WTWindowSnapshot()
        said.windowID = 1
        said.tab.tabID = 2
        var front = WTTabSummary()
        front.tabID = 2
        said.tabs = [front]
        if let fullScreen {
            said.fullScreen = fullScreen
        }
        said.rowTabs = UInt32(model.rowTabs) + 1
        core.emit(said, subscription: 3)
        let expected = Int(said.rowTabs)
        for _ in 0 ..< 200 {
            if model.rowTabs == expected {
                break
            }
            await Task.yield()
            try? await Task.sleep(for: .milliseconds(2))
        }
        XCTAssertEqual(model.rowTabs, expected, "the model was told")
    }

    private func full(_ tab: UInt64, _ host: String) -> WTFullScreenView {
        var view = WTFullScreenView()
        view.tabID = tab
        view.host = host
        return view
    }

    func testTheModelHasTheTabTheCoreSaysIsFullScreen() async {
        let (model, core) = await opened()
        await tell(model, core, fullScreen: nil)
        XCTAssertNil(model.fullScreen)
        await tell(model, core, fullScreen: full(2, "films.example.com"))
        XCTAssertEqual(model.fullScreen, full(2, "films.example.com"))
        await tell(model, core, fullScreen: nil)
        XCTAssertNil(model.fullScreen, "the page has left")
    }

    #if os(macOS)
        func testTheNoticeIsShownAsAPageGoesFullScreenAndAgainForAnotherAndPutAwayAsNoneIs() {
            let film = full(1, "films.example.com")
            XCTAssertEqual(FullScreenNoticeChange(from: nil, to: film), .show(host: "films.example.com"))
            XCTAssertEqual(FullScreenNoticeChange(from: film, to: film), .unchanged, "shown once")
            XCTAssertEqual(
                FullScreenNoticeChange(from: film, to: full(2, "games.example.com")), .show(host: "games.example.com"),
                "another tab's page, beside it, went full screen after it"
            )
            XCTAssertEqual(
                FullScreenNoticeChange(from: film, to: full(2, "films.example.com")), .show(host: "films.example.com"),
                "and another tab's page of the same site"
            )
            XCTAssertEqual(
                FullScreenNoticeChange(from: film, to: full(1, "news.example.com")), .show(host: "news.example.com"),
                "the tab's next page went full screen between two snapshots"
            )
            XCTAssertEqual(FullScreenNoticeChange(from: film, to: nil), .hide)
            XCTAssertEqual(FullScreenNoticeChange(from: nil, to: nil), .unchanged)
        }
    #endif
}
