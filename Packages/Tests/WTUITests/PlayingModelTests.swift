// What is playing among a window's tabs (110), the window's part, against a scripted core: the
// model has what the core says plays; pause and play ask the core for that tab; going to it
// shows its Space and then the tab, but in a private window, which has no Space to show; the
// command bar offers Pause Playback while it plays and Resume Playback while it is paused from
// the window; the playing tab's icon is asked for, wherever the tab is; and the row's button
// says and shows the one thing it does.
#if canImport(AppKit)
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
final class PlayingModelTests: XCTestCase {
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

    /// The window as the core says it is: tab 2 in front; and where something plays, tab 9 of
    /// Space 2, playing or paused from the window.
    private func snapshot(playing: Bool = true, paused: Bool = false, privately: Bool = false) -> WTWindowSnapshot {
        var said = WTWindowSnapshot()
        said.windowID = 1
        said.tab.tabID = 2
        said.privateWindow = privately
        var front = WTTabSummary()
        front.tabID = 2
        said.tabs = [front]
        if playing {
            said.playing.tab.tabID = 9
            said.playing.tab.title = "A song"
            said.playing.tab.host = "music.example.com"
            said.playing.tab.iconID = 70
            said.playing.spaceID = 2
            said.playing.paused = paused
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

    /// What the model asked the core of what plays, and of where the window is, since `before`:
    /// in order, in short.
    private func asked(_ core: ScriptedCore, after before: Int) -> [String] {
        core.requests.dropFirst(before).compactMap { request in
            switch request {
            case let .pauseSound(pause): "pause \(pause.tabID)"
            case let .playSound(play): "play \(play.tabID)"
            case let .switchSpace(show): "space \(show.spaceID) in \(show.windowID)"
            case let .activateTab(activate): "tab \(activate.tabID)"
            default: nil
            }
        }
    }

    /// The command bar's commands for what plays, by their names.
    private func offered(_ model: BrowserModel) -> [String] {
        model.barCommands().map(\.name).filter { $0.hasPrefix("playing.") }
    }

    /// The icons the model has asked the core for, in order.
    private func iconsAsked(_ core: ScriptedCore) -> [UInt64] {
        core.requests.flatMap { request -> [UInt64] in
            guard case let .queryIcons(query) = request else { return [] }
            return query.iconIds
        }
    }

    func testTheModelHasWhatTheCoreSaysPlays() async {
        let (model, core) = await opened()
        await tell(model, core, snapshot(playing: false))
        XCTAssertNil(model.playing)
        await tell(model, core, snapshot())
        XCTAssertEqual(model.playing?.tab.tabID, 9)
        XCTAssertEqual(model.playing?.spaceID, 2)
        XCTAssertEqual(model.playing?.paused, false)
        await tell(model, core, snapshot(paused: true))
        XCTAssertEqual(model.playing?.paused, true)
        await tell(model, core, snapshot(playing: false))
        XCTAssertNil(model.playing, "nothing plays: the row goes")
    }

    func testPauseAndPlayAskTheCoreForThePlayingTab() async {
        let (model, core) = await opened()
        await tell(model, core, snapshot())
        let before = core.requests.count
        model.pausePlaying()
        model.playPlaying()
        XCTAssertEqual(asked(core, after: before), ["pause 9", "play 9"])
    }

    func testGoingToThePlayingTabShowsItsSpaceAndThenTheTab() async {
        let (model, core) = await opened()
        await tell(model, core, snapshot())
        let before = core.requests.count
        model.goToPlaying()
        XCTAssertEqual(asked(core, after: before), ["space 2 in 1", "tab 9"])
    }

    func testAPrivateWindowHasNoSpaceToShowAndGoesToTheTab() async {
        let (model, core) = await opened()
        await tell(model, core, snapshot(privately: true))
        let before = core.requests.count
        model.goToPlaying()
        XCTAssertEqual(asked(core, after: before), ["tab 9"])
    }

    func testNothingIsAskedWhileNothingPlays() async {
        let (model, core) = await opened()
        await tell(model, core, snapshot(playing: false))
        let before = core.requests.count
        model.pausePlaying()
        model.playPlaying()
        model.goToPlaying()
        XCTAssertEqual(asked(core, after: before), [])
        XCTAssertEqual(iconsAsked(core), [], "and no icon: the tab in front has none")
    }

    func testTheCommandBarPausesWhatPlaysAndPlaysWhatWasPaused() async {
        let (model, core) = await opened()
        await tell(model, core, snapshot(playing: false))
        XCTAssertEqual(offered(model), [])
        await tell(model, core, snapshot())
        XCTAssertEqual(offered(model), ["playing.pause"])
        let before = core.requests.count
        model.barCommands().first { $0.name == "playing.pause" }?.action()
        await tell(model, core, snapshot(paused: true))
        XCTAssertEqual(offered(model), ["playing.resume"])
        model.barCommands().first { $0.name == "playing.resume" }?.action()
        XCTAssertEqual(asked(core, after: before), ["pause 9", "play 9"])
    }

    func testTheIconOfThePlayingTabIsAskedForWhereverTheTabIs() async {
        let (model, core) = await opened()
        await tell(model, core, snapshot())
        XCTAssertEqual(iconsAsked(core), [70], "the playing tab's, which is in no row the window shows")
    }

    func testTheRowsButtonSaysAndShowsPauseWhileItPlaysAndPlayOnceItIsPaused() {
        XCTAssertEqual(PlayingPress(paused: false), .pause)
        XCTAssertEqual(PlayingPress(paused: true), .play)
        for press in [PlayingPress.pause, .play] {
            #if canImport(AppKit)
                XCTAssertNotNil(NSImage(systemSymbolName: press.symbol, accessibilityDescription: nil), "\(press.symbol)")
            #else
                XCTAssertNotNil(UIImage(systemName: press.symbol), "\(press.symbol)")
            #endif
        }
        // Two bars to pause, a triangle to play, each with its own words.
        XCTAssertEqual(PlayingPress.pause.symbol, "pause.fill")
        XCTAssertEqual(PlayingPress.play.symbol, "play.fill")
        let english = Locale(identifier: "en")
        XCTAssertEqual(PlayingPress.pause.words.string(english), "Pause")
        XCTAssertEqual(PlayingPress.play.words.string(english), "Play")
    }
}
