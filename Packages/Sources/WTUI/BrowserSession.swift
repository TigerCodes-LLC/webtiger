// One core and one engine for the whole app. Windows ask it for their models.
public import Foundation
public import WTCoreClient
public import WTWebKit
import WTContract
#if canImport(UIKit)
    import UIKit
#endif

/// The app's connection to the core: started once, shared by every window.
@MainActor
public final class BrowserSession {
    public let core: any CoreClient
    public let engine: WebKitEngine
    /// The file the system's preview shows over a window (030): an iPhone's and an iPad's way
    /// to open a download.
    public let preview: FilePreview
    private var windows: [UInt64: @MainActor (WTWindowSnapshot) -> Void] = [:]
    /// Windows being opened, and the snapshots that came for subscriptions not yet known to be
    /// theirs.
    private var opening = 0
    private var unclaimed: [UInt64: WTWindowSnapshot] = [:]
    /// Whether the first window of the run that is not private has opened (096): it is told
    /// that windows kept when the app last ran wait, to open one for each that waits still a
    /// moment later; no window after it is.
    private var keptAskedFor = false
    /// How many kept windows wait, as the core said it last, as a window opened: each window
    /// the system put back has one as it opens.
    private var keptWaiting = 0
    /// The same, not taken by the first window: none once every kept window has its window.
    /// An ask for a Site waits for that (113 §3.3).
    private var keptWindowsWaiting = 0
    /// The asks for a Site that wait for the kept windows, by numbers of their own.
    private var keptWaits: [Int: CheckedContinuation<Void, Never>] = [:]
    private var lastKeptWait = 0
    /// The tab the next window opened is to have, moved to it from the window it is in (097).
    private var tabForTheNextWindow: UInt64?
    /// How each browser window that is drawn is brought forward (101), by the window of the
    /// core's it draws.
    private var forward: [UInt64: @MainActor () -> Void] = [:]
    private var listening: Task<Void, Never>?
    /// Where the import page has its file from (085): the system's picker in the app started
    /// for real; in fake mode, and in a test, what a suite gave it, or nothing.
    var importSource = ImportSource.given(nil)
    /// What fake mode hands the app as the system hands it links pressed in other apps (101),
    /// for the first browser window that is not private to hand over; taken once.
    var handing: Handing?
    /// What the system says of its memory, passed on to the core (055). `nil` in a session
    /// that does not listen to the system: a test's, and fake mode's.
    private(set) var memory: MemoryWatch?
    /// The windows asks from outside the app are made of (103), in the order they came in
    /// front, and on a Mac the windows the app's scene is to open for them.
    public let outside = OutsideAsks()
    /// How a window's Share… shares a page (106): the system's own way in the app, and a
    /// clipboard of the app's own in fake mode and in every session a test makes.
    let sharing: PageSharing
    /// What the session reads the default browser from, and asks the system by (109): on a
    /// Mac, the system's own in the app; a stand-in in fake mode and in every session a test
    /// makes, which reads and asks nothing of the system's.
    let systemBrowser: any SystemBrowser
    /// Where the session tells the Sites (113): the system's search in the app; a stand-in in
    /// fake mode, on a profile and in every session a test makes, which tells the system nothing.
    let siteIndex: any SiteIndex
    /// The app's going behind, listened for to tell the system's search the Sites again (113).
    var goingBehind: (any NSObjectProtocol)?
    /// The Sites the system's search was told last, in this run (113): what is told again only
    /// where it changed, as a Mac's app goes behind each time another app comes in front.
    var sitesTold: [SiteEntity]?
    /// The app's becoming active, listened for on a Mac to say again what the system says of
    /// the default browser (109).
    var becomingActive: (any NSObjectProtocol)?

