// Printing a page and saving it as a PDF (105), the window's part, against a scripted core: the
// commands can be chosen where the core says the page may be printed, and ask for the page the
// window shows, a Preview's while there is one; each PDF is a download of its own number; and the
// command bar offers both where they can be done.
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class PrintModelTests: XCTestCase {
    /// A core that opens window 1 with tab 2 and says Ack to the rest.
    private func session() -> (BrowserSession, ScriptedCore) {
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
        return (BrowserSession(core: core, engine: WebKitEngine()), core)
    }

    /// The window as the core says it is: tab 2 in front, with a Preview of another tab over it
    /// where one is given, and whether the page it shows may be printed now.
    private func snapshot(printable: Bool, preview: UInt64 = 0) -> WTWindowSnapshot {
        var said = WTWindowSnapshot()
        said.windowID = 1
        said.tab.tabID = 2
        var tab = WTTabSummary()
        tab.tabID = 2
        said.tabs = [tab]
        if preview != 0 {
            said.preview.tabID = preview
        }
        said.printable = printable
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

    /// What the window asked of the core about printing, in order: "print" and the tab, or
    /// "pdf", the tab and the download's number.
    private func asked(_ core: ScriptedCore) -> [String] {
        core.requests.compactMap { request in
            switch request {
            case let .printPage(print): "print \(print.tabID)"
            case let .savePageAsPdf(save): "pdf \(save.tabID) as \(save.downloadID)"
            default: nil
            }
        }
    }

    private func opened() async -> (BrowserModel, ScriptedCore) {
        let (session, core) = session()
        let model = BrowserModel(session: session)
        await model.open()
        return (model, core)
    }

    func testThePageIsPrintedOrSavedAsAPDFWhereTheCoreSaysItMayBe() async {
        let (model, core) = await opened()
        await tell(model, core, snapshot(printable: false))
        XCTAssertFalse(model.canPrint, "a page the core says may not be printed: an empty tab's, or a window's that is printing")
        model.printThePage()
        model.saveThePageAsPDF()
        XCTAssertEqual(asked(core), [], "nothing is asked of the core")

        await tell(model, core, snapshot(printable: true))
        XCTAssertTrue(model.canPrint)
        model.printThePage()
        model.saveThePageAsPDF()
        model.saveThePageAsPDF()
        // Each PDF is a download of its own, named by the shell from its one count.
        XCTAssertEqual(asked(core), ["print 2", "pdf 2 as 1", "pdf 2 as 2"])
    }

    func testWhileAPreviewIsOpenItsPageIsTheOnePrinted() async {
        let (model, core) = await opened()
        await tell(model, core, snapshot(printable: true, preview: 7))
        model.printThePage()
        model.saveThePageAsPDF()
        XCTAssertEqual(asked(core), ["print 7", "pdf 7 as 1"], "the page the window shows: the Preview's")
    }

    func testTheCommandBarOffersBothWhereThePageMayBePrinted() async {
        let english = Locale(identifier: "en")
        XCTAssertEqual(Words.printPrint.string(english), "Print…")
        XCTAssertEqual(Words.printSavePdf.string(english), "Save as PDF")
        let (model, core) = await opened()
        func offered() -> [String] {
            model.barCommands().map(\.name).filter { $0 == "page.print" || $0 == "page.save_pdf" }
        }
        await tell(model, core, snapshot(printable: false))
        XCTAssertEqual(offered(), [], "not where the page may not be printed")

        await tell(model, core, snapshot(printable: true))
        XCTAssertEqual(offered(), ["page.save_pdf", "page.print"], "in the order of the File menu")
        model.barCommands().first { $0.name == "page.print" }?.action()
        model.barCommands().first { $0.name == "page.save_pdf" }?.action()
        XCTAssertEqual(asked(core), ["print 2", "pdf 2 as 1"])
    }
}
