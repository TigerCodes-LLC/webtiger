// Sharing a page (106), the window's part, against a scripted core: Share… can be chosen where the
// core says what the page the window shows would be shared as, and not otherwise; chosen, it hands
// the session's way of sharing what the core said, and asks the core nothing. Fake mode's way puts
// the address on the app's own clipboard. The system's own sharing is never shown here: a session
// a test makes shares to that clipboard, or to what the test gives it.
#if os(macOS)
    import AppKit
#else
    import UIKit
#endif
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class ShareModelTests: XCTestCase {
    /// What a session was given to share: each address and title, in order.
    @MainActor
    private final class Shared {
        var pages: [String] = []
    }

    /// A model open on a core that opens window 1 with tab 2 and says Ack to the rest, sharing
    /// as it is given to.
    private func opened(sharing: PageSharing) async -> (BrowserModel, ScriptedCore) {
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
        let model = BrowserModel(session: BrowserSession(core: core, engine: WebKitEngine(), sharing: sharing))
        await model.open()
        return (model, core)
    }

    /// The window as the core says it is: tab 2 in front, and what its page would be shared as,
    /// where it may be.
    private func snapshot(sharing url: String? = nil, titled title: String = "") -> WTWindowSnapshot {
        var said = WTWindowSnapshot()
        said.windowID = 1
        said.tab.tabID = 2
        var tab = WTTabSummary()
        tab.tabID = 2
        said.tabs = [tab]
        if let url {
            said.share.url = url
            said.share.title = title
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

    func testThePageIsSharedAsTheCoreSaidWhereItSaidAnything() async {
        let shared = Shared()
        let (model, core) = await opened(sharing: PageSharing { url, title, _ in
            shared.pages.append("\(url.absoluteString) \(title)")
        })
        let before = core.requests.count
        await tell(model, core, snapshot())
        XCTAssertFalse(model.canShare, "a page the core says nothing of: an empty tab's, or one on its way")
        model.shareThePage()
        XCTAssertEqual(shared.pages, [], "nothing is shared")

        await tell(model, core, snapshot(sharing: "https://shop.example.org/item?id=42&colour=sea%20green", titled: "Sea green"))
        XCTAssertTrue(model.canShare)
        model.shareThePage()
        XCTAssertEqual(
            shared.pages,
            ["https://shop.example.org/item?id=42&colour=sea%20green Sea green"],
            "what the core said, as it said it"
        )
        XCTAssertEqual(core.requests.count, before, "and nothing was asked of the core for it")

        // The core says nothing again: there is nothing to share.
        await tell(model, core, snapshot())
        model.shareThePage()
        XCTAssertEqual(shared.pages.count, 1)
    }

    func testTheCommandBarOffersItAboveSaveAsPDFWhereThereIsSomethingToShare() async {
        XCTAssertEqual(Words.sharePage.string(Locale(identifier: "en")), "Share…")
        let shared = Shared()
        let (model, core) = await opened(sharing: PageSharing { url, _, _ in shared.pages.append(url.absoluteString) })
        func offered() -> [String] {
            model.barCommands().map(\.name).filter { $0.hasPrefix("page.") }
        }
        await tell(model, core, snapshot())
        XCTAssertEqual(offered(), [], "not where there is nothing to share")

        var said = snapshot(sharing: "https://www.example.com/", titled: "Example")
        said.printable = true
        await tell(model, core, said)
        XCTAssertEqual(offered(), ["page.share", "page.save_pdf", "page.print"], "in the order of the File menu")
        model.barCommands().first { $0.name == "page.share" }?.action()
        XCTAssertEqual(shared.pages, ["https://www.example.com/"])
    }

    func testFakeModesWayPutsTheAddressOnTheAppsOwnClipboard() throws {
        let address = try XCTUnwrap(URL(string: "https://www.example.com/story?id=7"))
        PageSharing.ownOfTheApp.share(address, "A story", nil)
        #if os(macOS)
            let own = NSPasteboard(name: NSPasteboard.Name(LinkClipboard.ownName))
            XCTAssertEqual(own.string(forType: .string), address.absoluteString)
        #else
            let own = UIPasteboard(name: UIPasteboard.Name(LinkClipboard.ownName), create: false)
            XCTAssertEqual(own?.url, address)
        #endif
    }

    #if os(macOS)
        /// The menus ask whether there is something to share, and nothing else of it: the menu bar
        /// is made again when that changes, and not for each title the page says (034 D5).
        func testTheMenusChangeWithWhetherThereIsSomethingToShareAndNotWithItsTitle() async {
            let (model, core) = await opened(sharing: .ownOfTheApp)
            await tell(model, core, snapshot())
            let nothing = MenuState(of: model, rightToLeft: false)
            XCTAssertFalse(nothing.canShare)

            await tell(model, core, snapshot(sharing: "https://www.example.com/", titled: "Waiting"))
            let something = MenuState(of: model, rightToLeft: false)
            XCTAssertTrue(something.canShare)
            XCTAssertNotEqual(something, nothing)

            await tell(model, core, snapshot(sharing: "https://www.example.com/", titled: "Retitled"))
            XCTAssertEqual(MenuState(of: model, rightToLeft: false), something, "a title is in no menu")
        }
    #endif
}
