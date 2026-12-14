// What the system asks of the app from outside it (103): a Space shown, a new tab, a private
// window, an address; asked by the app's intents, and in fake mode by a suite. On a Mac its
// Services menu asks two more (108): text another app shared, and words to search for. Each is
// made of the window that takes what comes from outside (103 §3.2): the first that is open, in
// the order the windows came in front, which the app keeps itself, as SwiftUI says each window
// appears active. The core is asked as the window's own command asks it, and its answer is the
// answer. Nothing is decided here: what opens, and what is refused, are the core's.
public import SwiftUI
import WTContract
import WTCoreClient

/// One of the four things the system can ask of the app from outside it (103 §3.1), or of the
/// two its Services menu asks on a Mac (108).
public enum OutsideAsk: Equatable, Sendable {
    /// The window is to show this Space, by the core's number for it.
    case showSpace(UInt64)
    /// An empty tab, in front, as the strip's button opens one.
    case newTab
    /// A private window, shown.
    case privateWindow
    /// This address, as a link pressed in another app is opened (031).
    case address(String)
    /// Text another app shared, by the Mac's "Open in WebTiger" (108): opened as shared text is
    /// (107), the first address of the web in it, or else a search for it.
    case shared(String)
    /// Words another app's selection gave, by the Mac's "Search With WebTiger" (108): searched
    /// for, as another app's words are (028).
    case words(String)
    /// A Site, by the core's key for it, as the system's search picks one (113): shown in the
    /// window whose row holds it, which comes forward.
    case site(UInt64)
}

/// What became of an ask from outside (103).
public enum OutsideAnswer: Equatable, Sendable {
    case done
    /// The core would not, with its code: "space.unknown" for a Space that is gone,
    /// "address.not_web" for an address that is not of the web, "search.no_words" for words
    /// with nothing in them to search for.
    case refused(String)
    /// Nothing was asked of the core: no window came for the ask in time, or the core did not
    /// answer.
    case failed
}

/// What an ask from outside is made of (103 §3.2): on a Mac a browser window, neither private
/// nor Quick; on the iPhone and the iPad a window of the system's, which shows the window the
/// app opened with, or a private window in its place.
@MainActor
protocol TakesAsks: AnyObject {
    /// The browser window an ask is made of, once the core has made it.
    var askedWindow: BrowserModel? { get }
    /// Shows that window, and brings it forward.
    func showAskedWindow()
    /// Shows a private window: the one there is, or a new one.
    func showPrivateWindow()
}

/// The windows asks from outside are made of (103 §3.2), in the order they came in front, and
/// the asks that wait for one. On a Mac, the windows the app's own scene is to open for asks.
@MainActor
@Observable
public final class OutsideAsks {
    /// Whether the app opens a window of its own for an ask (103 §3.2): on a Mac, a browser
    /// window where none is open, and a private window. Where the app shows one window at a
    /// time, the system's window shows a private one in its place, and there is always one
    /// while the app is in front.
    static var opensItsOwnWindows: Bool {
        #if os(macOS)
            true
        #else
            false
        #endif
    }

    /// The windows asks want opened, by their scenes' names, in the order asked: taken by the
    /// app's own scene, which is there with no window open.
    public private(set) var windowsToOpen: [String] = []
    /// The windows asks are made of: those that came in front, the last first; then those that
    /// opened without coming in front, in the order they opened. Held weakly, and asked only
    /// while open: a window that closed has no window in the core, and one that went is no
    /// window to ask.
    @ObservationIgnored private var order: [Held] = []
    /// The asks that wait for a window, by numbers of their own, in the order they came: each
    /// is told whether one came.
    @ObservationIgnored private var waiting: [Int: CheckedContinuation<Bool, Never>] = [:]
    @ObservationIgnored private var lastWaiting = 0
    /// A window has been open since the app started: with none now, the person closed them.
    @ObservationIgnored private var hadOne = false
    /// A browser window was asked for, and has not opened yet.
    @ObservationIgnored private var browserWindowAsked = false
    /// How long an ask waits, as the app starts, for the windows the system puts back before a
    /// window is opened for it: the moment the first window waits for them (096).
    @ObservationIgnored var moment: Duration = BrowserModel.keptWindowsAfter
    /// How long an ask waits for a window at all.
    @ObservationIgnored var patience: Duration = .seconds(15)

    private struct Held {
        weak var taker: (any TakesAsks)?
    }

    init() {}

    /// The first window, in the order, that is open.
    var first: (any TakesAsks)? {
        order.lazy.compactMap(\.taker).first { $0.askedWindow != nil }
    }

    /// A window came in front: asks are made of it first.
    func cameInFront(_ taker: any TakesAsks) {
        order.removeAll { $0.taker == nil || $0.taker === taker }
        order.insert(Held(taker: taker), at: 0)
        opened()
    }

