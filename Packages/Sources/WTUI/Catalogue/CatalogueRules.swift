// The page of your rules (079), for the design catalogue (004) and its pictures: what a core
// would say of a person's rules, with no core behind it.
import SwiftUI
import WTContract
import WTCoreClient

/// One state of the page of a person's rules.
enum CatalogueRules: String, CaseIterable, Identifiable {
    /// No rules yet: an empty field, nothing said of any, and nothing to save.
    case none
    /// Rules that are saved: a comment, three rules in force, and a line that would put a
    /// script in a page, which Guard cannot use. One line is longer than the field is wide.
    case saved
    /// The same, with a rule typed since and not saved: "Cancel", and "Save" to be pressed.
    case changed
    /// A text the core would not take for its length.
    case refused

    var id: String {
        rawValue
    }

    /// The state's name in the catalogue.
    var title: Word {
        switch self {
        case .none: Words.catalogueStateRulesNone
        case .saved: Words.catalogueStateRulesSaved
        case .changed: Words.catalogueStateRulesChanged
        case .refused: Words.catalogueStateRulesRefused
        }
    }

    /// Rules as a person might write them. The hosts are the documentation's own.
    private static let rules = """
    ! What I do not want fetched.
    ||ads.example.com^
    ||tracker.example.net^$third-party
    @@||ads.example.com/consent.js$script,domain=shop.example.org|news.example.org|a-site-whose-name-is-long.example.com
    shop.example.org##+js(nowebrtc)

    """

    /// A model as the state has it: nothing is asked of any core.
    @MainActor
    func model() -> GuardRulesModel {
        let core = ScriptedCore { _ in .ack(WTAck()) }
        switch self {
        case .none:
            return GuardRulesModel(core: core, saved: "", text: "", inForce: 0, unused: 0, refusal: nil)
        case .saved:
            return GuardRulesModel(core: core, saved: Self.rules, text: Self.rules, inForce: 3, unused: 1, refusal: nil)
        case .changed:
            let typed = Self.rules + "||banners.example.org^\n"
            return GuardRulesModel(core: core, saved: Self.rules, text: typed, inForce: 3, unused: 1, refusal: nil)
        case .refused:
            let typed = Self.rules + "||banners.example.org^\n"
            return GuardRulesModel(core: core, saved: Self.rules, text: typed, inForce: 3, unused: 1, refusal: "guard.rules_too_long")
        }
    }
}

/// The page of a person's rules in one state.
struct CatalogueRulesPage: View {
    @State private var model: GuardRulesModel

    init(state: CatalogueRules) {
        _model = State(initialValue: state.model())
    }

    var body: some View {
        GuardRulesView(model: model, done: {})
            .environment(\.locale, Locale(identifier: "en_GB"))
    }
}
