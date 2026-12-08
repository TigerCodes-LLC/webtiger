// The app's intents (103 §3.4): what the system can ask of WebTiger from outside it, in the
// Shortcuts app and in Spotlight, and on the iPhone and the iPad by Siri and the App Shortcuts:
// a Space shown, a new tab, a private window, an address. Each asks the session (OutsideAsks),
// which makes the ask of the window that takes what comes from outside (§3.2), and says what the
// session answered. Nothing is decided here: which window is the session's to say; what opens,
// and what is refused, the core's.
//
// They ask the session the app gives them as it starts (`BrowserSession.forIntents`); where the
// core did not start there is none, and every ask fails. They run in the app's own process, which
// comes forward for them. App Intents' own dependencies are not used: it sets them only as the
// system runs an intent, so no test could run one with them.
//
// The words the system shows of them are keys of the catalogue's (`intents.…`): App Intents
// reads them as the apps are built, and the system looks for them in the app's own bundle, so
// the generator writes them into a String Catalog of the apps' as well as the package's (040,
// 103). Every other word is said by the app, by name, from the package's.
public import AppIntents
public import Foundation
import WTContract
import WTCoreClient

/// The package's intents, and the Space as the system offers one: what each app's own App
/// Intents package includes (103 D4).
public struct WebTigerIntents: AppIntentsPackage {}

/// A new tab, in front, in WebTiger's window, as the strip's button opens one.
public struct NewTabIntent: AppIntent {
    public static let title: LocalizedStringResource = "intents.new_tab"
    /// The app comes forward, and the ask is made of its window.
    public static let supportedModes: IntentModes = .foreground

    public init() {}

    var ask: OutsideAsk {
        .newTab
    }

    public func perform() async throws -> some IntentResult {
        try await IntentAnswer.ask(ask)
        return .result()
    }
}

/// A private window, shown, as New Private Window opens one.
public struct NewPrivateWindowIntent: AppIntent {
    public static let title: LocalizedStringResource = "intents.private_window"
    public static let supportedModes: IntentModes = .foreground

    public init() {}

    var ask: OutsideAsk {
        .privateWindow
    }

    public func perform() async throws -> some IntentResult {
        try await IntentAnswer.ask(ask)
        return .result()
    }
}

/// A Space, shown in WebTiger's window, as the list of Spaces shows one.
public struct OpenSpaceIntent: AppIntent {
    public static let title: LocalizedStringResource = "intents.space"
    public static let supportedModes: IntentModes = .foreground
    @Parameter(title: "intents.space.parameter")
    public var space: SpaceEntity

    public init() {}

    init(space: SpaceEntity) {
        self.space = space
    }

    /// A number the core never gave a Space (one below nought, from a shortcut somebody made by
    /// hand) is asked as nought, which the core says is no Space's.
    var ask: OutsideAsk {
        .showSpace(UInt64(clamping: space.id))
    }

    public func perform() async throws -> some IntentResult {
        try await IntentAnswer.ask(ask)
        return .result()
    }
}

/// An address, opened as a link pressed in another app is (031): whether it is one to open, and
/// where, is the core's to say.
public struct OpenAddressIntent: AppIntent {
    public static let title: LocalizedStringResource = "intents.address"
    public static let supportedModes: IntentModes = .foreground
    @Parameter(title: "intents.address.parameter")
    public var address: URL

    public init() {}

    init(address: URL) {
        self.address = address
    }

    var ask: OutsideAsk {
        .address(address.absoluteString)
    }

    public func perform() async throws -> some IntentResult {
        try await IntentAnswer.ask(ask)
        return .result()
    }
}

/// A Space as the system offers one to choose (103 §3.4): by the core's number for it, with its
/// name, or the app's word for the Space it made while nobody has named it.
public struct SpaceEntity: AppEntity, Equatable {
    public static let typeDisplayRepresentation: TypeDisplayRepresentation = "intents.space.kind"
    public static let defaultQuery = SpaceQuery()
    public let id: Int
    /// The name as it is shown.
    public let name: String

    public var displayRepresentation: DisplayRepresentation {
        DisplayRepresentation(title: "\(name)")
    }
}

/// The Spaces an intent offers: those the core lists, in the person's order, every one of them a
/// suggestion, since Spaces are few. The core is asked each time, and needs no window for it.
public struct SpaceQuery: EntityQuery {
    public init() {}

    public func entities(for identifiers: [Int]) async throws -> [SpaceEntity] {
        await SpaceEntity.offered().filter { identifiers.contains($0.id) }
    }

    public func suggestedEntities() async throws -> [SpaceEntity] {
        await SpaceEntity.offered()
    }
}

extension SpaceEntity {
    /// The Spaces the session the intents ask lists; none where there is no session.
    @MainActor
    static func offered() async -> [SpaceEntity] {
        await BrowserSession.forIntents?.spacesToChoose() ?? []
    }
}

public extension BrowserSession {
    /// The session the app's intents ask (103 §3.4), and on a Mac its services (108): the app's
    /// own, which it gives as it starts. None where the core did not start, and then every
    /// intent fails, and no service is offered.
    @MainActor static var forIntents: BrowserSession?
}

extension BrowserSession {
    /// The Spaces the core lists, in its order, each by its number and the name it is shown by.
    /// None where the core did not answer.
    func spacesToChoose() async -> [SpaceEntity] {
        let answer = core.send(.querySpaces(WTQuerySpaces()))
        guard case let .spacesPage(page) = try? await answer.value else { return [] }
        return page.spaces.compactMap { space in
            Int(exactly: space.spaceID).map { SpaceEntity(id: $0, name: SpaceName.shown(space.name)) }
        }
    }
}

/// What an intent says of the session's answer: nothing where the ask was done; otherwise the
/// words for what became of it, thrown, which the system shows: those of the core's code for a
/// refusal, and for a code with none of its own, or an ask that failed, the app's words for that.
enum IntentAnswer {
    /// Asks it of the session the intents ask, and says what that answered.
    @MainActor
    static func ask(_ ask: OutsideAsk) async throws {
        try await say(BrowserSession.forIntents?.ask(ask) ?? .failed)
    }

    static func say(_ answer: OutsideAnswer) throws {
        switch answer {
        case .done:
            return
        case let .refused(code):
            throw IntentRefusal(words: (Word(named: "error.\(code)") ?? Words.intentsFailed).string())
        case .failed:
            throw IntentRefusal(words: Words.intentsFailed.string())
        }
    }
}

/// An ask the app did not do, in the app's words, said at the moment.
struct IntentRefusal: Error, CustomLocalizedStringResourceConvertible {
    let words: String

    var localizedStringResource: LocalizedStringResource {
        "\(words)"
    }
}