    /// A session over a core that is already running. Tests pass a `ScriptedCore`. A link is
    /// copied to a clipboard of the app's own unless the session is given the system's (018),
    /// and a page shared goes there too unless it is given the system's sharing (106).
    /// `preview`: what the session's opener of files shows a file in, where it has one (030).
    /// What the system says of the default browser is a stand-in's unless the session is given
    /// the system's (109), and the Sites are told a stand-in unless it is given the system's
    /// search (113).
    public init(
        core: any CoreClient,
        engine: WebKitEngine,
        clipboard: LinkClipboard = .ownOfTheApp,
        sharing: PageSharing = .ownOfTheApp,
        preview: FilePreview = FilePreview(),
        systemBrowser: any SystemBrowser = StandInBrowser(),
        siteIndex: any SiteIndex = StandInSiteIndex()
    ) {
        self.core = core
        self.engine = engine
        self.sharing = sharing
        self.systemBrowser = systemBrowser
        self.siteIndex = siteIndex
        self.preview = preview
        engine.linkMenu = .words(copyingTo: clipboard, cleanedBy: core)
        // A Site's link to another site opens a Preview over it (100): a panel where the
        // window is wide, a sheet on a phone.
        engine.drawsPreviews = true
        engine.attach(core)
        let events = core.events
        listening = Task { [weak self] in
            for await event in events {
                self?.receive(event)
            }
        }
    }

    #if WEBTIGER_CORE
        /// Starts the Rust core for this process.
        ///
        /// Fake mode, for UI suites and screenshots: `WEBTIGER_FAKE=1` keeps the store in memory,
        /// and what pages keep too, and makes ids deterministic; `WEBTIGER_FAKE_START` names an
        /// address every new window opens. Nothing leaves the app in it: a link for the system
        /// opens no other app.
        ///
        /// A profile, for a test that must outlive a quit, or for running the app without
        /// touching one's own data: `WEBTIGER_PROFILE=<name>` keeps everything in a folder of
        /// that name, apart from the usual one; with `WEBTIGER_PROFILE_FRESH=1` the folder is
        /// emptied first. It is the real app otherwise: the store is on disk, and the tabs come
        /// back (009).
        public static func live(environment: [String: String] = ProcessInfo.processInfo.environment) throws -> BrowserSession {
            var config = WTCoreConfig()
            #if os(macOS)
                config.platform = .macos
            #else
                config.platform = .ios
            #endif
            config.locale = Locale.current.identifier(.bcp47)
            config.appVersion = Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? "0"
            config.engines = [WebKitEngine.info]
            (config.deviceKind, config.memoryMegabytes) = device()
            let opener: OutsideOpener
            // Where downloads are saved (013). In fake mode, a folder of the engine's own among
            // the temporary files: a UI suite writes nothing into anybody's Downloads.
            let downloads: URL?
            // Where WebKit keeps the lists of Guard's rules it compiles (076). In fake mode, a
            // folder of the engine's own among the temporary files, which goes with it.
            let ruleLists: URL?
            if environment["WEBTIGER_FAKE"] == "1" {
                config.testMode = .fake
                config.fake = fakeOptions(environment)
                opener = .nothing
                downloads = nil
                ruleLists = nil
            } else {
                config.testMode = .live
                let profile = Self.profileName(environment["WEBTIGER_PROFILE"])
                let folder = try dataDirectory(profile: profile)
                if profile != nil, environment["WEBTIGER_PROFILE_FRESH"] == "1" {
                    // Only ever a named profile's folder: never the usual one.
                    try? FileManager.default.removeItem(at: folder)
                }
                config.dataDir = folder.path(percentEncoded: false)
                opener = .system
                downloads = Self.downloadsFolder(profile: profile, data: folder)
                // With the rest of what this profile keeps: compiled once, and found again
                // at the next start.
                ruleLists = folder.appendingPathComponent("GuardRuleLists")
            }
            let fake = config.testMode == .fake
            let engine = WebKitEngine(
                downloads: downloads, deviceAccess: deviceAccess(fake: fake), webData: webData(fake: fake), ruleLists: ruleLists
            )
            giveTheSystemsWays(to: engine, fake: fake, environment: environment)
            let preview = FilePreview()
            let files = filesOpener(fake: config.testMode == .fake, folder: engine.downloadsFolder, preview: preview)
            let core = try NativeCore.start(config: config, host: ShellHost(engine: engine, opener: opener, files: files))
            // In fake mode nothing of the person's is touched: not their clipboard either. Nor
            // is anything of the system's shown to share a page (106).
            let session = BrowserSession(
                core: core,
                engine: engine,
                clipboard: fake ? .ownOfTheApp : .system,
                sharing: fake ? .ownOfTheApp : .system,
                preview: preview,
                systemBrowser: systemBrowser(fake: fake, environment: environment),
                siteIndex: siteIndex(fake: fake, environment: environment)
            )
            session.importSource = importSource(fake: fake, environment: environment)
            session.handing = handed(fake: fake, environment: environment)
            // What the system says of the default browser (109), and the Sites in its search
            // (113), from now on.
            session.keepUpWithTheSystemFromNowOn()
            if let asks = fakeAsks(fake: fake, environment: environment) {
                session.askAsFakeModeDoes(asks)
            }
            if hearsTheSystemsMemory(fake: fake) {
                let memory = MemoryWatch(core: core)
                memory.listen()
                session.memory = memory
            }
            return session
        }

