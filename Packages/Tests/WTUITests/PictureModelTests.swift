// Picture in picture (111), the window's part, against a scripted core: the model has what the
// core says of the video of the page the window shows; the command bar offers Picture in
// Picture while it plays and is not there, and Leave Picture in Picture while it is, and each
// asks the core, for that tab, with nothing taken as done; nothing is offered, nor asked, where
// the page plays none.
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class PictureModelTests: XCTestCase {
    /// A model open on a core that opens window 1 with tab 2, has no icons, and says Ack to the
    /// rest.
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

    /// The window as the core says it is: tab 2 in front; where its page plays a video, the
    /// window's word of it, there or not.
    private func snapshot(video: Bool = true, there: Bool = false) -> WTWindowSnapshot {
        var said = WTWindowSnapshot()
        said.windowID = 1
        said.tab.tabID = 2
        var front = WTTabSummary()
        front.tabID = 2
        said.tabs = [front]
        if video {
            said.picture.tabID = 2
            said.picture.shown = there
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

    /// What the model asked the core of picture in picture since `before`: in order, in short.
    private func asked(_ core: ScriptedCore, after before: Int) -> [String] {
        core.requests.dropFirst(before).compactMap { request in
            guard case let .pictureInPicture(asked) = request else { return nil }
            return (asked.enter ? "there " : "back ") + String(asked.tabID)
        }
    }

    /// The command bar's commands for picture in picture, by their names.
    private func offered(_ model: BrowserModel) -> [String] {
        model.barCommands().map(\.name).filter { $0.hasPrefix("picture.") }
    }

    func testTheModelHasWhatTheCoreSaysOfThePagesVideo() async {
        let (model, core) = await opened()
        await tell(model, core, snapshot(video: false))
        XCTAssertNil(model.picture)
        await tell(model, core, snapshot())
        XCTAssertEqual(model.picture?.tabID, 2)
        XCTAssertEqual(model.picture?.shown, false)
        await tell(model, core, snapshot(there: true))
        XCTAssertEqual(model.picture?.shown, true)
        await tell(model, core, snapshot(video: false))
        XCTAssertNil(model.picture, "the page plays none now")
    }

    func testTheCommandBarPutsTheVideoThereAndBringsItBack() async {
        let (model, core) = await opened()
        await tell(model, core, snapshot(video: false))
        XCTAssertEqual(offered(model), [], "a page that plays no video")
        await tell(model, core, snapshot())
        XCTAssertEqual(offered(model), ["picture.enter"])
        let before = core.requests.count
        model.barCommands().first { $0.name == "picture.enter" }?.action()
        // Nothing is taken as done: the command is the same until the core says otherwise.
        XCTAssertEqual(offered(model), ["picture.enter"])
        await tell(model, core, snapshot(there: true))
        XCTAssertEqual(offered(model), ["picture.leave"])
        model.barCommands().first { $0.name == "picture.leave" }?.action()
        XCTAssertEqual(asked(core, after: before), ["there 2", "back 2"])
    }

    func testNothingIsAskedWhereThePagePlaysNoVideo() async {
        let (model, core) = await opened()
        await tell(model, core, snapshot(video: false))
        let before = core.requests.count
        model.askPictureInPicture(enter: true)
        model.askPictureInPicture(enter: false)
        XCTAssertEqual(asked(core, after: before), [])
    }

    func testTheCommandsHaveTheirOwnWords() async {
        let (model, core) = await opened()
        await tell(model, core, snapshot())
        XCTAssertEqual(model.barCommands().first { $0.name == "picture.enter" }?.words, Words.pictureInPictureCommandEnter)
        await tell(model, core, snapshot(there: true))
        XCTAssertEqual(model.barCommands().first { $0.name == "picture.leave" }?.words, Words.pictureInPictureCommandLeave)
        let english = Locale(identifier: "en")
        XCTAssertEqual(Words.pictureInPictureCommandEnter.string(english), "Picture in Picture")
        XCTAssertEqual(Words.pictureInPictureCommandLeave.string(english), "Leave Picture in Picture")
    }
}
