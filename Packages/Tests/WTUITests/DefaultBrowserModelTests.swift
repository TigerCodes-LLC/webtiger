// The default browser (109), the window's part on Apple's systems, against a scripted core: the
// question is shown where the core says to ask, once where searches go is answered; Make Default,
// Not Now and the question closed any other way send what §3.2 says; the command is offered only
// while the core says to offer it; Make Default asks the system only after the core's Ack, and
// what the system says is said then, at the start, and on a Mac each time the app becomes active.
// No test here reads or asks the system's own browser: a session a test makes has a stand-in, and
// the Mac's reading is tested on what the system would answer.
#if os(macOS)
    import AppKit
#endif
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class DefaultBrowserModelTests: XCTestCase {
    /// What the scripted core says of where searches go, and what it answers Make Default with.
    private final class Told: @unchecked Sendable {
        private let lock = NSLock()
        private var chosen = true
        private var refusal: String?

        func set(chosen: Bool) {
            lock.withLock { self.chosen = chosen }
        }

        func set(refusal: String) {
            lock.withLock { self.refusal = refusal }
        }

        func answer(_ request: WTRequest.OneOf_Kind) -> WTResponse.OneOf_Kind? {
            lock.withLock {
                switch request {
                case .querySearch:
                    var engine = WTSearchEngine()
                    engine.id = "duckduckgo"
                    engine.name = "DuckDuckGo"
                    engine.host = "duckduckgo.com"
                    var settings = WTSearchSettings()
                    settings.engines = [engine]
                    settings.chosenID = engine.id
                    settings.chosen = chosen
                    return .searchSettings(settings)
                case .chooseSearchEngine:
                    chosen = true
                    return .ack(WTAck())
                case .makeDefaultBrowser:
                    guard let refusal else { return .ack(WTAck()) }
                    var refused = WTError()
                    refused.code = refusal
                    return .error(refused)
                default:
                    return nil
                }
            }
        }
    }

    private let told = Told()

    /// A core that opens window 1 with tab 2, says where searches go, and says Ack to the rest.
    private func core() -> ScriptedCore {
        let told = told
        return ScriptedCore { request in
            if let answer = told.answer(request) {
                return answer
            }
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
    }

    /// A model open on such a core, in a session whose system is `browser`, once it knows where
    /// searches go.
    private func opened(_ browser: StandInBrowser) async -> (BrowserModel, ScriptedCore) {
        let core = core()
        let model = BrowserModel(session: BrowserSession(core: core, engine: WebKitEngine(), systemBrowser: browser))
        await model.open()
        await settle { model.search != nil }
        return (model, core)
    }

    /// Lets the model's request tasks run, until `done` or for a while.
    private func settle(until done: () -> Bool = { false }) async {
        for _ in 0 ..< 200 {
            if done() {
                break
            }
            await Task.yield()
            try? await Task.sleep(for: .milliseconds(2))
        }
    }

    /// The window as the core says it is: tab 2 in front, and what it says of the default
    /// browser, where it says anything.
    private func snapshot(ask: Bool, offer: Bool) -> WTWindowSnapshot {
        var said = WTWindowSnapshot()
        said.windowID = 1
        said.tab.tabID = 2
        var tab = WTTabSummary()
        tab.tabID = 2
        said.tabs = [tab]
        if ask || offer {
            said.defaultBrowser.ask = ask
            said.defaultBrowser.offer = offer
        }
        return said
    }

    /// Tells the model what the core says, and waits until it has it.
    private func tell(_ model: BrowserModel, _ core: ScriptedCore, _ said: WTWindowSnapshot) async {
        var marker = said
        marker.rowTabs = UInt32(model.rowTabs) + 1
        core.emit(marker, subscription: 3)
        let expected = Int(marker.rowTabs)
        await settle { model.rowTabs == expected }
        XCTAssertEqual(model.rowTabs, expected, "the model was told")
    }

    /// What the core was told of the default browser, in order: Make Default, Not Now, and what
    /// the system says.
    private func toldOfTheDefaultBrowser(_ core: ScriptedCore) -> [String] {
        core.requests.compactMap {
            switch $0 {
            case .makeDefaultBrowser: "make"
            case .declineDefaultBrowser: "decline"
            case let .sayDefaultBrowser(said): Self.said(said.state)
            default: nil
            }
        }
    }

    /// What the system says, as it was said to the core.
    private static func said(_ state: WTDefaultBrowserState) -> String {
        switch state {
        case .isDefault: "said default"
        case .notDefault: "said not default"
        case .unavailable: "said unavailable"
        default: "said \(state.rawValue)"
        }
    }

    /// The command, where it is offered.
    private func command(of model: BrowserModel) -> BarCommand? {
        model.barCommands().first { $0.name == "default_browser.make" }
    }

    func testTheQuestionIsAskedWhereTheCoreSaysOnceWhereSearchesGoIsAnswered() async {
        told.set(chosen: false)
        let (model, core) = await opened(StandInBrowser(saying: .notDefault))
        await tell(model, core, snapshot(ask: true, offer: true))
        XCTAssertTrue(model.asksWhereSearchesGo)
        XCTAssertFalse(model.asksDefaultBrowser, "where searches go is asked first")
        XCTAssertTrue(model.offersDefaultBrowser)

        model.chooseSearchEngine("duckduckgo")
        await settle { !model.asksWhereSearchesGo }
        XCTAssertTrue(model.asksDefaultBrowser, "then this question")

        // A question the core stops asking is gone; the command stays while it is offered.
        await tell(model, core, snapshot(ask: false, offer: true))
        XCTAssertFalse(model.asksDefaultBrowser)
        XCTAssertTrue(model.offersDefaultBrowser)
        // And where the core says nothing of it, neither is there.
        await tell(model, core, snapshot(ask: false, offer: false))
        XCTAssertNil(model.defaultBrowser)
        XCTAssertFalse(model.offersDefaultBrowser)
        XCTAssertEqual(toldOfTheDefaultBrowser(core), [], "nothing was answered")
    }

    func testMakeDefaultAsksTheSystemAfterTheCoresAckAndSaysWhatItSaysThen() async {
        let browser = StandInBrowser(saying: .notDefault)
        let (model, core) = await opened(browser)
        await tell(model, core, snapshot(ask: true, offer: true))
        XCTAssertTrue(model.asksDefaultBrowser)

        model.makeDefaultBrowser()

        XCTAssertFalse(model.asksDefaultBrowser, "answered, the question goes at once")
        await settle { toldOfTheDefaultBrowser(core).count == 2 }
        XCTAssertEqual(toldOfTheDefaultBrowser(core), ["make", "said default"], "the core was told, then what the system said")
        XCTAssertEqual(browser.asked, 1, "the system was asked once")
    }

    func testMakeDefaultRefusedAsksTheSystemNothing() async {
        for code in ["default_browser.already", "default_browser.unavailable"] {
            told.set(refusal: code)
            let browser = StandInBrowser(saying: .notDefault)
            let (model, core) = await opened(browser)
            await tell(model, core, snapshot(ask: true, offer: true))

            model.makeDefaultBrowser()
            await settle()

            XCTAssertEqual(toldOfTheDefaultBrowser(core), ["make"], code)
            XCTAssertEqual(browser.asked, 0, "refused with \(code), the system is not asked")
        }
    }

    func testNotNowAnswersTheQuestionAndLeavesTheCommand() async {
        let browser = StandInBrowser(saying: .notDefault)
        let (model, core) = await opened(browser)
        await tell(model, core, snapshot(ask: true, offer: true))

        model.declineDefaultBrowser()

        XCTAssertFalse(model.asksDefaultBrowser, "answered, the question goes at once")
        await settle { !toldOfTheDefaultBrowser(core).isEmpty }
        XCTAssertEqual(toldOfTheDefaultBrowser(core), ["decline"])
        XCTAssertEqual(browser.asked, 0, "the system is asked nothing")
        XCTAssertTrue(model.offersDefaultBrowser, "the command stays")
        XCTAssertNotNil(command(of: model))
    }

    func testAQuestionThatIsNotBeforeThePersonIsNotAnsweredAsItGoes() async {
        // The question goes because Make Default answered it: its sheet closing is no Not Now.
        let (model, core) = await opened(StandInBrowser(saying: .notDefault))
        await tell(model, core, snapshot(ask: true, offer: true))
        model.makeDefaultBrowser()
        model.declineDefaultBrowser()
        await settle { toldOfTheDefaultBrowser(core).count == 2 }
        await settle()
        XCTAssertEqual(toldOfTheDefaultBrowser(core), ["make", "said default"])

        // Nor where the core never asked it.
        let (offered, offeredCore) = await opened(StandInBrowser(saying: .notDefault))
        await tell(offered, offeredCore, snapshot(ask: false, offer: true))
        offered.declineDefaultBrowser()
        await settle()
        XCTAssertEqual(toldOfTheDefaultBrowser(offeredCore), [])
    }

    func testTheCommandIsOfferedWhileTheCoreSaysAndChosenIsMakeDefault() async {
        let browser = StandInBrowser(saying: .notDefault)
        let (model, core) = await opened(browser)
        XCTAssertNil(command(of: model), "not until the core says to offer it")
        await tell(model, core, snapshot(ask: false, offer: true))

        let names = model.barCommands().map(\.name)
        let offered = command(of: model)
        XCTAssertEqual(offered?.words, Words.defaultBrowserCommand)
        let rules = names.firstIndex(of: "links.rules")
        XCTAssertNotNil(rules)
        XCTAssertEqual(names.firstIndex(of: "default_browser.make"), rules.map { $0 + 1 }, "after Link Rules: \(names)")

        offered?.action()
        await settle { toldOfTheDefaultBrowser(core).count == 2 }
        XCTAssertEqual(toldOfTheDefaultBrowser(core), ["make", "said default"])
        XCTAssertEqual(browser.asked, 1)

        await tell(model, core, snapshot(ask: false, offer: false))
        XCTAssertNil(command(of: model), "offered no more once the core says so")
    }

    func testWhatTheSystemSaysIsSaidAtTheStartAndEachTimeTheAppBecomesActive() async {
        let browser = StandInBrowser(saying: .notDefault)
        let core = core()
        let session = BrowserSession(core: core, engine: WebKitEngine(), systemBrowser: browser)
        let centre = NotificationCenter()

        session.sayDefaultBrowserFromNowOn(centre: centre)
        await settle { !toldOfTheDefaultBrowser(core).isEmpty }
        XCTAssertEqual(toldOfTheDefaultBrowser(core), ["said not default"], "at the start")

        #if os(macOS)
            // Changed in the system's settings meanwhile: said as the app becomes active.
            browser.says = .isDefault
            centre.post(name: NSApplication.didBecomeActiveNotification, object: nil)
            await settle { toldOfTheDefaultBrowser(core).count == 2 }
            XCTAssertEqual(toldOfTheDefaultBrowser(core), ["said not default", "said default"])

            // Listened for once, however many times it is started.
            session.sayDefaultBrowserFromNowOn(centre: centre)
            centre.post(name: NSApplication.didBecomeActiveNotification, object: nil)
            await settle { toldOfTheDefaultBrowser(core).count == 5 }
            XCTAssertEqual(toldOfTheDefaultBrowser(core).count, 4, "\(toldOfTheDefaultBrowser(core))")
        #endif
    }

    func testTheStandInSaysWhatItWasToldAndAnswersYes() async {
        XCTAssertEqual(StandInBrowser().state(), .isDefault, "the default, unless a suite says otherwise")
        let browser = StandInBrowser(saying: .notDefault)
        XCTAssertEqual(browser.state(), .notDefault)
        await browser.ask()
        XCTAssertEqual(browser.state(), .isDefault, "asked, it says yes at once")
        XCTAssertEqual(browser.asked, 1)

        // A suite's word: "no" alone, as it is written.
        XCTAssertEqual(StandInBrowser.says(environment: ["WEBTIGER_FAKE_DEFAULT_BROWSER": "no"]), .notDefault)
        XCTAssertEqual(StandInBrowser.says(environment: ["WEBTIGER_FAKE_DEFAULT_BROWSER": "No"]), .isDefault)
        XCTAssertEqual(StandInBrowser.says(environment: ["WEBTIGER_FAKE_DEFAULT_BROWSER": "yes"]), .isDefault)
        XCTAssertEqual(StandInBrowser.says(environment: [:]), .isDefault)
    }

    #if os(macOS)
        func testAMacsDefaultIsTheAppThatOpensAnAddressOfTheWeb() {
            let own = "com.tigercodes.webtiger"
            XCTAssertEqual(MacBrowser.state(handler: own, own: own), .isDefault, "this app's, from any build of it")
            XCTAssertEqual(MacBrowser.state(handler: "com.example.browser", own: own), .notDefault, "another's")
            XCTAssertEqual(MacBrowser.state(handler: nil, own: own), .notDefault, "none")
            XCTAssertEqual(MacBrowser.state(handler: own, own: nil), .notDefault, "an app with no identifier is nobody's default")
            XCTAssertEqual(MacBrowser.state(handler: nil, own: nil), .notDefault)
        }
    #else
        func testAnIPhonesAndAnIPadsSystemLetsNothingBeAsked() async {
            let browser = UnavailableBrowser()
            XCTAssertEqual(browser.state(), .unavailable)
            await browser.ask()
            XCTAssertEqual(browser.state(), .unavailable)
        }
    #endif

    #if WEBTIGER_CORE
        func testTheSessionReadsTheSystemOnlyInTheAppOnAMac() {
            #if os(macOS)
                let standIn = BrowserSession.systemBrowser(fake: true, environment: [:])
                XCTAssertTrue(standIn is StandInBrowser, "fake mode never reads the system")
                XCTAssertEqual(standIn.state(), .isDefault)
                let told = BrowserSession.systemBrowser(fake: true, environment: ["WEBTIGER_FAKE_DEFAULT_BROWSER": "no"])
                XCTAssertEqual(told.state(), .notDefault, "the suite's word")
                // The system's own is not read here: only which it is.
                XCTAssertTrue(BrowserSession.systemBrowser(fake: false, environment: [:]) is MacBrowser)
                XCTAssertTrue(BrowserSession.systemBrowser(fake: false, environment: ["WEBTIGER_FAKE_DEFAULT_BROWSER": "no"]) is MacBrowser)
                // A profile is the app on data of its own: the system's browser is left alone
                // there too, and a run on one is asked nothing at its first start.
                let profiled = BrowserSession.systemBrowser(fake: false, environment: ["WEBTIGER_PROFILE": "ui-test-session"])
                XCTAssertTrue(profiled is StandInBrowser, "a profile never reads the system")
                XCTAssertEqual(profiled.state(), .isDefault)
                XCTAssertTrue(
                    BrowserSession.systemBrowser(fake: false, environment: ["WEBTIGER_PROFILE": "not a name"]) is MacBrowser,
                    "a name that is no profile's is the usual folder: the app itself"
                )
            #else
                for fake in [true, false] {
                    let browser = BrowserSession.systemBrowser(fake: fake, environment: ["WEBTIGER_FAKE_DEFAULT_BROWSER": "no"])
                    XCTAssertEqual(browser.state(), .unavailable, "fake: \(fake)")
                }
            #endif
        }
    #endif
}
