// Sites in the system's search (113): every Site, as an entity of App Intents that the system's
// search keeps, each by the core's key for it; told the system as the app starts and each time it
// goes behind; and picked there, shown in its window by the intent that opens a Site, which the
// Shortcuts app offers too. Nothing is decided here: what is a Site, and where it is, are the
// core's (`QuerySites`, `OpenSite`), and the window that shows it comes forward.
//
// Fake mode, a profile and every session a test makes tell a stand-in, which keeps what it is
// told (§3.5): a test that put Sites in the system's index would leave them in the search of the
// machine it ran on.
public import AppIntents
public import CoreSpotlight
public import Foundation
#if os(macOS)
    import AppKit
#else
    import UIKit
#endif
import WTContract
import WTCoreClient

/// A Site as the system's search keeps one, and as the Shortcuts app offers one to choose (113
/// §3.4): by the core's key for it, with the name it is shown by and the name of its Space; and
/// its home's host, a word it is found by that is not shown.
public struct SiteEntity: AppEntity, IndexedEntity, Equatable {
    public static let typeDisplayRepresentation: TypeDisplayRepresentation = "intents.site.kind"
    public static let defaultQuery = SiteQuery()
    public let id: Int
    /// The Site's name, or its home's host where it has none.
    public let name: String
    /// The name of its Space, as the app shows it.
    public let space: String
    /// Its home's host.
    public let host: String

    public var displayRepresentation: DisplayRepresentation {
        DisplayRepresentation(title: "\(name)", subtitle: "\(space)")
    }

    /// What the system's search finds it by besides its name and its Space's: its home's host.
    public var attributeSet: CSSearchableItemAttributeSet {
        let attributes = defaultAttributeSet
        attributes.keywords = host.isEmpty ? [] : [host]
        return attributes
    }
}

/// The Sites an intent offers, and those the system asks for by their keys: those the core lists,
/// in its order. The core is asked each time, and needs no window for it.
public struct SiteQuery: EntityQuery {
    public init() {}

    public func entities(for identifiers: [Int]) async throws -> [SiteEntity] {
        await SiteEntity.offered().filter { identifiers.contains($0.id) }
    }

    public func suggestedEntities() async throws -> [SiteEntity] {
        await SiteEntity.offered()
    }
}

extension SiteEntity {
    /// The Sites the session the intents ask lists; none where there is no session.
    @MainActor
    static func offered() async -> [SiteEntity] {
        await BrowserSession.forIntents?.sitesToChoose() ?? []
    }
}

/// A Site shown, as it is picked in the system's search or the Shortcuts app opens one (113
/// §3.3): the window whose row holds it shows its Space, with the Site in front, and comes
/// forward. The system's search runs it for a Site, as Apple's documentation says it does for an
/// entity it keeps whose app has an intent that opens one.
public struct OpenSiteIntent: OpenIntent {
    public static let title: LocalizedStringResource = "intents.site"
    public static let supportedModes: IntentModes = .foreground
    @Parameter(title: "intents.site.parameter")
    public var target: SiteEntity

    public init() {}

    init(target: SiteEntity) {
        self.target = target
    }

    /// A key the core never gave (one below nought, from a shortcut somebody made by hand) is
    /// asked as nought, which the core says is no Site's.
    var ask: OutsideAsk {
        .site(UInt64(clamping: target.id))
    }

    public func perform() async throws -> some IntentResult {
        try await IntentAnswer.ask(ask)
        return .result()
    }
}

/// Where the session tells the Sites (113 D3): every Site at once, which is all the system's
/// search has of them after.
@MainActor
public protocol SiteIndex: AnyObject {
    func tell(_ sites: [SiteEntity]) async
}

/// The system's search, in an index of the app's own, as Apple's documentation advises: what it
/// had of the Sites is taken out, and every Site there is put in.
final class SystemSiteIndex: SiteIndex {
    func tell(_ sites: [SiteEntity]) async {
        await Self.replace(with: sites)
    }

    private nonisolated static func replace(with sites: [SiteEntity]) async {
        let index = CSSearchableIndex(name: "Sites")
        try? await index.deleteAppEntities(ofType: SiteEntity.self)
        try? await index.indexAppEntities(sites)
    }
}

/// Fake mode's stand-in for the system's search (113 §3.5), and every session's a test makes: it
/// keeps the Sites it was told last, for a suite to read, and tells the system nothing.
public final class StandInSiteIndex: SiteIndex {
    /// The Sites it was told last.
    public private(set) var told: [SiteEntity] = []
    /// How many times it has been told.
    public private(set) var times = 0

    public init() {}

    public func tell(_ sites: [SiteEntity]) async {
        told = sites
        times += 1
    }
}

extension BrowserSession {
    /// The Sites the core lists (113), each as the system's search keeps one: by its key, named
    /// by its name or its home's host, with the name of its Space as the app shows it. None where
    /// the core did not answer.
    func sitesToChoose() async -> [SiteEntity] {
        await listedSites() ?? []
    }

    /// The Sites the core lists; nil where it did not answer, which is not that there are none.
    private func listedSites() async -> [SiteEntity]? {
        let sites = core.send(.querySites(WTQuerySites()))
        let spaces = core.send(.querySpaces(WTQuerySpaces()))
        guard case let .sitesPage(page) = try? await sites.value else { return nil }
        var names: [UInt64: String] = [:]
        if case let .spacesPage(listed) = try? await spaces.value {
            for space in listed.spaces {
                names[space.spaceID] = SpaceName.shown(space.name)
            }
        }
        return page.sites.compactMap { site in
            guard let id = Int(exactly: site.siteKey) else { return nil }
            let host = URL(string: site.home)?.host() ?? ""
            return SiteEntity(id: id, name: site.name.isEmpty ? host : site.name, space: names[site.spaceID] ?? "", host: host)
        }
    }

    /// Tells the system's search every Site there is (113 §3.4): at the first time in a run,
    /// and after only where the Sites are not as it was told them last. Not where the core did
    /// not answer: what the system has is left as it was, rather than emptied.
    func tellTheSystemsSearch() async {
        guard let sites = await listedSites(), sites != sitesTold else { return }
        sitesTold = sites
        await siteIndex.tell(sites)
    }

    /// Says what the system says of the default browser (109), and tells its search the Sites
    /// (113), now and from now on.
    func keepUpWithTheSystemFromNowOn() {
        sayDefaultBrowserFromNowOn()
        tellTheSystemsSearchFromNowOn()
    }

    /// Tells the system's search the Sites now, and each time the app goes behind (113 D3): a
    /// person changes their Sites in the app, which is in front while they do.
    func tellTheSystemsSearchFromNowOn(centre: NotificationCenter = .default) {
        tellTheSystemsSearchSoon()
        guard goingBehind == nil else { return }
        goingBehind = centre.addObserver(forName: Self.appGoesBehind, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated {
                self?.tellTheSystemsSearchSoon()
            }
        }
    }

    /// Tells the system's search the Sites, not waiting for it.
    private func tellTheSystemsSearchSoon() {
        Task {
            await tellTheSystemsSearch()
        }
    }

    /// What the system says as the app goes behind.
    static var appGoesBehind: Notification.Name {
        #if os(macOS)
            NSApplication.didResignActiveNotification
        #else
            UIApplication.didEnterBackgroundNotification
        #endif
    }
}