    /// A window opened, in front or not: it is asked where those in front before it have gone.
    func opened(_ taker: any TakesAsks) {
        order.removeAll { $0.taker == nil }
        if !order.contains(where: { $0.taker === taker }) {
            order.append(Held(taker: taker))
        }
        opened()
    }

    /// The window an ask is made of: the first that is open, or, where none is, the first that
    /// opens. On a Mac with none open, a browser window is opened for it: at once, where the
    /// person closed every window; a moment after the app started, where it starts, so that
    /// the windows the system puts back come first. Nil where none came in time.
    func taker() async -> (any TakesAsks)? {
        if let first {
            return first
        }
        lastWaiting += 1
        let number = lastWaiting
        let came = await withCheckedContinuation { continuation in
            waiting[number] = continuation
            Task { [weak self] in
                await self?.wait(number)
            }
        }
        return came ? first : nil
    }

    /// A window the app's scene is to open for an ask, by its scene's name.
    func open(_ scene: String) {
        windowsToOpen.append(scene)
    }

    /// The windows asked for, taken by the app's scene to open: each is opened once.
    public func takeWindowsToOpen() -> [String] {
        defer { windowsToOpen = [] }
        return windowsToOpen
    }

    private func wait(_ number: Int) async {
        if Self.opensItsOwnWindows {
            if !hadOne {
                try? await Task.sleep(for: moment)
            }
            if waiting[number] != nil, first == nil, !browserWindowAsked {
                browserWindowAsked = true
                open(BrowserWindowView.browserWindows)
            }
        }
        try? await Task.sleep(for: patience)
        waiting.removeValue(forKey: number)?.resume(returning: false)
    }

    /// A window is open: the asks that waited are made of the first, each in the order it came.
    private func opened() {
        guard first != nil else { return }
        hadOne = true
        browserWindowAsked = false
        guard !waiting.isEmpty else { return }
        let waited = waiting.sorted { $0.key < $1.key }
        waiting = [:]
        for (_, ask) in waited {
            ask.resume(returning: true)
        }
    }
}

public extension BrowserSession {
    /// Asks what the system asked of the app from outside it (103), of the window that takes
    /// what comes from outside (§3.2), as that window's own command asks it, and answers with
    /// the core's answer. The window asked comes forward; where it shows a private window in
    /// its place, it shows the window the app opened with again, and the private one stays.
    func ask(_ ask: OutsideAsk) async -> OutsideAnswer {
        // A private window on a Mac is a window of its own, as New Private Window opens one.
        if ask == .privateWindow, OutsideAsks.opensItsOwnWindows {
            outside.open(BrowserWindowView.privateWindows)
            return .done
        }
        guard let taker = await outside.taker() else { return .failed }
        // A Site is in one window's row: on a Mac, every kept window is let open first (113 §3.3).
        if case .site = ask {
            await untilNoKeptWindowWaits(patience: outside.patience)
        }
        if ask == .privateWindow {
            taker.showPrivateWindow()
            return .done
        }
        taker.showAskedWindow()
        guard let window = taker.askedWindow, let windowID = window.windowID else { return .failed }
        let answer: CoreAnswer?
        switch ask {
        case .newTab:
            var open = WTOpenTab()
            open.windowID = windowID
            answer = core.send(.openTab(open))
        case let .showSpace(space):
            var show = WTSwitchSpace()
            show.windowID = windowID
            show.spaceID = space
            answer = core.send(.switchSpace(show))
        case let .address(address):
            answer = window.openingFromOutside(address)
        case let .shared(text):
            answer = window.openingShared(text)
        case let .words(words):
            var search = WTSearchWords()
            search.windowID = windowID
            search.text = words
            answer = core.send(.searchWords(search))
        case let .site(key):
            var open = WTOpenSite()
            open.siteKey = key
            answer = core.send(.openSite(open))
        case .privateWindow:
            answer = nil
        }
        guard let answer else { return .failed }
        do {
            let answered = try await answer.value
            if case let .error(refused) = answered {
                return .refused(refused.code)
            }
            // The window that shows a Site comes forward (113 §3.3).
            if case let .siteOpened(opened) = answered, opened.windowID != windowID {
                bringForward(opened.windowID)
            }
            return .done
        } catch let CoreError.refused(code, _) {
            return .refused(code)
        } catch {
            return .failed
        }
    }
}

/// What fake mode asks of the app as the system asks it from outside (103), which a test cannot
/// have the system do: the asks, so many seconds apart.
struct FakeAsks: Equatable {
    let asks: [OutsideAsk]
    let every: Duration
}