        /// The engine's ways to what is beyond the app: the web's and the system's for real,
        /// and in fake mode this device's alone, with nothing of the system's shown.
        static func giveTheSystemsWays(to engine: WebKitEngine, fake: Bool, environment: [String: String]) {
            engine.iconFetching = iconFetching(fake: fake, environment: environment)
            // A list a person added to Guard (081) is fetched when the core asks for it:
            // from the web by the app started for real, and in fake mode from this device
            // only, where a suite's lists are (the core asks for no other there).
            engine.listFetching = fake ? .thisDevice : .web
            #if os(macOS)
                // A page's file input opens the system's picker (019). Not in fake mode: its
                // engine picks nothing, and shows nothing of the system's.
                if !fake {
                    engine.filePicker = .system
                }
            #endif
            // A print shows the system's printing (105). Not in fake mode: nothing of the system's
            // is shown there, and a print is said to have been closed without printing at once.
            if !fake {
                engine.printing = .system
            }
            // A film goes into the system's picture in picture (111). Not in fake mode, nor on a
            // profile, which is the real app under a test (as for 109): the adapter's stand-in
            // answers for the system there, and nothing of the system's is shown.
            if !fake, profileName(environment["WEBTIGER_PROFILE"]) == nil {
                engine.pictureInPicture = .system
            }
        }

        /// Whether the system's word that it is short of memory is passed on to the core
        /// (055). Not in fake mode: a suite's run must not go by how busy its machine is,
        /// and it has a knob for the core to be told by.
        static func hearsTheSystemsMemory(fake: Bool) -> Bool {
            !fake
        }

        /// Where the import page has its file from (085). In fake mode, the text a suite gave
        /// as `WEBTIGER_FAKE_IMPORT`, in the place of the system's picker, which no test may
        /// put on the screen; with none given, no file. In the app itself, the picker.
        static func importSource(fake: Bool, environment: [String: String]) -> ImportSource {
            fake ? .given(environment["WEBTIGER_FAKE_IMPORT"].map { Data($0.utf8) }) : .picker
        }

        /// What the session reads the default browser from (109). On a Mac, the system; in fake
        /// mode a stand-in, which says that WebTiger is the default unless a suite said otherwise
        /// (`WEBTIGER_FAKE_DEFAULT_BROWSER=no`, §3.8). On a profile too: the app runs there on
        /// data of its own, for a test that outlives a quit or to leave one's own data alone,
        /// and the system's browser is the person's, which a run on a profile neither asks to
        /// change nor goes by. On an iPhone and an iPad, unavailable, in fake mode as for real:
        /// nothing of the system's is read there (§3.7).
        static func systemBrowser(fake: Bool, environment: [String: String]) -> any SystemBrowser {
            #if os(macOS)
                if fake || profileName(environment["WEBTIGER_PROFILE"]) != nil {
                    return StandInBrowser(saying: StandInBrowser.says(environment: environment))
                }
                return MacBrowser()
            #else
                return UnavailableBrowser()
            #endif
        }

        /// Where the session tells the Sites (113 §3.5): the system's search in the app; in fake
        /// mode and on a profile, which is the real app under a test (as for 109 and 111), a
        /// stand-in, which tells the system nothing.
        static func siteIndex(fake: Bool, environment: [String: String]) -> any SiteIndex {
            if fake || profileName(environment["WEBTIGER_PROFILE"]) != nil {
                return StandInSiteIndex()
            }
            return SystemSiteIndex()
        }

        /// Addresses fake mode hands the app (101), as the system hands it a link pressed in
        /// another app, which a test cannot have the system do to a copy of the app that is
        /// running: `WEBTIGER_FAKE_HAND`, with spaces or lines between them, so many seconds
        /// apart (`WEBTIGER_FAKE_HAND_EVERY`). None without the seconds, and none outside
        /// fake mode.
        static func handed(fake: Bool, environment: [String: String]) -> Handing? {
            let addresses = (environment["WEBTIGER_FAKE_HAND"] ?? "").split(whereSeparator: \.isWhitespace).map(String.init)
            guard fake, !addresses.isEmpty, let every = Int(environment["WEBTIGER_FAKE_HAND_EVERY"] ?? ""), every > 0 else {
                return nil
            }
            return Handing(addresses: addresses, every: .seconds(every))
        }

