// Asks from outside the app (103), against a scripted core: what each of the four asks of the
// core, and of which window: the first that is open in the order the windows came in front,
// never a private window, a Quick window or one that has closed; an ask that waits for a window,
// and on a Mac a browser window asked for where none is open; where the app shows one window at
// a time, the first window shown again for an ask and a private window shown for one; a refusal
// answered with its code; and fake mode's asks. On a Mac, the services' asks (108), and its
// services given to AppKit, asking the session. Nothing is loaded.
#if os(macOS)
    import AppKit
#endif
import Synchronization
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class OutsideAskTests: XCTestCase {
    /// A session over a core that numbers the windows it opens from 1; refuses Space 9 as gone
    /// by throwing, and Space 8 by answering with the error; refuses an address that is not of
    /// the web; and says Ack to the rest. Its asks wait a short moment, and give up soon.
    private func session() -> (BrowserSession, ScriptedCore) {
        let numbers = Mutex<UInt64>(0)
        let core = ScriptedCore { request in
            switch request {
            case .openWindow:
                var opened = WTWindowOpened()
                opened.windowID = numbers.withLock { number in
                    number += 1
                    return number
                }
                opened.tabID = 100 + opened.windowID
                return .windowOpened(opened)
            case let .subscribe(subscribe):
                var subscribed = WTSubscribed()
                subscribed.subscriptionID = 200 + subscribe.window.windowID
                return .subscribed(subscribed)
            case let .switchSpace(show) where show.spaceID == 9:
                throw CoreError.refused(code: "space.unknown", field: "space_id")
            case let .switchSpace(show) where show.spaceID == 8:
                var refused = WTError()
                refused.code = "space.unknown"
                return .error(refused)
            case let .openAddress(open) where !open.url.hasPrefix("https://"):
                throw CoreError.refused(code: "address.not_web", field: "url")
            case let .searchWords(search) where search.text.allSatisfy(\.isWhitespace):
                throw CoreError.refused(code: "search.no_words", field: "text")
            case .openAddress, .openTab:
                return .tabOpened(WTTabOpened())
            default:
                return .ack(WTAck())
            }
        }
        let session = BrowserSession(core: core, engine: WebKitEngine())
        session.outside.moment = .milliseconds(300)
        session.outside.patience = .seconds(3)
        return (session, core)
    }

    /// A browser window, open in the core.
    private func window(in session: BrowserSession) async -> BrowserModel {
        let window = BrowserModel(session: session)
        await window.open()
        return window
    }

    /// What the core was asked of a window, in order: tabs, Spaces and addresses.
    private func asked(_ core: ScriptedCore) -> [String] {
        core.requests.compactMap {
            switch $0 {
            case let .openTab(open): "tab in \(open.windowID)"
            case let .switchSpace(show): "space \(show.spaceID) in \(show.windowID)"
            case let .openAddress(open): "\(open.url) in \(open.windowID)"
            case let .openShared(open): "shared \(open.text) in \(open.windowID)\(open.drawsQuickWindow ? ", Quick" : "")"
            case let .searchWords(search): "words \(search.text) in \(search.windowID)"
            default: nil
            }
        }
    }

    /// How many windows the core was asked to open.
    private func windowsOpened(_ core: ScriptedCore) -> Int {
        core.requests.count {
            if case .openWindow = $0 {
                true
            } else {
                false
            }
        }
    }

    func testEachAskAsksTheCoreWhatTheWindowsOwnCommandAsksOfTheWindowLastInFront() async {
        let (session, core) = session()
        let one = await window(in: session)
        let two = await window(in: session)
        // Two windows open, neither of them in front yet: the first that opened is asked.
        session.outside.opened(one)
        session.outside.opened(two)
        var answer = await session.ask(.newTab)
        XCTAssertEqual(answer, .done)

        // The second comes in front: every ask is made of it.
        session.outside.cameInFront(two)
        answer = await session.ask(.showSpace(5))
        XCTAssertEqual(answer, .done)
        answer = await session.ask(.address("https://example.com/story?id=7"))
        XCTAssertEqual(answer, .done)
        answer = await session.ask(.newTab)
        XCTAssertEqual(answer, .done)

        // The first comes in front again; a third opens behind it.
        session.outside.cameInFront(one)
        let three = await window(in: session)
        session.outside.opened(three)
        answer = await session.ask(.newTab)
        XCTAssertEqual(answer, .done)

        XCTAssertEqual(asked(core), [
            "tab in 1",
            "space 5 in 2",
            "https://example.com/story?id=7 in 2",
            "tab in 2",
            "tab in 1",
        ])
        XCTAssertEqual(windowsOpened(core), 3, "no window opened for them")
        XCTAssertEqual(session.outside.windowsToOpen, [], "none asked of the app's scene")
    }

    func testWhereTheWindowLastInFrontWentTheOneInFrontBeforeItIsAskedAndThenTheFirstThatOpened() async {
        let (session, core) = session()
        let one = await window(in: session)
        let two = await window(in: session)
        let three = await window(in: session)
        session.outside.opened(one)
        session.outside.opened(two)
        session.outside.opened(three)
        session.outside.cameInFront(three)
        session.outside.cameInFront(two)

        two.close()
        _ = await session.ask(.newTab)
        three.close()
        _ = await session.ask(.newTab)

        XCTAssertEqual(asked(core), ["tab in 3", "tab in 1"])
    }

    func testAPrivateWindowAQuickWindowAndAWindowThatClosedAreNeverAsked() async {
        let (session, core) = session()
        let one = await window(in: session)
        session.outside.cameInFront(one)
        // A private window, and a Quick window (101), each in front after it.
        let secret = BrowserModel(session: session)
        secret.opensPrivate = true
        await secret.open()
        session.outside.cameInFront(secret)
        let quick = BrowserModel(session: session)
        quick.drawsQuickWindow = 40
        await quick.open()
        session.outside.cameInFront(quick)
        XCTAssertNotNil(secret.windowID)
        XCTAssertNotNil(quick.windowID)

        var answer = await session.ask(.newTab)
        XCTAssertEqual(answer, .done)
        answer = await session.ask(.showSpace(5))
        XCTAssertEqual(answer, .done)
        XCTAssertEqual(asked(core), ["tab in 1", "space 5 in 1"], "the window in front before them")

        // The window closes: it is asked nothing more, and the ask waits for one that opens.
        one.close()
        async let waited = session.ask(.newTab)
        try? await Task.sleep(for: .milliseconds(100))
        XCTAssertEqual(asked(core), ["tab in 1", "space 5 in 1"], "nothing asked of a window that closed")
        let next = await window(in: session)
        session.outside.cameInFront(next)
        answer = await waited
        XCTAssertEqual(answer, .done)
        XCTAssertEqual(asked(core), ["tab in 1", "space 5 in 1", "tab in \(next.windowID ?? 0)"])
    }

    func testOnAMacABrowserWindowIsAskedForAtOnceWhereThePersonClosedEveryWindowAndTheAskIsMadeOfIt() async {
        let (session, core) = session()
        let one = await window(in: session)
        session.outside.cameInFront(one)
        one.close()

        async let waited = session.ask(.showSpace(5))
        try? await Task.sleep(for: .milliseconds(50))
        async let next = session.ask(.newTab)
        try? await Task.sleep(for: .milliseconds(50))
        // At once: there was a window, and the person closed it. One window for both asks.
        XCTAssertEqual(session.outside.windowsToOpen, OutsideAsks.opensItsOwnWindows ? [BrowserWindowView.browserWindows] : [])
        XCTAssertEqual(asked(core), [])
        let taken = session.outside.takeWindowsToOpen()
        XCTAssertEqual(taken, OutsideAsks.opensItsOwnWindows ? [BrowserWindowView.browserWindows] : [])
        XCTAssertEqual(session.outside.windowsToOpen, [], "taken by the app's scene, once")

        let opened = await window(in: session)
        session.outside.cameInFront(opened)
        let answers = await [waited, next]
        XCTAssertEqual(answers, [.done, .done])
        let id = opened.windowID ?? 0
        XCTAssertEqual(asked(core), ["space 5 in \(id)", "tab in \(id)"], "each made of it, in the order they came")
        XCTAssertEqual(session.outside.windowsToOpen, [])
    }

    func testAsTheAppStartsAnAskWaitsAMomentForTheWindowsTheSystemPutsBackBeforeOneIsAskedFor() async {
        // A window that the system puts back within the moment takes the ask: none is asked for.
        let (session, core) = session()
        async let first = session.ask(.newTab)
        try? await Task.sleep(for: .milliseconds(100))
        let putBack = await window(in: session)
        session.outside.opened(putBack)
        var answer = await first
        XCTAssertEqual(answer, .done)
        XCTAssertEqual(asked(core), ["tab in 1"])
        XCTAssertEqual(session.outside.windowsToOpen, [], "none asked for: one came")

        // None comes within the moment: on a Mac a browser window is asked for after it, and
        // not before.
        let (starting, startingCore) = self.session()
        async let second = starting.ask(.newTab)
        try? await Task.sleep(for: .milliseconds(100))
        XCTAssertEqual(starting.outside.windowsToOpen, [], "not before the moment is over")
        try? await Task.sleep(for: .milliseconds(500))
        XCTAssertEqual(starting.outside.windowsToOpen, OutsideAsks.opensItsOwnWindows ? [BrowserWindowView.browserWindows] : [])
        let opened = await window(in: starting)
        starting.outside.cameInFront(opened)
        answer = await second
        XCTAssertEqual(answer, .done)
        XCTAssertEqual(asked(startingCore), ["tab in 1"])
    }

    func testAnAskNoWindowCameForIsAnsweredThatItFailedAndAsksTheCoreNothing() async {
        let (session, core) = session()
        session.outside.patience = .milliseconds(400)
        let answer = await session.ask(.showSpace(5))
        XCTAssertEqual(answer, .failed)
        XCTAssertEqual(asked(core), [])
    }

    func testWhereTheAppShowsOneWindowAtATimeTheFirstIsShownAgainForAnAskAndAPrivateWindowForOne() async {
        let (session, core) = session()
        let windows = OneAtATime(session: session)
        // Before the first window is open the system's window is nothing to ask: an ask waits.
        session.outside.cameInFront(windows)
        async let waited = session.ask(.newTab)
        try? await Task.sleep(for: .milliseconds(50))
        XCTAssertEqual(asked(core), [])
        await windows.first.open()
        session.outside.cameInFront(windows)
        var answer = await waited
        XCTAssertEqual(answer, .done)

        // A private window shown in the first's place: an ask shows the first again, with the
        // new tab, and keeps the private window behind it.
        windows.showPrivate()
        let secret = windows.hidden
        await secret?.open()
        XCTAssertTrue(windows.showsPrivate)
        answer = await session.ask(.newTab)
        XCTAssertEqual(answer, .done)
        XCTAssertFalse(windows.showsPrivate, "the first window shown again")
        XCTAssertTrue(windows.hidden === secret, "the private window kept")
        let first = windows.first.windowID ?? 0
        XCTAssertEqual(asked(core), ["tab in \(first)", "tab in \(first)"], "never the private window's")

        // A private window asked for: where the app shows one window at a time, the one there is
        // is shown; on a Mac the app's scene opens one of its own.
        answer = await session.ask(.privateWindow)
        XCTAssertEqual(answer, .done)
        if OutsideAsks.opensItsOwnWindows {
            XCTAssertEqual(session.outside.windowsToOpen, [BrowserWindowView.privateWindows])
            XCTAssertFalse(windows.showsPrivate)
        } else {
            XCTAssertEqual(session.outside.windowsToOpen, [])
            XCTAssertTrue(windows.showsPrivate, "the private window shown")
            XCTAssertTrue(windows.hidden === secret, "the one there is")
        }

        // Where there is none, one is made and shown.
        windows.closePrivate()
        XCTAssertNil(windows.hidden)
        answer = await session.ask(.privateWindow)
        XCTAssertEqual(answer, .done)
        if !OutsideAsks.opensItsOwnWindows {
            XCTAssertTrue(windows.showsPrivate)
            XCTAssertEqual(windows.hidden?.opensPrivate, true, "a private window made")
        }
        XCTAssertEqual(asked(core).count, 2, "a private window asks the core nothing of the first")
    }

    func testAPrivateWindowAskedForWithNoWindowOpenIsOpenedByTheAppsSceneOnAMacAndWaitsForAWindowElsewhere() async {
        let (session, core) = session()
        session.outside.patience = .milliseconds(400)
        let answer = await session.ask(.privateWindow)
        if OutsideAsks.opensItsOwnWindows {
            // A window of its own, at once: no window need be open.
            XCTAssertEqual(answer, .done)
            XCTAssertEqual(session.outside.windowsToOpen, [BrowserWindowView.privateWindows])
        } else {
            // Shown in a window of the system's, of which none came.
            XCTAssertEqual(answer, .failed)
            XCTAssertEqual(session.outside.windowsToOpen, [])
        }
        XCTAssertEqual(core.requests.count, 0, "the window asks the core as it opens")
    }

    func testASpaceThatIsGoneAndAnAddressThatIsNotOfTheWebAreAnsweredWithTheirCodes() async {
        let (session, core) = session()
        let one = await window(in: session)
        session.outside.cameInFront(one)

        var answer = await session.ask(.showSpace(9))
        XCTAssertEqual(answer, .refused("space.unknown"), "refused by throwing")
        answer = await session.ask(.showSpace(8))
        XCTAssertEqual(answer, .refused("space.unknown"), "refused by answering with the error")
        answer = await session.ask(.address("mailto:somebody@example.com"))
        XCTAssertEqual(answer, .refused("address.not_web"))
        answer = await session.ask(.address("https://example.com/"))
        XCTAssertEqual(answer, .done)

        XCTAssertEqual(asked(core), [
            "space 9 in 1",
            "space 8 in 1",
            "mailto:somebody@example.com in 1",
            "https://example.com/ in 1",
        ])
    }

    /// The two asks of the Mac's services (108) are made of the window last in front, as the
    /// others are: the text shared as it was given, saying whether the app draws Quick windows,
    /// and the words to search for. The core's refusal of words with nothing in them is the
    /// answer.
    func testTheServicesAsksAskTheCoreForSharedTextAndWordsOfTheWindowLastInFront() async {
        let (session, core) = session()
        let one = await window(in: session)
        let two = await window(in: session)
        session.outside.opened(one)
        session.outside.opened(two)
        session.outside.cameInFront(two)

        var answer = await session.ask(.shared("A story https://example.com/story?id=7."))
        XCTAssertEqual(answer, .done)
        answer = await session.ask(.words("tigers in the wild"))
        XCTAssertEqual(answer, .done)
        answer = await session.ask(.words(" "))
        XCTAssertEqual(answer, .refused("search.no_words"))

        let quick = BrowserModel.systemDrawsQuickWindows ? ", Quick" : ""
        XCTAssertEqual(asked(core), [
            "shared A story https://example.com/story?id=7. in 2\(quick)",
            "words tigers in the wild in 2",
            "words   in 2",
        ])
        XCTAssertEqual(windowsOpened(core), 2, "no window opened for them")
    }

    func testFakeModesAsksAreReadFromWhatASuiteGaveAndNothingElse() {
        let both = [
            "WEBTIGER_FAKE_ASK": "new-tab private-window\nspace:3 address:https://a.example.com/x?y=1#z",
            "WEBTIGER_FAKE_ASK_EVERY": "2",
        ]
        XCTAssertEqual(
            BrowserSession.fakeAsks(fake: true, environment: both),
            FakeAsks(asks: [.newTab, .privateWindow, .showSpace(3), .address("https://a.example.com/x?y=1#z")], every: .seconds(2))
        )
        XCTAssertNil(BrowserSession.fakeAsks(fake: false, environment: both), "never outside fake mode")
        // The Mac's services' asks (108), their text written as in an address.
        XCTAssertEqual(
            BrowserSession.fakeAsks(fake: true, environment: [
                "WEBTIGER_FAKE_ASK": "shared:A%20story%20https://a.example.com/x?y=1. words:tigers%20in%0Athe%20wild",
                "WEBTIGER_FAKE_ASK_EVERY": "2",
            ]),
            FakeAsks(asks: [.shared("A story https://a.example.com/x?y=1."), .words("tigers in\nthe wild")], every: .seconds(2))
        )
        XCTAssertNil(BrowserSession.fakeAsks(fake: true, environment: ["WEBTIGER_FAKE_ASK": "new-tab"]), "not without the seconds")
        XCTAssertNil(BrowserSession.fakeAsks(fake: true, environment: ["WEBTIGER_FAKE_ASK_EVERY": "2"]), "not without asks")
        XCTAssertNil(BrowserSession.fakeAsks(fake: true, environment: [:]))
        let unknown = ["new-tab close-window", "space:0", "space:three", "address:", "new tab", "Space:3", "space:-1"]
        for words in unknown + ["shared:", "words:", "shared:%ZZ", "Words:tigers"] {
            XCTAssertNil(
                BrowserSession.fakeAsks(fake: true, environment: ["WEBTIGER_FAKE_ASK": words, "WEBTIGER_FAKE_ASK_EVERY": "2"]),
                "\(words): none, where an ask is not one fake mode knows"
            )
        }
        XCTAssertNil(
            BrowserSession.fakeAsks(fake: true, environment: ["WEBTIGER_FAKE_ASK": "new-tab", "WEBTIGER_FAKE_ASK_EVERY": "0"]),
            "not with no seconds between them"
        )
    }

    #if os(macOS)
        /// The Mac's services given to AppKit ask the session; what fake mode asks of them is
        /// handed to them as AppKit hands it, on a pasteboard of the app's own, and its other
        /// asks are asked as before. With no services given to AppKit, nothing is asked of them.
        func testTheServicesGivenToAppKitAskTheSessionAndFakeModeHandsThemItsAsks() async {
            let (session, core) = session()
            let one = await window(in: session)
            session.outside.cameInFront(one)
            let before = NSApplication.shared.servicesProvider
            defer { NSApplication.shared.servicesProvider = before }

            NSApplication.shared.servicesProvider = nil
            XCTAssertTrue(ServicesOffered.handAsAppKitDoes(.words("tigers")), "a services' ask, with no services to hand it to")
            XCTAssertFalse(ServicesOffered.handAsAppKitDoes(.newTab), "not the services' ask")
            ServicesOffered.offer(asking: nil)
            XCTAssertNil(NSApplication.shared.servicesProvider, "no services where the core did not start")
            func expectAsked(_ count: Int) async {
                for _ in 0 ..< 100 {
                    if asked(core).count >= count {
                        break
                    }
                    try? await Task.sleep(for: .milliseconds(20))
                }
            }
            // With none given, fake mode's asks of them go nowhere, as they would from another
            // app; its other asks are asked as before.
            session.askAsFakeModeDoes(FakeAsks(asks: [.words("lost"), .newTab], every: .milliseconds(100)))
            await expectAsked(1)
            XCTAssertEqual(asked(core), ["tab in 1"])

            ServicesOffered.offer(asking: session)
            XCTAssertTrue(NSApplication.shared.servicesProvider is ServicesOffered)
            let asks: [OutsideAsk] = [.shared("A story https://example.com/story."), .words("tigers"), .newTab]
            session.askAsFakeModeDoes(FakeAsks(asks: asks, every: .milliseconds(100)))
            await expectAsked(4)
            XCTAssertEqual(asked(core), [
                "tab in 1", "shared A story https://example.com/story. in 1, Quick", "words tigers in 1", "tab in 1",
            ])
        }
    #endif

    func testFakeModesAsksAreAskedInTurnAsTheIntentsAskThem() async {
        let (session, core) = session()
        let one = await window(in: session)
        session.outside.cameInFront(one)
        session.askAsFakeModeDoes(FakeAsks(asks: [.showSpace(4), .newTab, .address("https://example.com/")], every: .milliseconds(300)))
        try? await Task.sleep(for: .milliseconds(100))
        XCTAssertEqual(asked(core), [], "none before its seconds are over")
        for _ in 0 ..< 100 {
            if asked(core).count == 3 {
                break
            }
            try? await Task.sleep(for: .milliseconds(20))
        }
        XCTAssertEqual(asked(core), ["space 4 in 1", "tab in 1", "https://example.com/ in 1"])
    }
}
