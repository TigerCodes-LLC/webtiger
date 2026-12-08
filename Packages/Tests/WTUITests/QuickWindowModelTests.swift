// The Quick window's model (101), against a scripted core: a Quick window is drawn by the id the
// core gave it, and nothing is opened or asked for it; it says what the core says of it, "Open
// in" its Space among that; moved in, the window it went to comes forward, or, with none, a
// browser window is opened with its tab; closed by the person, the core is asked to close it,
// and closed by the core, nothing is asked. A browser window asks for a Quick window for an
// address from another app, and for text another app shared (108), where the app draws one,
// and opens the one the core answers with; a Quick window opens each window its page opened,
// once. Fake mode's addresses are handed over by the first window that is not private, so many
// seconds apart.
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class QuickWindowModelTests: XCTestCase {
    private static let quick: UInt64 = 9
    private static let quickTab: UInt64 = 10

    /// A session over a core that opens window 1, subscribes as 3, answers an address or a text
    /// from outside with `opened` (or an Ack where that is nil), and a move with `movedTo`.
    private func session(opened: WTQuickWindowOpened? = nil, movedTo: UInt64 = 1) -> (BrowserSession, ScriptedCore) {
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
            case .openAddress, .openShared:
                guard let opened else { return .ack(WTAck()) }
                return .quickWindowOpened(opened)
            case .moveQuickWindow:
                var moved = WTQuickWindowMoved()
                moved.windowID = movedTo
                return .quickWindowMoved(moved)
            default:
                return .ack(WTAck())
            }
        }
        return (BrowserSession(core: core, engine: WebKitEngine()), core)
    }

    /// The Quick window as the core says it: one tab, at rest, of the Space `space`.
    private func snapshot(space: String = "Work", opened: [UInt64] = [], closed: Bool = false) -> WTWindowSnapshot {
        var window = WTWindowSnapshot()
        window.windowID = Self.quick
        window.quickWindow = true
        window.closed = closed
        window.tab.tabID = Self.quickTab
        window.tab.webViewID = 11
        window.tab.title = "A link"
        window.tab.loadState = .idle
        window.spaceID = 4
        window.spaceName = space
        window.spaceColour = "blue"
        window.openedWindows = opened
        return window
    }

    private func quickModel(_ session: BrowserSession) -> BrowserModel {
        let model = BrowserModel(session: session)
        model.drawsQuickWindow = Self.quick
        return model
    }

    /// Lets the session's event task and the model's request tasks run.
    private func settle(until done: () -> Bool = { false }) async {
        for _ in 0 ..< 200 {
            if done() {
                break
            }
            await Task.yield()
            try? await Task.sleep(for: .milliseconds(2))
        }
    }

    private func addressesOpened(_ core: ScriptedCore) -> [WTOpenAddress] {
        core.requests.compactMap { request in
            if case let .openAddress(open) = request {
                open
            } else {
                nil
            }
        }
    }

    private func textsShared(_ core: ScriptedCore) -> [WTOpenShared] {
        core.requests.compactMap { request in
            if case let .openShared(open) = request {
                open
            } else {
                nil
            }
        }
    }

    func testAQuickWindowIsDrawnByItsIdAndSaysWhatTheCoreSaysOfIt() async {
        let (session, core) = session()
        let model = quickModel(session)
        await model.open()

        // Subscribed to the core's window, and nothing else asked: no window opened, nothing of
        // where searches go, nothing that waited from outside.
        XCTAssertEqual(core.requests.count, 1, "\(core.requests)")
        guard case let .subscribe(subscribe) = core.requests.first else {
            return XCTFail("the window was not subscribed to: \(core.requests)")
        }
        XCTAssertEqual(subscribe.window.windowID, Self.quick)
        XCTAssertEqual(model.windowID, Self.quick)
        XCTAssertTrue(model.isQuick, "drawn as a Quick window before the core has said anything")

        core.emit(snapshot(), subscription: 3)
        await settle { model.tab.tabID == Self.quickTab }
        XCTAssertEqual(model.tab.title, "A link")
        XCTAssertEqual(model.openInWords, "Open in Work")
        XCTAssertTrue(model.canMoveIntoItsSpace)
        XCTAssertTrue(model.quickWindowsToOpen.isEmpty)

        // The Space the app made, while nobody has named it, by the shell's word for it.
        core.emit(snapshot(space: ""), subscription: 3)
        await settle { model.spaceName.isEmpty }
        XCTAssertEqual(model.openInWords, "Open in Home")
    }

    func testMovedInTheWindowItWentToComesForwardAndClosedByTheCoreNothingIsAsked() async {
        let (session, core) = session(movedTo: 1)
        var forward: [UInt64] = []
        session.drawn(1) { forward.append(1) }
        session.drawn(5) { forward.append(5) }
        let model = quickModel(session)
        await model.open()
        core.emit(snapshot(), subscription: 3)
        await settle { model.tab.tabID == Self.quickTab }

        model.moveIntoItsSpace()
        guard case let .moveQuickWindow(move) = core.requests.last else {
            return XCTFail("no move was asked: \(core.requests)")
        }
        XCTAssertEqual(move.windowID, Self.quick)
        await settle { !forward.isEmpty }
        XCTAssertEqual(forward, [1], "the window the core named came forward, and no other")
        XCTAssertFalse(model.opensABrowserWindow)

        // The core closes it: it can be moved no more, and closing it asks nothing.
        core.emit(snapshot(closed: true), subscription: 3)
        await settle { model.isClosedByTheCore }
        XCTAssertTrue(model.isClosedByTheCore)
        XCTAssertFalse(model.canMoveIntoItsSpace)
        let asked = core.requests.count
        model.moveIntoItsSpace()
        model.close()
        XCTAssertEqual(core.requests.count, asked, "\(core.requests.dropFirst(asked))")
    }

    func testMovedInWithNoWindowOpenABrowserWindowIsOpenedWithItsTab() async throws {
        let (session, core) = session(movedTo: 0)
        let model = quickModel(session)
        await model.open()
        core.emit(snapshot(), subscription: 3)
        await settle { model.tab.tabID == Self.quickTab }

        model.moveIntoItsSpace()
        await settle { model.opensABrowserWindow }
        XCTAssertTrue(model.opensABrowserWindow, "a browser window is to be opened")
        model.browserWindowOpened()
        XCTAssertFalse(model.opensABrowserWindow)

        // The window opened has the Quick window's tab.
        let window = BrowserModel(session: session)
        await window.open()
        let open = try XCTUnwrap(core.requests.compactMap { request -> WTOpenWindow? in
            if case let .openWindow(open) = request {
                open
            } else {
                nil
            }
        }.first)
        XCTAssertEqual(open.movedTabID, Self.quickTab)
    }

    func testClosedByThePersonTheCoreIsAskedToCloseIt() async {
        let (session, core) = session()
        let model = quickModel(session)
        await model.open()
        core.emit(snapshot(), subscription: 3)
        await settle { model.tab.tabID == Self.quickTab }

        model.close()
        guard case let .closeWindow(close) = core.requests.last else {
            return XCTFail("the window was not closed: \(core.requests)")
        }
        XCTAssertEqual(close.windowID, Self.quick)
    }

    func testWhatItsPageOpenedIsOpenedOnceEach() async {
        let (session, core) = session()
        let model = quickModel(session)
        await model.open()

        core.emit(snapshot(opened: [21]), subscription: 3)
        await settle { !model.quickWindowsToOpen.isEmpty }
        XCTAssertEqual(model.quickWindowsToOpen, [21])
        model.quickWindowsOpened()

        // Named again until a window draws it: asked for once.
        core.emit(snapshot(opened: [21, 22]), subscription: 3)
        await settle { !model.quickWindowsToOpen.isEmpty }
        XCTAssertEqual(model.quickWindowsToOpen, [22])
    }

    func testAnAddressFromOutsideAsksForAQuickWindowAndTheOneTheCoreAnswersWithIsOpened() async {
        var opened = WTQuickWindowOpened()
        opened.windowID = 31
        opened.tabID = 32
        let (session, core) = session(opened: opened)
        let model = BrowserModel(session: session)
        model.drawsQuickWindows = true
        await model.open()

        model.openFromOutside("https://news.example.com/today")
        await settle { !model.quickWindowsToOpen.isEmpty }
        XCTAssertEqual(addressesOpened(core).map(\.url), ["https://news.example.com/today"])
        XCTAssertEqual(addressesOpened(core).map(\.drawsQuickWindow), [true])
        XCTAssertEqual(addressesOpened(core).map(\.windowID), [1])
        XCTAssertEqual(model.quickWindowsToOpen, [31])
        model.quickWindowsOpened()
        XCTAssertTrue(model.quickWindowsToOpen.isEmpty)
    }

    func testAnAddressFromOutsideThatARuleSentToASpaceOpensNoQuickWindow() async {
        // The core answers with no Quick window: the rule's Space has the tab (087).
        let (session, core) = session(opened: nil)
        let model = BrowserModel(session: session)
        model.drawsQuickWindows = true
        await model.open()

        model.openFromOutside("https://bank.example.com/")
        await settle { !addressesOpened(core).isEmpty }
        await settle()
        XCTAssertEqual(addressesOpened(core).map(\.drawsQuickWindow), [true])
        XCTAssertTrue(model.quickWindowsToOpen.isEmpty)
    }

    func testWhereTheAppDrawsNoQuickWindowNoneIsAskedFor() async {
        var opened = WTQuickWindowOpened()
        opened.windowID = 31
        let (session, core) = session(opened: opened)
        let model = BrowserModel(session: session)
        model.drawsQuickWindows = false
        await model.open()

        model.openFromOutside("https://news.example.com/today")
        await settle { !addressesOpened(core).isEmpty }
        await settle()
        XCTAssertEqual(addressesOpened(core).map(\.drawsQuickWindow), [false])
        XCTAssertTrue(model.quickWindowsToOpen.isEmpty, "an answer it did not ask for opens nothing")
    }

    /// Text another app shared, by the Mac's services (108), is handed to the core with the
    /// window, and whether it draws Quick windows; the one the core answers with is opened, as
    /// for an address from outside. Where the window draws none, none is opened.
    func testSharedTextAsksForAQuickWindowAndTheOneTheCoreAnswersWithIsOpened() async {
        var opened = WTQuickWindowOpened()
        opened.windowID = 31
        opened.tabID = 32
        let (session, core) = session(opened: opened)
        let model = BrowserModel(session: session)
        model.drawsQuickWindows = true
        await model.open()

        _ = model.openingShared("A story https://news.example.com/today.")
        await settle { !model.quickWindowsToOpen.isEmpty }
        XCTAssertEqual(textsShared(core).map(\.text), ["A story https://news.example.com/today."])
        XCTAssertEqual(textsShared(core).map(\.drawsQuickWindow), [true])
        XCTAssertEqual(textsShared(core).map(\.windowID), [1])
        XCTAssertEqual(model.quickWindowsToOpen, [31])
        XCTAssertTrue(addressesOpened(core).isEmpty, "the text is the core's to read")

        model.quickWindowsOpened()
        model.drawsQuickWindows = false
        _ = model.openingShared("tigers")
        await settle { textsShared(core).count == 2 }
        await settle()
        XCTAssertEqual(textsShared(core).map(\.drawsQuickWindow), [true, false])
        XCTAssertTrue(model.quickWindowsToOpen.isEmpty, "an answer it did not ask for opens nothing")
    }

    func testOnlyAMacDrawsQuickWindows() {
        #if os(macOS)
            XCTAssertTrue(BrowserModel(session: session().0).drawsQuickWindows)
        #else
            XCTAssertFalse(BrowserModel(session: session().0).drawsQuickWindows)
        #endif
    }

    func testFakeModesAddressesAreHandedOverByTheFirstWindowSoManySecondsApart() async {
        let (session, core) = session()
        session.handing = Handing(addresses: ["https://a.example.com/", "https://b.example.com/"], every: .milliseconds(20))
        // A private window takes nothing from outside (037), and leaves them for the next.
        let hidden = BrowserModel(session: session)
        hidden.opensPrivate = true
        await hidden.open()
        await settle()
        XCTAssertTrue(addressesOpened(core).isEmpty)

        let first = BrowserModel(session: session)
        first.drawsQuickWindows = true
        await first.open()
        let second = BrowserModel(session: session)
        await second.open()
        await settle { addressesOpened(core).count == 2 }
        await settle()
        XCTAssertEqual(addressesOpened(core).map(\.url), ["https://a.example.com/", "https://b.example.com/"], "in order, once each")
        XCTAssertEqual(addressesOpened(core).map(\.drawsQuickWindow), [true, true])
    }

    #if WEBTIGER_CORE
        func testFakeModesHandingIsReadFromWhatTheAppWasStartedWith() {
            let both = ["WEBTIGER_FAKE_HAND": "https://a.example.com/ \n https://b.example.com/", "WEBTIGER_FAKE_HAND_EVERY": "3"]
            XCTAssertEqual(
                BrowserSession.handed(fake: true, environment: both),
                Handing(addresses: ["https://a.example.com/", "https://b.example.com/"], every: .seconds(3))
            )
            XCTAssertNil(BrowserSession.handed(fake: false, environment: both), "never outside fake mode")
            XCTAssertNil(
                BrowserSession.handed(fake: true, environment: ["WEBTIGER_FAKE_HAND": "https://a.example.com/"]),
                "none without the seconds"
            )
            XCTAssertNil(BrowserSession.handed(fake: true, environment: ["WEBTIGER_FAKE_HAND_EVERY": "3"]), "none without addresses")
            XCTAssertNil(BrowserSession.handed(fake: true, environment: [:]))
        }
    #endif
}