        /// Fake mode's knobs, as a suite set them in what the app was started with.
        static func fakeOptions(_ environment: [String: String]) -> WTFakeOptions {
            var fake = WTFakeOptions()
            fake.startAddress = environment["WEBTIGER_FAKE_START"] ?? ""
            // A first run, in which nobody has chosen where searches go (020).
            fake.firstRun = environment["WEBTIGER_FAKE_FIRST_RUN"] == "1"
            // How far the core's clock moves each time it is read, in seconds, for a suite
            // that must see a day pass (049). Without it: a second.
            fake.secondsARead = UInt32(environment["WEBTIGER_FAKE_CLOCK_STEP"] ?? "") ?? 0
            // How long a tab is out of sight before the core puts it to sleep, in seconds,
            // for a suite that must see one sleep (053). Without it: the usual half hour.
            fake.sleepAfterSeconds = UInt32(environment["WEBTIGER_FAKE_SLEEP_AFTER"] ?? "") ?? 0
            // The most tabs that are alive at once, for a suite that must see the limit met
            // (054). Without it fake mode has none, whatever it runs on.
            fake.liveTabs = UInt32(environment["WEBTIGER_FAKE_LIVE_TABS"] ?? "") ?? 0
            // How often the core acts as though the system had said it is short of memory,
            // in seconds, for a suite that must see what follows (055). Without it: never.
            fake.memoryShortEverySeconds = UInt32(environment["WEBTIGER_FAKE_MEMORY_SHORT_EVERY"] ?? "") ?? 0
            // The core starts on the standard session of the plan's budgets, for an app that
            // is to be measured on it (060): its tab in front is at the start address.
            fake.standardSession = environment["WEBTIGER_FAKE_STANDARD"] == "1"
            // Addresses the core opens by itself, so many seconds apart, each as a link from
            // another app is opened: for a run that is to be measured with a list of sites
            // open (063). With spaces or lines between them. Without the seconds: none.
            fake.openAddresses = (environment["WEBTIGER_FAKE_OPEN"] ?? "").split(whereSeparator: \.isWhitespace).map(String.init)
            fake.openEverySeconds = UInt32(environment["WEBTIGER_FAKE_OPEN_EVERY"] ?? "") ?? 0
            // The limit of live tabs is this device's own, as it is outside fake mode, where
            // fake mode has none: for a run that is to be of the app as it is (063).
            fake.deviceLimits = environment["WEBTIGER_FAKE_DEVICE_LIMITS"] == "1"
            // Rules for Guard of a suite's own, a rule to a line (064): the core hands them
            // to the engine as a list, and the engine holds requests against it (076).
            fake.guardRules = environment["WEBTIGER_FAKE_GUARD"] ?? ""
            return fake
        }

        /// What the app runs on (054): the core works out from it how many tabs may be alive
        /// at once. A Mac is a desktop, an iPad a tablet and an iPhone a phone; the memory is
        /// the device's own, in megabytes. Said once, as the app starts.
        static func device() -> (kind: WTDeviceKind, megabytes: UInt32) {
            let megabytes = UInt32(clamping: ProcessInfo.processInfo.physicalMemory / (1024 * 1024))
            #if os(macOS)
                return (.desktop, megabytes)
            #else
                return (kind(of: UIDevice.current.userInterfaceIdiom), megabytes)
            #endif
        }

        #if !os(macOS)
            /// An iPad is a tablet; anything else the app runs on here is taken for a phone.
            static func kind(of idiom: UIUserInterfaceIdiom) -> WTDeviceKind {
                idiom == .pad ? .tablet : .phone
            }
        #endif

        /// What opens a downloaded file from where the app saves (030). On a Mac the system
        /// opens it with whatever it has for its kind; on an iPhone and an iPad the system's
        /// preview shows it. Not in fake mode: no test starts another app, and none shows
        /// anything of the system's.
        static func filesOpener(fake: Bool, folder: URL, preview: FilePreview) -> FileOpener {
            if fake {
                return .nothing
            }
            #if os(macOS)
                return .system(in: folder)
            #else
                return .preview(in: folder, showing: preview)
            #endif
        }

