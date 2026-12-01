// The page of link rules (087), for the design catalogue (004) and its pictures: what a core
// would say of a person's rules and Spaces, with no core behind it.
import SwiftUI
import WTContract
import WTCoreClient

/// One state of the page of link rules.
enum CatalogueLinks: String, CaseIterable, Identifiable {
    /// No rules yet: an empty field, the Space the window shows chosen.
    case none
    /// Three rules: one that looks in an address, for a Space with a name; one that means an
    /// address, for the Space the app made, which has none; and one whose text and whose
    /// Space's name are each longer than the page is wide.
    case some
    /// A rule the core would not take, still in the field, over one rule.
    case refused

    var id: String {
        rawValue
    }

    /// The state's name in the catalogue.
    var title: Word {
        switch self {
        case .none: Words.catalogueStateLinksNone
        case .some: Words.catalogueStateLinksSome
        case .refused: Words.catalogueStateLinksRefused
        }
    }

    /// Spaces as a core would say them: the app's own, unnamed; and two a person made.
    private static var spaces: [WTSpaceSummary] {
        let names = ["", "Work", "A Space whose name is longer than the page is wide, as a name may be"]
        return names.enumerated().map { place, name in
            var space = WTSpaceSummary()
            space.spaceID = UInt64(place + 1)
            space.name = name
            return space
        }
    }

    /// A rule as a core would say one.
    private static func rule(_ id: UInt64, _ pattern: String, _ how: WTLinkRuleHow, _ space: UInt64) -> WTLinkRule {
        var said = WTLinkRule()
        said.id = id
        said.pattern = pattern
        said.how = how
        said.spaceID = space
        return said
    }

    /// Rules as a core would say them. The hosts are the documentation's own.
    private static var rules: [WTLinkRule] {
        let long = "tracker.example.com/projects/a-project-with-a-long-name/boards/the-board-everybody-looks-at?view=mine"
        return [
            rule(1, "tracker.example.com", .contains, 2),
            rule(2, "example.com/board", .is, 1),
            rule(3, long, .contains, 3),
        ]
    }

    /// A model as the state has it: nothing is asked of any core.
    @MainActor
    func model() -> LinkRulesModel {
        let core = ScriptedCore { _ in .ack(WTAck()) }
        switch self {
        case .none:
            return LinkRulesModel(core: core, rules: [], spaces: Self.spaces, pattern: "", refusal: nil)
        case .some:
            return LinkRulesModel(core: core, rules: Self.rules, spaces: Self.spaces, pattern: "", refusal: nil)
        case .refused:
            let one = Array(Self.rules.prefix(1))
            return LinkRulesModel(core: core, rules: one, spaces: Self.spaces, pattern: "tracker.example.com", refusal: "link_rule.exists")
        }
    }
}

/// The page of link rules in one state.
struct CatalogueLinksPage: View {
    @State private var model: LinkRulesModel

    init(state: CatalogueLinks) {
        _model = State(initialValue: state.model())
    }

    var body: some View {
        LinkRulesView(model: model, done: {})
            .environment(\.locale, Locale(identifier: "en_GB"))
    }
}
