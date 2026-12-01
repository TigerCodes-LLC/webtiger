// The page of link rules (087 §3.6), its model: the rules as the core has them, the Spaces a
// rule can name, and the rule being made. What a rule may look for, whether it is there
// already and which address it means are the core's to say: the shell asks.
import Foundation
import Observation
import WTContract
import WTCoreClient

/// One rule as the page says it: which rule, the words of its sentence, what it looks for,
/// and the name of its Space as the core has it (none for the Space the app made, until a
/// person names it: the shell has a word for that).
struct LinkRuleRow: Hashable {
    let id: UInt64
    let words: Word
    let pattern: String
    let space: String
}

@MainActor
@Observable
final class LinkRulesModel {
    /// The rules as the core has them, in the order they are tried.
    private(set) var rules: [WTLinkRule] = []
    /// The Spaces there are, in their order: what a rule can name.
    private(set) var spaces: [WTSpaceSummary] = []
    /// What is in the field: what a new rule is to look for, the person's to type.
    var pattern = ""
    /// How a new rule is to look.
    var how = WTLinkRuleHow.contains
    /// The Space a new rule is to name: the one the window shows, until another is chosen.
    var space: UInt64
    /// The core has said what the rules and the Spaces are. Until then nothing is said of
    /// them: a page that is empty because nobody has answered does not say "no rules".
    private(set) var loaded = false
    /// Why the core would not take the rule, by its code; nothing when it did, or when
    /// nothing has been sent.
    private(set) var refusal: String?
    /// A rule is on its way to the core.
    private(set) var isAdding = false

    private let core: any CoreClient
    /// Counts what was asked: an answer to anything but the last question is out of date.
    private var asked = 0

    /// A page opened in a window that shows `shown`.
    init(core: any CoreClient, shown: UInt64) {
        self.core = core
        space = shown
    }

    /// A model as a picture of the page (004): what a core said, what is in the field, and
    /// why a rule was refused, with nothing asked of anybody.
    init(core: any CoreClient, rules: [WTLinkRule], spaces: [WTSpaceSummary], pattern: String, refusal: String?) {
        self.core = core
        self.rules = rules
        self.spaces = spaces
        self.pattern = pattern
        self.refusal = refusal
        space = spaces.first?.spaceID ?? 0
        loaded = true
    }

    /// There is something in the field to send, a Space to name, and nothing on its way.
    /// Whether the text will do for a rule is the core's to say. (Until the core has said
    /// what the Spaces are there is none to name.)
    var canAdd: Bool {
        !isAdding && !pattern.isEmpty && spaces.contains { $0.spaceID == space }
    }

    /// The core has said there are no rules. Until it has answered, the page says nothing of
    /// rules: not that there are none.
    var saysNone: Bool {
        loaded && rules.isEmpty
    }

    /// The rules as the page says them, in the order they are tried. A rule whose Space the
    /// page has not been told of says nothing until it has.
    var rows: [LinkRuleRow] {
        rules.compactMap { rule in
            guard let space = spaces.first(where: { $0.spaceID == rule.spaceID }) else { return nil }
            let words = rule.how == .is ? Words.linksRuleIs : Words.linksRuleContains
            return LinkRuleRow(id: rule.id, words: words, pattern: rule.pattern, space: space.name)
        }
    }

    /// Asks the core what the Spaces and the rules are.
    func reload() {
        asked += 1
        let question = asked
        let spacesSaid = core.send(.querySpaces(WTQuerySpaces()))
        let rulesSaid = core.send(.queryLinkRules(WTQueryLinkRules()))
        Task { [weak self] in
            guard case let .spacesPage(page) = try? await spacesSaid.value,
                  case let .linkRules(said) = try? await rulesSaid.value,
                  let self, question == asked else { return }
            spaces = page.spaces
            rules = said.rules
            // The Space a new rule names is one there is: the one the window shows, or,
            // where the page was told of none such, the first.
            if !page.spaces.contains(where: { $0.spaceID == self.space }) {
                space = page.spaces.first?.spaceID ?? 0
            }
            loaded = true
        }
    }

    /// The page is gone: nothing that is answered from now is shown.
    func stop() {
        asked += 1
    }

    /// Sends the rule the field and the two choices describe, the text as it was typed.
    /// Taken, the field is emptied and the core is asked what the rules are. Refused,
    /// nothing has changed, and what was typed stays in the field.
    func add() {
        guard canAdd else { return }
        let sent = pattern
        var add = WTAddLinkRule()
        add.pattern = sent
        add.how = how
        add.spaceID = space
        isAdding = true
        refusal = nil
        let answer = core.send(.addLinkRule(add))
        Task { [weak self] in
            var refused: String?
            do {
                switch try await answer.value {
                case .linkRuleAdded: break
                // A core says no by throwing; one that answers with the error says the same.
                case let .error(error): refused = error.code
                default: refused = "link_rule.not_added"
                }
            } catch let CoreError.refused(code, _) {
                refused = code
            } catch {
                refused = "link_rule.not_added"
            }
            guard let self else { return }
            isAdding = false
            refusal = refused
            if refused == nil {
                // (Unless something else has been typed since.)
                if pattern == sent {
                    pattern = ""
                }
                reload()
            }
        }
    }

    /// Takes a rule away: gone at once, and then as the core says.
    func remove(_ id: UInt64) {
        rules.removeAll { $0.id == id }
        var remove = WTRemoveLinkRule()
        remove.id = id
        asked += 1
        let question = asked
        let answer = core.send(.removeLinkRule(remove))
        Task { [weak self] in
            _ = try? await answer.value
            // Whatever it answered, the rules are what the core says they are; unless
            // something more was asked meanwhile, or the page has gone.
            guard let self, question == asked else { return }
            reload()
        }
    }

    /// A rule as a sentence: what it looks for, how, and its Space by the name it is shown
    /// by (the shell's word, for the Space the app made, until a person names it).
    nonisolated static func sentence(_ row: LinkRuleRow, _ locale: Locale = .current) -> String {
        row.words.filled(row.pattern, SpaceName.shown(row.space, locale: locale), locale: locale)
    }

    /// The words for a code a rule was refused with: its own, or those for a rule that
    /// could not be added where no more is known. Never the code's text.
    static func words(for code: String, _ locale: Locale = .current) -> String {
        (Word(named: "error." + code) ?? Words.errorLinkRuleNotAdded).string(locale)
    }
}

extension BrowserModel {
    /// The window can have the page of link rules: it is open, and no private one. A rule
    /// is kept, where nothing of a private window is; and no rule sends one anywhere.
    var canMakeLinkRules: Bool {
        windowID != nil && !isPrivate
    }

    /// Opens the page of link rules (087): from the command bar.
    func openLinkRules() {
        guard canMakeLinkRules else { return }
        asksForLinkRules = true
    }

    func closeLinkRules() {
        asksForLinkRules = false
    }
}