        /// Whether a page is let have what the core grants it of the device's (014). Not in
        /// fake mode: letting a page start a capture makes the system put its own dialog on
        /// the screen, which a UI suite must never do.
        static func deviceAccess(fake: Bool) -> DeviceAccess {
            fake ? .never : .asTheCoreSays
        }

        /// Where what pages keep is kept (their cookies, their storage). In fake mode in memory,
        /// as the core's store is: nothing of one run is there in the next, so that a suite's
        /// test finds nothing another left (the owner's, WT-D35). Otherwise on disk.
        static func webData(fake: Bool) -> WebKitEngine.WebData {
            fake ? .inMemory : .kept
        }

        /// Whether the app fetches a page's icon itself (046 §5a), and from where. Started for
        /// real, from the web. In fake mode from nowhere, unless a suite says so
        /// (`WEBTIGER_FAKE_ICONS=1`): and then from this device only, where its site is.
        static func iconFetching(fake: Bool, environment: [String: String]) -> WebKitEngine.IconFetching {
            guard fake else { return .web }
            return environment["WEBTIGER_FAKE_ICONS"] == "1" ? .thisDevice : .never
        }

        /// Where the app saves downloads (013): the system's place for them. A profile's go in
        /// its own folder, with the rest of its data and apart from the person's own.
        static func downloadsFolder(profile: String?, data: URL) -> URL? {
            profile == nil ? WebKitEngine.systemDownloads : data.appending(path: "Downloads", directoryHint: .isDirectory)
        }

        /// Application Support/WebTiger, made if it is not there; a profile's data is in
        /// Application Support/WebTiger Profiles/<name>.
        private static func dataDirectory(profile: String?) throws -> URL {
            let support = try FileManager.default.url(
                for: .applicationSupportDirectory,
                in: .userDomainMask,
                appropriateFor: nil,
                create: true
            )
            guard let profile else { return support.appending(path: "WebTiger", directoryHint: .isDirectory) }
            return support.appending(path: "WebTiger Profiles", directoryHint: .isDirectory)
                .appending(path: profile, directoryHint: .isDirectory)
        }

        /// A profile's name as a folder's: letters, digits and hyphens, at most forty. Anything
        /// else is no profile at all, and the usual data is used: a name is never a path.
        static func profileName(_ text: String?) -> String? {
            guard let text, !text.isEmpty, text.count <= 40 else { return nil }
            let allowed = text.unicodeScalars.allSatisfy { scalar in
                scalar.isASCII && (scalar.properties.isAlphabetic || scalar.properties.numericType != nil || scalar == "-")
            }
            return allowed ? text : nil
        }
    #endif

    /// Opens a window in the core and delivers its snapshots to `update` until it is closed.
    func openWindow(private asPrivate: Bool = false, update: @escaping @MainActor (WTWindowSnapshot) -> Void) async throws -> OpenedWindow {
        opening += 1
        defer {
            opening -= 1
            if opening == 0 {
                unclaimed.removeAll()
            }
        }
        // A private window (037) is asked for as one: its logins are its own, and nothing it
        // visits is kept.
        var open = WTOpenWindow()
        open.privateWindow = asPrivate
        // A tab moved to a window of its own (097): the next window that is not private has it.
        if !asPrivate, let moved = tabForTheNextWindow {
            open.movedTabID = moved
            tabForTheNextWindow = nil
        }
        guard case let .windowOpened(opened) = try await core.request(.openWindow(open)) else {
            throw CoreError.refused(code: "response.unexpected", field: "")
        }
        let subscriptionID = try await subscribe(opened.windowID, update: update)
        // The kept windows that wait (096) are the first window's to open, once a run.
        var keptToOpen = 0
        if !asPrivate {
            keptWaiting = Int(opened.keptWaiting)
            keptWindowsWaiting = keptWaiting
            if keptWindowsWaiting == 0 {
                let waits = keptWaits
                keptWaits = [:]
                for (_, wait) in waits.sorted(by: { $0.key < $1.key }) {
                    wait.resume()
                }
            }
            if !keptAskedFor {
                keptAskedFor = true
                keptToOpen = keptWaiting
            }
        }
        return OpenedWindow(
            windowID: opened.windowID, tabID: opened.tabID, subscriptionID: subscriptionID, keptToOpen: keptToOpen
        )
    }

