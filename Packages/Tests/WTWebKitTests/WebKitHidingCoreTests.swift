// What a rule hides, on WebKit, whole (080): the core as an app runs it, in fake mode with
// rules of the suite's own, and the adapter as its host. What WebKit does with a rule of a
// list that hides, and what the core makes of a line that hides, are each tested where they
// are made; this is that the two are joined: a rule the core starts with hides the box in
// the page a tab shows, from the page's first script on; a site's switch shows it again in
// one reload; rules that are set hide from the page's next load; and a rule is for the page
// a tab shows, in the frames within it too.
#if WEBTIGER_CORE
    import WebKit
    import WTContract
    import WTCoreClient
    import WTWebKit
    import XCTest

    @MainActor
    final class WebKitHidingCoreTests: XCTestCase {
        /// What the window's tab has been titled, in order, each change once.
        @MainActor
        private final class Titles {
            var all: [String] = []

            func say(_ title: String) {
                if all.last != title {
                    all.append(title)
                }
            }
        }

        private let site = TestSite()
        private let engine = WebKitEngine(webData: .inMemory)
        private var core: NativeCore?
        private var window: WTWindowOpened?
        private let titles = Titles()
        private var listening: Task<Void, Never>?

        /// What the page with a box in it says where nothing is hidden, and where its box
        /// is: as its first script found the box, and as it was once the page had loaded.
        private let drawn = "box block then block, kept block"
        private let hidden = "box none then none, kept block"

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
            listening?.cancel()
        }

        /// A core in fake mode whose suite gave Guard these rules, with the engine as its
        /// host, and a window whose tab is at a page of the site; what the tab is titled is
        /// kept from then on.
        private func start(
            rules: String, at path: String = "/boxed", rulesAPart: UInt32 = 0
        ) async throws -> (core: NativeCore, tab: UInt64) {
            var config = WTCoreConfig()
            #if os(macOS)
                config.platform = .macos
            #else
                config.platform = .ios
            #endif
            config.locale = "en-GB"
            config.testMode = .fake
            config.engines = [WebKitEngine.info]
            config.fake.startAddress = site.url(path)
            config.fake.guardRules = rules
            config.fake.guardRulesAPart = rulesAPart
            let core = try NativeCore.start(config: config, host: engine)
            engine.attach(core)
            self.core = core
            let events = core.events
            let titles = titles
            listening = Task { @MainActor in
                for await event in events {
                    if case let .snapshot(snapshot) = event, case let .window(window) = snapshot.model {
                        titles.say(window.tab.title)
                    }
                }
            }
            guard case let .windowOpened(opened) = try await core.request(.openWindow(WTOpenWindow())) else {
                throw CoreError.stopped
            }
            window = opened
            var subscribe = WTSubscribe()
            subscribe.window.windowID = opened.windowID
            guard case .subscribed = try await core.request(.subscribe(subscribe)) else {
                throw CoreError.stopped
            }
            return (core, opened.tabID)
        }

        /// What the tab's page says of itself, in a title that begins so, that was not said
        /// before `mark` (a count of the titles the tab has had); nothing when a minute has
        /// gone by without one. A page that loads again is titled anew, so what it says is a
        /// title after the mark even where it says what the page before it said.
        private func said(since mark: Int, _ prefix: String = "box ") async -> String? {
            for _ in 0 ..< Patience.steps {
                if let found = titles.all.dropFirst(mark).first(where: { $0.hasPrefix(prefix) }) {
                    return found
                }
                try? await Task.sleep(for: .milliseconds(10))
            }
            return nil
        }

        private func setGuard(_ of: WTSetGuard.OneOf_Of, _ says: WTGuardSwitch, in core: NativeCore) async throws {
            var set = WTSetGuard()
            set.of = of
            set.switch = says
            try await core.perform(.setGuard(set))
        }

        private func setRules(_ text: String, in core: NativeCore) async throws {
            var set = WTSetGuardRules()
            set.text = text
            try await core.perform(.setGuardRules(set))
        }

        /// Loads the tab's page again, and gives what it then says of itself.
        private func reloaded(_ tab: UInt64, in core: NativeCore, _ prefix: String = "box ") async throws -> String? {
            let mark = titles.all.count
            var command = WTTabCommand()
            command.tabID = tab
            command.command = .reload
            try await core.perform(.tabCommand(command))
            return await said(since: mark, prefix)
        }

        func testASuitesRuleHidesTheBoxFromThePagesFirstScriptOnAndASitesSwitchShowsItInOneReload() async throws {
            let (core, tab) = try await start(rules: "! A suite's rules.\n##.box\n")
            // The window's first page, in the web view the core asked for after the list:
            // its box is never drawn, and what the rule does not name is.
            var found = await said(since: 0)
            XCTAssertEqual(found, hidden, "hidden by the rules the core started with")

            // The site's switch, off: the core has the tab load its page again, and that one
            // load is as the page was written.
            var mark = titles.all.count
            var loads = site.requests.count
            try await setGuard(.tabID(tab), .off, in: core)
            found = await said(since: mark)
            XCTAssertEqual(found, drawn, "off for the site, from the one reload the switch brought")
            XCTAssertEqual(site.requests.dropFirst(loads).count { $0 == "/boxed" }, 1, "one reload")

            // And on again: one load more, with the box hidden.
            mark = titles.all.count
            loads = site.requests.count
            try await setGuard(.tabID(tab), .on, in: core)
            found = await said(since: mark)
            XCTAssertEqual(found, hidden, "on for the site, from the one reload")
            XCTAssertEqual(site.requests.dropFirst(loads).count { $0 == "/boxed" }, 1, "one reload")

            // The site says nothing again; everywhere's switch, off, loads nothing again by
            // itself, and holds from the page's next load.
            try await setGuard(.tabID(tab), .unspecified, in: core)
            try await setGuard(.everywhere(true), .off, in: core)
            found = try await reloaded(tab, in: core)
            XCTAssertEqual(found, drawn, "off everywhere")
            try await setGuard(.everywhere(true), .on, in: core)
            found = try await reloaded(tab, in: core)
            XCTAssertEqual(found, hidden, "on everywhere")
        }

        /// The core's list in parts (081): two rules to a part. What hides is in parts of
        /// its own, after a part that refuses, and is hidden all the same.
        func testWhatHidesInAPartOfItsOwnIsHidden() async throws {
            _ = try await start(rules: "/kinds/picture\n##.box\n##.kept\n##.nothing-here\n", rulesAPart: 2)
            let found = await said(since: 0)
            XCTAssertEqual(found, "box none then none, kept none")
        }

        func testRulesThatAreSetHideFromThePagesNextLoad() async throws {
            // No rules to start with: nothing is hidden.
            let (core, tab) = try await start(rules: "")
            var found = await said(since: 0)
            XCTAssertEqual(found, drawn)

            // A person's rule for this site, set: the page that is open is as it was, and
            // its next load is without the box.
            let before = titles.all.count
            try await setRules("127.0.0.1##.box\n", in: core)
            try? await Task.sleep(for: .milliseconds(300))
            XCTAssertEqual(titles.all.count, before, "a page that is open is not reached into")
            found = try await reloaded(tab, in: core)
            XCTAssertEqual(found, hidden, "for this site")

            // Other rules, in their place. A rule for another site hides nothing here; a
            // rule for every site hides here; an exception takes this site out of it; and a
            // rule beside one that refuses a request holds with it.
            for (rules, says) in [
                ("localhost##.box\n", drawn),
                ("##.box\n", hidden),
                ("##.box\n127.0.0.1#@#.box\n", drawn),
                ("~localhost##.box\n", hidden),
                ("~127.0.0.1##.box\n", drawn),
                ("/kinds/picture\n##div.box\n", hidden),
                ("##.kept\n", "box block then block, kept none"),
                // A line Guard does not take hides nothing, and the rule beside it holds.
                ("##.kept:has-text(Kept)\n##.box:nonsense\n", drawn),
                ("", drawn),
            ] {
                try await setRules(rules, in: core)
                found = try await reloaded(tab, in: core)
                XCTAssertEqual(found, says, "\(rules.debugDescription)")
            }
        }

        func testARuleIsForThePageATabShowsInTheFramesWithinItToo() async throws {
            // A page of this site that holds a frame of another site's, with the box in it.
            let (core, tab) = try await start(rules: "", at: "/holds-another-site?frame=boxed")
            var found = await said(since: 0, "frame: ")
            XCTAssertEqual(found, "frame: " + drawn)

            for (rules, says) in [
                // For every site: hidden in the frame.
                ("##.box\n", hidden),
                // For the site of the page the tab shows: hidden in another site's frame
                // within it.
                ("127.0.0.1##.box\n", hidden),
                // For the frame's own site: nothing, while it is in another site's page.
                ("localhost##.box\n", drawn),
                // An exception for the page's site shows it in the frame.
                ("##.box\n127.0.0.1#@#.box\n", drawn),
                // And one for the frame's site does not.
                ("##.box\nlocalhost#@#.box\n", hidden),
            ] {
                try await setRules(rules, in: core)
                found = try await reloaded(tab, in: core, "frame: ")
                XCTAssertEqual(found, "frame: " + says, "\(rules.debugDescription)")
            }
        }
    }
#endif
