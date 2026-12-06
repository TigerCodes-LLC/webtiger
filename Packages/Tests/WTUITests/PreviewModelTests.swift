// A window's Preview (100), against a scripted core: the window says it as the core last did;
// sends the page's commands, its zoom, its find and the answer to its question to it while it
// is shown, and to the tab in front otherwise; draws it as a sheet where it has no room for a
// panel; and asks the core to keep it or to close it, for the window, only while there is one.
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class PreviewModelTests: XCTestCase {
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

    /// The window with its Site in front, at rest with nowhere to go back to; and over it, when
    /// asked for, a Preview that is loading and has somewhere to go back to.
    private func snapshot(preview: Bool) -> WTWindowSnapshot {
        var window = WTWindowSnapshot()
        window.windowID = 1
        window.tab.tabID = 2
        window.tab.webViewID = 5
        window.tab.title = "Mail"
        window.tab.loadState = .idle
        window.tab.zoom.percent = 100
        if preview {
            window.preview.tabID = 7
            window.preview.webViewID = 8
            window.preview.title = "Your order"
            window.preview.canGoBack = true
            window.preview.loadState = .loading
            window.preview.zoom.percent = 125
        }
        return window
    }

    /// What the model asked of the core, but for where searches go, which every window asks.
    private func sent(_ core: ScriptedCore) -> [WTRequest.OneOf_Kind] {
        core.requests.filter {
            if case .querySearch = $0 {
                false
            } else {
                true
            }
        }
    }

    /// The tab and the command of the last command the model sent, if the last thing it sent
    /// was one.
    private func lastCommand(_ core: ScriptedCore) -> (UInt64, WTNavigationCommand)? {
        guard case let .tabCommand(command) = sent(core).last else { return nil }
        return (command.tabID, command.command)
    }

    /// Each find the model asked for, by its tab and its text.
    private func finds(_ core: ScriptedCore) -> [String] {
        sent(core).compactMap { request -> String? in
            if case let .findInPage(find) = request {
                "\(find.tabID) \(find.text.isEmpty ? "(stop)" : find.text)"
            } else {
                nil
            }
        }
    }

    /// Lets the session's event task and the model's request tasks run.
    private func settle(until done: () -> Bool = { false }) async {
        for _ in 0 ..< 200 where !done() {
            await Task.yield()
            try? await Task.sleep(for: .milliseconds(2))
        }
    }

    func testThePagesCommandsAndZoomGoToThePreviewWhileItIsShownAndToTheTabInFrontOtherwise() async {
        let (session, core) = session()
        let model = BrowserModel(session: session)
        await model.open()
        core.emit(snapshot(preview: true), subscription: 3)
        await settle { model.preview != nil }

        XCTAssertEqual(model.preview?.title, "Your order")
        XCTAssertEqual(model.tab.title, "Mail", "the tab in front is the Site's still")
        XCTAssertEqual(model.pageShown.tabID, 7)
        XCTAssertTrue(model.pageShown.canGoBack, "Back is the Preview's")
        XCTAssertTrue(model.pageShownIsLoading, "and so is Stop")
        model.perform(.back)
        await settle { self.lastCommand(core) != nil }
        XCTAssertEqual(lastCommand(core)?.0, 7)
        XCTAssertEqual(lastCommand(core)?.1, .back)
        // Zoom too: the level said is the Preview's page's, and a change is asked of its tab.
        XCTAssertEqual(model.zoom?.percent, 125)
        model.zoom(.in)
        await settle {
            if case .zoomPage = self.sent(core).last {
                true
            } else {
                false
            }
        }
        guard case let .zoomPage(zoomed) = sent(core).last else { return XCTFail("expected ZoomPage") }
        XCTAssertEqual(zoomed.tabID, 7)

        // Gone: the commands are the tab's again.
        core.emit(snapshot(preview: false), subscription: 3)
        await settle { model.preview == nil }
        XCTAssertEqual(model.pageShown.tabID, 2)
        XCTAssertFalse(model.pageShown.canGoBack)
        XCTAssertFalse(model.pageShownIsLoading)
        XCTAssertEqual(model.zoom?.percent, 100)
        model.perform(.reload)
        await settle { self.lastCommand(core)?.1 == .reload }
        XCTAssertEqual(lastCommand(core)?.0, 2)
    }

    func testTheFindIsInThePageShownAndStopsWhenAPreviewComesOrGoes() async {
        let (session, core) = session()
        let model = BrowserModel(session: session)
        await model.open()
        core.emit(snapshot(preview: false), subscription: 3)
        await settle { model.hasPage }
        model.openFind()
        model.findText = "order"
        await settle { self.finds(core) == ["2 order"] }

        // A Preview comes: the find stops in the Site's page, and the bar closes.
        var over = snapshot(preview: true)
        core.emit(over, subscription: 3)
        await settle { model.preview != nil }
        XCTAssertFalse(model.isFinding, "the bar closed")
        await settle { self.finds(core).count == 2 }
        XCTAssertEqual(finds(core), ["2 order", "2 (stop)"])

        // Found in the Preview's page: asked of its tab, and what is said is its own.
        model.openFind()
        model.findText = "order"
        await settle { self.finds(core).count == 3 }
        XCTAssertEqual(finds(core).last, "7 order")
        over.tab.find.answered = true
        over.tab.find.text = "order"
        over.preview.find.text = "order"
        over.preview.find.answered = true
        over.preview.find.found = true
        over.preview.find.counted = true
        over.preview.find.matches = 3
        over.preview.find.current = 1
        core.emit(over, subscription: 3)
        await settle { model.findOutcome != .nothing }
        XCTAssertEqual(model.findOutcome, .match(1, of: 3), "the Preview's, and not the Site's (not found)")

        // Gone: the find stops in the Preview's tab, and the bar closes.
        core.emit(snapshot(preview: false), subscription: 3)
        await settle { model.preview == nil }
        XCTAssertFalse(model.isFinding)
        await settle { self.finds(core).count == 4 }
        XCTAssertEqual(finds(core).last, "7 (stop)")
    }

    func testTheQuestionShownIsThePreviewsAndIsAnsweredForItsTab() async {
        let (session, core) = session()
        let model = BrowserModel(session: session)
        await model.open()
        // The Site's page says something, and waits; the Preview's offers a file, which no
        // page waits for.
        var window = snapshot(preview: true)
        window.tab.prompt.promptID = 4
        window.tab.prompt.dialog.site = "mail.example.com"
        window.tab.prompt.dialog.kind = .alert
        window.tab.prompt.dialog.message = "From the Site"
        window.preview.prompt.promptID = 9
        window.preview.prompt.download.site = "shop.example.net"
        window.preview.prompt.download.fileName = "Order.pdf"
        core.emit(window, subscription: 3)
        await settle { model.preview != nil }
        XCTAssertEqual(model.prompt?.promptID, 9, "the Preview's question is the one shown")
        XCTAssertTrue(model.pageWaits, "the Site's page waits behind it")
        XCTAssertFalse(model.previewWaits, "the Preview's does not")
        model.answerPrompt(allow: true)
        await settle {
            if case .answerPrompt = self.sent(core).last {
                true
            } else {
                false
            }
        }
        guard case let .answerPrompt(answer) = sent(core).last else { return XCTFail("expected AnswerPrompt") }
        XCTAssertEqual(answer.tabID, 7, "answered for the Preview's tab")
        XCTAssertEqual(answer.promptID, 9)

        // The Preview's page says something in its turn, and waits.
        window.preview.prompt = WTPromptView()
        window.preview.prompt.promptID = 10
        window.preview.prompt.dialog.site = "shop.example.net"
        window.preview.prompt.dialog.kind = .confirm
        window.preview.prompt.dialog.message = "From the Preview"
        core.emit(window, subscription: 3)
        await settle { model.prompt?.promptID == 10 }
        XCTAssertTrue(model.previewWaits)

        // Gone: the Site's question is the one shown.
        window.clearPreview()
        core.emit(window, subscription: 3)
        await settle { model.preview == nil }
        XCTAssertEqual(model.prompt?.promptID, 4)
        XCTAssertFalse(model.previewWaits)
        XCTAssertTrue(model.pageWaits)
    }

    func testThePreviewIsASheetWhereTheWindowHasNoRoomForAPanel() async {
        let (session, core) = session()
        let model = BrowserModel(session: session)
        await model.open()
        // A phone's window, or an iPad's narrow one: no room for a sidebar, nor for a panel.
        model.hasRoomForSidebar = false
        core.emit(snapshot(preview: false), subscription: 3)
        await settle { model.hasPage }
        XCTAssertFalse(model.previewIsASheet, "no Preview, no sheet")
        core.emit(snapshot(preview: true), subscription: 3)
        await settle { model.preview != nil }
        XCTAssertTrue(model.previewIsASheet, "a Preview in a narrow window is a sheet")
        // The window made wide: the Preview is a panel.
        model.hasRoomForSidebar = true
        XCTAssertFalse(model.previewIsASheet, "a wide window draws a panel")
    }

    func testKeepingAndClosingAreAskedForTheWindowOnlyWhileThereIsAPreview() async {
        let (session, core) = session()
        let model = BrowserModel(session: session)
        await model.open()
        core.emit(snapshot(preview: false), subscription: 3)
        await settle { model.tab.title == "Mail" }
        let before = sent(core).count
        model.keepPreview()
        model.closePreview()
        await settle()
        XCTAssertEqual(sent(core).count, before, "with no Preview, nothing is asked")

        core.emit(snapshot(preview: true), subscription: 3)
        await settle { model.preview != nil }
        model.keepPreview()
        model.closePreview()
        await settle { self.sent(core).count == before + 2 }
        let asked = Array(sent(core).dropFirst(before))
        guard asked.count == 2, case let .keepPreview(keep) = asked[0], case let .closePreview(close) = asked[1] else {
            return XCTFail("expected KeepPreview and ClosePreview, not \(asked)")
        }
        XCTAssertEqual(keep.windowID, 1)
        XCTAssertEqual(close.windowID, 1)
    }
}