    /// Draws a window the core has opened already (a Quick window, 101), and delivers its
    /// snapshots to `update` until it is closed. Its tab is the one its first snapshot names.
    func drawWindow(_ windowID: UInt64, update: @escaping @MainActor (WTWindowSnapshot) -> Void) async throws -> OpenedWindow {
        opening += 1
        defer {
            opening -= 1
            if opening == 0 {
                unclaimed.removeAll()
            }
        }
        let subscriptionID = try await subscribe(windowID, update: update)
        return OpenedWindow(windowID: windowID, tabID: 0, subscriptionID: subscriptionID)
    }

    /// Subscribes to a window's snapshots, and hands them to `update`: the first among them.
    private func subscribe(_ windowID: UInt64, update: @escaping @MainActor (WTWindowSnapshot) -> Void) async throws -> UInt64 {
        var subscribe = WTSubscribe()
        subscribe.window.windowID = windowID
        guard case let .subscribed(subscribed) = try await core.request(.subscribe(subscribe)) else {
            throw CoreError.refused(code: "response.unexpected", field: "")
        }
        windows[subscribed.subscriptionID] = update
        // The first snapshot follows the answer at once, and may have been taken off the events
        // before this was told its subscription's id.
        if let first = unclaimed.removeValue(forKey: subscribed.subscriptionID) {
            update(first)
        }
        return subscribed.subscriptionID
    }

    /// The next window opened is to have this tab, moved to it from the window it is in (097).
    func moveToTheNextWindow(_ tab: UInt64) {
        tabForTheNextWindow = tab
    }

    /// How many kept windows wait still (096), now that the windows the system put back have
    /// opened: the first window opens one for each. None waits once it is asked.
    func keptStillWaiting() -> Int {
        defer { keptWaiting = 0 }
        return keptWaiting
    }

    /// Waits until every kept window has its window (096), as an ask for a Site does (113 §3.3):
    /// on a Mac, those the first window opens a moment after itself, where the system put back
    /// none. At most `patience`.
    func untilNoKeptWindowWaits(patience: Duration) async {
        guard keptWindowsWaiting > 0 else { return }
        lastKeptWait += 1
        let number = lastKeptWait
        await withCheckedContinuation { continuation in
            keptWaits[number] = continuation
            Task { [weak self] in
                try? await Task.sleep(for: patience)
                self?.keptWaits.removeValue(forKey: number)?.resume()
            }
        }
    }

    /// What fake mode hands the app (101), for the window that asks first; nothing after it.
    func takeHanding() -> Handing? {
        defer { handing = nil }
        return handing
    }

    func closeWindow(_ window: OpenedWindow) {
        stopDrawing(window)
        var close = WTCloseWindow()
        close.windowID = window.windowID
        _ = core.send(.closeWindow(close))
    }

    /// The window is drawn no more, and its snapshots go to nobody: for a window the core has
    /// closed itself (a Quick window, 101), which nobody need ask it to close.
    func stopDrawing(_ window: OpenedWindow) {
        windows[window.subscriptionID] = nil
        forward[window.windowID] = nil
    }

    /// A browser window says how it is brought forward, once it is drawn (101): by the window
    /// of the core's it draws.
    func drawn(_ windowID: UInt64, bringsItForward: @escaping @MainActor () -> Void) {
        forward[windowID] = bringsItForward
    }

    /// Brings forward the window that draws a window of the core's (101). False where none
    /// does.
    @discardableResult
    func bringForward(_ windowID: UInt64) -> Bool {
        guard let bring = forward[windowID] else { return false }
        bring()
        return true
    }

    private func receive(_ event: WTEvent.OneOf_Kind) {
        guard case let .snapshot(snapshot) = event, case let .window(window) = snapshot.model else { return }
        if let update = windows[snapshot.subscriptionID] {
            update(window)
        } else if opening > 0 {
            unclaimed[snapshot.subscriptionID] = window
        }
    }
}

struct OpenedWindow: Equatable {
    let windowID: UInt64
    let tabID: UInt64
    let subscriptionID: UInt64
    /// How many kept windows the window is to open (096): those that wait, for the first
    /// window of a run; nought for any other.
    var keptToOpen = 0
}
