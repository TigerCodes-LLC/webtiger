// Guard on WebKit, whole (076): the core as an app runs it, in fake mode with rules of the
// suite's own, and the adapter as its host. What the adapter does with a list, and what the
// core makes of rules, are each tested where they are made; this is that the two are joined:
// the rules the core starts with are what WebKit holds a page against, a site's switch
// takes hold in one reload, and rules that are set are in force when their request is
// answered.
#if WEBTIGER_CORE
    import WebKit
    import WTContract
    import WTCoreClient
    import WTWebKit
    import XCTest

    @MainActor
    final class WebKitGuardCoreTests: XCTestCase {
        private let site = TestSite()
        private let engine = WebKitEngine(webData: .inMemory)
        private var core: NativeCore?
        private var window: WTWindowOpened?

        private let everything: Set = ["/kinds/style", "/kinds/face", "/kinds/picture", "/kinds/frame", "/kinds/script", "/kinds/data"]

        override func setUp() async throws {
            XCTAssertNotEqual(site.port, 0, "the loopback site is listening")
            await WebKitWarmUp.run(loading: site.url("/"), titled: "Home")
        }

        override func tearDown() async throws {
            // The window's web views go with it, and then the core.
            if let core, let window {
                var close = WTCloseWindow()
                close.windowID = window.windowID
                _ = try? await core.request(.closeWindow(close))
            }
            core?.stop()
        }

        /// A core in fake mode whose suite gave Guard these rules, with the engine as its
        /// host, and a window whose tab is at the page of kinds.
        private func start(rules: String, rulesAPart: UInt32 = 0) async throws -> (core: NativeCore, tab: UInt64) {
            var config = WTCoreConfig()
            #if os(macOS)
                config.platform = .macos
            #else
                config.platform = .ios
            #endif
            config.locale = "en-GB"
            config.testMode = .fake
            config.engines = [WebKitEngine.info]
            config.fake.startAddress = site.url("/kinds")
            config.fake.guardRules = rules
            config.fake.guardRulesAPart = rulesAPart
            let core = try NativeCore.start(config: config, host: engine)
            engine.attach(core)
            self.core = core
            guard case let .windowOpened(opened) = try await core.request(.openWindow(WTOpenWindow())) else {
                throw CoreError.stopped
            }
            window = opened
            return (core, opened.tabID)
        }

        /// What the site was asked for since `mark` (a count of its requests), of what the
        /// page of kinds fetches, once all of `expected` has been asked for and half a second
        /// more has gone by.
        private func asked(since mark: Int, expecting expected: Set<String>) async -> Set<String> {
            let paths = { Set(self.site.requests.dropFirst(mark).filter { $0.hasPrefix("/kinds/") }) }
            for _ in 0 ..< Patience.steps {
                if expected.isSubset(of: paths()) {
                    break
                }
                try? await Task.sleep(for: .milliseconds(10))
            }
            try? await Task.sleep(for: .milliseconds(500))
            return paths()
        }

        private func setGuard(_ of: WTSetGuard.OneOf_Of, _ says: WTGuardSwitch, in core: NativeCore) async throws {
            var set = WTSetGuard()
            set.of = of
            set.switch = says
            try await core.perform(.setGuard(set))
        }

        private func reload(_ tab: UInt64, in core: NativeCore) async throws {
            var command = WTTabCommand()
            command.tabID = tab
            command.command = .reload
            try await core.perform(.tabCommand(command))
        }

        func testASuitesRulesAreWhatAPageIsHeldAgainstAndASitesSwitchTakesHoldInOneReload() async throws {
            let butThePicture = everything.subtracting(["/kinds/picture"])
            var mark = site.requests.count
            let (core, tab) = try await start(rules: "! A suite's rules.\n/kinds/picture\n")
            // The window's first page, in the web view the core asked for after the list:
            // its picture is never asked for.
            var found = await asked(since: mark, expecting: butThePicture)
            XCTAssertEqual(found, butThePicture, "held against the rules the core started with")

            // The site's switch, off: the core has the tab load its page again, and that one
            // load is held against nothing.
            mark = site.requests.count
            try await setGuard(.tabID(tab), .off, in: core)
            found = await asked(since: mark, expecting: everything)
            XCTAssertEqual(found, everything, "off for the site, from the one reload the switch brought")
            XCTAssertEqual(site.requests.dropFirst(mark).count { $0 == "/kinds" }, 1, "one reload")

            // And on again: one load more, held against the rules.
            mark = site.requests.count
            try await setGuard(.tabID(tab), .on, in: core)
            found = await asked(since: mark, expecting: butThePicture)
            XCTAssertEqual(found, butThePicture, "on for the site, from the one reload")
            XCTAssertEqual(site.requests.dropFirst(mark).count { $0 == "/kinds" }, 1, "one reload")

            // The site says nothing again; everywhere's switch, off, loads nothing again by
            // itself, and holds from the page's next load.
            try await setGuard(.tabID(tab), .unspecified, in: core)
            mark = site.requests.count
            try await setGuard(.everywhere(true), .off, in: core)
            try await reload(tab, in: core)
            found = await asked(since: mark, expecting: everything)
            XCTAssertEqual(found, everything, "off everywhere")
            mark = site.requests.count
            try await setGuard(.everywhere(true), .on, in: core)
            try await reload(tab, in: core)
            found = await asked(since: mark, expecting: butThePicture)
            XCTAssertEqual(found, butThePicture, "on everywhere")
        }

        /// The core's list in parts (081): with three rules to a part, each part that
        /// refuses anything has the exception, the rule for a page's own document, and one
        /// rule of its own. WebKit holds a page against them all as one list.
        func testRulesHandedOverInSeveralPartsAreHeldAsOneListWithTheirExceptionInEachPart() async throws {
            let rules = "/kinds/picture\n/kinds/script\n/kinds/style\n/kinds/face\n@@/kinds/style\n/kinds/data$important\n"
            var mark = site.requests.count
            let (core, tab) = try await start(rules: rules, rulesAPart: 3)
            // What four parts refuse between them is not asked for; what the exception lets
            // by is, though the rule that refuses it is in a part of its own; and the page
            // itself is shown, each part letting a page's own document by.
            let letBy: Set = ["/kinds/style", "/kinds/frame"]
            var found = await asked(since: mark, expecting: letBy)
            XCTAssertEqual(found, letBy, "held against every part, with the exception in each")
            XCTAssertEqual(site.requests.dropFirst(mark).count { $0 == "/kinds" }, 1, "the page itself was loaded")

            // Other rules in their place, which are fewer parts: the old parts are gone.
            var set = WTSetGuardRules()
            set.text = "/kinds/frame\n"
            try await core.perform(.setGuardRules(set))
            mark = site.requests.count
            try await reload(tab, in: core)
            let butTheFrame = everything.subtracting(["/kinds/frame"])
            found = await asked(since: mark, expecting: butTheFrame)
            XCTAssertEqual(found, butTheFrame)
        }

        func testRulesThatAreSetAreWhatAPageIsHeldAgainstOnceTheirRequestIsAnswered() async throws {
            var mark = site.requests.count
            // No rules to start with: nothing is held.
            let (core, tab) = try await start(rules: "")
            var found = await asked(since: mark, expecting: everything)
            XCTAssertEqual(found, everything)

            // A person's rules, set: in force when the request is answered. The page's next
            // load is held against them.
            var set = WTSetGuardRules()
            set.text = "/kinds/style\n@@/kinds/style$domain=example.com\n"
            try await core.perform(.setGuardRules(set))
            mark = site.requests.count
            try await reload(tab, in: core)
            let butTheStyle = everything.subtracting(["/kinds/style"])
            found = await asked(since: mark, expecting: butTheStyle)
            XCTAssertEqual(found, butTheStyle)

            // Other rules, in their place; and none.
            set.text = "/kinds/script"
            try await core.perform(.setGuardRules(set))
            mark = site.requests.count
            try await reload(tab, in: core)
            let butTheScript = everything.subtracting(["/kinds/script"])
            found = await asked(since: mark, expecting: butTheScript)
            XCTAssertEqual(found, butTheScript)
            set.text = ""
            try await core.perform(.setGuardRules(set))
            mark = site.requests.count
            try await reload(tab, in: core)
            found = await asked(since: mark, expecting: everything)
            XCTAssertEqual(found, everything)
        }
    }
#endif
