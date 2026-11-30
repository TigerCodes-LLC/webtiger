// A list a person adds to Guard, on WebKit, whole (081): the core as an app runs it, in fake
// mode, and the adapter as its host. What the core does with a list, and how the adapter
// fetches one, are each tested where they are made; this is that the two are joined: a list
// that is added is fetched from the site, arrives in the core, and is what WebKit holds a
// page against; what a fetch fails by is what the list says; and a list taken away is in
// force no more.
//
// The list is the test site's own, in the test's own process: in fake mode the core asks for
// no list that is not this device's, and the engine is let ask this device and nothing else.
#if WEBTIGER_CORE
    import WebKit
    import WTContract
    import WTCoreClient
    import WTWebKit
    import XCTest

    @MainActor
    final class WebKitListCoreTests: XCTestCase {
        private let site = TestSite()
        private let engine = WebKitEngine(webData: .inMemory)
        private var core: NativeCore?
        private var window: WTWindowOpened?

        private let everything: Set = ["/kinds/style", "/kinds/face", "/kinds/picture", "/kinds/frame", "/kinds/script", "/kinds/data"]

        override func setUp() async throws {
            XCTAssertNotEqual(site.port, 0, "the loopback site is listening")
            await WebKitWarmUp.run(loading: site.url("/"), titled: "Home")
            engine.listFetching = .thisDevice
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

        /// A core in fake mode with no rules, with the engine as its host, and no window yet:
        /// its first tab will be at the page of kinds.
        private func start() throws -> NativeCore {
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
            let core = try NativeCore.start(config: config, host: engine)
            engine.attach(core)
            self.core = core
            return core
        }

        private func openWindow(in core: NativeCore) async throws -> UInt64 {
            guard case let .windowOpened(opened) = try await core.request(.openWindow(WTOpenWindow())) else {
                throw CoreError.stopped
            }
            window = opened
            return opened.tabID
        }

        private func lists(of core: NativeCore) async throws -> [WTGuardList] {
            guard case let .guardLists(lists) = try await core.request(.queryGuardLists(WTQueryGuardLists())) else {
                throw CoreError.stopped
            }
            return lists.lists
        }

        /// Adds a list at a path of the site, and gives it as the core says it once nothing of
        /// it is on its way any more.
        private func added(_ path: String, to core: NativeCore) async throws -> WTGuardList {
            var add = WTAddGuardList()
            add.address = site.url(path)
            guard case let .guardListAdded(added) = try await core.request(.addGuardList(add)) else {
                throw CoreError.stopped
            }
            for _ in 0 ..< Patience.steps {
                if let list = try await lists(of: core).first(where: { $0.id == added.id }), !list.fetching {
                    return list
                }
                try? await Task.sleep(for: .milliseconds(10))
            }
            throw CoreError.stopped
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

        private func reload(_ tab: UInt64, in core: NativeCore) async throws {
            var command = WTTabCommand()
            command.tabID = tab
            command.command = .reload
            try await core.perform(.tabCommand(command))
        }

        func testAListThatIsAddedIsFetchedAndIsWhatAPageIsHeldAgainstUntilItIsTakenAway() async throws {
            let core = try start()
            let list = try await added("/lists/suite", to: core)
            // Fetched from the site, once, as nobody; it says what it is called, and every
            // line of it is a rule in force where an engine holds a list.
            XCTAssertEqual(site.requests.filter { $0.hasPrefix("/lists/") }, ["/lists/suite"])
            XCTAssertNil(site.headers(of: "/lists/suite").last?["cookie"])
            XCTAssertEqual(list.name, "The suite's list")
            XCTAssertEqual(list.error, "")
            XCTAssertGreaterThan(list.fetchedAt, 0)
            XCTAssertEqual([list.inForce, list.unused], [3, 0])
            XCTAssertTrue(list.on)

            // A window opened now: its first page is held against the list, and the picture
            // the list names is never asked for.
            let butThePicture = everything.subtracting(["/kinds/picture"])
            var mark = site.requests.count
            let tab = try await openWindow(in: core)
            var found = await asked(since: mark, expecting: butThePicture)
            XCTAssertEqual(found, butThePicture, "held against the list that was added")

            // Turned off: in force no more when that is answered, and the page's next load
            // has its picture. On again: held again.
            var turn = WTSetGuardListOn()
            turn.id = list.id
            turn.on = false
            try await core.perform(.setGuardListOn(turn))
            mark = site.requests.count
            try await reload(tab, in: core)
            found = await asked(since: mark, expecting: everything)
            XCTAssertEqual(found, everything, "off")
            turn.on = true
            try await core.perform(.setGuardListOn(turn))
            mark = site.requests.count
            try await reload(tab, in: core)
            found = await asked(since: mark, expecting: butThePicture)
            XCTAssertEqual(found, butThePicture, "on again")

            // Taken away: gone, with its rules.
            var remove = WTRemoveGuardList()
            remove.id = list.id
            try await core.perform(.removeGuardList(remove))
            mark = site.requests.count
            try await reload(tab, in: core)
            found = await asked(since: mark, expecting: everything)
            XCTAssertEqual(found, everything, "taken away")
            let left = try await lists(of: core)
            XCTAssertTrue(left.isEmpty)
            XCTAssertEqual(site.requests.count { $0 == "/lists/suite" }, 1, "and it was fetched once in all")
        }

        func testWhatAFetchFailsByIsWhatTheListSaysAndNothingOfItIsInForce() async throws {
            let core = try start()
            for (path, code) in [
                ("/lists/no-such-list", "guard.list_not_found"),
                ("/lists/moved-away", "guard.list_not_secure"),
                ("/lists/not-text", "guard.list_not_text"),
            ] {
                let list = try await added(path, to: core)
                XCTAssertEqual(list.error, code, path)
                XCTAssertEqual(list.fetchedAt, 0, path)
                XCTAssertEqual([list.inForce, list.unused], [0, 0], path)
            }
            // A list that has moved within the site is followed to, and is a list.
            let moved = try await added("/lists/moved", to: core)
            XCTAssertEqual(moved.error, "")
            XCTAssertEqual(moved.name, "The suite's list")
            // The page loads with everything but what that one names.
            let butThePicture = everything.subtracting(["/kinds/picture"])
            let mark = site.requests.count
            _ = try await openWindow(in: core)
            let found = await asked(since: mark, expecting: butThePicture)
            XCTAssertEqual(found, butThePicture)
        }
    }
#endif
