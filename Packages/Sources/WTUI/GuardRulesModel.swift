// The page of your rules (079), its model: a person's own rules for Guard as the core has
// them, the text being written, and what the core says of the rules that are saved. Which
// line is a rule, and how many are in force, are the core's to say: the shell asks.
import Foundation
import Observation
import WTContract
import WTCoreClient

@MainActor
@Observable
final class GuardRulesModel {
    /// The rules as the core has them: what was saved.
    private(set) var saved = ""
    /// What is in the field: the person's to change. It is the saved text until they type.
    var text = ""
    /// How many of the saved lines are rules in force, and how many are lines Guard cannot
    /// use: the core's counts.
    private(set) var inForce: UInt32 = 0
    private(set) var unused: UInt32 = 0
    /// The core has said what the rules are. Until then nothing is said of them, and nothing
    /// can be saved: a field that is empty because nobody has answered is not "no rules".
    private(set) var loaded = false
    /// Why the core would not take the text, by its code; nothing when it did, or when
    /// nothing has been sent.
    private(set) var refusal: String?
    /// A text is on its way to the core.
    private(set) var isSaving = false

    private let core: any CoreClient
    /// Counts what was asked: an answer to anything but the last question is out of date.
    private var asked = 0

    init(core: any CoreClient) {
        self.core = core
    }

    /// A model as a picture of the page (004): what a core said, what is in the field, and
    /// why a text was refused, with nothing asked of anybody.
    init(core: any CoreClient, saved: String, text: String, inForce: UInt32, unused: UInt32, refusal: String?) {
        self.core = core
        self.saved = saved
        self.text = text
        self.inForce = inForce
        self.unused = unused
        self.refusal = refusal
        loaded = true
    }

    /// What is in the field differs from what is saved.
    var hasChanges: Bool {
        loaded && text != saved
    }

    var canSave: Bool {
        hasChanges && !isSaving
    }

    /// There are saved rules to say something of: any line that is not blank. (Until the
    /// core has answered there are none to speak of.)
    var saysCounts: Bool {
        !saved.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    /// Asks the core what the rules are, and what it says of them.
    func reload() {
        asked += 1
        let question = asked
        let answer = core.send(.queryGuardRules(WTQueryGuardRules()))
        Task { [weak self] in
            guard case let .guardRules(rules) = try? await answer.value, let self, question == asked else { return }
            // The field holds the saved text, unless something else has been typed since.
            if !loaded || text == saved {
                text = rules.text
            }
            saved = rules.text
            inForce = rules.inForce
            unused = rules.unused
            loaded = true
        }
    }

    /// Sends the whole text, in the place of the rules there were. When the core has taken
    /// it, the core is asked what the rules are again, counts and all. Refused, nothing has
    /// changed, and what was typed stays in the field.
    func save() {
        guard canSave else { return }
        let sent = text
        var set = WTSetGuardRules()
        set.text = sent
        isSaving = true
        refusal = nil
        let answer = core.send(.setGuardRules(set))
        Task { [weak self] in
            var refused: String?
            do {
                switch try await answer.value {
                case .ack: break
                // A core says no by throwing; one that answers with the error says the same.
                case let .error(error): refused = error.code
                default: refused = "guard.rules_failed"
                }
            } catch let CoreError.refused(code, _) {
                refused = code
            } catch {
                refused = "guard.rules_failed"
            }
            guard let self else { return }
            isSaving = false
            refusal = refused
            if refused == nil {
                // What was sent is what is saved: said at once, and then as the core says it.
                saved = sent
                reload()
            }
        }
    }

    /// The words for why the rules were not saved: the code's own, or what is said when no
    /// more is known. Never the code's text.
    static func words(for code: String) -> String {
        (Word(named: "error." + code) ?? Words.errorGuardRulesFailed).string()
    }
}

extension BrowserModel {
    /// Opens the page of a person's rules (079): from Guard's panel, or from the command
    /// bar, where no page need be open.
    func openGuardRules() {
        asksForRules = true
    }

    func closeGuardRules() {
        asksForRules = false
    }
}