extension OutsideAsk {
    /// An ask as fake mode's knob writes it: `new-tab`, `private-window`, `space:<number>`,
    /// `address:<address>`, `site:<key>` (113), and the Mac's services' `shared:<text>` and
    /// `words:<text>` (108), whose text is written as in an address (`%20` for a space). Nothing
    /// for anything else.
    init?(fake word: String) {
        switch word {
        case "new-tab":
            self = .newTab
        case "private-window":
            self = .privateWindow
        default:
            if word.hasPrefix("space:"), let space = UInt64(word.dropFirst("space:".count)), space > 0 {
                self = .showSpace(space)
            } else if word.hasPrefix("site:"), let key = UInt64(word.dropFirst("site:".count)), key > 0 {
                self = .site(key)
            } else if word.hasPrefix("address:"), word.count > "address:".count {
                self = .address(String(word.dropFirst("address:".count)))
            } else if let text = Self.text(of: word, after: "shared:") {
                self = .shared(text)
            } else if let words = Self.text(of: word, after: "words:") {
                self = .words(words)
            } else {
                return nil
            }
        }
    }

    /// What follows `prefix` in fake mode's word, written as in an address. Nil where it is not
    /// that word, or holds nothing, or is not written so.
    private static func text(of word: String, after prefix: String) -> String? {
        guard word.hasPrefix(prefix), let text = String(word.dropFirst(prefix.count)).removingPercentEncoding else {
            return nil
        }
        return text.isEmpty ? nil : text
    }
}

extension BrowserSession {
    /// What fake mode asks (103): `WEBTIGER_FAKE_ASK`, with spaces or lines between the asks,
    /// so many seconds apart (`WEBTIGER_FAKE_ASK_EVERY`). None without the seconds, none where
    /// an ask is not one fake mode knows, and none outside fake mode.
    static func fakeAsks(fake: Bool, environment: [String: String]) -> FakeAsks? {
        let words = (environment["WEBTIGER_FAKE_ASK"] ?? "").split(whereSeparator: \.isWhitespace).map(String.init)
        let asks = words.compactMap(OutsideAsk.init(fake:))
        guard fake, !asks.isEmpty, asks.count == words.count,
              let every = Int(environment["WEBTIGER_FAKE_ASK_EVERY"] ?? ""), every > 0
        else {
            return nil
        }
        return FakeAsks(asks: asks, every: .seconds(every))
    }

    /// Asks what fake mode asks, each in turn, so many seconds apart, as the intents ask it; on
    /// a Mac, the services' asks as AppKit hands the app's services what they are for (108).
    func askAsFakeModeDoes(_ fake: FakeAsks) {
        Task { [weak self] in
            for ask in fake.asks {
                try? await Task.sleep(for: fake.every)
                #if os(macOS)
                    // The services' asks are handed to the app's services, as AppKit hands
                    // them what another app's selection gave (108).
                    if ServicesOffered.handAsAppKitDoes(ask) {
                        continue
                    }
                #endif
                _ = await self?.ask(ask)
            }
        }
    }
}

extension BrowserModel: TakesAsks {
    /// On a Mac the window is what an ask is made of, once the core has made it: one that is
    /// neither private nor Quick, and that the core has not closed.
    var askedWindow: BrowserModel? {
        windowID != nil && !isPrivate && !isQuick && !isClosedByTheCore ? self : nil
    }

    func showAskedWindow() {
        if let windowID {
            session.bringForward(windowID)
        }
    }

    /// A private window on a Mac is a window of its own: the session opens one (`ask`).
    func showPrivateWindow() {}
}

/// A browser window says when it comes in front, and when it opens (103 §3.2): asks from
/// outside are made of the one last in front. On a Mac, where each browser window is a window
/// of the system's; where the app shows one window at a time, the system's window says it.
struct ComesInFront: ViewModifier {
    let model: BrowserModel
    @Environment(\.appearsActive) private var appearsActive

    func body(content: Content) -> some View {
        content
            .onChange(of: appearsActive, initial: true) { say() }
            .onChange(of: model.windowID, initial: true) { say() }
    }

    private func say() {
        guard model.askedWindow != nil else { return }
        if appearsActive {
            model.session.outside.cameInFront(model)
        } else {
            model.session.outside.opened(model)
        }
    }
}

#if os(macOS)
    public extension Scene {
        /// Opens the windows asks from outside the app want (103 §3.2), on a Mac: a browser
        /// window where none is open, and private windows. The app's own scene is there with
        /// no window open, and opens them with the app's own `openWindow`.
        func opensWindowsForAsks(of session: BrowserSession?, with openWindow: OpenWindowAction) -> some Scene {
            onChange(of: session?.outside.windowsToOpen ?? []) {
                for window in session?.outside.takeWindowsToOpen() ?? [] {
                    openWindow(id: window)
                }
            }
        }
    }
#endif
