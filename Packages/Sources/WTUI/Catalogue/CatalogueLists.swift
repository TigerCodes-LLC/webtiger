// The page of lists (081), for the design catalogue (004) and its pictures: what a core
// would say of the lists a person added, with no core behind it.
import SwiftUI
import WTContract
import WTCoreClient

/// One state of the page of lists.
enum CatalogueLists: String, CaseIterable, Identifiable {
    /// No lists yet: an empty field, and nothing to update.
    case none
    /// Four lists: one that arrived, with lines Guard cannot use here; one being fetched for
    /// the first time, named by its host until it says what it is called; one whose last
    /// fetch failed, with the rules that arrived before still in force; and one that is off,
    /// of which no count is said.
    /// One address is longer than the page is wide.
    case some
    /// An address the core would not take, still in the field, over one list.
    case refused

    var id: String {
        rawValue
    }

    /// The state's name in the catalogue.
    var title: Word {
        switch self {
        case .none: Words.catalogueStateListsNone
        case .some: Words.catalogueStateListsSome
        case .refused: Words.catalogueStateListsRefused
        }
    }

    /// Midday on the twenty-ninth of November 2026, in milliseconds.
    private static let arrived: Int64 = 1_795_953_600_000

    /// Lists as a core would say them. The hosts are the documentation's own.
    private static var lists: [WTGuardList] {
        var first = WTGuardList()
        first.id = 1
        first.address = "https://lists.example.org/ads.txt"
        first.name = "Example Ads"
        first.on = true
        first.inForce = 61234
        first.unused = 1204
        first.fetchedAt = arrived

        var coming = WTGuardList()
        coming.id = 2
        coming.address = "https://a-host-whose-name-is-long.example.com/filters/lists/of/everything/that-tracks-anybody-anywhere.txt"
        coming.name = "a-host-whose-name-is-long.example.com"
        coming.on = true
        coming.fetching = true

        var failed = WTGuardList()
        failed.id = 3
        failed.address = "https://lists.example.net/privacy.txt"
        failed.name = "Example Privacy"
        failed.on = true
        failed.inForce = 18020
        failed.fetchedAt = arrived - 86_400_000
        failed.error = "guard.list_unreachable"

        var off = WTGuardList()
        off.id = 4
        off.address = "https://lists.example.org/annoyances.txt"
        off.name = "Example Annoyances"
        // (Counted by the core, on or off; not said of a list that is off.)
        off.inForce = 5200
        off.unused = 310
        off.fetchedAt = arrived - 3 * 86_400_000
        return [first, coming, failed, off]
    }

    /// A model as the state has it: nothing is asked of any core.
    @MainActor
    func model() -> GuardListsModel {
        let core = ScriptedCore { _ in .ack(WTAck()) }
        switch self {
        case .none:
            return GuardListsModel(core: core, lists: [], address: "", refusal: nil)
        case .some:
            return GuardListsModel(core: core, lists: Self.lists, address: "", refusal: nil)
        case .refused:
            return GuardListsModel(
                core: core, lists: [Self.lists[0]], address: "http://lists.example.org/more.txt", refusal: "guard.list_not_secure"
            )
        }
    }
}

/// The page of lists in one state. Its times are shown as one place and one language would
/// show them, so a picture of it is the same wherever it is drawn.
struct CatalogueListsPage: View {
    @State private var model: GuardListsModel

    init(state: CatalogueLists) {
        _model = State(initialValue: state.model())
    }

    var body: some View {
        GuardListsView(model: model, done: {})
            .environment(\.timeZone, Self.calendar.timeZone)
            .environment(\.calendar, Self.calendar)
            .environment(\.locale, Locale(identifier: "en_GB"))
    }

    private static let calendar: Calendar = {
        var calendar = Calendar(identifier: .gregorian)
        calendar.timeZone = TimeZone(identifier: "UTC") ?? .gmt
        calendar.locale = Locale(identifier: "en_GB")
        return calendar
    }()
}
